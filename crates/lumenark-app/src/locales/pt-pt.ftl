# lumenark: tag = pt-pt
# lumenark: autonym = Português europeu
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (desenvolvimento)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = O Lumenark teve de fechar: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Pronto
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = A usar o processador, mais lento ({ $technical-details })
status-without-effect = O efeito “{ $name }” não pode ser usado: { $technical-details }
error-folder-open = Falha ao abrir a pasta: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versão { $version }
settings-label = Definições
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Definições…
menu-plugins = Plugins…
menu-galleries = Galerias…
menu-shared-projects = Projetos partilhados…
menu-import-history = Histórico de importações…
menu-assistant-changes = Alterações por assistentes…
menu-catalog-backup = Cópia de segurança do catálogo…
menu-about = Acerca de…
menu-exit = Sair
menu-tooltip = Menu
module-library = Biblioteca
module-develop = Revelação
module-export = Exportar
module-print = Imprimir
module-export-hint-library = Selecione primeiro as fotos a exportar
module-export-hint-photo = Abra primeiro uma foto
about-title = Acerca do Lumenark
about-credits = Créditos
about-license = Licença:
about-home-page = Página inicial
device-lost-saved = A placa gráfica deixou de responder e o Lumenark tem de fechar. As suas edições estão guardadas. Inicie o Lumenark novamente.
device-lost-unsaved = A placa gráfica deixou de responder e o Lumenark tem de fechar. As suas últimas edições não puderam ser guardadas. Inicie o Lumenark novamente.
exit-save-error = As suas últimas edições não puderam ser guardadas: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
status-video-opened = O vídeo está aberto no leitor predefinido
error-video-play = Falha ao reproduzir o vídeo: { $technical-details }
error-thumbnail-create = Falha ao criar a miniatura: { $technical-details }
error-catalog-read = Falha ao ler o catálogo: { $technical-details }
status-other-edits = { $author } também editou esta foto. Essas edições estão no histórico
status-other-edits-assistant = Um assistente também editou esta foto. Essas edições estão no histórico
status-edits-saved-again = As edições voltam a ser guardadas
error-edits-save-retry = Falha ao guardar as edições, a tentar novamente: { $technical-details }
status-shared-photo-read-only = Não pode editar esta foto de um projeto partilhado. Crie uma cópia virtual para a editar
error-edits-read = Falha ao ler as edições: { $technical-details }
error-soft-proof = A prova de cor está desligada: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = A verificar a biblioteca…
recovery-repairing = A reparar a biblioteca. Pode demorar alguns minutos…
recovery-replacing = A abrir a biblioteca…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Detalhes: Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] Detalhes: A cópia de segurança desapareceu: { $path }
    [damaged-copy] Detalhes: A cópia difere do ficheiro original
    [catalog-unsupported-version] Detalhes: A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] Detalhes: Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] Detalhes: O catálogo está em uso
    [catalog-damaged] Detalhes: O catálogo está danificado: { $technical-details }
   *[raw] Detalhes: { $technical-details }
}
recovery-damaged-title = A sua biblioteca está danificada
recovery-damaged-text = Uma parte do ficheiro com a sua biblioteca e edições não pode ser lida. As suas fotos não são afetadas. O Lumenark pode tentar repará-la e guarda o ficheiro danificado.
recovery-damaged-open = Pode continuar sem a reparar, mas podem faltar fotos, o dano pode agravar-se e o que alterar agora pode perder-se.
recovery-wait = Para a reparar, aguarde até que as importações, exportações e outras tarefas terminem.
recovery-repair = Tentar reparar
recovery-show-backups = Mostrar cópias de segurança…
recovery-not-now = Agora não
recovery-close = Fechar o Lumenark
recovery-try-again = Tentar novamente
recovery-incomplete-title = A biblioteca só pode ser parcialmente reparada
recovery-saved-photos = { $count ->
    [one] { $count } foto pode ser salva.
    [many] { $count } fotos podem ser salvas.
   *[other] { $count } fotos podem ser salvas.
}
recovery-lost-photos = { $count ->
    [one] Pelo menos { $count } foto perde-se da biblioteca. O seu ficheiro não é afetado e pode importá-la novamente.
    [many] Pelo menos { $count } fotos perdem-se da biblioteca. Os seus ficheiros não são afetados e pode importá-las novamente.
   *[other] Pelo menos { $count } fotos perdem-se da biblioteca. Os seus ficheiros não são afetados e pode importá-las novamente.
}
recovery-lost-edits = { $count ->
    [one] { $count } foto volta a edições anteriores, ou não tem nenhuma.
    [many] { $count } fotos voltam a edições anteriores, ou não têm nenhuma.
   *[other] { $count } fotos voltam a edições anteriores, ou não têm nenhuma.
}
recovery-lost-others = { $count ->
    [one] Pelo menos { $count } outra entrada perde-se, como um passo do histórico, uma pasta ou uma palavra-chave.
    [many] Pelo menos { $count } outras entradas perdem-se, como passos do histórico, pastas ou palavras-chave.
   *[other] Pelo menos { $count } outras entradas perdem-se, como passos do histórico, pastas ou palavras-chave.
}
recovery-left-projects = Os projetos partilhados são desligados para que nada seja removido para os outros. Pode voltar a juntar-se a eles.
recovery-lost-files = Ficheiros das fotos perdidas
recovery-copy-files = Copiar lista
recovery-backup = A última cópia de segurança boa é de { $time }, com { $count ->
    [one] { $count } foto.
    [many] { $count } fotos.
   *[other] { $count } fotos.
}
recovery-no-backup = Não há nenhuma cópia de segurança boa na pasta de cópias de segurança.
recovery-kept = O ficheiro danificado é guardado, qualquer que seja a sua escolha.
recovery-use-repaired = Usar a biblioteca reparada
recovery-restore = Restaurar esta cópia de segurança
recovery-failed-title = A biblioteca não pode ser reparada
recovery-empty = Começar com uma biblioteca vazia…
recovery-empty-title = Começar com uma biblioteca vazia?
recovery-empty-text = As fotos ficam onde estão e pode importá-las novamente. A nova biblioteca não tem as suas edições, classificações, pastas e palavras-chave. O ficheiro danificado é guardado.
recovery-empty-accept = Começar vazia
recovery-status-repaired = A biblioteca está reparada e não foi encontrada qualquer perda. Tem { $count ->
    [one] { $count } foto.
    [many] { $count } fotos.
   *[other] { $count } fotos.
} O ficheiro danificado é guardado como { $path }
recovery-status-replaced = A biblioteca está pronta. O ficheiro danificado é guardado como { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Definições
settings-page-general = Geral
settings-page-appearance = Aspeto
settings-page-import = Importar
settings-page-metadata = Metadados
settings-page-collaboration = Colaboração
settings-page-color = Ecrã e impressão
settings-page-pen = Caneta e tablete
settings-page-export = Exportar
settings-page-codecs = Codecs

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Integrado
    [installed] Instalado
    [fallback] Alternativa de compatibilidade
    [not-offered] Não oferecido
   *[missing] Em falta
}
codec-operation = { $operation ->
    [opening] A abrir
   *[exporting] A exportar
}
codec-provider-built-in = Integrado
codec-provider-original-file-copy = Cópia do ficheiro original
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Incluído { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = As fotos HEIC precisam de libheif com um descodificador para HEVC. No Fedora, instale libheif-freeworld do RPM Fusion; no Ubuntu e Debian, libheif1 e libheif-plugin-libde265. Depois reinicie a aplicação
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Sempre disponível
    [installed] Instalado
    [jxl-installed] Instalado. Animação, CMYK e cores spot não são suportadas
    [avif-installed] Instalado. A exportação HDR de 10 bits usa o codificador incluído
    [avif-fallback] Alternativa de compatibilidade: não foi encontrado um codificador AV1 do sistema. A exportação HDR de 10 bits usa sempre o codificador incluído
    [dng-copy] A exportação DNG copia o ficheiro original
    [not-offered] Esta operação não é oferecida
    [jxl-export-not-offered] A exportação JPEG XL não é oferecida
    [heic-export-not-offered] A exportação HEIC não é oferecida
    [raw-export-not-offered] A exportação RAW não é oferecida; exporte para JPEG, PNG, TIFF, WebP ou AVIF
    [video-opening-not-offered] Os vídeos são mantidos junto às fotos; outros programas reproduzem-nos
   *[video-export-not-offered] A exportação de vídeo não é oferecida
}
codec-format-video = Vídeo
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = As fotos JPEG, PNG, TIFF e RAW estão integradas. HEIC, AVIF, WebP e JPEG XL usam as bibliotecas de codecs instaladas neste computador, por isso o que abre depende do que está instalado. O Apple ProRAW tem o seu próprio descodificador JPEG XL dentro do Lumenark e não precisa de libjxl. Depois de instalar um codec, prima Reanalisar.
codec-settings-rescan = Reanalisar
codec-settings-rescan-hint = Carregar novamente as bibliotecas de codecs, por exemplo depois de instalar uma
codec-settings-rescan-status = As bibliotecas de codecs foram analysiertas novamente
codec-settings-format-header = Formato
codec-settings-operation-header = Operação
codec-settings-status-header = Estado
codec-settings-provider-header = Fornecedor e orientação

settings-page-backup = Cópia de segurança
settings-page-ai = IA
settings-page-plugins = Plugins
settings-page-shortcuts = Atalhos
settings-metadata-creator = Criador e direitos de autor
settings-metadata-custom-fields = Campos personalizados
settings-metadata-custom-templates = Modelos para campos personalizados
settings-metadata-sidecars = Ficheiros laterais XMP
settings-color-screen = Cores do ecrã
settings-color-hdr = Gama dinâmica alta
settings-color-soft-proof = Prova de cor
settings-export-defaults-hint = São as mesmas escolhas que em Exportar. São usadas para cada foto exportada sem uma predefinição.
language-title = Idioma
language-system-default = Predefinição do sistema
catalog-label-source = { $autonym } · Origem
catalog-label-ai-draft = { $autonym } · Rascunho de IA
catalog-label-ai-assisted-reviewed = { $autonym } · Assistido por IA · revisto
catalog-label-unreviewed = { $autonym } · Não revisto
catalog-label-reviewed = { $autonym } · Revisto
language-catalog-not-loaded = O catálogo “{ $requested }” não pôde ser carregado.
language-explicit-fallback = “{ $requested }” não está disponível; a usar { $active-name } ({ $active-tag }).
language-explicit-matched = “{ $requested }” corresponde a { $active-name } ({ $active-tag }).
language-system-fallback = Nenhum idioma do sistema corresponde a um catálogo instalado; a usar { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Abrir pasta de idiomas
language-open-folder-hint = Coloque ficheiros de idioma (.ftl) nesta pasta para adicionar ou corrigir um idioma e, em seguida, escolha o idioma novamente
language-progress = { $translated } de { $total } textos estão traduzidos. O inglês é usado para os restantes.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” não pode ser usado: { $technical-details }
language-file-says-english = “{ $file }” ainda diz que é inglês. Altere as linhas no topo que começam com “# lumenark:”
language-file-right-to-left = “{ $file }” não pode ser usado: o Lumenark ainda não consegue mostrar texto da direita para a esquerda
language-file-outdated = { $count ->
    [one] “{ $file }” tem 1 texto que não se ajusta a esta versão do Lumenark. O inglês é usado para ele.
    [many] “{ $file }” tem { $count } textos que não se ajustam a esta versão do Lumenark. O inglês é usado para eles.
   *[other] “{ $file }” tem { $count } textos que não se ajustam a esta versão do Lumenark. O inglês é usado para eles.
}
language-system-effective = Idioma efetivo: { $active-name } ({ $active-tag }).
settings-profiles-title = Perfil de definições
settings-profiles-description = Conjuntos diferentes de definições, por exemplo para casa e para um estúdio.
settings-start-with = Começar com
settings-show-filmstrip = Mostrar a tira de filme abaixo da foto
settings-read-ahead = Ler antecipadamente a foto seguinte e a anterior
settings-read-ahead-hint = Abrem mais depressa, mas precisam de até 1 GB de memória
settings-histogram = Histograma
histogram-brightness = Luz
settings-show-photo-map = Mostrar um mapa para fotos com localização
settings-map-privacy = O mapa vem do OpenStreetMap, que pode ver que área consulta. Sem o mapa, o Lumenark não o contacta e continua a mostrar as coordenadas e o local.
settings-restore-panel-layout = Restaurar disposição dos painéis
settings-restore-panel-layout-hint = Voltar a colocar os painéis ao lado da foto onde estavam primeiro
status-panels-restored = Os painéis voltaram aos seus primeiros lugares
settings-interface-title = Interface
settings-reset-interface = Repor interface…
settings-reset-interface-hint = Voltar ao aspeto que o Lumenark tinha quando o iniciou pela primeira vez
settings-reset-confirmation = Isto repõe o tema, o tamanho do texto, os painéis e os seus tamanhos, a tira de filme, o histograma, o tamanho das miniaturas, com o que o Lumenark começa e o idioma para Predefinição do sistema. As alterações ao tema que não guardou perdem-se.
settings-reset-preserved = Fotos, edições, temas guardados, perfis de definições, atalhos e todas as outras definições mantêm-se.
settings-reset-confirm = Repor
dialog-cancel = Cancelar
status-interface-reset = A interface está como estava primeiro
settings-import-description = O que é sugerido quando importa fotos. Pode alterá-lo todas as vezes.
settings-import-photos = Importar fotos
settings-new-raw = Novas fotos RAW
settings-sharpen-new-raw = Começar com nitidez e redução de ruído
settings-sharpen-new-raw-hint = As câmaras fazem o mesmo às suas fotos JPEG. A redução de ruído depende do valor ISO. As fotos que já estão na biblioteca não mudam.
settings-correct-lens-new-raw = Começar com uma objetiva corrigida
settings-correct-lens-new-raw-hint = Usa a base de dados de objetivas ou o que a câmara guardou na foto. As fotos que já estão na biblioteca não mudam.
settings-watched-folder = Pasta vigiada
settings-files = Ficheiros
settings-tethered-sessions = Sessões ligadas

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Guardar como perfil…
profile-none = Nenhum
profile-selected-changed = { $name } (alterado)
profile-no-profiles = Ainda não há perfis
profile-save-as = Guardar como…
profile-save-as-hint = Guardar todas as definições e a disposição dos painéis com um nome
profile-import = Importar…
profile-import-hint = Adicionar um perfil de um ficheiro e usá-lo
profile-undo-switch = Anular mudança
profile-undo-switch-hint = Recuperar as definições que tinha antes
profile-always-start = Começar sempre com este perfil
profile-always-start-hint = As alterações às definições só são mantidas se atualizar o perfil
profile-name-hint = Nome
profile-rename = Mudar o nome
profile-rename-menu = Mudar o nome…
profile-replace = Substituir
profile-save = Guardar
status-profile-previous-restored = As definições anteriores voltaram
status-profile-renamed = Perfil mudado para “{ $name }”
status-profile-deleted = Perfil “{ $name }” eliminado
status-profile-start-with = O Lumenark começa com o perfil “{ $name }”
status-profile-start-last = O Lumenark começa com as últimas definições
error-profile-use = Falha ao usar o perfil: { $technical-details }
profile-rejected-settings = Esta versão do Lumenark não pode usar: { $names }
error-profile-save = Falha ao guardar o perfil: { $technical-details }
status-profile-applied = Estão a ser usadas as definições de “{ $name }”
status-profile-saved = Perfil “{ $name }” guardado
error-profiles-save = Falha ao guardar os perfis: { $technical-details }
status-profile-exported = Exportado para { $path }
error-profile-export = Falha ao exportar o perfil: { $technical-details }
error-profile-import = Falha ao importar o perfil: { $technical-details }
status-profile-imported = Perfil “{ $name }” importado
profile-import-missing-header = Não está neste computador, por isso a sua própria definição mantém-se:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Perfil de cor do ecrã: { $path }
    [soft-proof-profile] Perfil para prova de cor: { $path }
    [export-color-profile] Perfil de cor para exportações: { $path }
    [export-folder] Pasta para exportações: { $path }
    [import-folder] Pasta para importações: { $path }
    [watched-folder] Pasta vigiada: { $path }
    [watched-destination] Pasta para fotos da pasta vigiada: { $path }
    [tether-folder] Pasta para ligação: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Atualizar
profile-update-hint = Guardar as definições atuais em “{ $name }”
profile-update-disabled-hint = As definições são as mesmas que no perfil
profile-more = Mais
profile-export-menu = Exportar…
profile-export-hint = Guardá-lo como um ficheiro para outro computador. Contém os seus textos de criador e direitos de autor e os nomes das pastas, mas não as definições para cópias de segurança
profile-delete = Eliminar
profile-delete-hint = As definições atuais mantêm-se como estão
profile-file-filter = Perfis de definições

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Compensação do ponto preto
settings-black-point-compensation-hint = Torna as sombras um pouco mais claras, porque nenhuma impressão é tão escura como um ecrã. Sem ela, perdem-se detalhes em sombras muito escuras. As tabelas percetuais de perfis mais recentes (versão 4) fazem-no sempre.
settings-soft-proof-enabled = Mostrar a foto como ficaria impressa
settings-soft-proof-no-profile = Perfil: Sem perfil
settings-soft-proof-profile = Perfil: { $file-name }
settings-soft-proof-profile-hint = O perfil ICC da impressora e do papel, para RGB ou CMYK
file-filter-color-profiles = Perfis de cor
settings-soft-proof-intent = Intenção
rendering-intent = { $intent ->
   *[perceptual] Percetual
    [relative-colorimetric] Colorimétrica relativa
}
settings-gamut-warning = Aviso de gama
settings-gamut-warning-hint = Realçar cores que a impressora não consegue reproduzir.
settings-watermark-enabled = Marca de água na exportação
settings-watermark-enabled-hint = Aplicada a cada exportação. Uma marca de água do projeto substitui esta.
settings-watermark-text = Texto
settings-watermark-position = Posição
settings-watermark-size = Tamanho
settings-watermark-size-value = { $scale } da largura
settings-watermark-opacity = Opacidade
settings-watermark-color = Cor
watermark-position = { $position ->
   *[top-center] Centro superior
    [top-left] Canto superior esquerdo
    [top-right] Canto superior direito
    [center-left] Centro esquerdo
    [center] Centro
    [center-right] Centro direito
    [bottom-left] Canto inferior esquerdo
    [bottom-center] Centro inferior
    [bottom-right] Canto inferior direito
}
watermark-color = { $color ->
   *[white] Branca
    [black] Preta
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Um assistente alterou a biblioteca
status-assistant-changed = { $count ->
    [one] Um assistente alterou uma foto
    [many] Um assistente alterou { $count } fotos
   *[other] Um assistente alterou { $count } fotos
}
status-assistant-edited-photo = { $author } editou esta foto. Pode anular
status-assistant-edited-photo-default = Um assistente editou esta foto. Pode anular
error-assistant-read-edits = Falha ao ler edições feitas noutro lado: { $technical-details }
error-edited-elsewhere = A foto foi editada noutro lado ao mesmo tempo
settings-assistants-title = Assistentes
settings-assistants-description = Assistentes com MCP, como o Claude, podem importar fotos, procurar na sua biblioteca e classificar e editar fotos. Também funciona enquanto o Lumenark está aberto.
settings-assistants-allow-changes = Permitir alterações
settings-assistants-allow-changes-hint = Os assistentes nunca podem eliminar fotos nem alterar os ficheiros originais
settings-assistants-install-instructions = Adicione isto às definições MCP do seu assistente e inicie-o novamente:
action-copy = Copiar
status-assistant-settings-copied = Definições copiadas para o seu assistente
settings-assistants-privacy = Os assistentes podem enviar o que veem para o seu fornecedor, incluindo pré-visualizações de fotos.
settings-assistants-show-changes-hint = O que os assistentes fizeram nesta biblioteca
settings-assistants-show-changes = Mostrar alterações…
status-compare-on = Comparação antes/depois ligado — arraste o divisor
status-compare-off = Comparação antes/depois desligado

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fotos
error-open-photo = Falha ao abrir a foto: { $technical-details }
status-opening-photo = A abrir { $path }…
status-needs-original = Isto precisa do original, que está noutro computador e ainda não está aqui
error-open-image = Falha ao abrir a imagem: { $technical-details }
status-photo-loaded = Carregada: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Carregada: { $filename } ({ $width }x{ $height }). Edições estranhas encontradas: { $fields }. Os campos globais suportados são importados quando compatíveis
opening-report-title = { $report-kind ->
   *[develop] Compatibilidade de revelação para { $filename }
    [combined] Relatórios de importação para { $filename }
    [comments] Problemas de importação de comentários para { $filename }
}
status-project-preset-applied = Predefinição do projeto "{ $preset-name }" aplicada
error-open-compare-photo = Falha ao abrir a foto de comparação: { $technical-details }
dialog-edits-save-confirm = As suas últimas edições não puderam ser guardadas: { $technical-details }{ "\u000A\u000A" }Continuar e perdê-las?
error-file-missing = O ficheiro falta ou a sua unidade não está ligada: { $path }
error-photo-missing = A foto falta ou a sua unidade não está ligada
error-file-changed = O ficheiro foi alterado por outro programa após a sua importação: { $path }
error-project-folder-not-found = A pasta no disco do projeto “{ $project }” não foi encontrada: { $path }. Ligue a sua unidade ou escolha outra pasta nas definições do projeto
error-image-not-in-catalog = A foto não está no catálogo: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = A cópia de segurança desapareceu: { $path }
error-restore-from-itself = Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
error-damaged-copy = A cópia difere do ficheiro original
error-would-overwrite-original = A recusar substituir uma imagem original: { $path }
error-destination-exists = O ficheiro de destino já existe: { $path }
error-destination-required = Fotos numa câmara ou cartão de memória têm de ser copiadas para uma pasta
error-folder-missing = Esta pasta não existe: { $path }
error-source-missing = A pasta de origem falta ou a sua unidade não está ligada: { $path }
error-destination-missing = A pasta de destino falta ou a sua unidade não está ligada: { $path }
error-copy-changed = A biblioteca tem esta foto, mas o seu ficheiro falta ou foi alterado: { $path }
error-camera-locked = A câmara não mostra fotos. Desbloqueie-a e permita o acesso a ficheiros se ela perguntar
error-camera-in-use = Outro programa usa a câmara. Feche os programas que mostram as suas fotos e, em seguida, ligue-a novamente
error-camera-not-allowed = O sistema não permite o acesso à câmara
error-camera-disconnected = A ligação à câmara perdeu-se
error-camera-missing = Esta câmara não está ligada: { $camera }. Ligue-a e ligue-a, e depois continue
error-photo-not-on-camera = A foto já não está na câmara
error-job-missing = Esta importação já não existe
error-job-running = Esta importação já está a ser executada
error-job-not-startable = Esta importação está completa
error-job-version = Esta importação foi guardada por outra versão da aplicação (formato { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = O projeto ainda está partilhado
error-no-camera-jpeg = Esta foto não tem um JPEG da câmara
error-destination-on-camera = A pasta de destino está numa câmara ou cartão de memória
error-camera-not-watchable = Só pastas podem ser vigiadas, não câmaras
error-relative-destination = A pasta de destino precisa de um caminho completo
error-nested-rule = Uma pasta inteligente não pode basear-se noutra pasta inteligente
error-no-repair-source = Não há outra parte da foto que seja grande o suficiente. Use um tamanho mais pequeno
error-repair-not-found = A reparação já não existe
error-unknown-denoise-network = O ruído desta foto foi removido com uma versão mais recente da aplicação
error-cancelled = Cancelado
error-no-subject = Nenhum assunto se destaca aí. Desenhe a caixa mais perto dele ou use o pincel
error-no-people = Isto não foi encontrado na foto. As pessoas têm de ser grandes o suficiente e visíveis
error-no-faces = Não foram encontrados rostos na foto. Têm de ser grandes o suficiente e visíveis
error-no-sky = Não foi encontrado céu nesta foto. Use o pincel ou um gradiente
error-lens-profile-library-full = A biblioteca de perfis de objetivas atingiu o seu limite de ficheiros ou de tamanho descodificado
error-no-lines = Não há linhas claras suficientes. Desenhe algumas ao longo de paredes ou bordos
error-nothing-to-group = Não há camadas para agrupar
error-reimport-changed = O estado do ficheiro lateral ou do catálogo mudou após a pré-visualização da reimportação: { $path }. Pré-visualize novamente
error-file-of-other-photo = Este ficheiro pertence a outra foto da biblioteca: { $path }
error-different-file = Não é a mesma foto, porque o seu conteúdo é diferente: { $path }
error-different-kind = Um ficheiro RAW e outro formato não podem substituir-se um ao outro: { $path }
error-preset-missing = A predefinição de revelação "{ $preset }" já não existe
error-camera-ambiguous = Várias câmaras deste modelo estão ligadas: { $camera }. Ligue apenas a certa
error-not-a-brush = O componente de máscara { $index } não é um pincel
error-mask-index-out-of-bounds = Índice do componente de máscara { $index } fora dos limites
error-layer-not-found = Camada não encontrada: { $layer }
error-not-a-group = A camada { $layer } não é um grupo
error-merged-not-added = A foto fundida está guardada, mas não pôde ser adicionada à biblioteca: { $technical-details } ({ $path })
error-camera-reported = A câmara comunicou um erro: { $technical-details }
error-job-store = O progresso da importação não pôde ser guardado: { $technical-details }
error-job-damaged = O ficheiro desta importação está danificado: { $technical-details }
error-network = A rede de IA falhou: { $technical-details }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = O ficheiro de modelo não pode ser usado: { $problem-kind ->
    [no-templates-to-export] não há modelos para exportar
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] o ficheiro não é um objeto JSON
    [no-valid-format] o ficheiro não tem um formato válido
    [wrong-file-kind] é outro tipo de ficheiro
    [no-valid-version] o ficheiro não tem uma versão válida
    [unsupported-version] versão de ficheiro de modelo de camadas { $problem-version } não suportada; esperada { $problem-expected }
    [no-template-array] o ficheiro não tem uma matriz de modelos
    [no-templates] o ficheiro não contém modelos
    [template-not-object] o modelo { $problem-index } não é um objeto JSON
    [template-unknown-fields] o modelo { $problem-index } tem campos desconhecidos ou em falta
    [name-empty-or-whitespace] modelo { $problem-index } { $problem-name-debug }: o nome está vazio ou tem espaços envolventes
    [source-size-invalid] modelo { $problem-index } { $problem-name-debug }: o tamanho de origem tem de ser finito e positivo
    [mask-image] modelo { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] uma máscara de assunto não tem imagem
        [not-an-object] uma imagem de máscara de assunto não é um objeto
        [no-valid-width] uma máscara de assunto não tem uma largura válida
        [no-valid-height] uma máscara de assunto não tem uma altura válida
        [invalid-dimensions] dimensões de máscara de assunto inválidas { $mask-width }×{ $mask-height }
        [no-valid-runs] uma máscara de assunto não tem sequências válidas
        [incomplete-run] uma máscara de assunto tem uma sequência incompleta
        [invalid-value] uma máscara de assunto tem um valor inválido
        [invalid-run-length] uma máscara de assunto tem um comprimento de sequência inválido
        [too-large] uma máscara de assunto é demasiado grande
        [runs-dont-match-dimensions] as sequências de uma máscara de assunto não correspondem às suas dimensões
        [expanded-masks-too-large] as máscaras expandidas são demasiado grandes
        [expanded-masks-exceed-limit] as máscaras de assunto expandidas excedem 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] modelo { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] modelo { $problem-index } { $problem-name-debug }: o grafo de edição contém definições fora da pilha de camadas
    [no-layers] modelo { $problem-index } { $problem-name-debug }: o modelo não contém camadas
    [layer-count-mismatch] modelo { $problem-index } { $problem-name-debug }: a contagem de camadas não corresponde ao seu grafo de edição
    [edit-graph-validation] modelo { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” não pode ser usado: { $technical-details }
error-lens-profile-file = “{ $name }” não pode ser usado como perfil de objetiva: { $technical-details }
error-invalid-parameter = Parâmetro inválido: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Falha ao descodificar a imagem em { $path }: { $technical-details }
error-image-heif = Falha ao abrir { $path }: { $technical-details }
error-image-codec = Falha ao { $operation } { $format } em { $path }: { $technical-details }
error-image-unsupported-format = Formato de imagem não suportado: { $format }
error-image-lens-correction = A correção da objetiva está fora do intervalo numérico suportado
error-image-io = Erro de E/S: { $technical-details }
error-image-invalid-dimensions = Dimensões de imagem inválidas: { $width }x{ $height }
error-image-raw = Falha ao ler o ficheiro RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Escolha de 2 a { $count } fotos
error-merge-not-raw = Só fotos RAW podem ser fundidas. { $name } não é
error-merge-other-camera = { $name } é de outra câmara
error-merge-other-size = { $name } tem outro tamanho
error-merge-unknown-exposure = { $name } não indica como foi exposta
error-merge-other-scene = { $name } mostra outra coisa do que as outras fotos
error-merge-same-exposure = As fotos têm a mesma exposição
error-merge-other-focal-length = { $name } foi tirada com outra distância focal
error-merge-no-overlap = { $name } não se sobrepõe o suficiente com as outras fotos
error-merge-moved = As fotos não encaixam. A câmara pode ter-se movido para outro lugar entre elas
error-merge-write = A foto fundida não pôde ser guardada: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Erro de base de dados: { $technical-details }
error-catalog-not-found = Catálogo não encontrado no caminho: { $path }
error-catalog-unsupported-version = A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
error-catalog-name-exists = O nome { $name } já é usado aqui
error-catalog-entry-not-found = Pasta ou palavra-chave não encontrada no catálogo
error-catalog-inside-itself = Nada pode ser movido para dentro de si mesmo
error-catalog-smart-folder = Uma pasta inteligente contém as fotos que correspondem à sua regra, nada mais
error-catalog-project-nesting = Um projeto tem de ficar no nível superior, não pode ser movido para dentro de uma pasta
error-catalog-rule = Não é possível ler ou escrever a regra de uma pasta inteligente: { $technical-details }
error-catalog-invalid-keyword = Uma palavra-chave precisa de um nome sem /
error-catalog-damaged = O catálogo está danificado: { $technical-details }
error-catalog-invalid-comment = Comentário inválido: { $technical-details }
error-catalog-edits-serialization = Não é possível ler ou escrever edições: Erro de serialização: { $technical-details }
error-catalog-edits-unsupported-edit-version = Não é possível ler ou escrever edições: As edições usam a versão de formato { $found }, mas esta aplicação suporta até { $supported }
error-catalog-edits-unsupported-capture-time-version = Não é possível ler ou escrever edições: Os detalhes de hora de captura usam a versão { $found }, mas esta aplicação suporta { $supported }
error-catalog-edits-invalid-capture-time-details = Não é possível ler ou escrever edições: Detalhes de hora de captura inválidos: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = O modelo não pode ser usado: Erro de serialização: { $technical-details }
error-template-unsupported-edit-version = O modelo não pode ser usado: As edições usam a versão de formato { $found }, mas esta aplicação suporta até { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = A procura na foto falhou: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Ampliar com IA
print-enlarge-hint = Fotos com menos píxeis do que a sua impressão recebem novos detalhes de uma rede neste computador, até quatro vezes a largura. Demora segundos por foto com uma placa gráfica e minutos sem uma. A pré-visualização não o mostra
print-enlarge-count = { $count ->
    [one] Amplia { $count } foto
    [many] Amplia { $count } fotos
   *[other] Amplia { $count } fotos
}
print-enlarge-none = Todas as fotos têm píxeis suficientes para esta impressão
print-progress-photo = Foto { $current } de { $total }
print-progress-photo-part = Foto { $current } de { $total }, { $percent }%
print-progress-pages = A preparar as páginas
print-cancel = Cancelar
print-cancel-hint = Parar sem imprimir nem escrever um ficheiro
# A button in the status bar. It stops preparing the current print.
print-stop = Parar impressão
print-stopping = A parar…
status-print-saved = Guardado em { $path }
status-print-sent = Enviado para { $printer }
status-print-stopped = A impressão foi parada
error-print = A impressão falhou: { $technical-details }
error-printer-list = Falha ao listar impressoras: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Uma impressão ainda está a ser preparada
closing-print-waiting = O Lumenark fecha depois da impressão
closing-print-hint = Se parar agora, nada é impresso nem guardado.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Cópias de segurança do catálogo
backup-content = Uma cópia de segurança contém a sua biblioteca, todas as edições, predefinições e definições. Também looks importados, perfis de câmara e de objetiva, plugins e os perfis de cor que escolheu, mas não as próprias fotos.
backup-file-filter-catalogs = Catálogos
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Todas as vezes
    [daily] Uma vez por dia
    [weekly] Uma vez por semana
   *[never] Nunca
}
backup-interval-hint = Só se algo mudou desde a última cópia de segurança
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Ao fechar
    [manual] Manual
    [before-restore] Antes de restaurar
   *[before-update] Antes de uma atualização
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Perfil de câmara
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Perguntar ao fechar
backup-ask-me = Perguntar-me
backup-and-keep = e manter
backup-keep-hint = As mais antigas são eliminadas, exceto as que criar aqui
backup-folder-button = Pasta…
backup-folder-hint = Escolha uma noutro disco, caso este falhe
backup-default-folder = Predefinição
backup-back-up-now = Criar cópia agora
backup-no-backups = Não há cópias de segurança nesta pasta.
backup-restore-button = Restaurar…
backup-restore-from-file = Restaurar de ficheiro…
backup-restore-from-file-hint = Por exemplo depois de mudar para outro computador
backup-restore-page-button = Restaurar uma cópia de segurança…
backup-progress = A criar cópia de segurança do catálogo…
backup-restoring-progress = A restaurar o catálogo…
backup-update-progress = A criar cópia de segurança da biblioteca antes de a atualizar…
backup-status-backed-up = Cópia criada em { $path }
backup-status-updated = A biblioteca foi atualizada para esta versão. Uma cópia está em { $path }
backup-close-hub-recovery = Guarde o código de recuperação do Hub antes de fechar o Lumenark
backup-catalog-restore-hint = Restaure uma cópia de segurança para continuar. Um catálogo danificado é mantido.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] A cópia de segurança desapareceu: { $path }
    [damaged-copy] A cópia difere do ficheiro original
    [catalog-unsupported-version] A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] O catálogo está em uso
    [catalog-damaged] O catálogo está danificado: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] A cópia de segurança desapareceu: { $path }
    [damaged-copy] A cópia difere do ficheiro original
    [catalog-unsupported-version] A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] O catálogo está em uso
    [catalog-damaged] O catálogo está danificado: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Falha ao criar cópia do catálogo: Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] Falha ao criar cópia do catálogo: A cópia de segurança desapareceu: { $path }
    [damaged-copy] Falha ao criar cópia do catálogo: A cópia difere do ficheiro original
    [catalog-unsupported-version] Falha ao criar cópia do catálogo: A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] Falha ao criar cópia do catálogo: Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] Falha ao criar cópia do catálogo: O catálogo está em uso
    [catalog-damaged] Falha ao criar cópia do catálogo: O catálogo está danificado: { $technical-details }
   *[raw] Falha ao criar cópia do catálogo: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Falha ao ler a pasta de cópias: Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] Falha ao ler a pasta de cópias: A cópia de segurança desapareceu: { $path }
    [damaged-copy] Falha ao ler a pasta de cópias: A cópia difere do ficheiro original
    [catalog-unsupported-version] Falha ao ler a pasta de cópias: A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] Falha ao ler a pasta de cópias: Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] Falha ao ler a pasta de cópias: O catálogo está em uso
    [catalog-damaged] Falha ao ler a pasta de cópias: O catálogo está danificado: { $technical-details }
   *[raw] Falha ao ler a pasta de cópias: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] O catálogo não foi restaurado: Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] O catálogo não foi restaurado: A cópia de segurança desapareceu: { $path }
    [damaged-copy] O catálogo não foi restaurado: A cópia difere do ficheiro original
    [catalog-unsupported-version] O catálogo não foi restaurado: A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] O catálogo não foi restaurado: Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] O catálogo não foi restaurado: O catálogo está em uso
    [catalog-damaged] O catálogo não foi restaurado: O catálogo está danificado: { $technical-details }
   *[raw] O catálogo não foi restaurado: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catálogo indisponível, as edições não serão guardadas: Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] Catálogo indisponível, as edições não serão guardadas: A cópia de segurança desapareceu: { $path }
    [damaged-copy] Catálogo indisponível, as edições não serão guardadas: A cópia difere do ficheiro original
    [catalog-unsupported-version] Catálogo indisponível, as edições não serão guardadas: A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] Catálogo indisponível, as edições não serão guardadas: Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] Catálogo indisponível, as edições não serão guardadas: O catálogo está em uso
    [catalog-damaged] Catálogo indisponível, as edições não serão guardadas: O catálogo está danificado: { $technical-details }
   *[raw] Catálogo indisponível, as edições não serão guardadas: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] O catálogo não pode ser aberto: Este ficheiro é o próprio catálogo. Escolha uma cópia de segurança
    [backup-missing] O catálogo não pode ser aberto: A cópia de segurança desapareceu: { $path }
    [damaged-copy] O catálogo não pode ser aberto: A cópia difere do ficheiro original
    [catalog-unsupported-version] O catálogo não pode ser aberto: A versão do esquema do catálogo { $found } é mais recente do que a versão suportada { $supported }
    [catalog-not-found] O catálogo não pode ser aberto: Catálogo não encontrado no caminho: { $path }
    [catalog-in-use] O catálogo não pode ser aberto: O catálogo está em uso
    [catalog-damaged] O catálogo não pode ser aberto: O catálogo está danificado: { $technical-details }
   *[raw] O catálogo não pode ser aberto: { $technical-details }
}
closing-backup-question = Criar cópia do catálogo antes de fechar?
closing-backup-accept = Criar cópia e fechar
closing-backup-without = Fechar sem cópia
closing-backup-failed-title = O catálogo não foi copiado
closing-backup-close-anyway = Fechar mesmo assim
closing-export-title = As fotos ainda estão a ser exportadas
closing-export-waiting-current = O Lumenark fecha depois da foto atual
closing-export-waiting = O Lumenark fecha depois da exportação
closing-export-hint = Se parar agora, pode continuar com o resto na próxima vez.
closing-work-finish = Terminar e depois fechar
closing-work-stop = Parar e fechar
closing-work-cancel-hint = Não fechar
updating-failed-title = A biblioteca não foi copiada
updating-warning = Esta versão do Lumenark tem de atualizar a sua biblioteca. Versões mais antigas não a podem abrir depois e, sem uma cópia de segurança, não pode voltar atrás.
updating-continue = Atualizar sem cópia
updating-close = Fechar o Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Restaurar { $name }?
backup-restore-list-question = Restaurar a cópia de segurança de { $time }?
backup-restore-question-text = A biblioteca e todas as edições voltam ao estado em que estavam. As alterações desde então perdem-se, a menos que restaure a cópia de segurança que é criada agora. Os ficheiros das fotos não mudam. O histórico de importações é limpo, também das importações não terminadas.
backup-restore-accept = Restaurar
backup-restore-with-settings = Restaurar também definições e predefinições
backup-restore-with-settings-hint = Também adiciona perfis de cor (ICC) em falta. As definições das cópias de segurança mantêm-se como estão
backup-restore-missing-add-ons = Looks, perfis de câmara e plugins em falta são sempre adicionados.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Catálogo restaurado, com { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . A danificada é mantida como { $damaged }
}{ $settings-kind ->
    [missing] . A cópia de segurança não contém definições nem predefinições
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Adicionados { $added ->
        [one] { $added } look, perfil ou plugin
        [many] { $added } looks, perfis ou plugins
       *[other] { $added } looks, perfis ou plugins
    }
}
backup-settings-restore-failed = As definições e predefinições não foram restauradas: { $technical-details }
backup-add-ons-title = Algumas fotos podem ter outro aspeto
backup-add-ons-missing-label = As fotos usam estes, mas não estão neste computador:
backup-add-ons-missing-help = Importe looks e perfis de câmara em “Looks” na Revelação e instale plugins nas definições. As fotos mantêm as suas edições e ficam como antes depois.
backup-add-ons-failed-label = Estes estão danificados na cópia de segurança ou não puderam ser guardados:
backup-add-ons-other-versions-label = Estes plugins estão instalados noutra versão, que foi mantida:
backup-add-on-failure-look-list = a lista de looks
backup-add-on-failure-plugin-disabled-list = a lista de plugins desligados
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Detalhes técnicos: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] valor inválido
    [out-of-range] fora do intervalo suportado
    [duplicate-property] propriedade duplicada
    [unsupported-process-version] versão de processo não suportada
    [missing-process-version] a versão de processo falta
    [conflicting-settings] definições em conflito
    [native-graph-present] o grafo de edição nativo do Lumenark tem precedência
    [catalog-conflict] as edições do catálogo requerem confirmação explícita
   *[unsupported-field] campo de revelação não suportado
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } vídeo
    [many] { $count } vídeos
   *[other] { $count } vídeos
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } foto
    [many] { $photos } fotos
   *[other] { $photos } fotos
} e { $videos ->
    [one] { $videos } vídeo
    [many] { $videos } vídeos
   *[other] { $videos } vídeos
}

# Generic action labels shared by several Library dialogs.
action-save = Guardar
action-add = Adicionar
action-delete = Eliminar
action-edit = Editar
action-remove = Remover
action-replace = Substituir
action-rename = Mudar o nome
action-change = Alterar
action-stop = Parar
action-merge = Fundir
library-stopping = A parar…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Falha ao ler a biblioteca: { $technical-details }
library-error-change = Falha ao alterar a biblioteca: { $technical-details }
library-status-opening-video = A abrir { $filename } no leitor de vídeo…
library-status-removed-from-folder = Removida da pasta: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-status-keyword-removed = Palavra-chave removida: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-not-available = A biblioteca não está disponível. Ainda pode abrir fotos individuais.
library-open-photo = Abrir foto…
library-no-match = Nenhuma foto corresponde ao filtro.
library-no-photos-here = Não há fotos aqui. Arraste algumas para uma pasta para as adicionar.
library-empty = A sua biblioteca está vazia
library-import-photos = Importar fotos…
library-copy-badge = Cópia { $variant }
library-new-feedback-badge = 💬 { $count } novas
library-missing = Em falta
library-open = Abrir
library-export = Exportar…
library-export-hint = Exportar as fotos selecionadas
library-edits-menu = Edições
library-edits-menu-hint = Copiar e colar edições, usar predefinições ou repor
library-folders-menu = Pastas
library-change-capture-time = Alterar hora de captura…
library-change-capture-time-hint = Se o relógio da câmara estava errado
library-remove-from-library = Remover da biblioteca…
library-delete-from-disk = ⚠ Eliminar do disco…
library-delete-from-disk-hint = Mover originais, ficheiros laterais XMP e companheiros RAW+JPEG para o lixo do SO. Isto não é uma remoção só do catálogo
library-open-hint-video = Reproduzir este vídeo no leitor predefinido do sistema
library-open-hint-awaited = Mostrar a pré-visualização desta foto
library-open-hint-edit = Editar esta foto
library-no-preview = Sem pré-visualização
library-missing-codec-heic = { $os ->
    [linux] As fotos HEIC precisam de libheif com um descodificador para HEVC. No Fedora, instale libheif-freeworld do RPM Fusion; no Ubuntu e Debian, libheif1 e libheif-plugin-libde265. Depois reinicie a aplicação
    [windows] As fotos HEIC precisam de “HEIF Image Extensions” e “HEVC Video Extensions” da Microsoft Store. Depois reinicie a aplicação
    [macos] As fotos HEIC precisam de um descodificador HEVC do sistema. Depois reinicie a aplicação
   *[other] As fotos HEIC não podem ser abertas neste sistema
}
library-missing-codec-avif = { $os ->
    [linux] As fotos AVIF precisam de libheif com um descodificador AV1. Instale libheif e o seu plugin descodificador AV1 (os nomes dos pacotes diferem por distribuição). Depois reinicie a aplicação
    [windows] As fotos AVIF precisam de libheif com um descodificador AV1 instalado. Depois reinicie a aplicação
    [macos] As fotos AVIF precisam de libheif com um descodificador AV1 instalado. Depois reinicie a aplicação
   *[other] As fotos AVIF precisam de libheif com um descodificador AV1 instalado. Depois reinicie a aplicação
}
library-missing-codec-jxl = { $os ->
    [linux] As fotos JPEG XL precisam de libjxl. No Fedora, instale libjxl; no Ubuntu e Debian, libjxl0.7 ou libjxl0.11. Depois reinicie a aplicação
    [windows] As fotos JPEG XL precisam de libjxl. Instale a biblioteca JPEG XL para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
    [macos] As fotos JPEG XL precisam de libjxl. Instale a biblioteca JPEG XL para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
   *[other] As fotos JPEG XL precisam de libjxl. Instale a biblioteca JPEG XL para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
}
library-missing-codec-webp-decode = { $os ->
    [linux] As fotos WebP precisam de libwebp. No Fedora, instale libwebp; no Ubuntu e Debian, libwebp7. Depois reinicie a aplicação
    [windows] As fotos WebP precisam de libwebp. Instale a biblioteca WebP para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
    [macos] As fotos WebP precisam de libwebp. Instale a biblioteca WebP para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
   *[other] As fotos WebP precisam de libwebp. Instale a biblioteca WebP para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
}
library-missing-codec-webp-export = { $os ->
    [linux] A exportação WebP precisa de libwebp e libwebpmux. No Fedora, instale libwebp; no Ubuntu e Debian, libwebp7 e libwebpmux3. Depois reinicie a aplicação
    [windows] A exportação WebP precisa de libwebp e libwebpmux. Instale ambas as bibliotecas WebP para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
    [macos] A exportação WebP precisa de libwebp e libwebpmux. Instale ambas as bibliotecas WebP para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
   *[other] A exportação WebP precisa de libwebp e libwebpmux. Instale ambas as bibliotecas WebP para o seu sistema operativo, por exemplo com Homebrew no macOS. Depois reinicie a aplicação
}
library-not-for-videos = Isto funciona só com fotos. Faça duplo clique num vídeo para o reproduzir
library-back-to-grid = Voltar à grelha (Esc)
library-no-reference-photo = Sem foto de referência
library-loading = A carregar…
library-reference = Referência
library-candidate = Candidata
library-previous-candidate = Candidata anterior (tecla seta esquerda)
library-next-candidate = Candidata seguinte (tecla seta direita)
library-right-filename = Direita: { $filename }
library-no-photo-selected = Nenhuma foto selecionada
library-back-to-grid-button = Voltar à grelha
library-previous-photo = Foto anterior (tecla seta esquerda)
library-next-photo = Foto seguinte (tecla seta direita)
library-position-of = { $position } de { $total }
library-grid = Grelha
library-error-compare-preview = Falha ao atualizar a pré-visualização de comparação: { $technical-details }
library-error-preview-update = Falha ao atualizar a pré-visualização: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Vigiar uma pasta…
library-watch-folder-hint = Importar fotos novas assim que aparecem numa pasta, por exemplo durante uma sessão com uma câmara ligada
library-find-similar = Encontrar fotos semelhantes…
library-find-similar-hint = Compara o aspeto das fotos mostradas agora, por exemplo para encontrar cópias mais pequenas. Lê cada foto uma vez, o que pode demorar, mas nada muda até si decidir
library-all-photos = Todas as fotos
library-unsorted = Em nenhuma pasta
library-projects = Projetos
library-folders = Pastas
library-keywords = Palavras-chave
library-projects-empty = Crie um projeto para agrupar um corpo de trabalho.
library-folders-empty = Crie uma pasta e depois arraste fotos para ela.
library-keywords-empty = Selecione fotos para lhes adicionar palavras-chave.
library-project-settings-title = Definições do projeto
library-default-develop-preset = Predefinição de revelação predefinida
library-default-develop-preset-hint = Aplicada quando uma foto sem edições é aberta dentro deste projeto
library-export-preset = Predefinição de exportação
library-export-preset-hint = Aplicada quando fotos deste projeto são exportadas
library-project-disk-folder = Pasta no disco
library-project-disk-folder-hint = Para os ficheiros deste projeto, como fotos novas e exportações. Ficheiros que existem ficam onde estão
library-project-disk-folder-none = Nenhuma. Escolha uma pasta ou introduza o seu caminho
library-project-disk-folder-note = Contém só ficheiros. Edições, classificações e palavras-chave ficam na biblioteca, por isso uma cópia da pasta não as contém.
library-project-originals-name = Subpasta para fotos novas
library-project-exports-name = Subpasta para exportações
library-project-folder-used = Esta pasta pertence ao projeto “{ $project }”, está dentro da sua pasta ou contém-na. Escolha outra.
library-project-folder-names = As subpastas precisam de dois nomes diferentes sem caracteres como / ou :
library-project-folder-missing = Esta pasta e a que a rodeia não existem, ou o seu disco não está ligado.
library-project-folder-relative = Introduza o caminho completo da pasta.
library-project-folder-on-camera = Esta pasta está numa câmara ou cartão de memória. Escolha uma neste computador ou noutro disco.
library-project-folder-failed = A pasta não pôde ser criada: { $technical-details }
library-project-folder-lost = A pasta deste projeto não está aí. O seu disco pode não estar ligado. Se foi movida ou teve o nome mudado, escolha o seu novo lugar e guarde: fotos com o mesmo conteúdo são encontradas aí novamente.
library-project-all-inside = Todas as fotos deste projeto estão guardadas nele
library-project-elsewhere = { $count } de { $total } fotos estão guardadas noutro lugar
library-show-them = Mostrar
library-only-elsewhere = Só são mostradas fotos fora da pasta no disco do projeto
library-show-all-again = Mostrar todas
library-status-already-in = Já em { $name }
library-status-added-to = Adicionada { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} a { $name }
library-delete-smart-folder-title = Eliminar a pasta inteligente { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Todas as fotos ficam na biblioteca. Já não é sincronizada aqui, mas fica no Hub e noutros computadores. Pode anular isto até fechar o Lumenark.
   *[no] Todas as fotos ficam na biblioteca. Pode anular isto até fechar o Lumenark.
}
library-delete-folder-title = Eliminar a pasta { $name }?
library-delete-folder-text = { $shared ->
    [yes] As suas subpastas também são eliminadas. Todas as fotos ficam na biblioteca. Já não é sincronizada aqui, mas fica no Hub e noutros computadores. Pode anular isto até fechar o Lumenark.
   *[no] As suas subpastas também são eliminadas. Todas as fotos ficam na biblioteca. Pode anular isto até fechar o Lumenark.
}
library-delete-keyword-title = Eliminar a palavra-chave { $name }?
library-delete-keyword-text = É removida de todas as fotos, com as palavras-chave dentro dela. As fotos ficam na biblioteca. Pode anular isto até fechar o Lumenark.
library-folders-hint = As pastas existem só no Lumenark. Uma foto pode estar em várias e o seu ficheiro nunca é movido
library-keywords-hint = Uma foto com uma palavra-chave também é encontrada pelas palavras-chave à sua volta
library-header-menu-hint = Alterar o que está selecionado abaixo
library-header-menu-disabled-hint = Selecione primeiro algo abaixo
library-new-folder-hint = Nova pasta
library-new-keyword-hint = Nova palavra-chave
library-shared-project-locked = Não pode alterar este projeto partilhado
library-shared-project-menu = Projeto partilhado…
library-invite-members = Convidar e membros…
library-members = Membros…
library-sync-now = Sincronizar agora
library-stop-sharing = Parar partilha…
library-leave = Sair…
library-share = Partilhar…
library-edit-rule = Editar regra
library-project-settings-menu = Definições do projeto…
library-import-into-folder = Importar para pasta…
library-new-subfolder = Nova subpasta
library-new-keyword-inside = Nova palavra-chave dentro
library-move-to = Mover para
library-top-level = Nível superior
library-merge-into = Fundir em
library-merge-into-hint = Substituir esta palavra-chave por outra em todas as fotos
library-delete-menu = Eliminar…
library-none-choice = — nenhuma —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Procurar
library-at-least = Pelo menos
library-flag-picks = Escolhidas
library-flag-none = Sem bandeira
library-flag-rejects = Rejeitadas
library-flag-pick = Escolher
library-flag-reject = Rejeitar
library-date-from = De
library-date-to = a
library-any-time = Qualquer altura
library-last-days = Últimos { $days } dias
library-any-camera = Qualquer câmara
library-any-lens = Qualquer objetiva
library-selected-cameras = { $count } câmaras
library-selected-lenses = { $count } objetivas
library-clear-filter = Limpar filtro
library-shown-selected = { $shown } de { $total } mostradas, { $selected } selecionadas
library-select-all = Selecionar tudo
library-select-none = Selecionar nada
library-save-as-smart-folder = Guardar como pasta inteligente
library-save-as-smart-folder-hint = Uma pasta que contém sempre as fotos mostradas agora e novas que correspondam
library-rule-of = Regra de { $name }:
library-rule-hint = Escolha uma pasta ou palavra-chave à esquerda e um filtro acima.
library-save-rule = Guardar regra
library-save-rule-disabled-hint = Uma pasta inteligente não pode basear-se noutra pasta inteligente
library-match-all = Todas
library-match-all-hint = Todas as condições têm de ser cumpridas (E)
library-match-any = Qualquer
library-match-any-hint = Qualquer condição pode ser cumprida (OU)
library-photo-size-hint = Tamanho das fotos
library-second-window-hint = Mostrar a foto selecionada grande noutro ecrã
library-second-window = Segunda janela
library-focus-mode-hint = Mostrar só a foto, sem painéis
library-focus-mode = Modo de foco
library-select-photo-first = Selecione primeiro uma foto
library-compare = Comparar
library-compare-hint = Comparar duas fotos lado a lado
library-loupe = Lupa
library-loupe-hint = Mostrar a foto selecionada grande
library-grid-hint = Mostrar fotos pequenas
library-date-hint = Ano-mês-dia
library-color-label = { $color ->
    [red] Vermelha
    [orange] Laranja
    [yellow] Amarela
    [green] Verde
    [blue] Azul
    [purple] Roxa
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Selecione uma foto para a classificar ou adicionar a pastas.
library-double-click-hint = Faça duplo clique numa foto para a editar ou num vídeo para o reproduzir.
library-edits-menu-button = Edições ⏷
library-folders-menu-button = Pastas ⏷
library-shared-no-edit = Não pode editar algumas destas fotos de projetos partilhados.
library-suggest-keywords = Sugerir palavras-chave
library-suggest-keywords-hint = Deixar a IA encontrar palavras-chave para as fotos selecionadas
library-file-missing = O ficheiro falta
library-file = Ficheiro
library-jpeg = JPEG
library-taken = Capturada
library-size = Tamanho
# An example of a keyword below another one.
library-keyword-example-hint = Locais/Itália
library-keyword-remove-hint = { $path }{ "\u000A" }Clique para remover
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nova pasta
library-remove-from-folder = Remover desta pasta
library-remove-from-folder-hint = A foto fica na biblioteca e nas suas outras pastas

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Alterar a hora de captura de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-capture-time-originals-stay = Os ficheiros originais ficam como estão.
library-capture-time-local-unchanged = Os valores de data e hora locais ficam inalterados.
library-unknown = Desconhecida
library-new-utc-offset = Novo desvio UTC: { $offset }
library-capture-time-restore-original = Restaurar o valor do ficheiro original, incluindo o seu desvio e fuso.
library-capture-time-offset-error = Introduza um desvio como +02:00 ou -05:30, ou deixe vazio
library-capture-time-exact-error = Introduza uma data e hora como 2025-12-31 18:30:00
library-reset-to-original = Repor para original
library-move-by-amount = Mover por uma quantidade
library-move-by-amount-hint = Por exemplo depois de uma viagem com o fuso horário errado
library-later = Mais tarde
library-earlier = Mais cedo
library-days = Dias
library-hours = Horas
library-minutes = Minutos
library-seconds = Segundos
library-exact-time-of-photo = Introduza a hora exata de uma foto
library-exact-time-hint = Por exemplo de um relógio na foto ou de outra câmara
library-others-move-same = As outras movem-se pela mesma quantidade.
library-year-month-day-hours-minutes = Ano-mês-dia horas:minutos
library-change-utc-offset = Alterar o desvio UTC
library-change-utc-offset-hint = Por exemplo +02:00 ou -05:30. Fusos com nome não são convertidos.
library-offset-empty-hint = Deixe vazio quando o desvio é desconhecido. As horas locais ficam inalteradas.
library-same-offset-all = O mesmo desvio é aplicado a cada foto selecionada.
library-previous-photo-hint = Foto anterior
library-next-photo-hint = Foto seguinte
library-photo = Foto
library-now = Agora
library-new = Nova
library-stays-as-it-is = Fica como está
library-and-more = E mais { $count }
library-no-time-to-change = Sem uma hora para alterar, por isso ficam como estão: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-status-capture-time-changed = Hora de captura alterada: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-status-capture-time-offset-changed = Desvio da hora de captura alterado: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-status-capture-time-reset = Hora de captura reposta: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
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
        [estimated] estimado da modificação do ficheiro
        [edited] editada
       *[legacy] antiga
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimado da modificação do ficheiro
        [edited] editada
       *[legacy] antiga
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimado da modificação do ficheiro
        [edited] editada
       *[legacy] antiga
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimado da modificação do ficheiro
        [edited] editada
       *[legacy] antiga
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Comentários
library-comments-multiple = Os comentários são editados uma foto de cada vez. Selecione uma foto para ler e escrever os seus comentários.
library-comments-video = Os vídeos não têm comentários nesta versão.
library-no-comments-yet = Ainda não há comentários.
library-comment-signed-hint = Os comentários novos são assinados “{ $author }”. Mude o nome nas definições de Colaboração.
library-write-comment = Escrever um comentário
library-delete-comment-question = Eliminar este comentário?
library-status-comment-added = Comentário adicionado
library-status-comment-saved = Comentário guardado
library-status-comment-deleted = Comentário eliminado

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Título
    [caption] Legenda
    [creator] Criador
   *[copyright] Direitos de autor
}
library-description-field-in-text = { $field ->
    [title] título
    [caption] legenda
    [creator] criador
   *[copyright] direitos de autor
}
library-gps-location-in-text = Localização GPS
library-custom-field = Campo personalizado
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Remover o { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Título
        [caption] Legenda
        [creator] Criador
        [location] GPS
       *[copyright] Direitos de autor
    }
    [custom] { $name }
   *[custom-missing] Campo personalizado
} alterado: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-remove-field-question = Remover o { $field } de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
library-replace-field-question = Substituir o { $field } de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
library-description-question-text = Algumas já têm um.
library-fill-creator-copyright = Preencher criador e direitos de autor
library-fill-creator-copyright-hint = Usar os textos das definições onde faltam
library-status-creator-copyright-changed = Criador e direitos de autor: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} alteradas
library-custom-fields-button = Campos personalizados…
library-custom-fields-hint = Adicionar campos para outra informação, como um cliente ou um número de trabalho
library-fill-in-menu = Preencher ⏷
library-fill-in-hint = Usar um modelo para campos personalizados que ainda não têm valor
library-status-template-nothing = { $name }: não havia nada para preencher
library-status-template-changed = { $name }: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} alteradas
library-error-gps-location = Isto não é uma localização GPS: use graus como 48.505, 2.26
library-different-values = Valores diferentes
library-location-hint = Como 48.505, 2.26
library-error-find-photos-without-metadata = Falha ao encontrar fotos sem metadados: { $technical-details }
library-error-read-photos-metadata = Falha ao ler metadados das fotos: { $technical-details }
library-template-added-hint = Adicionado a fotos importadas que não têm criador nem direitos de autor.
library-your-name-hint = O seu nome
library-copyright-hint = © { "{year}" } O seu nome
library-year-hint = { "{year}" } é o ano em que uma foto foi tirada.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Fundir para HDR…
library-merge-to-hdr-hint = Cria uma foto a partir de fotos RAW da mesma cena com exposições diferentes. Tem detalhes nas partes claras e escuras e pode ser editada como uma foto RAW
library-merge-to-panorama = Fundir para Panorama…
library-merge-to-panorama-hint = Cria uma foto larga a partir de fotos RAW que se sobrepõem. Pode ser editada como uma foto RAW
library-status-merge-wait = Aguarde até as outras fotos serem fundidas
library-status-merge-select-two = Selecione pelo menos duas fotos diferentes
library-merge-title = Fundir { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} em { $kind ->
    [hdr] HDR
   *[panorama] um panorama
}
library-merge-saved-as = É guardada como um ficheiro DNG junto às fotos. Elas ficam como estão.
library-merge-problem-raw-only = Só fotos RAW podem ser fundidas
library-merge-problem-too-many = Selecione no máximo { $max } fotos
library-merge-problem-cameras = As fotos são de câmaras diferentes
library-status-merging = A fundir fotos…
library-status-merging-stopped = A fusão foi parada
library-error-merge = Falha ao fundir as fotos: { $technical-details }
library-merge-progress = A fundir fotos
library-hdr-description = A nova foto parece a que tem a exposição do meio, mas mantém detalhes nas partes claras e escuras. Na Revelação, baixe a Exposição e aumente as Sombras para os mostrar.
library-hdr-align = Alinhar fotos
library-hdr-align-hint = Para fotos tiradas sem tripé
library-hdr-remove-movement = Remover movimento
library-hdr-remove-movement-hint = Usa só uma foto onde algo se moveu, por exemplo pessoas ou folhas
library-panorama-description = As fotos têm de se sobrepor, de preferência um terço, e ser tiradas do mesmo lugar. A sua ordem não importa.
library-projection = Projeção
library-projection-name = { $projection ->
    [automatic] Automática
    [perspective] Perspetiva
    [cylinder] Cilindro
   *[sphere] Esfera
}
library-projection-hint = { $projection ->
    [automatic] Escolhe a projeção pela quantidade que as fotos mostram
    [perspective] Todas as linhas retas ficam retas. Para vistas estreitas
    [cylinder] Linhas verticais ficam retas. Para vistas largas
   *[sphere] Para vistas largas e altas, até tudo à volta
}
library-panorama-crop = Cortar bordos vazios
library-panorama-crop-hint = Os bordos de um panorama não são retos. Sem isto, as partes à sua volta são pretas
library-status-merged = Fundida em { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } foto
        [many] { $not-aligned } fotos
       *[other] { $not-aligned } fotos
    } não puderam ser alinhadas
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Encontrar ficheiro em falta…
library-find-missing-file-hint = Escolha onde o ficheiro está agora. Outras fotos em falta que foram movidas da mesma forma também são encontradas
library-search-folder-button = Procurar numa pasta ficheiros em falta…
library-search-folder-hint = Procura todos os ficheiros em falta da biblioteca numa pasta e nas suas subpastas, pelo nome e conteúdo
library-missing-files = Ficheiros em falta: { $count }
library-missing-files-hint = Os seus ficheiros foram movidos, tiveram o nome mudado ou foram eliminados, ou o seu disco não está ligado
library-show-only-these = Mostrar só estas
library-status-wait-search-import = Aguarde até a procura ou importação atual terminar
library-status-looking-for-missing = A procurar ficheiros em falta…
library-error-check-files = Falha ao verificar os ficheiros: { $technical-details }
library-error-no-file-found = Nenhum ficheiro foi encontrado novamente: { $technical-details }
library-stop-search = Parar procura
library-progress-of = { $done } de { $total }
library-status-search-result = { $state ->
    [stopped] Procura parada
   *[finished] Procura terminada
}: { $found ->
    [one] { $found } foto
    [many] { $found } fotos
   *[other] { $found } fotos
} encontrada(s) novamente{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG de fotos RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } ainda em falta
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } não lidas
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Encontrar { $name }
library-search-folder-dialog-title = Procurar numa pasta ficheiros em falta

# Library RAW+JPEG pairs.
library-combine-pairs = Combinar RAW e JPEG
library-combine-pairs-hint = Fotos RAW e JPEG ou HEIC selecionadas com o mesmo nome tornam-se uma foto, se estiverem na mesma pasta ou tiverem sido tiradas ao mesmo tempo. Os ficheiros ficam onde estão
library-separate-pairs = Separar RAW e JPEG
library-separate-pairs-hint = O JPEG torna-se uma foto própria, com os mesmos metadados mas sem edições
library-error-find-pairs = Falha ao encontrar pares RAW e JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Não combinados, porque o JPEG tem cópias virtuais. Remova-as primeiro
library-status-pairs-none-selected = Não estão selecionadas fotos RAW e JPEG com o mesmo nome
library-status-pairs-combined = RAW e JPEG combinados: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-error-combine-pairs = Falha ao combinar RAW e JPEG: { $technical-details }
library-pair-question-title = Combinar RAW e JPEG de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
library-pair-question-text = A foto RAW e a JPEG têm classificações, etiquetas, bandeiras ou textos diferentes, ou o JPEG tem edições. Quais quer manter? As palavras-chave e pastas de ambas são mantidas.
action-combine = Combinar
library-pair-raw-choice = As da foto RAW
library-pair-raw-hint = As edições da foto JPEG são eliminadas. Isto não pode ser anulado.
library-pair-jpeg-choice = As da foto JPEG
library-pair-jpeg-hint = Se as tiver, substituem as da foto RAW, que ficam no histórico. Podem ter outro aspeto numa foto RAW.
library-error-separate-pairs = Falha ao separar RAW e JPEG: { $technical-details }
library-status-pairs-separated = RAW e JPEG separados: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } falharam
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = A procurar fotos semelhantes…
library-error-find-similar = Falha ao encontrar fotos semelhantes: { $technical-details }
library-similar-photos-button = Fotos semelhantes: { $count ->
    [one] { $count } grupo
    [many] { $count } grupos
   *[other] { $count } grupos
}…
library-show-kept-button = Mostrar { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} mantidas antes…
library-show-kept-hint = Decidir novamente sobre fotos semelhantes que queria manter
library-similar-stop-hint = Fotos que já foram comparadas não são lidas novamente da próxima vez
library-similar-progress-hint = A procurar fotos semelhantes
library-status-similar-found = { $state ->
    [stopped] A procura de fotos semelhantes parou. A próxima continua aí
    [no-new] Nenhuma foto semelhante nova entre { $count ->
        [one] { $count } foto
        [many] { $count } fotos
       *[other] { $count } fotos
    }
    [none] Nenhuma foto semelhante entre { $count ->
        [one] { $count } foto
        [many] { $count } fotos
       *[other] { $count } fotos
    }
   *[found] { $groups ->
        [one] { $groups } grupo
        [many] { $groups } grupos
       *[other] { $groups } grupos
    } de fotos semelhantes entre { $count ->
        [one] { $count } foto
        [many] { $count } fotos
       *[other] { $count } fotos
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } mantidas antes
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } não puderam ser comparadas
}
library-similar-choice-name = { $choice ->
    [skip] Remover
    [replace] Substituir
   *[keep-both] Manter ambas
}
library-similar-choice-description = { $choice ->
    [skip] Manter só a foto à esquerda
    [replace] Ficheiro da foto à direita, edições da à esquerda
   *[keep-both] Ambas ficam e não são encontradas juntas novamente
}
library-similar-choice-key-hint = { $choice ->
    [skip] A foto à direita é removida da biblioteca quando aplica.
    [replace] A foto à esquerda mantém tudo exceto o seu ficheiro. A entrada à direita é removida com as suas próprias edições. O ficheiro anterior fica no disco.
   *[keep-both] Até uma delas receber outro ficheiro.
} Também a tecla { $number }
library-similar-choice-disabled-hint = Um ficheiro RAW e outro formato não podem substituir-se um ao outro, e o mesmo para fotos que consistem num ficheiro RAW e num JPEG
library-similar-kept-before = Mantida antes
library-similar-undecided = Por decidir
library-similar-stays = Fica
library-similar-similar = Semelhante
library-similar-better-hint = Fica em vez da foto à esquerda e decide sobre essa mais tarde
library-similar-remove-rest = Remover o resto
library-similar-remove-rest-hint = Remover todas as fotos deste grupo sobre as quais não decidiu. Nada acontece antes de aplicar as suas escolhas
library-similar-measuring = A comparar a nitidez…
library-similar-undecided-count = { $count } por decidir
library-similar-apply = Aplicar escolhas
library-similar-apply-confirm = Aplicar escolhas…
library-similar-apply-disabled-hint = Ainda não há escolhas. Fotos por decidir ficam
library-similar-decisions-summary = Remover: { $removed } · Substituir: { $replaced } · Manter: { $kept }
library-status-similar-applied = Fotos semelhantes: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } substituídas
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } removidas
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } mantidas
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } foto
        [many] { $replaced } fotos
       *[other] { $replaced } fotos
    } usa(rão) outro ficheiro e manter as edições.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } foto
        [many] { $removed } fotos
       *[other] { $removed } fotos
    } ser(ão) removida(s), com cópias virtuais, edições, classificações e palavras-chave.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } foto
        [many] { $kept } fotos
       *[other] { $kept } fotos
    } ser(ão) mantida(s) e não encontrada(s) como semelhantes novamente.
}
library-similar-close-question = Fechar sem aplicar { $count ->
    [one] { $count } escolha
    [many] { $count } escolhas
   *[other] { $count } escolhas
}?
library-similar-close-text = Todas as fotos ficam como estão.
action-close = Fechar
library-similar-apply-question = Aplicar { $count ->
    [one] { $count } escolha
    [many] { $count } escolhas
   *[other] { $count } escolhas
}?
action-apply = Aplicar
library-similar-undo-hint = Pode anular isto até fechar o Lumenark.
library-similar-undo-hover-hint = Pode anular isto até fechar o Lumenark
library-similar-show-kept-button = Mostrar { $count } mantidas antes…
library-similar-show-kept-hint = Procurar novamente, com fotos semelhantes que queria manter
library-similar-keep-files = Manter os ficheiros removidos no disco
library-similar-trash-files = Mover os ficheiros removidos para o lixo
library-similar-trash-warning = ⚠ Originais, ficheiros laterais XMP e ficheiros JPEG de fotos RAW saem das suas pastas. Não pode anular isto e as alterações anteriores da biblioteca também não podem ser anuladas depois
library-status-similar-wait-loaded = Aguarde até ambas as fotos estarem carregadas e depois tente novamente
library-error-similar-save-edits = Nada mudou, porque guardar as edições falhou: { $technical-details }
library-similar-all-photos = Todas as fotos
library-similar-all-photos-hint = Voltar a todas as fotos (Esc)
library-similar-group-of = Grupo { $group } de { $groups }, { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-similar-identical = Os ficheiros são idênticos
library-similar-look-alike = Têm um aspeto semelhante. Pode ser uma cópia ou outra foto do mesmo assunto
library-similar-not-compared = Não comparadas: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-similar-missing-files = Ficheiros em falta: { $count }
library-similar-not-read = Não lida
library-similar-apply-first = Aplique primeiro as suas escolhas
library-similar-video = Vídeo

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Anular
library-redo = Refazer
library-undo-hint = { $travel ->
    [undo] Anular
   *[redo] Refazer
}: { $step ->
    [add-to-folder] A adicionar a uma pasta
    [remove-from-folder] A remover de uma pasta
    [create-folder] A criar uma pasta
    [create-smart-folder] A criar uma pasta inteligente
    [create-project] A criar um projeto
    [project-settings] Definições do projeto
    [change-smart-folder] A alterar uma pasta inteligente
    [move-folder] A mover uma pasta
    [rename-folder] A mudar o nome de uma pasta
    [delete-folder] A eliminar uma pasta
    [add-keyword] A adicionar uma palavra-chave
    [create-keyword] A criar uma palavra-chave
    [remove-keyword] A remover uma palavra-chave
    [rename-keyword] A mudar o nome de uma palavra-chave
    [move-keyword] A mover uma palavra-chave
    [merge-keywords] A fundir palavras-chave
    [delete-keyword] A eliminar uma palavra-chave
    [custom-field] Campo personalizado
    [metadata-template] Modelo de metadados
    [remove-from-library] A remover da biblioteca
    [resolve-similar] A decidir sobre fotos semelhantes
    [rating] Classificação
    [label] Etiqueta
    [flag] Bandeira
    [title] Título
    [caption] Legenda
    [creator] Criador
    [copyright] Direitos de autor
    [location] Localização
    [creator-and-copyright] Criador e direitos de autor
    [capture-time] Hora de captura
    [capture-time-offset] Desvio da hora de captura
    [import] Importação
   *[reset-capture-time] Repor hora de captura
}
library-nothing-to-undo = { $travel ->
    [undo] Nada para anular
   *[redo] Nada para refazer
}
library-status-nothing-to-travel = { $travel ->
    [undo] Nada para anular na biblioteca
   *[redo] Nada para refazer na biblioteca
}
library-status-travel = { $verb ->
    [undo] Anulado
   *[redo] Refeito
}: { $step ->
    [add-to-folder] A adicionar a uma pasta
    [remove-from-folder] A remover de uma pasta
    [create-folder] A criar uma pasta
    [create-smart-folder] A criar uma pasta inteligente
    [create-project] A criar um projeto
    [project-settings] Definições do projeto
    [change-smart-folder] A alterar uma pasta inteligente
    [move-folder] A mover uma pasta
    [rename-folder] A mudar o nome de uma pasta
    [delete-folder] A eliminar uma pasta
    [add-keyword] A adicionar uma palavra-chave
    [create-keyword] A criar uma palavra-chave
    [remove-keyword] A remover uma palavra-chave
    [rename-keyword] A mudar o nome de uma palavra-chave
    [move-keyword] A mover uma palavra-chave
    [merge-keywords] A fundir palavras-chave
    [delete-keyword] A eliminar uma palavra-chave
    [custom-field] Campo personalizado
    [metadata-template] Modelo de metadados
    [remove-from-library] A remover da biblioteca
    [resolve-similar] A decidir sobre fotos semelhantes
    [rating] Classificação
    [label] Etiqueta
    [flag] Bandeira
    [title] Título
    [caption] Legenda
    [creator] Criador
    [copyright] Direitos de autor
    [location] Localização
    [creator-and-copyright] Criador e direitos de autor
    [capture-time] Hora de captura
    [capture-time-offset] Desvio da hora de captura
    [import] Importação
   *[reset-capture-time] Repor hora de captura
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }nada mais para alterar
   *[count] { ", " }{ $count ->
        [one] { $count } foto
        [many] { $count } fotos
       *[other] { $count } fotos
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Anular a importação de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
library-undo-import-text = São removidas da biblioteca, com tudo o que alterou desde a importação. Os seus ficheiros ficam no disco e as fotos que a biblioteca já tinha ficam como estão. Refazer traz tudo de volta, até alterar outra coisa na biblioteca ou fechar o Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Outros com um projeto partilhado são avisados e os seus ficheiros também ficam.
   *[told-and-deleted] { " " }Outros com o projeto partilhado são avisados e os ficheiros que receberam vão para o seu lixo.
}
library-undo-import-confirm = Anular importação
library-undo-import-decline = Manter as fotos
library-remove-question = Remover { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} da biblioteca?
library-remove-text = As suas edições, classificações e palavras-chave são eliminadas. Pode anular isto até fechar o Lumenark. Os ficheiros ficam no disco. Para esconder fotos só aqui, remova-as da pasta.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Outros com um projeto partilhado são avisados e os seus ficheiros também ficam.
   *[told-and-deleted] { " " }Outros com o projeto partilhado são avisados e os ficheiros que receberam vão para o seu lixo.
}
library-remove-confirm = Remover da biblioteca
library-status-removed-from-library = Removidas { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} da biblioteca
library-error-save-edits = Falha ao guardar as edições: { $technical-details }
library-trash-question = Mover { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} para o lixo?
library-trash-text = As fotos originais, ficheiros laterais XMP existentes (ambas as convenções de nomes) e companheiros RAW+JPEG com os seus ficheiros laterais serão movidos para o lixo/reciclagem do SO, não apagados permanentemente. Depois de todos os ficheiros de uma foto serem movidos com sucesso, as suas entradas no catálogo, edições, classificações e palavras-chave são removidas. Originais partilhados com cópias virtuais não selecionadas são ignorados. Se importações, pastas vigiadas, exportações, escrita de ficheiros laterais ou carregamentos de fotos estiverem ativos, o Lumenark pede para esperar e tentar novamente. O Lumenark não pode anular esta ação e limpa o histórico de anular/refazer da biblioteca. Se um ficheiro falhar, ficheiros anteriores podem já estar no lixo; o relatório lista-os. Recupere através do SO e reimporte{ $note-kind ->
    [zero] { "" }
    [told] { " " }Outros com um projeto partilhado são avisados e os seus ficheiros também ficam.
   *[told-and-deleted] { " " }Outros com o projeto partilhado são avisados e os ficheiros que receberam vão para o seu lixo.
}
action-move-to-trash = Mover para o lixo
library-trash-warning = ⚠ Os ficheiros saem das suas pastas atuais. Isto é separado da remoção só do catálogo
library-error-trash-save-edits = Os ficheiros não foram movidos porque guardar as edições falhou: { $technical-details }
library-error-files-not-moved-busy = Os ficheiros não foram movidos: Aguarde até importações, pastas vigiadas, exportações, escrita de ficheiros laterais e carregamentos de fotos terminarem e depois tente novamente
library-status-trash = { $removed-kind ->
    [zero] Nenhuma foto removida da biblioteca
   *[nonzero] Movidas { $removed ->
        [one] { $removed } foto
        [many] { $removed } fotos
       *[other] { $removed } fotos
    } para o lixo
}{ $failed-kind ->
    [zero] { " (" }{ $files } ficheiros{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Os ficheiros foram movidos, mas atualizar a biblioteca falhou: { $technical-details }
        [recheck-photo-failed] Não foi possível verificar a foto antes de processar: { $technical-details }
        [changed-before-processing] O catálogo ou ficheiros mudaram antes de processar. As suas entradas foram mantidas; repita a ação de lixo
        [catalog-changed-during-move] O catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
        [recheck-catalog-failed] Não foi possível verificar o catálogo enquanto os ficheiros eram movidos: { $technical-details }. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
        [move-failed] Não foi possível mover { $problem-path } para o lixo: { $technical-details }
        [catalog-changed-retry] O catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; repita a ação de lixo
        [catalog-remove-failed] Os ficheiros foram movidos para o lixo, mas remover as entradas do catálogo falhou: { $technical-details }
        [same-file-as-companion] O original e o seu companheiro são o mesmo ficheiro
        [compare-companion-failed] Não foi possível comparar o original e o seu companheiro: { $technical-details }
        [inspect-sidecars-failed] Não foi possível inspecionar ficheiros laterais para { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] O ficheiro lateral { $problem-path } também está catalogado como foto { $problem-other }
        [check-sidecar-cataloged-failed] Não foi possível verificar se o ficheiro lateral { $problem-path } está catalogado: { $technical-details }
        [check-sidecar-ownership-failed] Não foi possível verificar a propriedade do ficheiro lateral para { $problem-path }: { $technical-details }
        [sidecar-shared] O ficheiro lateral { $problem-path } também é usado por { $problem-other }; selecione cada foto que o partilha
        [file-shared] { $problem-path } também é usado por { $problem-other } (ID do catálogo { $problem-catalog-id }). Selecione cada cópia virtual e referência antes de o mover para o lixo
        [not-regular-file] { $problem-path } não é um ficheiro regular
        [file-missing] { $problem-path } falta
        [file-inaccessible] { $problem-path } não pode ser acedido: { $technical-details }
        [check-shared-failed] Não foi possível verificar se { $problem-path } é partilhado: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } tem mais de um caminho no plano de eliminação; nenhum ficheiro foi movido para as unidades afetadas
        [same-file-check-failed] Não foi possível verificar se { $problem-path } e { $problem-other } são o mesmo ficheiro: { $technical-details }; nenhum ficheiro foi movido para as unidades afetadas
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ A ação de lixo precisa de atenção
library-trash-report-text = As fotos que falharam ficam na biblioteca. Os ficheiros já movidos estão no lixo do SO e o Lumenark não os pode reverter
library-trash-failure = { $path }{ "\u000A" }Detalhes técnicos: { $problem-kind ->
    [refresh-failed] Os ficheiros foram movidos, mas atualizar a biblioteca falhou: { $technical-details }
    [recheck-photo-failed] Não foi possível verificar a foto antes de processar: { $technical-details }
    [changed-before-processing] O catálogo ou ficheiros mudaram antes de processar. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-changed-during-move] O catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [recheck-catalog-failed] Não foi possível verificar o catálogo enquanto os ficheiros eram movidos: { $technical-details }. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [move-failed] Não foi possível mover { $problem-path } para o lixo: { $technical-details }
    [catalog-changed-retry] O catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-remove-failed] Os ficheiros foram movidos para o lixo, mas remover as entradas do catálogo falhou: { $technical-details }
    [same-file-as-companion] O original e o seu companheiro são o mesmo ficheiro
    [compare-companion-failed] Não foi possível comparar o original e o seu companheiro: { $technical-details }
    [inspect-sidecars-failed] Não foi possível inspecionar ficheiros laterais para { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] O ficheiro lateral { $problem-path } também está catalogado como foto { $problem-other }
    [check-sidecar-cataloged-failed] Não foi possível verificar se o ficheiro lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] Não foi possível verificar a propriedade do ficheiro lateral para { $problem-path }: { $technical-details }
    [sidecar-shared] O ficheiro lateral { $problem-path } também é usado por { $problem-other }; selecione cada foto que o partilha
    [file-shared] { $problem-path } também é usado por { $problem-other } (ID do catálogo { $problem-catalog-id }). Selecione cada cópia virtual e referência antes de o mover para o lixo
    [not-regular-file] { $problem-path } não é um ficheiro regular
    [file-missing] { $problem-path } falta
    [file-inaccessible] { $problem-path } não pode ser acedido: { $technical-details }
    [check-shared-failed] Não foi possível verificar se { $problem-path } é partilhado: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tem mais de um caminho no plano de eliminação; nenhum ficheiro foi movido para as unidades afetadas
    [same-file-check-failed] Não foi possível verificar se { $problem-path } e { $problem-other } são o mesmo ficheiro: { $technical-details }; nenhum ficheiro foi movido para as unidades afetadas
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Já movidos para o lixo:{ $moved }
}
library-trash-see-report = Ver o relatório
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Detalhes técnicos: { $problem-kind ->
    [refresh-failed] Os ficheiros foram movidos, mas atualizar a biblioteca falhou: { $technical-details }
    [recheck-photo-failed] Não foi possível verificar a foto antes de processar: { $technical-details }
    [changed-before-processing] O catálogo ou ficheiros mudaram antes de processar. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-changed-during-move] O catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [recheck-catalog-failed] Não foi possível verificar o catálogo enquanto os ficheiros eram movidos: { $technical-details }. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [move-failed] Não foi possível mover { $problem-path } para o lixo: { $technical-details }
    [catalog-changed-retry] O catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-remove-failed] Os ficheiros foram movidos para o lixo, mas remover as entradas do catálogo falhou: { $technical-details }
    [same-file-as-companion] O original e o seu companheiro são o mesmo ficheiro
    [compare-companion-failed] Não foi possível comparar o original e o seu companheiro: { $technical-details }
    [inspect-sidecars-failed] Não foi possível inspecionar ficheiros laterais para { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] O ficheiro lateral { $problem-path } também está catalogado como foto { $problem-other }
    [check-sidecar-cataloged-failed] Não foi possível verificar se o ficheiro lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] Não foi possível verificar a propriedade do ficheiro lateral para { $problem-path }: { $technical-details }
    [sidecar-shared] O ficheiro lateral { $problem-path } também é usado por { $problem-other }; selecione cada foto que o partilha
    [file-shared] { $problem-path } também é usado por { $problem-other } (ID do catálogo { $problem-catalog-id }). Selecione cada cópia virtual e referência antes de o mover para o lixo
    [not-regular-file] { $problem-path } não é um ficheiro regular
    [file-missing] { $problem-path } falta
    [file-inaccessible] { $problem-path } não pode ser acedido: { $technical-details }
    [check-shared-failed] Não foi possível verificar se { $problem-path } é partilhado: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tem mais de um caminho no plano de eliminação; nenhum ficheiro foi movido para as unidades afetadas
    [same-file-check-failed] Não foi possível verificar se { $problem-path } e { $problem-other } são o mesmo ficheiro: { $technical-details }; nenhum ficheiro foi movido para as unidades afetadas
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Guardar edições e metadados no ficheiro lateral
library-save-sidecars-hint = Cria ou atualiza um ficheiro XMP junto a cada foto. Outras aplicações podem ler classificações, palavras-chave, títulos e mais a partir dele. As edições estão incluídas, mas só o Lumenark as compreende
library-reimport-sidecars = Reimportar metadados do ficheiro lateral…
library-error-find-sidecar-changes = Falha ao encontrar alterações para ficheiros laterais: { $technical-details }
library-error-write-sidecars = Falha ao escrever ficheiros laterais: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } ficheiro lateral não escrito, veja as definições
    [many] { $count } ficheiros laterais não escritos, veja as definições
   *[other] { $count } ficheiros laterais não escritos, veja as definições
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } ficheiro lateral com outros metadados não substituído, veja as definições
    [many] { $count } ficheiros laterais com outros metadados não substituídos, veja as definições
   *[other] { $count } ficheiros laterais com outros metadados não substituídos, veja as definições
}
library-error-sidecars-save-edits = Ficheiros laterais não guardados, porque guardar as edições falhou: { $technical-details }
library-status-saving-sidecars = A guardar ficheiros laterais…
library-error-save-sidecars = Falha ao guardar ficheiros laterais: { $technical-details }
library-status-sidecars-saved = Ficheiros laterais: { $saved } guardados{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } sem nada para guardar
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } não guardados, porque cópias virtuais não têm ficheiro lateral
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } com outros metadados não substituídos
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } falharam
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Substituir os ficheiros laterais de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
library-overwrite-text = Estes ficheiros contêm classificações, palavras-chave, títulos ou edições que não estão na biblioteca. Esses valores padrão podem perder-se se substituir os ficheiros. Para os manter, cancele e reimporte primeiro os metadados. As edições de outras aplicações ficam nos ficheiros. Comentários desconhecidos ou mais recentes ainda bloqueiam a substituição; reimporte-os explicitamente para que as conversas possam ser fundidas.
action-overwrite = Substituir
library-error-overwrite-sidecars = Falha ao substituir os ficheiros laterais: { $technical-details }
library-overwrite-sidecars-question = Substituir os ficheiros laterais?
library-overwrite-sidecars-text = Classificações, palavras-chave, títulos e outros valores padrão que existem só nestes ficheiros podem perder-se. As edições de outras aplicações ficam nos ficheiros. Comentários desconhecidos ou mais recentes ainda bloqueiam a substituição e requerem uma reimportação explícita para que as conversas possam ser fundidas.
library-reimport-question = Reimportar metadados dos ficheiros laterais?
library-reimport-text = Os metadados padrão na biblioteca, como classificações e palavras-chave, são substituídos pelos dos ficheiros laterais XMP. Isto não pode ser anulado. As edições são substituídas só se o Lumenark as escreveu e ficam no histórico. Os comentários são fundidos por ID estável e revisão em vez de substituídos; envelopes de comentários ilegíveis são relatados e não são parcialmente importados.
action-reimport = Reimportar
library-reimport-preview-question = Reimportar { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
library-reimport-preview-text = Os metadados padrão e personalizados são substituídos por esta reimportação. Os comentários são fundidos por ID estável e revisão, por isso entradas únicas de cada lado sobrevivem; um envelope ilegível é relatado sem importar parcialmente as suas entradas. Reveja os mapeamentos de revelação estrangeiros e todos os problemas de compatibilidade. Mapeamentos estrangeiros confirmados alteram só os seus controlos globais correspondentes; edições de revelação não relacionadas e XMP estrangeiro são preservados.
library-error-preview-reimport = Falha ao pré-visualizar a reimportação: { $technical-details }
library-error-reimport = Falha ao reimportar metadados: { $technical-details }
library-status-reimport = Metadados: { $replaced } reimportados{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } sem ficheiro lateral
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } sem edições, que pertencem a uma cópia removida
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } mapeamentos de revelação estrangeiros
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } com comentários não importados
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } falharam
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = O grafo nativo do Lumenark tem precedência sobre definições estrangeiras.
library-sidecar-custom-metadata = Metadados personalizados
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Envelope de metadados personalizados inválido
    [unsupported-version] Versão de metadados personalizados não suportada
    [invalid-definition] Definição de campo personalizado inválida
    [unsupported-definition] Definição de campo personalizado não suportada
    [definition-conflict] Definição de campo personalizado em conflito
    [duplicate-field] Campo personalizado duplicado
   *[invalid-value] Valor de campo personalizado inválido
}
library-sidecar-comments-not-imported = Comentários não importados: { $reason }
library-sidecar-assumed-process = Process 2012 assumido
library-sidecar-unknown-process = desconhecido
library-sidecar-mapping-summary = { $source } — mapeamento v{ $mapping-version }, processo { $process }. Os mapeamentos de parâmetros não são uma garantia de identidade de píxeis.
library-sidecar-not-read = Ficheiros laterais não lidos
library-sidecar-settings-text = Escrever ficheiros laterais XMP junto às fotos
library-sidecar-settings-hint = Outras aplicações podem ler classificações, palavras-chave, títulos e mais a partir deles. As edições estão incluídas, mas só o Lumenark as compreender. Isto também cria ficheiros para fotos que já estão na biblioteca.
library-sidecar-naming = Nomes de ficheiros novos
library-sidecar-naming-with-extension = foto.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = foto.xmp (Lightroom, Capture One)
library-sidecar-writing = A escrever ficheiros laterais…
library-sidecar-missing-photos = { $count ->
    [one] { $count } foto não encontrada. Ligue o seu disco para escrever os ficheiros laterais.
    [many] { $count } fotos não encontradas. Ligue o seu disco para escrever os ficheiros laterais.
   *[other] { $count } fotos não encontradas. Ligue o seu disco para escrever os ficheiros laterais.
}
library-sidecar-not-written = Não escrito
library-sidecar-unread-title = Contêm metadados que não estão na biblioteca
library-sidecar-unread-hint = Para os manter, selecione as fotos na biblioteca e reimporte os seus metadados.
action-try-again = Tentar novamente
library-sidecar-overwrite = Substituir…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Novo feedback de galerias: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}
library-error-feedback-ask = Falha ao pedir o feedback das galerias: { $technical-details }
library-error-feedback-store = Falha ao guardar uma alteração: { $technical-details }
library-status-feedback-hidden = Os visitantes já não o veem
library-status-feedback-shown = Os visitantes voltam a vê-lo
library-error-feedback-change-visible = Falha ao alterar o que os visitantes veem: { $technical-details }
library-error-feedback-change-visible-not-found = Falha ao alterar o que os visitantes veem: O Hub não pôde fazer isto: O Hub não o conhece
library-status-feedback-one-new = Um comentário ou classificação nova nas suas galerias
library-status-feedback-new = { $count } comentários ou classificações novos nas suas galerias
library-error-feedback-store-gallery = Falha ao guardar o feedback de uma galeria: { $technical-details }
library-error-feedback-read = Falha ao ler o feedback das galerias: { $technical-details }
library-error-feedback-store-seen = Falha ao guardar o que viu: { $technical-details }
library-status-feedback-busy = O Lumenark está a preguntar ao Hub. Tente novamente dentro de momentos
library-status-feedback-connect-hub = Ligue-se primeiro ao Hub, nas Definições na página Colaboração
library-feedback-from-galleries = De galerias
library-feedback-average = ★ { $average } de { $count } visitantes
action-use = Usar
library-feedback-use-hint = Dê à foto o mesmo por si próprio
library-feedback-used-hint = A foto já tem o mesmo de si
library-feedback-visitor = Visitante
library-feedback-author-hint = “{ $author }”, um visitante da galeria “{ $gallery }”, { $time }
library-feedback-new-badge = Novo
library-feedback-gallery = Galeria “{ $gallery }”
library-feedback-hidden = Escondido
action-show-again = Mostrar novamente
library-feedback-show-again-hint = Todos os visitantes da galeria voltam a vê-lo
action-hide = Esconder
library-feedback-hide-hint = Nenhum visitante da galeria o vê mais

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Já não tem acesso a “{ $name }”. Fica neste computador até o eliminar
library-status-received-changes = Alterações recebidas de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} em “{ $name }”
library-status-removed-for-everyone = Alguém removeu { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} para todos. Os ficheiros estão no lixo
library-error-read-shared-projects = Falha ao ler os projetos partilhados: { $technical-details }
library-error-shared-not-synced = Os projetos partilhados não estão sincronizados: { $technical-details }
library-shared-removed-by = { $by } removeu esta foto do projeto partilhado
library-shared-removed-note = Ainda está neste computador. O que fizer com ela não é enviado aos outros.
library-shared-removed-hint = As suas edições, classificações e descrições partilhadas foram repostas
library-shared-bring-back = Trazer edições de volta
library-shared-remove-here = Remover aqui também…
library-shared-newer-edits = Alguém editou esta foto com uma versão mais recente do Lumenark. Atualize o Lumenark para a ver. Até lá, as suas edições ficam neste computador.
library-error-bring-edits-back = Falha ao trazer as edições de volta: { $technical-details }
library-status-edits-back = As edições voltaram. Pode anulá-las no histórico
library-shared-limits-view = Só pode ver esta foto de um projeto partilhado. Para a editar, crie uma cópia virtual, que os outros não veem, ou peça ao dono do projeto a permissão.
library-shared-limits-comment = Pode comentar nesta foto de um projeto partilhado e classificá-la. Para a editar, crie uma cópia virtual, que os outros não veem, ou peça ao dono do projeto a permissão.
library-note-for-others-delete =  Outros com o projeto partilhado são avisados e os ficheiros que receberam vão para o seu lixo.
library-note-for-others-keep =  Outros com um projeto partilhado são avisados e os seus ficheiros também ficam.
library-error-retry-sync = Falha ao tentar novamente: { $technical-details }
library-sign-synced = Partilhado, sincronizado
library-sign-busy = Partilhado, a sincronizar
library-sign-off = Partilhado, offline
library-sign-attention = Partilhado, precisa de atenção
library-sign-ended = Já não tem acesso a este projeto. Fica neste computador até o eliminar
library-sign-conflict-one = Você e outra pessoa alteraram o mesmo valor. Clique para decidir
library-sign-conflicts = Você e outros alteraram os mesmos { $count } valores. Clique para decidir
library-sign-refused = { $count ->
    [one] O Hub não aceitou uma alteração
    [many] O Hub não aceitou { $count } alterações
   *[other] O Hub não aceitou { $count } alterações
}
library-sign-too-new = Alguém editou fotos com uma versão mais recente do Lumenark. Atualize-o para as ver
library-sign-hub-off = O Lumenark Hub está desligado ou este projeto está noutro{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Uma foto ou pasta espera para ser enviada" }
   *[many] { ". " }{ $waiting } fotos ou pastas esperam para ser enviadas
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Uma foto ou pasta espera para ser enviada" }
   *[many] { ". " }{ $waiting } fotos ou pastas esperam para ser enviadas
}
library-sign-trash-problem = Alguém removeu fotos para todos, mas { $problem-kind ->
    [refresh-failed] os ficheiros foram movidos, mas atualizar a biblioteca falhou: { $technical-details }
    [recheck-photo-failed] não foi possível verificar a foto antes de processar: { $technical-details }
    [changed-before-processing] o catálogo ou ficheiros mudaram antes de processar. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-changed-during-move] o catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [recheck-catalog-failed] não foi possível verificar o catálogo enquanto os ficheiros eram movidos: { $technical-details }. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [move-failed] não foi possível mover { $problem-path } para o lixo: { $technical-details }
    [catalog-changed-retry] o catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-remove-failed] os ficheiros foram movidos para o lixo, mas remover as entradas do catálogo falhou: { $technical-details }
    [same-file-as-companion] o original e o seu companheiro são o mesmo ficheiro
    [compare-companion-failed] não foi possível comparar o original e o seu companheiro: { $technical-details }
    [inspect-sidecars-failed] não foi possível inspecionar ficheiros laterais para { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] o ficheiro lateral { $problem-path } também está catalogado como foto { $problem-other }
    [check-sidecar-cataloged-failed] não foi possível verificar se o ficheiro lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] não foi possível verificar a propriedade do ficheiro lateral para { $problem-path }: { $technical-details }
    [sidecar-shared] o ficheiro lateral { $problem-path } também é usado por { $problem-other }; selecione cada foto que o partilha
    [file-shared] { $problem-path } também é usado por { $problem-other } (ID do catálogo { $problem-catalog-id }). Selecione cada cópia virtual e referência antes de o mover para o lixo
    [not-regular-file] { $problem-path } não é um ficheiro regular
    [file-missing] { $problem-path } falta
    [file-inaccessible] { $problem-path } não pode ser acedido: { $technical-details }
    [check-shared-failed] não foi possível verificar se { $problem-path } é partilhado: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tem mais de um caminho no plano de eliminação; nenhum ficheiro foi movido para as unidades afetadas
    [same-file-check-failed] não foi possível verificar se { $problem-path } e { $problem-other } são o mesmo ficheiro: { $technical-details }; nenhum ficheiro foi movido para as unidades afetadas
   *[raw] { $technical-details }
}
library-sign-waiting-files = Partilhado. A aguardar os ficheiros de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} de outro computador
library-sign-synced-time = Partilhado. Tudo sincronizado{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", última vez às " }{ $time }
}
library-sign-syncing = Partilhado. A sincronizar{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Uma foto ou pasta espera para ser enviada" }
   *[many] { ". " }{ $waiting } fotos ou pastas esperam para ser enviadas
}

# Library awaited-photo previews.
library-awaited-video-short = Não está neste computador
library-awaited-video-long = Este vídeo está noutro computador. Só pré-visualizações de fotos são partilhadas neste projeto
library-awaited-no-file-short = Ficheiro ainda não está aqui
library-awaited-no-file-long = O ficheiro está noutro computador. Chega quando o Lumenark está aberto aí
library-awaited-outdated-short = A aguardar uma nova pré-visualização
library-awaited-outdated-long = Alguém editou esta foto depois de a pré-visualização ser feita. Uma nova chega quando o Lumenark está aberto num computador com o original
library-awaited-preview-short = Pré-visualização
library-awaited-preview-original-long = O original está a caminho. Pode editar a foto quando chegar
library-awaited-preview-only-long = Só pré-visualizações são partilhadas neste projeto. Pode classificar e descrever a foto, mas não a editar

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Seu
    [edit] Pode editar
    [comment-and-rate] Pode comentar e classificar
   *[view] Pode ver
}
library-connect-hub = Ligue-se primeiro ao Hub, nas Definições na página Colaboração
library-connect-hub-page = Ligue-se primeiro ao Hub, nas Definições na página Colaboração.
library-shared-projects-title = Projetos partilhados
library-shared-on-this-computer = Neste computador
library-shared-none-can-share = Nenhum. Para partilhar um projeto, escolha “Partilhar…” no seu menu.
library-shared-none-cannot-share = Nenhum. Para participar num projeto, introduza o código de um convite.
library-waiting-for-hub = A aguardar o Hub…
library-shared-too-large = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} não pode(m) ser enviada(s), porque o Hub não aceita ficheiros deste tamanho
library-shared-show-photos = Mostrar fotos
library-shared-decide = Decidir…
library-shared-delete-received = Eliminar ficheiros recebidos…
library-shared-keep-normal = Manter como projeto normal…
library-shared-keep-only-here = Manter só aqui
library-shared-keep-only-here-hint = Não enviar as alterações que o Hub não aceitou. Os outros não as veem
library-shared-only-in-hub = Só no Hub
library-shared-none-other = Nenhum. Projetos que partilhar ou a que se juntar noutro computador aparecem aqui.
library-shared-add-to-computer = Adicionar a este computador
library-shared-join-with-code = Juntar-se com um código
library-shared-code-hint = Código de um convite
library-shared-join = Juntar-se
library-share-question = Partilhar “{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} com as suas edições, classificações, palavras-chave, descrições, localizações e comentários são enviadas para { $server }, e alterações posteriores também. Quem executa este Hub as pode ver.
library-share-send-originals = Enviar ficheiros originais
library-share-originals-hint = Os outros podem editar as fotos e ver todas as edições logo.
library-share-previews-hint = Os outros só recebem imagens mais pequenas, que podem classificar e descrever.
library-share-files-hint = Os ficheiros são enviados enquanto o Lumenark está aberto neste computador.
action-share = Partilhar
library-stop-sharing-question = Parar a partilha?
library-stop-sharing-text = Torna-se um projeto normal neste computador, com todas as fotos e edições. Alterações que ainda não foram enviadas ficam só aqui.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Os originais de { $without ->
        [one] { $without } foto
        [many] { $without } fotos
       *[other] { $without } fotos
    } não estão neste computador. Já não chegarão e não há pré-visualização deles depois disto.
}
library-stop-sharing-accept = Parar partilha
library-stop-for-everybody = Para todos
library-stop-for-everybody-hint = Os outros mantêm o que têm, mas não recebem mais alterações.
library-leave-question = Sair do projeto?
library-leave-text = Não recebe mais alterações, em nenhum dos seus computadores. O dono pode convidar novamente. As suas alterações que ainda não foram enviadas ficam só aqui.
action-leave = Sair
library-leave-delete-received = Eliminar o que recebi
library-leave-delete-hint = Os ficheiros dos outros vão para o lixo e as suas fotos e as suas edições delas são removidas da biblioteca. Não pode anular isto no Lumenark. As fotos que adicionou ficam.
library-leave-keep-hint = Torna-se um projeto normal neste computador, com todas as fotos e edições.
library-delete-received-question = Eliminar ficheiros recebidos?
library-delete-received-text = Os ficheiros de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} dos outros vão para o lixo. As fotos e as suas edições delas são removidas da biblioteca. Não pode anular isto no Lumenark. As fotos que adicionou ficam.
library-keep-normal-question = Mantê-lo como projeto normal?
library-keep-normal-text = Todas as fotos e edições ficam. Já não está ligado ao projeto partilhado.
action-keep = Manter
library-status-project-shared = “{ $name }” está partilhado
library-error-share-project = Falha ao partilhar o projeto: { $technical-details }
library-status-project-not-shared = O projeto já não está partilhado neste computador
library-error-stop-sharing = Falha ao parar a partilha: { $technical-details }
library-status-project-already-here = Este projeto já está neste computador
library-status-receiving-project = A receber “{ $name }”
library-error-add-project = Falha ao adicionar o projeto: { $technical-details }
library-error-leave-project = Falha ao sair do projeto: { $technical-details }
library-status-moving-received-files = A mover ficheiros recebidos para o lixo…
library-error-delete-received-files = Falha ao eliminar os ficheiros recebidos: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} não pôde(puderam) ser eliminada(s) e fica(m) na biblioteca: { $problem-kind ->
    [refresh-failed] os ficheiros foram movidos, mas atualizar a biblioteca falhou: { $technical-details }
    [recheck-photo-failed] não foi possível verificar a foto antes de processar: { $technical-details }
    [changed-before-processing] o catálogo ou ficheiros mudaram antes de processar. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-changed-during-move] o catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [recheck-catalog-failed] não foi possível verificar o catálogo enquanto os ficheiros eram movidos: { $technical-details }. As suas entradas foram mantidas; nenhum ficheiro adicional foi movido
    [move-failed] não foi possível mover { $problem-path } para o lixo: { $technical-details }
    [catalog-changed-retry] o catálogo mudou enquanto os ficheiros eram movidos. As suas entradas foram mantidas; repita a ação de lixo
    [catalog-remove-failed] os ficheiros foram movidos para o lixo, mas remover as entradas do catálogo falhou: { $technical-details }
    [same-file-as-companion] o original e o seu companheiro são o mesmo ficheiro
    [compare-companion-failed] não foi possível comparar o original e o seu companheiro: { $technical-details }
    [inspect-sidecars-failed] não foi possível inspecionar ficheiros laterais para { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] o ficheiro lateral { $problem-path } também está catalogado como foto { $problem-other }
    [check-sidecar-cataloged-failed] não foi possível verificar se o ficheiro lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] não foi possível verificar a propriedade do ficheiro lateral para { $problem-path }: { $technical-details }
    [sidecar-shared] o ficheiro lateral { $problem-path } também é usado por { $problem-other }; selecione cada foto que o partilha
    [file-shared] { $problem-path } também é usado por { $problem-other } (ID do catálogo { $problem-catalog-id }). Selecione cada cópia virtual e referência antes de o mover para o lixo
    [not-regular-file] { $problem-path } não é um ficheiro regular
    [file-missing] { $problem-path } falta
    [file-inaccessible] { $problem-path } não pode ser acedido: { $technical-details }
    [check-shared-failed] não foi possível verificar se { $problem-path } é partilhado: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tem mais de um caminho no plano de eliminação; nenhum ficheiro foi movido para as unidades afetadas
    [same-file-check-failed] não foi possível verificar se { $problem-path } e { $problem-other } são o mesmo ficheiro: { $technical-details }; nenhum ficheiro foi movido para as unidades afetadas
   *[raw] { $technical-details }
}
library-status-removed-others = Removidas { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} dos outros deste computador
library-status-changes-stay-here = Estas alterações ficam só neste computador
library-error-keep-changes = Falha ao manter as alterações: { $technical-details }
library-error-store-project-settings = Falha ao guardar as definições do projeto: { $technical-details }
library-member-rights = { $rights ->
    [view] Ver
    [comment-and-rate] Comentar e classificar
    [edit] Editar
   *[owner] Dono
}
library-member-rights-hint = { $rights ->
    [view] Veem as fotos com todas as edições e recebem os ficheiros.
    [comment-and-rate] Também podem escrever comentários, dar estrelas e definir etiquetas de cor.
   *[edit] Podem alterar tudo e também adicionar e remover fotos.
}
library-members-owner-only = Só o dono do projeto pode convidar e remover pessoas.
library-members-delete-files = Eliminar ficheiros para todos
library-members-delete-files-hint = Se alguém remover uma foto do projeto, o ficheiro que os outros receberam vai para o seu lixo. Ficheiros que adicionaram eles próprios ficam sempre e o mesmo para fotos com alterações que ainda não foram enviadas. Sem isto, ficheiros recebidos nunca são eliminados.
library-members-header = Membros
action-refresh = Atualizar
library-members-nobody = Mais ninguém tem acesso.
library-members-since = desde { $date }
library-members-remove = Remover…
library-members-invite = Convidar alguém
library-members-no-permissions = Esta versão do Hub não tem permissões, por isso todos os que convidar podem alterar tudo. Atualize o Hub para escolher o que podem fazer.
library-members-they-can = Podem
library-members-create-code = Criar um código
library-members-invitation-text = Para uma pessoa, com a permissão “{ $rights }”. Funciona por mais { $minutes } minutos.
library-members-invitation-hint = Também precisam do endereço do Hub. Introduzem ambos nas Definições, na página Colaboração, ou só o código em “Projetos partilhados” se já usam este Hub.
library-members-title = Pessoas em “{ $name }”
library-members-remove-question = Remover { $name } do projeto?
library-members-remove-text = Não recebe mais alterações, em nenhum dos seus computadores. Os ficheiros e edições que já recebeu ficam com ela e ninguém os pode retirar.
library-conflict-field = { $field ->
    [edits] Edições
    [rating] Classificação
    [color] Etiqueta de cor
    [flag] Bandeira
    [title] Título
    [caption] Legenda
    [creator] Criador
    [copyright] Direitos de autor
    [location] Localização
    [capture-time] Hora de captura
    [custom] Campo personalizado
    [name] Nome
   *[value] Valor
}
library-conflict-value-none = Nenhum
library-conflict-value-rating = { $value } de 5 estrelas
library-conflict-value-rejected = Rejeitada
library-conflict-value-picked = Escolhida
library-conflict-value-removed = Removida
library-conflicts-title = Alterado por si e por outros
library-conflicts-text = Você e outra pessoa alteraram estes valores ao mesmo tempo. As suas fotos mantêm os seus valores até decidir e os outros mantêm os deles.
library-conflicts-keep-mine = Manter todos os meus…
library-conflicts-use-theirs = Usar todos os deles…
library-conflicts-field-of = { $field } de { $name }
library-conflicts-you = Você
library-conflicts-keep-mine-button = Manter os meus
library-conflicts-use-theirs-button = Usar os deles
library-conflicts-use-all-question = Usar { $count } valores dos outros?
library-conflicts-keep-all-question = Manter { $count } dos seus valores?
library-conflicts-use-all-text = Os seus são substituídos. As suas edições ficam no histórico das fotos, mas as suas classificações, etiquetas e descrições não podem ser trazidas de volta.
library-conflicts-keep-all-text = Substituem os dos outros em todos os computadores. As edições ficam no histórico das fotos.
library-conflicts-use-for-all = Usar para todos
library-error-read-conflicts = Falha ao ler o que tem de decidir: { $technical-details }
library-error-store-decision = Falha ao guardar a sua decisão: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Importação não iniciada
    [running] Importação a decorrer
    [interrupted] Importação interrompida
    [failed] Importação falhou
    [cancelled] Importação parada
   *[completed] Importação terminada
}: { $added } adicionadas{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG combinados com RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } já na biblioteca
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } encontradas novamente
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } substituídas
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } com um ficheiro lateral XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } noutros formatos ignoradas
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } falharam
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } não removidas da origem
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } com mapeamentos de revelação estrangeiros
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } restantes
}

import-report-title = Relatório de importação

import-report-not-imported = Não importadas

import-report-not-removed = Importadas, mas ainda na câmara ou cartão

import-report-failed-sidecars = Importadas sem o seu ficheiro lateral XMP

import-report-comment-issues = Importadas sem comentários (metadados padrão mantidos)

import-report-foreign-edits-title = Foram encontradas edições de outras aplicações

import-report-foreign-edits-description = Os campos globais suportados são importados quando possível. O XMP estrangeiro fica nos ficheiros.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

import-report-develop-title = Compatibilidade de revelação estrangeira

import-report-develop-summary = { $image } — { $source } (mapeamento v{ $mapping-version }, processo { $process-kind ->
    [version] { $process }
    [assumed-2012] Process 2012 assumido
   *[unknown] desconhecido
})

import-report-develop-counts = { $mapped } mapeados, { $changed } alterados; { $applied ->
    [applied] aplicados
   *[not-applied] não aplicados
}

status-importing-photos = A importar fotos…

status-import-stopping = A parar…

import-action-stop = Parar importação
import-stop-question = Parar esta importação?
import-stop-text = { $done } de { $total } ficheiros estão feitos. Fotos que já foram importadas ficam na biblioteca e pode continuar com as outras mais tarde. A importação continua até si decidir.
import-stop-decline = Continuar a importar

import-progress = { $done } de { $total }

import-job-problem = { $state ->
    [pending] Importação não iniciada
    [running] Importação a decorrer
    [interrupted] Importação interrompida
    [failed] Importação falhou
    [cancelled] Importação parada
   *[completed] Importação terminada
}: { $technical-details }

error-import-not-finished = A importação não está terminada: { $technical-details }

error-import-history-read = Falha ao ler as últimas importações: { $technical-details }

error-import-history = Falha ao atualizar o histórico de importações: { $technical-details }

import-interrupted = Uma importação foi interrompida

import-left-to-import = { $count ->
    [one] { $count } foto por importar
    [many] { $count } fotos por importar
   *[other] { $count } fotos por importar
}

import-action-show = Mostrar

import-action-continue = Continuar

import-action-continue-import = Continuar importação

import-continue-hint = Importar o resto com as mesmas escolhas

import-interrupted-count = { $count ->
    [one] { $count } importação foi interrompida
    [many] { $count } importações foram interrompidas
   *[other] { $count } importações foram interrompidas
}

import-history-title = Histórico de importações

import-history-preserved = As fotos ficam na biblioteca se remover uma importação desta lista.

import-history-empty = Ainda não há importações

import-history-running = A importar agora. A barra de estado mostra o progresso

import-history-unreadable = Estas não podem ser lidas

import-action-retry-failed = Tentar novamente os ficheiros que falharam

import-retry-hint = Importar novamente os ficheiros que falharam, por exemplo depois de libertar espaço no disco

import-action-show-report = Mostrar relatório

import-report-hint = Listar os ficheiros com problemas

import-action-remove = Remover

import-remove-hint = Esquecer esta importação. As fotos ficam na biblioteca

import-wait-finished = Aguarde até a importação atual terminar

import-none = Nenhuma

import-button = Importar { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } foto
    [many] { $photos } fotos
   *[other] { $photos } fotos
}
    [videos] { $videos ->
    [one] { $videos } vídeo
    [many] { $videos } vídeos
   *[other] { $videos } vídeos
}
   *[both] { $photos ->
    [one] { $photos } foto
    [many] { $photos } fotos
   *[other] { $photos } fotos
} e { $videos ->
    [one] { $videos } vídeo
    [many] { $videos } vídeos
   *[other] { $videos } vídeos
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }ignorar { $skipped }
}

import-folder-in-library = Pasta na biblioteca

import-create-folder-inside = Criar uma nova pasta nela

import-create-folder = Criar uma nova pasta

import-folder-name-hint = Nome da pasta

import-missing-select-photos = Selecione primeiro as fotos a importar

import-missing-destination = Escolha primeiro a pasta para as fotos

import-missing-folder-name = Introduza primeiro um nome para a nova pasta

import-from = De

import-folder-with-photos = Pasta com fotos

import-memory-card = Cartão de memória: { $name }

import-camera = Câmara: { $name }

import-looking-for-devices = A procurar câmaras e cartões de memória…

import-no-devices = Nenhuma câmara ou cartão de memória está ligado.

import-search-again = Procurar novamente

import-include-subfolders = Incluir subpastas

import-create-source-folders = Criar as pastas da origem

import-only-new-photos = Só fotos novas

import-only-show-new-photos = Mostrar só fotos novas

import-all-formats = Todos os formatos

import-select-all = Selecionar tudo

import-select-none = Selecionar nada

import-photo-size-hint = Tamanho das fotos

import-compare-library = Comparar { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} com a biblioteca…

import-compare-library-hint = A biblioteca pode já ter estas fotos. Escolha se as ignora, substitui a foto na biblioteca ou mantém ambas

import-filter-shown = { $shown } de { $all } mostradas, { $selected } selecionadas

import-comparing-library = A comparar com a biblioteca: { $checked } de { $all }

import-looking-similar = A procurar fotos semelhantes: { $count } restantes

import-library-not-compared = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} da biblioteca ainda não comparadas

import-unsupported-count = Noutros formatos: { $count }

import-exports-left-out = Pastas com exportações, não mostradas: { $count }

import-exports-left-out-hint = As exportações de projetos não são fotos para importar. Escolha uma dessas pastas para as importar.

import-unreadable-folders = Pastas que não puderam ser lidas: { $count }

import-not-read = Não lida

import-looking-for-photos = A procurar fotos…

import-choose-source = Escolha uma câmara ou uma pasta com fotos.

import-no-photos = Não há fotos aqui.

import-no-filter-match = Nenhuma foto corresponde ao filtro.

import-compare-with-library = Comparar com a biblioteca

import-compare-with-similar-new = Comparar com fotos novas semelhantes

import-compare-with-similar-new-ellipsis = Comparar com fotos novas semelhantes…

import-compare-with-library-ellipsis = Comparar com a biblioteca…

import-choose = Escolher…

import-combine-raw-jpeg = Combinar RAW e JPEG

import-combine-raw-jpeg-hint = Um ficheiro RAW e um JPEG ou HEIC com o mesmo nome na mesma pasta tornam-se uma foto. O Lumenark edita o ficheiro RAW e mantém o outro com ele

import-include-videos = Incluir vídeos

import-include-videos-hint = Os vídeos recebem classificações, palavras-chave e pastas como fotos. Abrem no leitor predefinido do sistema

import-look-for-similar = Procurar fotos semelhantes

import-look-for-similar-hint = Compara o aspeto das fotos novas com as da biblioteca, por exemplo para encontrar cópias mais pequenas. Lê cada foto completamente, por isso demora mais. Fotos semelhantes são importadas a menos que decida o contrário

import-similar-library-hint = Fotos semelhantes só são encontradas se a biblioteca foi comparada antes. Use “Encontrar fotos semelhantes…” na Biblioteca para isso

import-similar-disabled-camera = Não para câmaras, porque as suas pré-visualizações são demasiado pequenas

import-leave-files = Deixá-los onde estão

import-camera-copy-disabled-hint = Fotos numa câmara ou cartão de memória têm de ser copiadas, porque nem sempre estará ligado

import-copy-to-folder = Copiá-los para uma pasta

import-source-stays = A origem fica como está

import-move-to-folder = Movê-los para uma pasta

import-move-hint = Cada foto é eliminada da origem depois de verificar a sua cópia

import-destination-folder = Pasta para as fotos

import-by-date = Usar subpastas para ano, mês e dia

import-back-to-library-hint = Voltar à biblioteca (Esc)

import-folder-missing = Esta pasta não existe: { $path }

import-project-folder = Na pasta no disco do projeto

import-project-folder-hint = Sugerida porque as fotos são para este projeto. Ficheiros que já estão na sua pasta ficam onde estão. Outra escolha só conta desta vez.

import-new-photos = Fotos novas

import-preset = Predefinição

import-edits = Edições

import-keywords = Palavras-chave

import-keywords-example-hint = Cliente X, Locais/Itália

import-keywords-separator-hint = Separadas por vírgulas. Um / coloca uma palavra-chave dentro de outra

import-metadata = Metadados

import-template-deleted = Um modelo que foi eliminado

import-custom-template-hint = Preenche campos personalizados para os quais as fotos não têm valor

import-same-as-previous = Igual à foto anterior

import-previous-edits-hint = Os seus ajustes, sem camadas, reparações e o corte

import-no-develop-presets = Guarde predefinições na Revelação para as escolher aqui

import-only-watched-folder = Só para uma pasta vigiada

import-delete = Eliminar

import-delete-preset-hint = A biblioteca não muda

import-save-ellipsis = Guardar…

import-save-preset-hint = Guardar as escolhas abaixo para as usar novamente

import-preset-name-hint = Nome da predefinição

import-action-save = Guardar

import-action-replace = Substituir

import-save-presets-error = Falha ao guardar predefinições: { $technical-details }

import-edits-as-imported = Como é importada

import-edits-from-library = As da foto na biblioteca

import-choice-name = { $choice ->
    [skip] Ignorar
    [replace] Substituir
    [keep-both] Manter ambas
   *[undecided] Por decidir
}

import-choice-description = { $choice ->
    [skip] Manter só a foto na biblioteca
    [replace] Usar o novo ficheiro, com as edições e classificação da biblioteca
   *[keep-both] Importar o novo ficheiro como outra foto
}

import-badge = { $kind ->
    [replaces] Substitui
    [keep-both] Manter ambas
    [keep] Manter
    [in-library] Na biblioteca
    [same-shot] Mesmo disparo na biblioteca
    [similar-in-library] Semelhante na biblioteca
    [similar-new] Foto nova semelhante
    [sharpest] Mais nítida
    [stays] Fica
   *[similar] Semelhante
}

import-review-title = { $side ->
    [new-file] Novo ficheiro
    [in-library] Na biblioteca
    [stays] Fica
   *[similar] Semelhante
}

import-facts-label = { $field ->
    [name] Nome
    [pixels] Píxeis
    [file-size] Tamanho do ficheiro
    [taken] Capturada
    [folder] Pasta
   *[edits] Edições
}

import-edits-text = { $state ->
    [edited] Editada
   *[not-edited] Não editada
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }cópia virtual { $variant }
}

import-loading = A carregar…

import-only-small-preview = Só a pré-visualização pequena, até ser importada

import-all-photos = Todas as fotos

import-back-to-all-photos-hint = Voltar a todas as fotos (Esc)

import-previous-photo-hint = Foto anterior (tecla seta esquerda)

import-next-photo-hint = Foto seguinte (tecla seta direita)

import-review-similar-look = Tem um aspeto semelhante. Pode ser uma cópia ou outra foto do mesmo assunto

import-review-same-shot = Mesmo nome e hora, mas outro ficheiro

import-review-camera-same = Mesmo nome, tamanho e hora

import-review-identical = Os ficheiros são idênticos

import-copy-number = Cópia { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Tecla { $number }
    [replace] O ficheiro anterior não é eliminado. Cópias virtuais também usam o novo ficheiro. Tecla { $number }
   *[keep-both] A foto na biblioteca não muda. Tecla { $number }
}

import-choice-disabled-hint = A biblioteca tem este ficheiro como o JPEG de uma foto RAW, ou só um dos dois é um ficheiro RAW. As mesmas edições não se ajustariam

import-use-choice-for-all = Usar “{ $choice ->
    [skip] Ignorar
    [replace] Substituir
   *[keep-both] Manter ambas
}” para todas as { $count } { $kind ->
    [identical] idênticas
   *[matching] correspondentes
} fotos

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Ignorar: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Substituir: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Manter ambas: { $keep-both }
}

import-watch-folder-with-new-photos = Pasta com fotos novas

import-watch-combine-hint = O ficheiro RAW e o JPEG de um disparo tornam-se uma foto

import-watch-show-each-large = Mostrar cada foto nova grande

import-watch-description = Fotos novas nesta pasta são importadas logo. Escolha a pasta onde o software da sua câmara guarda as suas fotos.

import-watch-folder-to-watch = Pasta a vigiar

import-watch-import-existing = Importar as fotos que já estão aí

import-watch-missing-folder = Escolha primeiro a pasta a vigiar

import-watch-title = Vigiar uma pasta

import-watch-start = Começar a vigiar

import-watching = A vigiar { $folder }

import-watching-without-exports = A vigiar { $folder }, sem as exportações de projetos

import-watch-session-ended = A sessão terminou: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} adicionadas

import-watch-stopped = Deixou de vigiar a pasta: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} adicionadas

import-watch-internal-error = Deixou de vigiar a pasta: houve um erro interno

import-watch-new-photos = Fotos novas: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

import-watch-stop = Parar de vigiar

import-watch-show-new-photos = Mostrar fotos novas

import-watch-show-new-photos-hint = Mostrar cada foto nova grande enquanto a Biblioteca está aberta

import-watch-not-imported = { $count } não importadas

import-watch-retry-hint = Tentou novamente automaticamente

import-watch-unavailable = Pasta vigiada não disponível

import-watch-session-count = { $name }: { $count } novas

import-watch-folder-count = A vigiar { $name }: { $count } novas

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Pasta para todas as sessões
import-tether-subfolders = { $subfolders ->
    [none] Sem subpastas
    [by-hour] Uma subpasta para cada hora
   *[by-shot-number] Uma subpasta para cada 100 disparos
}
import-tether-missing-library = Instale primeiro libgphoto2
import-tether-missing-session-name = Introduza primeiro um nome para a sessão
import-tether-missing-folder = Escolha primeiro onde guardar as fotos
import-tether-install-macos = Instale-o com Homebrew: brew install libgphoto2
import-tether-install-linux = Instale o pacote libgphoto2 (Fedora) ou libgphoto2-6 (Debian e Ubuntu)
import-tether-library-missing = Controlar câmaras precisa da biblioteca livre libgphoto2, que não foi encontrada.
import-tether-error-library-missing = libgphoto2 não está instalado: { $technical-details }
import-tether-error-in-use = Outro programa usa a câmara. Feche os programas que mostram as suas fotos
import-tether-error-disconnected = A ligação à câmara perdeu-se
import-tether-error-busy = A câmara está ocupada
import-tether-error-not-supported = A câmara não suporta isto
import-tether-check-again = Verificar novamente
import-tether-watch-works = “Vigiar uma pasta…” funciona sem ela.
import-tether-description = As fotos de uma sessão são guardadas numa pasta própria e importadas.
import-tether-session-label = Sessão
import-tether-session-name-hint = Nome da sessão
import-tether-save-folder-in = Guardar a sua pasta em
import-tether-session-exists = Esta sessão já existe e é continuada.
import-tether-session-title = Sessão ligada
import-tether-start-session = Iniciar sessão
import-tether-next-photos-title = Fotos seguintes
import-tether-next-photos-description = O que as fotos seguintes desta sessão recebem quando são importadas.
import-tether-use-for-next = Usar para as fotos seguintes
import-tether-setting-name = { $kind ->
    [shutter-speed] Velocidade do obturador
    [aperture] Abertura
    [iso] ISO
    [exposure-compensation] Compensação da exposição
    [white-balance] Balanço de brancos
    [focus-mode] Modo de foco
   *[storage] Guardar fotos em
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] BB
    [focus-mode] Foco
   *[storage] Guardar em
}
import-tether-setting-fixed-hint = { $name }, escolhido pela câmara
import-tether-storage-choice = { $storage ->
    [internal-ram] Só este computador
   *[memory-card] Também o cartão de memória
}
import-tether-capturing = A capturar…
import-tether-capture = Capturar
import-tether-take-photo = Tirar uma foto
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware desconhecido
import-tether-live-view = Vista ao vivo
import-tether-connecting = A ligar…
import-tether-disconnect = Desligar
import-tether-session-ellipsis = Sessão ligada…
import-tether-button-hint = Controlar uma câmara ligada por USB e importar as suas fotos logo
import-tether-session-started = “{ $name }” iniciada
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = A guardar as últimas fotos…
import-tether-connect-hint = Ligue uma câmara com um cabo USB e ligue-a.
import-tether-connect-camera = Ligar { $model }
import-tether-next-photos-hint = Escolha as edições e palavras-chave que as fotos seguintes recebem
import-tether-next-photos-ellipsis = Fotos seguintes…
import-tether-end-session = Terminar sessão
import-tether-live-view-of = Vista ao vivo de { $model }
import-tether-close-live-view = Fechar vista ao vivo

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Empilhar fotos semelhantes
import-stacks-toggle-hint = Mostrar fotos novas que têm um aspeto semelhante como uma. São todas importadas a menos que decida o contrário
import-groups-decided = { $groups ->
    [one] { $groups } grupo, { $decided } decididos
    [many] { $groups } grupos, { $decided } decididos
   *[other] { $groups } grupos, { $decided } decididos
}
import-groups-review = Rever grupos…
import-groups-review-hint = Comparar fotos novas semelhantes lado a lado e escolher quais importar
# Short labels on a small photo.
import-stack-identical = Ficheiros idênticos
import-stack-burst = Rajada · { $seconds } s
import-stack-same-time = Mesma hora
import-stack-similar = Semelhante
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } ficheiro idêntico
    [many] { $count } ficheiros idênticos
   *[other] { $count } ficheiros idênticos
}
import-stack-title-burst = { $count ->
    [one] Rajada · { $count } foto em { $seconds } s
    [many] Rajada · { $count } fotos em { $seconds } s
   *[other] Rajada · { $count } fotos em { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } foto semelhante com a mesma hora
    [many] { $count } fotos semelhantes com a mesma hora
   *[other] { $count } fotos semelhantes com a mesma hora
}
import-stack-title-similar = { $count ->
    [one] { $count } foto semelhante
    [many] { $count } fotos semelhantes
   *[other] { $count } fotos semelhantes
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } de { $count }
import-stack-library = { $count } semelhantes na biblioteca
import-stack-open-hint = Clique para mostrar todas
import-stack-close-hint = Clique para as esconder novamente
import-stack-compare = Comparar…
import-stack-compare-hint = Comparar estas fotos lado a lado (barra de espaço)
import-stack-keep-all = Manter todas
import-stack-keep-all-hint = Importar todas, também ficheiros idênticos, e não as encontrar juntas novamente
import-stack-collapse = Colapsar
import-stack-collapse-hint = Mostrar- novamente como uma pilha (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Melhor até agora
import-group-number = Grupo { $number } de { $total }
import-group-counts = { $kept } mantidas · { $skipped } ignoradas · { $undecided } por decidir
import-group-previous-hint = Grupo anterior (tecla seta para cima)
import-group-next-hint = Grupo seguinte (tecla seta para baixo)
import-group-skip = Ignorar
import-group-skip-text = Não importar a foto à direita
import-group-skip-hint = O ficheiro fica onde está
import-group-keep = Manter
import-group-keep-text = Importar ambas e não as encontrar juntas novamente
import-group-keep-hint = Fotos sem decisão também são importadas, mas a Biblioteca encontra-as novamente
import-group-better = Melhor
import-group-better-text = Comparar as outras com a foto à direita
import-group-better-hint = Torna-se a melhor foto até agora. Decide sobre a anterior mais tarde
import-group-undecided = Por decidir
import-group-skip-rest = Ignorar o resto
import-group-skip-rest-hint = Importar só a melhor foto deste grupo e as que manteve
import-group-keep-rest = Manter o resto
import-group-keep-rest-hint = Manter todas as fotos deste grupo sobre as quais não decidiu
import-group-undo = Anular
import-group-undo-hint = Retirar a última decisão (Ctrl+Z, ou Cmd+Z num Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Mais nítida
import-sharpest-hint = Claramente mais nítida do que outras fotos deste grupo. Verifique os rostos por si próprio, porque um fundo nítido também conta
import-group-identical-hint = Só um destes ficheiros é importado a menos que mantenha mais
import-groups-all-decided = Decidiu sobre todos os grupos

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looks
develop-tab-light = Luz
develop-tab-color = Cor
develop-tab-detail = Detalhe
develop-tab-mask = Máscara
develop-tab-lens = Objetiva
develop-tab-crop = Corte
develop-tab-history = Histórico
develop-tab-looks-help = Perfil de câmara, looks e predefinições
develop-tab-light-help = Exposição, contraste e curvas
develop-tab-color-help = Balanço de brancos, saturação, preto e branco, cores individuais e gradação de cor
develop-tab-detail-help = Nitidez, redução de ruído, pele suave, vinheta e grão
develop-tab-mask-help = Opacidade, modo de mistura e área da camada selecionada
develop-tab-lens-help = Corrigir distorção, franjas de cor e cantos escuros
develop-tab-crop-help = Cortar, endireitar, corrigir perspetiva, rodar ou espelhar a foto
develop-tab-history-photo-help = Instantâneos, passos de edição e informações da foto

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Ficheiro
develop-info-format = Formato
develop-info-size = Tamanho
develop-info-cropped = Cortada
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Realces até { $stops } stops acima do branco
develop-info-taken = Capturada
develop-info-camera = Câmara
develop-info-lens = Objetiva
develop-info-focal-length = Distância focal
develop-info-aperture = Abertura
develop-info-iso = ISO
develop-info-shutter = Obturador
develop-info-location = Localização
develop-info-focus-area = Área de foco
develop-info-focus-distance = Distância de foco

# Develop history panel chrome.
develop-history-snapshot-name-hint = Nome do instantâneo
develop-history-new-snapshot = Novo instantâneo
develop-history-rename-snapshot = Mudar o nome do instantâneo
develop-history-snapshots-section = Instantâneos
develop-history-steps-section = Passos

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Não editada
develop-history-first-edits = Primeiras edições
develop-history-back = Voltar a um passo anterior
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } alteração
    [many] { $count } alterações
   *[other] { $count } alterações
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Perfil de câmara
develop-history-part-ai-noise-removal = Remoção de ruído por IA
develop-history-part-repair = Reparação
develop-history-part-lens-correction = Correção da objetiva
develop-history-part-crop = Corte
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Redução de ruído
    [skin] Pele
    [white-balance] Balanço de brancos
    [light] Luz
    [curves] Curvas
    [mixer] Misturador de cores
    [black-white] Preto e branco
    [color] Cor
    [grading] Gradação de cor
    [sharpening] Nitidez
    [vignette] Vinheta
   *[grain] Grão
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Exposição
    [brightness] Brilho
    [contrast] Contraste
    [highlights] Realces
    [shadows] Sombras
    [whites] Brancos
   *[blacks] Pretos
}
# { $name } is the raw look name.
develop-history-part-look = Look “{ $name }”
develop-history-part-no-look = Sem look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Adicionar “{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Adicionar { $count } camada
    [many] Adicionar { $count } camadas
   *[other] Adicionar { $count } camadas
}
develop-history-part-layer-removed-one = Eliminar “{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Eliminar { $count } camada
    [many] Eliminar { $count } camadas
   *[other] Eliminar { $count } camadas
}
develop-history-part-layers-changed = Camadas
develop-history-part-layer-one = Camada “{ $name }”
develop-history-part-layer-order = Ordem das camadas

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Camadas
develop-variant-original = Original
develop-variant-copy = Cópia { $number }
develop-variant-new-copy = Nova cópia virtual
develop-variant-new-copy-hint = Editar a mesma foto de outra forma. O ficheiro não é copiado
develop-status-variant-created = Cópia virtual { $number } criada
develop-error-variant-create = Falha ao criar uma cópia virtual: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Mostrada: Original
   *[copy] Mostrada: Cópia { $number }
}
develop-error-variant-open = Falha ao abrir a cópia: { $technical-details }
develop-error-histogram = Falha ao calcular o histograma: { $technical-details }
develop-no-photo-open = Nenhuma foto está aberta
develop-background-title = Fundo
develop-background-hint = Altera a foto inteira. Adicione uma camada para alterar uma parte dela.
develop-dust-repair-count = { $count ->
    [one] { $count } reparação
    [many] { $count } reparações
   *[other] { $count } reparações
}
develop-error-preview-update = Falha ao atualizar a pré-visualização: { $technical-details }
develop-error-preview-before-update = Falha ao atualizar a pré-visualização anterior: { $technical-details }
develop-error-mask-edit = Falha ao editar a máscara: { $technical-details }
develop-status-no-mixer-color = Não há cor para alterar. Clique em algo menos cinzento
develop-error-mixer-color-pick = Falha ao escolher uma cor do misturador: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Vermelho escolhido no misturador de cores
    [orange] Laranja escolhido no misturador de cores
    [yellow] Amarelo escolhido no misturador de cores
    [green] Verde escolhido no misturador de cores
    [aqua] Azul-agua escolhido no misturador de cores
    [blue] Azul escolhido no misturador de cores
    [purple] Roxo escolhido no misturador de cores
   *[magenta] Magenta escolhido no misturador de cores
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Esta foto tem outro aspeto onde foi editada. Não está neste computador: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Escolher cinzento
develop-wb-pick-gray-hint = Clique em algo na foto que devia ser cinzento
develop-wb-kelvin = Kelvin
develop-wb-presets = Predefinições:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Luz do dia
    [cloudy] Nublado
    [shade] Sombra
    [tungsten] Tungsténio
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
    [red] Vermelho
    [green] Verde
   *[blue] Azul
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Remover ponto
develop-curve-remove-point-hint = Clique na curva para adicionar ou selecionar um ponto
develop-mixer-not-used-bw = Não usado a preto e branco
develop-sharpening-amount = Quantidade
develop-sharpening-radius = Raio
develop-sharpening-threshold = Limiar
develop-sharpening-hint = Raio: tamanho dos detalhes. Limiar: deixa de fora ruído e áreas suaves.
develop-noise-luminance = Luminância
develop-noise-keep-detail = Manter detalhe
develop-noise-color = Cor
develop-skin-smoothness = Suavidade
develop-skin-even-color = Cor uniforme
develop-skin-keep-pores = Manter poros
develop-skin-size = Tamanho
develop-skin-hint = Para uma camada que seleciona pele. Cor uniforme: enfraquece áreas vermelhas. Tamanho: da maior irregularidade na foto, cerca da largura de uma borbulha.
develop-vignette-amount = Quantidade
develop-vignette-midpoint = Ponto médio
develop-vignette-roundness = Redondeza
develop-vignette-feather = Esbatimento
develop-vignette-hint = Ponto médio: distância do centro. Redondeza: à esquerda é um retângulo, à direita um círculo. Esbatimento: quão suave é o bordo.
develop-grain-amount = Quantidade
develop-grain-size = Tamanho
develop-grain-roughness = Rugosidade
develop-grain-hint = Ampliar para 100% para o avaliar. Imagens pequenas mostram menos.
develop-color-vibrance = Vivacidade
develop-color-saturation = Saturação
develop-slider-reset-hint = Duplo clique para repor

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Vermelho
    [orange] Laranja
    [yellow] Amarelo
    [green] Verde
    [aqua] Azul-agua
    [blue] Azul
    [purple] Roxo
   *[magenta] Magenta
}
develop-pick-from-photo = Escolher da foto
develop-mixer-pick-hint = Clique numa cor na foto para a escolher aqui
develop-mixer-hue = Matiz
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Esquerda: mais { $before ->
    [red] vermelho
    [orange] laranja
    [yellow] amarelo
    [green] verde
    [aqua] azul-agua
    [blue] azul
    [purple] roxo
   *[magenta] magenta
}. Direita: mais { $after ->
    [red] vermelho
    [orange] laranja
    [yellow] amarelo
    [green] verde
    [aqua] azul-agua
    [blue] azul
    [purple] roxo
   *[magenta] magenta
}.
develop-mixer-saturation = Saturação
develop-mixer-luminance = Luminância
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Sombras
    [midtones] Tons médios
   *[highlights] Realces
}
develop-grading-wheel-hint = Arraste na roda para adicionar uma cor. Duplo clique remove-a
develop-grading-hue = Matiz
develop-grading-saturation = Saturação
develop-grading-luminance = Luminância
develop-grading-blending = Mistura
develop-grading-balance = Equilíbrio
develop-grading-hint = Mistura: quão longe os tons se sobrepõem. Equilíbrio: à esquerda contam mais tons como sombras, à direita como realces.
develop-bw-remove-color = Remover cor
develop-bw-remove-color-hint = A gradação de cor ainda funciona, por exemplo para sépia
develop-bw-filter = Filtro
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Nenhum
    [yellow] Amarelo
    [orange] Laranja
    [red] Vermelho
    [green] Verde
    [blue] Azul
   *[other] { $name }
}
develop-bw-filter-custom = Personalizado
develop-bw-filter-hint = Como um filtro colorido à frente da objetiva

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Clique numa cor na foto para mover o intervalo para aí
develop-hue-wheel-hint = Arraste o intervalo para outras cores, os seus lados para o alargar e as suas curvas para escolher quão saturadas as cores são.{ "\u000A" }O cinzento está no meio. Clique fora para mover o intervalo para aí
develop-hue-hue = Matiz
develop-hue-width = Largura
develop-hue-least-saturated = Menos saturado
develop-hue-most-saturated = Mais saturado
develop-hue-smoothness = Suavidade
develop-error-hue-pick = Falha ao escolher uma cor: { $technical-details }
develop-status-hue-gray = Isto é cinzento. Clique em algo com cor

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Falha ao escolher o balanço de brancos: { $technical-details }
develop-status-grey-too-dark = Demasiado escuro para ver uma cor aí. Clique num cinzento mais claro
develop-status-grey-too-bright = Demasiado claro aí, por isso a sua cor perde-se. Clique num cinzento mais escuro
develop-status-grey-out-of-range = Esta cor é demasiado forte para se tornar cinzenta. O balanço de brancos está no seu limite
develop-status-grey-set = Balanço de brancos definido
develop-grey-hint-too-dark = Demasiado escuro
develop-grey-hint-too-bright = Demasiado claro
develop-grey-hint-gray = Já cinzento
develop-grey-hint-colorful = Demasiado colorido
develop-grey-hint-click = Clique para tornar cinzento

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Clique para alternar entre cores e brilho
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Clique para alternar entre cores e brilho{ "\u000A" }À direita da linha clara: realces mais claros do que o branco, até { $stops ->
    [one] { $stops } stop
    [many] { $stops } stops
   *[other] { $stops } stops
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Sombras
   *[highlights] Realces
} { $percent }
develop-histogram-clipping-shadows-hint = Sombras: parte da foto com detalhe perdido em pelo menos um canal de cor
develop-histogram-clipping-highlights-hint = Realces: parte da foto com detalhe perdido em pelo menos um canal de cor
develop-histogram-clipping-highlights-hdr-hint = Realces: parte da foto que é mais clara do que este ecrã pode mostrar

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Remoção de ruído por IA
develop-denoise-toggle-hint = Para fotos tiradas com pouca luz. Uma rede neural neste computador remove o ruído e mantém os detalhes. A foto não é enviada para lado nenhum
develop-denoise-amount = Quantidade
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = A remover ruído… { $percent }%
develop-error-denoise = Falha ao remover o ruído: { $technical-details }
develop-status-denoise-fallback = Ruído removido sem a placa gráfica, que é mais lenta ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Dodging e burning
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Clarear
   *[burn] Escurecer
}
develop-dodge-burn-dodge-hint = Tornar partes da foto mais claras
develop-dodge-burn-burn-hint = Tornar partes da foto mais escuras
develop-dodge-burn-change-label = Alteração
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Todos os tons
    [shadows] Sombras
    [midtones] Tons médios
   *[highlights] Realces
}
develop-dodge-burn-tones-hint = Quais as partes que reagem, pelo seu brilho na foto não editada
develop-dodge-burn-hint = Pinte sobre um lugar novamente para o tornar mais forte. Alt remove um pouco.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Novo perfil de uma carta de cores…
develop-chart-new-profile-hint = Criar um perfil para a sua câmara a partir de uma foto de uma carta de cores com 24 amostras, como a Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Nenhuma carta de cores foi encontrada. Mova os cantos para as suas amostras
develop-error-chart-search = Falha ao procurar uma carta de cores: { $technical-details }
develop-chart-title = Perfil de uma carta de cores
develop-chart-searching = A procurar a carta…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Diferença média de cor nesta foto: { $before } sem e { $after } com o perfil
develop-chart-difference-hint = Medida nas 24 amostras com o balanço de brancos corrigido (CIEDE2000). Cerca de 1 é mal visível
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ O balanço de brancos da câmara não se ajusta a esta luz. Se o definir na câmara e tirar as fotos novamente, a diferença pode ser { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ A carta não está neste lugar. Mova os cantos para os das 24 amostras de cor
    [too-bright] ⚠ A amostra branca é demasiado clara para ser medida. Tire a foto com menos exposição
    [too-dark] ⚠ A carta é demasiado escura. Tire a foto com mais exposição
    [unusable] ⚠ Nenhum perfil se ajusta a estas cores. Tire a foto com luz uniforme sem reflexos
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Mova os cantos para os das 24 amostras de cor
develop-chart-name = Nome
develop-chart-set-wb = Definir o balanço de brancos
develop-chart-set-wb-hint = Torna as amostras cinzentas cinzentas nesta foto
develop-chart-set-exposure = Definir a exposição
develop-chart-set-exposure-hint = Dá às amostras cinzentas a luz que refletem, 18% para cinzento médio
develop-chart-make-profile = Criar perfil
develop-chart-find-again = Encontrar novamente
# { $name } is the raw made-profile name.
develop-chart-profile-made = Perfil “{ $name }” criado. Pode copiá-lo para as outras fotos com esta luz
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Falha ao criar o perfil: A carta não está neste lugar. Mova os cantos para os das 24 amostras de cor
    [too-bright] Falha ao criar o perfil: A amostra branca é demasiado clara para ser medida. Tire a foto com menos exposição
    [too-dark] Falha ao criar o perfil: A carta é demasiado escura. Tire a foto com mais exposição
    [unusable] Falha ao criar o perfil: Nenhum perfil se ajusta a estas cores. Tire a foto com luz uniforme sem reflexos
   *[other] Falha ao criar o perfil: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Falha ao criar o perfil: { $technical-details }

# Shared camera-profile presentation (develop/profile_text.rs). { $profile } is
# a stable select key; { $name } is the raw stored name, shown verbatim by the
# file branch so an imported profile is never mislabeled as a built-in one.
develop-profile-name = { $profile ->
    [standard] Standard
    [neutral] Neutro
    [flat] Plano
    [linear] Linear
    [embedded] Da foto
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] As cores e o contraste que se ajustam à câmara
    [neutral] Menos contraste, com mais detalhes em áreas escuras e claras
    [flat] Pouco contraste, como um início para as suas próprias edições
    [linear] A luz como foi medida, que parece escura
    [embedded] O perfil que a câmara ou outra aplicação guardou
   *[file] Um perfil importado
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Um perfil importado para { $camera }
   *[any] Um perfil importado para qualquer câmara
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Copiar edições
develop-copy-edits-hint = Copiar os ajustes, o look e o perfil de câmara desta foto. Não as suas camadas, corte, correção da objetiva e reparações
develop-paste-edits = Colar edições
develop-paste-edits-hint = Usar os ajustes copiados para esta foto
develop-paste-edits-disabled-hint = Copie primeiro as edições de outra foto
develop-paste-edits-hint-selection = Usar as edições copiadas para todas as fotos selecionadas
develop-paste-edits-disabled-hint-selection = Copie primeiro as edições de uma foto
develop-paste-repairs = Colar reparações
develop-use-preset-menu = Usar predefinição
develop-reset-edits = Repor edições…
develop-camera-profile-menu = Perfil de câmara
develop-camera-profile-disabled-hint = Só fotos RAW têm um perfil de câmara
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Copiadas { $count ->
    [one] { $count } definição
    [many] { $count } definições
   *[other] { $count } definições
}
develop-status-nothing-to-copy = Esta foto não tem ajustes para copiar
develop-error-copy-edits = Falha ao copiar os ajustes: { $technical-details }
develop-status-nothing-to-paste = Nada para colar. Copie primeiro as edições de uma foto
develop-error-change-edits = Falha ao alterar as edições: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = A verificar o perfil de câmara para { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}…
develop-error-check-profile = Falha ao verificar o perfil de câmara: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Coladas { $settings ->
    [one] { $settings } definição
    [many] { $settings } definições
   *[other] { $settings } definições
} em { $changed ->
    [one] { $changed } foto
    [many] { $changed } fotos
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
        [many] { $unfit } fotos
       *[other] { $unfit } fotos
    } não pode(m) usar o perfil de câmara
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}
develop-status-profile-used = Usado o perfil de câmara “{ $name }” para { $changed ->
    [one] { $changed } foto
    [many] { $changed } fotos
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
        [many] { $unfit } fotos
       *[other] { $unfit } fotos
    } não pode(m) usar o perfil de câmara
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}
develop-status-preset-used = Usada “{ $name }” para { $changed ->
    [one] { $changed } foto
    [many] { $changed } fotos
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
        [many] { $unfit } fotos
       *[other] { $unfit } fotos
    } não pode(m) usar o perfil de câmara
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}
develop-status-reset = Repostas { $changed ->
    [one] { $changed } foto
    [many] { $changed } fotos
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
        [many] { $unfit } fotos
       *[other] { $unfit } fotos
    } não pode(m) usar o perfil de câmara
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Nada mudou. As fotos já têm esse aspeto
   *[nonzero] Nada mudou. { $unfit ->
        [one] { $unfit } foto
        [many] { $unfit } fotos
       *[other] { $unfit } fotos
    } não pode(m) usar o perfil de câmara
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Repor as edições de { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}?
develop-reset-text = Ajustes, camadas, corte e reparações são removidos. O histórico de cada foto na Revelação mantém as edições anteriores.
develop-reset-accept = Repor edições

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Predefinições
develop-save-as-preset = Guardar como predefinição…
develop-save-as-preset-hint = Guardar os ajustes e o look para outras fotos
develop-save-as-preset-disabled-hint = Esta foto não tem ajustes para guardar
develop-rename-or-delete = Mudar o nome ou eliminar…
develop-no-presets = Não há predefinições guardadas
develop-save-preset-title = Guardar como predefinição
develop-preset-name-hint = Nome
develop-preset-replace-warning = Isto substitui a predefinição com o mesmo nome
develop-action-save = Guardar
develop-action-replace = Substituir
develop-action-rename = Mudar o nome
develop-action-delete = Eliminar
develop-action-close = Fechar
develop-action-import = Importar…
develop-action-export = Exportar…
develop-action-export-all = Exportar tudo…
# { $name } is the raw preset name.
develop-status-preset-saved = Predefinição “{ $name }” guardada
# { $name } is the raw new preset name.
develop-status-preset-renamed = Predefinição mudada para “{ $name }”
develop-status-preset-name-taken = Já existe uma predefinição com este nome
develop-error-preset-rename = Falha ao mudar o nome da predefinição: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Predefinição “{ $name }” eliminada
develop-error-import-presets-save = Falha ao guardar as predefinições de importação: { $technical-details }
develop-error-presets-save = Falha ao guardar as predefinições: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } definição
    [many] { $count } definições
   *[other] { $count } definições
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Nada está guardado
develop-rename-disabled-hint = Introduza um nome que ainda não é usado

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Adicionar modelo de camada
develop-templates-menu = Modelos
develop-templates-menu-hint = Usar as mesmas camadas em várias fotos
develop-no-templates = Ainda não há modelos
develop-save-as-template = Guardar como modelo…
develop-save-as-template-hint = Guardar as camadas com as suas máscaras para as usar noutras fotos
develop-save-as-template-disabled-hint = Esta foto não tem camadas
develop-manage-templates = Gerir modelos…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Adicionar { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Esta máscara foi pintada para outra foto. Verifique se se ajusta
    [found-subject] Isto foi procurado novamente nesta foto. Verifique se é a área certa
   *[missing-subject] Nada adequado foi encontrado nesta foto, por isso a camada está escondida. Escolha a sua área e depois mostre a camada
}.{ "\u000A" }Clique para remover este sinal.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Adicionadas { $added ->
    [one] { $added } camada
    [many] { $added } camadas
   *[other] { $added } camadas
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } camada sem uma área correspondente está escondida
        [many] { $missing } camadas sem uma área correspondente estão escondidas
       *[other] { $missing } camadas sem uma área correspondente estão escondidas
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Verifique as máscaras marcadas com ⚠
}
develop-layer-templates-title = Modelos de camada
# { $name } is the raw template name.
develop-status-template-saved = Modelo “{ $name }” guardado
# { $name } is the raw new template name.
develop-status-template-renamed = Modelo mudado para “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Modelo “{ $name }” eliminado
develop-status-no-layers-to-save = Não há camadas para guardar
develop-error-template-save = Falha ao guardar o modelo: { $technical-details }
develop-error-templates-save = Falha ao guardar os modelos: { $technical-details }
develop-error-templates-import = Falha ao importar modelos de camada: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Importados { $count ->
    [one] { $count } modelo
    [many] { $count } modelos
   *[other] { $count } modelos
} de { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflitos com nome mudado; nomes finais: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Verifique as máscaras marcadas ⚠ depois de as aplicar
}
develop-status-template-gone = Um modelo já não está guardado
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Exportados { $count ->
    [one] { $count } modelo
    [many] { $count } modelos
   *[other] { $count } modelos
} para { $path }
develop-error-templates-export = Falha ao exportar modelos de camada: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = A adicionar “{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = A adicionar “{ $name }” a { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}…
develop-error-add-layers = Falha ao adicionar as camadas: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Camadas adicionadas a { $changed ->
    [one] { $changed } foto
    [many] { $changed } fotos
   *[other] { $changed } fotos
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Verifique as máscaras de { $check ->
        [one] { $check } foto
        [many] { $check } fotos
       *[other] { $check } fotos
    } na Revelação, marcadas com ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Modelos de camada
develop-save-template-title = Guardar camadas como modelo
develop-template-name-hint = Nome, como Retrato
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Só as selecionadas ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = A pilha inteira ({ $count })
develop-template-masks-note = As máscaras também são guardadas. Assuntos, pessoas e o céu são procurados novamente em cada foto.
develop-template-replace-warning = Isto substitui o modelo com o mesmo nome

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Corrigir a objetiva
develop-lens-correct-hint = Desligue para comparar. As definições são mantidas.
develop-lens-profile-title = Perfil
develop-lens-manual-title = Manual
develop-lens-reset = Repor
develop-lens-fringes-title = Franjas em bordos claros
develop-lens-zoom-hint = Ampliar para 100% para o avaliar.
develop-lens-applies-hint = Aplica-se à foto inteira, antes de todas as camadas.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distorção
develop-lens-corners = Cantos
develop-lens-red-cyan = Vermelho / Ciano
develop-lens-blue-yellow = Azul / Amarelo
develop-lens-purple = Roxo
develop-lens-green = Verde
develop-lens-use-profile = Usar perfil de objetiva
develop-lens-use-profile-hint = De Lensfun, de um perfil XML importado ou da própria foto
develop-lens-choose = Escolher objetiva…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importar perfis de objetiva Lensfun XML ou XML.GZ
develop-lens-source-database = Base de dados
develop-lens-source-database-hint = De Lensfun ou de um perfil que importou
develop-lens-source-embedded = Da foto
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Guardado na foto pela câmara
# { $name } is the raw detected lens name.
develop-lens-found = Encontrada: { $name }
develop-lens-photo-contains-profile = A foto contém um perfil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Não encontrada com certeza: { $lens }
   *[unknown] A foto não contém o nome da objetiva.
}
develop-lens-finished-photo-hint = Muitas câmaras já corrigem fotos terminadas. Verifique primeiro as linhas retas.
develop-lens-search-hint = Procurar, por exemplo: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importada)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Nenhuma objetiva encontrada
    [some] { $count } encontradas
   *[capped] { $shown } de { $count } mostradas
}
develop-lens-focal-length-hint = Distância focal
develop-lens-aperture-hint = Abertura. Necessária para corrigir cantos escuros
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] A foto não contém isto ou não numa forma conhecida
   *[database] Não medido para esta objetiva
}
develop-lens-remove-fringes = Remover franjas de cor
develop-error-lens-correction = Esta correção da objetiva não pode ser usada: { $technical-details }
develop-status-lens-profile-unusable = Este perfil de objetiva não pode ser usado para esta foto
develop-error-lens-profiles-import = Falha ao importar perfis de objetiva: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Perfis Lensfun XML
develop-status-lens-profile-already-imported = Este ficheiro de perfil de objetiva já está importado
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Importadas { $added ->
    [one] { $added } entrada de perfil de objetiva
    [many] { $added } entradas de perfil de objetiva
   *[other] { $added } entradas de perfil de objetiva
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; com nome mudado " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; com nome mudado " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; com nome mudado " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; com nome mudado " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, e mais { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Perfil de câmara
develop-look-profile-label-hint = Como a luz que a câmara mediu se torna cores
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ O perfil não é usado: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Usar para fotos novas de { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Cor
    [film] Filme
    [cinema] Cinema
    [black-white] P&B
   *[imported] Importado
}
develop-look-empty-hint = Importe tabelas de cor (.cube) para as usar aqui.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tabelas de cor (.cube) e perfis de câmara (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” não é usado: { $technical-details }
develop-look-amount = Quantidade
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Nenhum
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Looks
   *[some] Looks: { $name }
}
develop-look-remove-from-list = Remover da lista
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Remover “{ $name }” da lista. As fotos que o usam ficam como estão e pode importá-lo novamente
develop-error-look-previews = Falha ao mostrar os looks: { $technical-details }
develop-error-look-list-store = Falha ao guardar a lista de looks: { $technical-details }
develop-error-look-import = Falha ao importar o look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Look “{ $name }” importado
    [profile-camera] Perfil “{ $name }” importado para { $camera }
   *[profile] Perfil “{ $name }” importado
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looks e perfis de câmara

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
develop-layers-add-menu = + Camada
develop-layers-add-question = Que área deve alterar?
develop-layers-whole-photo = Foto inteira
develop-layers-add-menu-hint = Adicionar uma camada com todos os ajustes, para a foto inteira ou uma parte dela
develop-layers-action-group = Agrupar
develop-layers-action-duplicate = Duplicar
develop-layers-action-ungroup = Desagrupar
develop-layers-save-as-template = Guardar como modelo…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Agrupar as camadas selecionadas
develop-layers-duplicate-hint = Duplicar as camadas selecionadas
develop-layers-delete-hint = Eliminar as camadas selecionadas
develop-layers-select-first-hint = Selecione primeiro uma camada
develop-layers-nodes-toggle = Nós
develop-layers-nodes-toggle-hint = Mostrar as camadas e máscaras como nós ligados, para mover máscaras entre camadas
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Ajustar a foto inteira
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Mostrar ou esconder
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Mostrar as camadas deste grupo
   *[expanded] Esconder as camadas deste grupo
}
develop-layers-color-tag-hint = Mudar a cor
develop-layers-move-down-hint = Mover para baixo
develop-layers-move-up-hint = Mover para cima
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Duplo clique para mudar o nome, clique direito para mais.{ "\u000A" }{ $modifiers }+clique e Shift+clique selecionam várias camadas.
develop-layers-opacity = Opacidade
develop-layers-blend-mode = Modo de mistura
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grupo com { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
develop-layers-add-for = Adicionar uma camada para

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Área
develop-layers-add-area-hint = Adicionar uma área à máscara desta camada
develop-layers-show-mask = Mostrar máscara
develop-layers-show-mask-hint = Colorir a área mascarada de vermelho. Camadas sem quaisquer alterações mostram-na sempre
develop-layers-whole-photo-mask-note = A camada altera a foto inteira.
develop-layers-edit-mask-hint = Editar esta máscara
develop-layers-remove-hint = Remover
develop-layers-feather = Esbatimento
develop-layers-edge-smoothness = Suavidade do bordo
develop-layers-edge-smoothness-hint = Ignorar ruído e textura fina em intervalos de brilho e cor
develop-layers-density = Densidade
develop-layers-invert = Inverter
develop-layers-linear-gradient-note = Arraste os manipuladores na foto. O efeito completo começa no verde.
develop-layers-radial-gradient-note = Arraste os manipuladores na foto: verde move, vermelho redimensiona, azul roda.
develop-layers-brush-paint = Pintar
develop-layers-brush-paint-hint = Adicionar à máscara
develop-layers-brush-erase = Apagar
develop-layers-brush-erase-hint = Remover da máscara (ou mantenha Alt enquanto pinta)
develop-layers-brush-clear = Limpar
develop-layers-darkest = Mais escura
develop-layers-brightest = Mais clara
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Suavidade
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Escolher da foto
develop-layers-pick-luminance-hint = Clique na foto para selecionar o seu brilho aí
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Selecionada por cor. Se falta algo, desenhe outra caixa com a ferramenta Assunto ou pinte com o pincel.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Se falta algo ou há demasiado, adicione um pincel.
develop-layers-brush-size = Tamanho
develop-layers-brush-hardness = Dureza
develop-layers-brush-strength = Força
develop-layers-pen-pressure = Pressão da caneta
develop-layers-brush-note = Arraste na foto para pintar. [ e ] mudam o tamanho.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Clique para remover
develop-areas-pick-color-hint = Clique numa cor na foto. Shift+clique adiciona outra cor
develop-areas-tolerance = Tolerância
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG da câmara
    [before] Antes
    [guides] Desenhe linhas ao longo de bordos que devia(m) ser verticais ou horizontais
    [repair] Clique numa mancha ou olho vermelho, ou pinte sobre ele
    [brush-dodge] Pinte para tornar mais claro. Alt retira
    [brush-burn] Pinte para tornar mais escuro. Alt retira
    [brush] Pinte. Alt apaga
    [linear] Arraste do efeito completo até onde termina
    [radial] Arraste do centro para o bordo
    [luminance] Clique no brilho para selecionar
    [range-color] Clique na cor para selecionar. Shift+clique adiciona outra cor
    [hue] Clique numa cor ou escolha-a na roda de cores
    [subject] Arraste uma caixa à volta de todo o assunto
    [mixer-color] Clique na cor para alterar
    [grey] Clique em algo que devia ser cinzento
   *[color-chart] Mova os cantos para os das 24 amostras de cor
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Pessoa inteira
    [head] Cabeça
    [hair] Cabelo
    [clothes] Roupa
    [face-skin] Pele do rosto
    [body-skin] Pele do corpo
    [eyes] Olhos
    [irises] Íris
    [eyebrows] Sobrancelhas
    [lips] Lábios
   *[teeth] Dentes
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Com roupa e o que seguram
    [head] Cabelo, rosto, chapéus e óculos, sem o pescoço
    [hair] Também barbas, se forem longas
    [clothes] Tudo o que vestem
    [face-skin] Sem olhos, sobrancelhas e boca, por exemplo para a suavizar
    [body-skin] Pescoço, braços, mãos e pernas
    [eyes] Tudo entre as pálpebras de ambos os olhos
    [irises] A parte colorida de ambos os olhos, com as pupilas
    [eyebrows] Ambas as sobrancelhas
    [lips] Sem o interior da boca
   *[teeth] O interior de uma boca aberta
}
# Also the "People" menu button of the layers panel.
develop-people-name = Pessoas
develop-people-retouch-label = Retoque
develop-people-remove-blemishes = Remover imperfeições
develop-people-remove-blemishes-hint = Reparar borbulhas e pequenas manchas nos rostos. Depois pode alterar cada reparação
develop-people-remove-red-eyes = Remover olhos vermelhos
develop-people-remove-red-eyes-hint = Tornar escuras as pupilas que estão vermelhas de um flash
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Suavizar pele
    [brighten-eyes] Clarear olhos
   *[whiten-teeth] Branquear dentes
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Adicionar uma camada que torna a pele mais uniforme e mantém os seus poros. Altere-a no separador Detalhe
    [brighten-eyes] Adicionar uma camada que torna todos os olhos mais claros e nítidos
   *[whiten-teeth] Adicionar uma camada que torna os dentes mais claros e menos amarelos
}
develop-people-choose = Escolher pessoas…
develop-people-choose-hint = Encontrar novamente as pessoas nesta foto, para selecionar só algumas delas
develop-people-everyone = Todas
develop-people-everyone-hint = Selecionar estas partes de todas as pessoas
develop-people-person-hint = Selecionar só esta pessoa. Clique noutras para as adicionar
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Pessoa { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Nós
develop-nodes-photo = Foto
develop-nodes-look = Look
develop-nodes-result = Resultado
develop-nodes-mask = Máscara
develop-nodes-drag-layer-hint = Arraste-a para outra camada para mudar a ordem
develop-nodes-drag-mask-hint = Arraste-a para outra camada para a usar aí. Se essa tiver uma máscara, são trocadas
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
develop-nodes-mask-empty = Vazia
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Multiplicar
    [screen] Ecrã
    [overlay] Sobrepor
    [soft-light] LuzSuave
    [hard-light] LuzForte
    [color] Cor
    [luminosity] Luminosidade
    [hue] Matiz
    [saturation] Saturação
    [difference] Diferença
    [lighter-color] CorMaisClara
   *[darker-color] CorMaisEscura
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Adicionar
    [subtract] Subtrair
   *[intersect] Intersetar
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Gradiente linear
    [radial-gradient] Gradiente radial
    [brightness-range] Intervalo de brilho
    [color-range] Intervalo de cor
    [color-wheel] Roda de cores
    [brush] Pincel
    [subject] Assunto
    [people] { $parts }
    [sky] Céu
    [ai-subject] Assunto IA
   *[ai-sky] Céu IA
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Eliminadas { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Duplicadas { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Agrupadas { $count ->
    [one] { $count } camada
    [many] { $count } camadas
   *[other] { $count } camadas
}
develop-status-group-dissolved = Grupo dissolvido
# { $name } is the raw name of the added layer.
develop-status-layer-added = Camada adicionada: { $name }
develop-status-looking-for-subject = A procurar o assunto…
develop-status-subject-selected = Assunto selecionado. Melhore-o com mais caixas ou o pincel
develop-status-looking-for-sky = A procurar o céu…
develop-status-sky-selected = Céu selecionado. Melhore-o com o pincel
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = A procurar pessoas…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Nenhum rosto encontrado
    [one] Um rosto encontrado
   *[many] { $count } rostos encontrados
}
develop-status-no-face-found = Nenhum rosto foi encontrado. Verifique se as coisas certas estão selecionadas
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Selecionadas: { $name }. Escolha mais partes à direita
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Máscaras de ambas as camadas trocadas
   *[moved] Máscara movida para a outra camada
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Falha ao eliminar camadas: { $technical-details }
develop-error-layers-duplicate = Falha ao duplicar camadas: { $technical-details }
develop-error-layers-toggle = Falha ao alternar camadas: { $technical-details }
develop-error-layers-group = Falha ao agrupar camadas: { $technical-details }
develop-error-layers-ungroup = Falha ao desagrupar: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Falha ao alternar camada: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Falha ao mover camada: { $technical-details }
develop-error-layer-color-tag = Falha ao definir etiqueta de cor: { $technical-details }
develop-error-layer-thumbnail = Falha ao renderizar miniatura da camada: { $technical-details }
develop-error-layer-rename = Falha ao mudar o nome da camada: { $technical-details }
develop-error-layer-opacity = Falha ao definir opacidade: { $technical-details }
develop-error-layer-blend-mode = Falha ao definir modo de mistura: { $technical-details }
develop-error-layer-adjustments = Falha ao alterar ajustes: { $technical-details }
develop-error-mask-combine = Falha ao definir modo de combinação: { $technical-details }
develop-error-mask-remove = Falha ao remover máscara: { $technical-details }
develop-error-mask-feather = Falha ao definir esbatimento: { $technical-details }
develop-error-mask-edge-smoothness = Falha ao definir suavidade do bordo: { $technical-details }
develop-error-mask-density = Falha ao definir densidade: { $technical-details }
develop-error-mask-invert = Falha ao inverter máscara: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Falha ao alterar máscara: { $technical-details }
develop-error-mask-clear-strokes = Falha ao limpar traços: { $technical-details }
develop-error-mask-add = Falha ao adicionar máscara: { $technical-details }
develop-error-layer-add = Falha ao adicionar camada: { $technical-details }
develop-error-range-color-pick = Falha ao escolher uma cor de intervalo: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nada selecionado: { $technical-details }
develop-error-nothing-changed = Nada alterado: { $technical-details }
develop-error-mask-move = Falha ao mover a máscara: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Proporção
develop-crop-ratio-free = Livre
develop-crop-ratio-original = Original
develop-crop-swap = Trocar
develop-crop-swap-hint = Trocar largura e altura
develop-crop-straighten = Endireitar
develop-crop-perspective-vertical = Vertical
develop-crop-perspective-horizontal = Horizontal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Esquerda
develop-crop-turn-left-hint = Rodar 90° no sentido anti-horário
develop-crop-turn-right = ⟳ Direita
develop-crop-turn-right-hint = Rodar 90° no sentido horário
develop-crop-flip = Espelhar
develop-crop-flip-hint = Trocar esquerda e direita
develop-crop-reset = Repor
develop-crop-reset-hint = Mostrar a foto inteira como foi tirada
# Shared by the crop and the repair tool.
develop-done = Feito
develop-crop-done-hint = Fechar a ferramenta de corte (Enter)
develop-crop-straighten-by-lines = Endireitar por linhas
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Nível
    [vertical] Vertical
   *[full] Completa
}
develop-crop-upright-hint = { $upright ->
    [level] Só rodar a foto, por linhas que são encontradas nela
    [vertical] Tornar paredes e outras linhas verticais paralelas, por linhas que são encontradas nela
   *[full] Tornar linhas verticais e horizontais paralelas, por linhas que são encontradas nela
}
develop-crop-draw-lines = Desenhar linhas
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Desenhe ao longo de bordos que devia(m) ser verticais ou horizontais. Uma linha roda a foto. Duas do mesmo tipo também corrigem a perspetiva
develop-crop-remove-lines = Remover linhas
develop-crop-remove-lines-hint = A foto fica como está
develop-status-crop-line-too-strong = Esta linha precisaria de uma correção demasiado forte
develop-status-looking-for-lines = A procurar linhas…
develop-status-photo-straightened = Foto endireitada

# The repair tool.
develop-error-repairs-place = Falha ao colocar reparações: { $technical-details }
develop-error-repair-move = Falha ao mover reparação: { $technical-details }
develop-error-repair-source-move = Falha ao mover fonte: { $technical-details }
develop-error-nothing-repaired = Nada reparado: { $technical-details }
develop-error-repair-delete = Falha ao eliminar reparação: { $technical-details }
develop-status-repair-deleted = Reparação eliminada
develop-error-repair-change = Falha ao alterar reparação: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Reparação { $number } de { $count }
develop-repair-new = Novas reparações
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Curar
    [clone] Clonar
   *[red-eye] Olho vermelho
}
develop-repair-kind-hint = { $kind ->
    [heal] Usar a estrutura de outra parte, com a cor e o brilho à volta da mancha
    [clone] Copiar outra parte como está
   *[red-eye] Tornar escura uma pupila vermelha. Tudo o resto no círculo fica
}
develop-repair-size = Tamanho
develop-repair-softness = Suavidade
develop-repair-other-source = Outra fonte
develop-repair-other-source-hint = Usar outra parte da foto. Também pode arrastar o círculo branco
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Eliminar esta reparação
develop-repair-delete-all = Eliminar tudo
develop-error-repairs-delete = Falha ao eliminar reparações: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Eliminadas { $count } reparações
develop-repair-note = As reparações alteram a foto abaixo de todas as camadas e ajustes.

# The repair search.
develop-repair-search-dust = Pó
develop-repair-search-sensitivity = Sensibilidade
develop-repair-search-dust-hint = Reparar pequenas manchas escuras em áreas suaves, por exemplo no céu
develop-repair-search-find-dust = Encontrar pó
develop-repair-search-skin = Pele
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Reparar borbulhas e pequenas manchas nos rostos. Sinais escuros ficam. Clique num círculo para alterar ou eliminar uma reparação
develop-repair-search-find-blemishes = Encontrar imperfeições
develop-repair-search-eyes = Olhos
develop-repair-search-red-eyes-hint = Tornar escuras as pupilas que estão vermelhas de um flash. Para corrigir uma à mão, escolha Olho vermelho acima e clique nela
develop-repair-search-find-red-eyes = Encontrar olhos vermelhos
develop-repair-search-all = Todas as reparações
develop-repair-search-copy = Copiar
develop-repair-search-copy-hint = Para outras fotos com o mesmo pó. Para colar em várias fotos, selecione-as na Biblioteca e clique com o botão direito numa delas
develop-repair-search-paste = Colar
develop-repair-search-paste-hint = Reparar os mesmos lugares do sensor da câmara nesta foto
develop-status-looking-for-dust = A procurar pó…
develop-status-looking-for-blemishes = A procurar imperfeições…
develop-status-looking-for-red-eyes = A procurar olhos vermelhos…
develop-status-pasting-repairs = A colar reparações…
develop-status-no-repairs-to-copy = Nada para copiar. Os olhos vermelhos estão noutro lugar noutras fotos
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Copiada { $count } reparação
    [many] Copiadas { $count } reparações
   *[other] Copiadas { $count } reparações
}
develop-error-repairs-find = Falha ao encontrar reparações: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Nenhum olho vermelho encontrado
develop-status-no-red-eyes-found-with-outside = Nenhum olho vermelho encontrado. { $outside } não coube(ram) nesta foto
develop-status-nothing-new-to-repair = Nada de novo para reparar
develop-status-nothing-new-to-repair-with-outside = Nada de novo para reparar. { $outside } não coube(ram) nesta foto
develop-status-repairs-added = { $count ->
    [one] Adicionada { $count } reparação
    [many] Adicionadas { $count } reparações
   *[other] Adicionadas { $count } reparações
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Adicionada { $count } reparação. { $outside } não coube(ram) nesta foto
    [many] Adicionadas { $count } reparações. { $outside } não coube(ram) nesta foto
   *[other] Adicionadas { $count } reparações. { $outside } não coube(ram) nesta foto
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] A reparar { $count } foto…
    [many] A reparar { $count } fotos…
   *[other] A reparar { $count } fotos…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Falha ao colar reparações: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Reparada { $changed } foto
    [many] Reparadas { $changed } fotos
   *[other] Reparadas { $changed } fotos
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Reparada { $changed } foto
    [many] Reparadas { $changed } fotos
   *[other] Reparadas { $changed } fotos
}. { $outside ->
    [one] { $outside } reparação
    [many] { $outside } reparações
   *[other] { $outside } reparações
} não coube(ram)
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Reparada { $changed } foto
    [many] Reparadas { $changed } fotos
   *[other] Reparadas { $changed } fotos
}. { $failed ->
    [one] { $failed } foto
    [many] { $failed } fotos
   *[other] { $failed } fotos
} falharam
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Reparada { $changed } foto
    [many] Reparadas { $changed } fotos
   *[other] Reparadas { $changed } fotos
}. { $outside ->
    [one] { $outside } reparação
    [many] { $outside } reparações
   *[other] { $outside } reparações
} não coube(ram). { $failed ->
    [one] { $failed } foto
    [many] { $failed } fotos
   *[other] { $failed } fotos
} falharam

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Ajustar { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Ampliar (roda do rato)
develop-canvas-fit-hint = Ajustar à janela (duplo clique na foto)
develop-canvas-zoom-out-hint = Reduzir (roda do rato)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Escolha uma na biblioteca

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  A abrir…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Antes
develop-focus-before-hint = Mostrar a foto sem edições
develop-focus-compare-hint = Não editada à esquerda, editada à direita
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Mostrar os painéis novamente
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Sair
develop-focus-exit-hint = { $hint } ou Esc

# The focus points.
develop-focus-points-name = Pontos de foco
develop-focus-points-hint = Mostrar onde a câmara focou
develop-focus-points-unavailable = A câmara não guardou pontos de foco nesta foto

# The camera JPEG.
develop-camera-jpeg-name = JPEG da câmara
develop-camera-jpeg-hint = Mostrar o JPEG que a câmara fez, sem as suas edições
develop-camera-jpeg-opening = A abrir o JPEG…
develop-error-camera-jpeg-cannot-show = O JPEG não pode ser mostrado: { $technical-details }
develop-error-camera-jpeg-show = Falha ao mostrar o JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Arraste para ver outra parte ou clique na foto
develop-error-loupe-update = Falha ao atualizar a vista de 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = A biblioteca não mostra fotos
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } de { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, cópia { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, cortada
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursor
    [repair] Reparação
    [gray] Cinzento
    [brush] Pincel
    [linear] Linear
    [radial] Radial
    [brightness] Brilho
    [color] Cor
    [wheel] Roda
    [subject] Assunto
    [dodge] Clarear
    [sky] Céu
   *[filmstrip] Tira de filme
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Selecionar camadas e arrastar manipuladores de máscara
develop-tool-repair-help = Remover pó, imperfeições e linhas finas
develop-tool-grey-help = Clique em algo que devia ser cinzento neutro para definir o balanço de brancos
develop-tool-dodge-help = Clarear e escurecer: pinte partes da foto mais claras ou mais escuras, pouco a pouco
develop-tool-compare-hint = Vista dividida: não editada à esquerda, editada à direita. Arraste o divisor
develop-tool-filmstrip-hint = Mostrar as fotos da biblioteca abaixo
develop-tool-export-hint = Adicionar a foto aberta à fila de exportação
develop-tool-export-name = Exportar
develop-tool-mask-name = Máscara
develop-tool-people-select-label = Selecionar
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Pintar a área que uma camada altera ({ $shortcut }).
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-brush-help-no-shortcut = Pintar a área que uma camada altera.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-linear-help = Arrastar na foto para um gradiente de um lado para o outro.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-radial-help = Arrastar na foto para um gradiente redondo.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-brightness-help = Clicar na foto para selecionar tudo com esse brilho.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-color-help = Clicar na foto para selecionar tudo com essa cor.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-wheel-help = Selecionar um intervalo de cores numa roda de cores.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-subject-help = Desenhar uma caixa à volta de algo para o selecionar.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-sky-help = Selecionar o céu, sem os seus reflexos.
    Adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-people-help = Retocar pessoas ou selecionar o seu cabelo, pele, olhos ou outras partes.
    Selecionar adiciona à máscara da camada selecionada. Se o fundo estiver selecionado, cria uma camada ({ $command }+Z remove-a).
develop-tool-mask-help = Colorir a máscara da camada selecionada de vermelho ({ $shortcut }).
    Camadas sem quaisquer alterações mostram-na sempre.
develop-tool-mask-help-no-shortcut = Colorir a máscara da camada selecionada de vermelho.
    Camadas sem quaisquer alterações mostram-na sempre.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Selecione fotos na Biblioteca ou abra uma na Revelação para imprimir.
print-photos-not-loaded = Não foi possível carregar as fotos selecionadas.
print-photos-to-print = Fotos a imprimir:
print-photo-number = Foto { $number }
print-save-as-pdf = Guardar como PDF…
print-print = Imprimir
print-presets-title = Predefinições
print-my-presets = As minhas predefinições
print-save-as-preset = Guardar como predefinição…
print-save-as-preset-hint = Guardar as definições atuais para as usar novamente
# { $name } is the raw preset name.
status-print-preset-deleted = Predefinição de impressão "{ $name }" eliminada
error-print-presets-save = Falha ao guardar predefinições: { $technical-details }
status-print-preset-saved = Predefinição de impressão "{ $name }" guardada
print-preset-new-name = Novo nome de "{ $name }"
print-preset-name-label = Nome da predefinição
print-preset-name-taken = Outra predefinição tem este nome
status-print-preset-renamed = Predefinição de impressão mudada para "{ $name }"
print-printer = Impressora
print-no-printers = Nenhuma impressora encontrada. Guarde como PDF.
print-choose-printer = Escolher uma impressora
print-printer-default = { $name } (predefinição)
print-copies = Cópias:
print-layout = Disposição
print-template = Modelo
print-layout-template = { $template ->
    [single-image] Imagem Única
    [contact-sheet] Folha de Contactos
   *[picture-package] Pacote de Imagens
}
print-rotate-to-fit = Rodar para ajustar
print-alignment = Alinhamento
print-alignment-value = { $alignment ->
   *[center] Centro
    [top-left] Canto superior esquerdo
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Linhas: " }
print-columns-prefix = { "Colunas: " }
print-spacing-prefix = { "Espaçamento: " }
print-cells = Células:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Adicionar célula
print-page = Página
print-paper = Papel
print-paper-custom = Personalizado
print-orientation = Orientação
print-orientation-value = { $orientation ->
   *[portrait] Retrato
    [landscape] Paisagem
}
print-margins = Margens (mm):
print-margin-side = { $side ->
    [top] { "C " }
    [right] { "D " }
    [bottom] { "B " }
   *[left] { "E " }
}
print-output = Saída
print-dpi-prefix = { "DPI: " }
print-sharpening = Nitidez
print-sharpening-value = { $preset ->
    [none] Nenhuma
    [print-glossy] Impressão brilhante
    [print-matte] Impressão mate
   *[screen] Ecrã
}
print-sharpening-amount = Quantidade
print-nothing-to-preview = Nada para pré-visualizar.
print-page-of = Página { $current } de { $total }
print-guides = Guias
print-choose-printer-first = Escolha primeiro uma impressora.
print-printer-gone = A impressora desapareceu. Escolha outra.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Atualizar com as definições atuais
print-preset-rename-menu = Mudar o nome…
print-preset-changed-hint = As definições mudaram desde então. Clique para usar a predefinição novamente.
print-preset-apply-hint = Clique para aplicar esta predefinição

export-format-dng = DNG (cópia do original)
export-format-unknown = Desconhecido
export-overwrite-policy = { $policy ->
   *[ask] Perguntar
    [rename] Mudar o nome
    [skip] Ignorar
    [overwrite] Substituir
}
export-status-wait-finished = Aguarde até a exportação atual terminar ou pare-a
export-status-dropped = { $count ->
    [one] { $count } foto de antes, sem ficheiro ainda: já não está na fila
    [many] { $count } fotos de antes, sem ficheiro ainda: já não estão na fila
   *[other] { $count } fotos de antes, sem ficheiro ainda: já não estão na fila
}
export-status-preset-missing = A predefinição de exportação "{ $name }" do projeto já não existe
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , cópia { $copy }
} adicionada à fila de exportação: { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}{ $project-kind ->
    [same] { "" }
    [folder] . O projeto da primeira foto decide a pasta e a marca de água
   *[different] . O projeto da primeira foto decide a marca de água
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , cópia { $copy }
} já está na fila de exportação
export-status-left-over = { $count ->
    [one] { $count } foto restante da última exportação. Limpe a fila para exportar outras
    [many] { $count } fotos restantes da última exportação. Limpe a fila para exportar outras
   *[other] { $count } fotos restantes da última exportação. Limpe a fila para exportar outras
}
export-queue-header = { $count ->
    [one] { $count } foto na fila
    [many] { $count } fotos na fila
   *[other] { $count } fotos na fila
}
export-queue-clear = Limpar
export-queue-empty = Não há fotos na fila. Escolha Exportar na Revelação ou na Biblioteca.
export-queue-remove-hint = Remover da fila. A foto fica na biblioteca
export-queue-photo-label-copy = { $filename }, cópia { $number }
export-action-publish = Publicar…
export-action-export-and-publish = Exportar e publicar…
export-action-publish-hint = Pergunta primeiro pela galeria e o que os visitantes podem fazer
export-action-not-ready-hint = Coloque fotos na fila e escolha primeiro onde as guardar
export-action-export = Exportar
export-action-export-hint = Exportar as fotos na fila
export-camera-jpeg = JPEG da câmara de pares RAW+JPEG
export-camera-jpeg-publish-hint = Publica o JPEG que a câmara fez, sem as suas edições
export-camera-jpeg-hint = Exporta o JPEG que a câmara fez, sem as suas edições, mas com todas as definições abaixo. Outras fotos são exportadas como usual.
export-camera-jpeg-disabled-hint = Cópias do original são sempre o ficheiro RAW
export-watermark = Marca de água
export-file = Ficheiro
export-format = Formato
export-quality = Qualidade
export-lossless = Sem perdas
export-lossless-hint = Mantém cada píxel como está. Os ficheiros são muito maiores
export-bit-depth = Profundidade de bits
export-bit-depth-value = { $depth ->
    [bits-8] 8 bits
   *[bits-16] 16 bits
}
export-hdr-color-space-hint = Espaço de cor: Rec. 2020, 10 bits
export-hdr-jpeg-hint = O ficheiro também contém a foto usual, por isso parece certa em todo o lado. Apps e ecrãs com HDR mostram os realces mais claros (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = O ficheiro só contém a foto mais clara (HDR10). Apps sem HDR podem mostrá-la demasiado escura ou demasiado clara. Ficheiros JPEG parecem certos em todo o lado.
export-hdr = HDR: realces mais claros do que o branco
export-hdr-disabled-hint = Escolha primeiro um espaço de cor em vez do seu próprio perfil
export-color-space = Espaço de cor
export-profile = Perfil…
export-profile-hint = Usar um ficheiro ICC para RGB ou CMYK, por exemplo o do seu laboratório de impressão.
export-intent = Intenção
export-intent-hint = O que acontece a cores que não podem ser impressas. Percetual comprime todas as cores para fazer lugar para elas e colorimétrica relativa só as corta. Perfis sem tabelas fazem sempre o último.
export-status-cmyk-profile = Este perfil é para CMYK. Funciona com ficheiros JPEG e TIFF
error-export-profile = O perfil não pode ser usado: { $technical-details }
export-size = Tamanho
export-resize = Redimensionar
export-enlarge-hint = Fotos mais pequenas do que o tamanho escolhido recebem novos detalhes de uma rede neste computador, até quatro vezes a largura. Demora segundos por foto com uma placa gráfica e minutos sem uma
export-enlarge-no-size = Escolha um tamanho para ampliar fotos
export-sharpen-for = Nitidez para
export-sharpen-preset = { $preset ->
    [off] Desligada
    [screen] Ecrã
    [print-glossy] Impressão brilhante
   *[print-matte] Impressão mate
}
export-amount = Quantidade
export-metadata = Metadados
export-metadata-copy-hint = Uma cópia do original mantém todos os seus metadados, incluindo campos personalizados e localização. As escolhas de metadados de exportação não são aplicadas.
error-export-metadata-fields = Falha ao listar campos de metadados personalizados: { $technical-details }
export-metadata-include = Incluir
export-metadata-choice = { $choice ->
   *[all] Todos
    [none] Nenhum
    [custom] Personalizado
}
export-metadata-camera = Câmara, exposição e data
export-metadata-location = Localização (GPS)
export-metadata-description = Título e legenda
export-metadata-comments = Comentários
export-metadata-copyright = Direitos de autor e criador
export-metadata-keywords = Palavras-chave
export-metadata-rating = Classificação e etiqueta de cor
export-metadata-edits = Edições do Lumenark
export-metadata-edits-hint = Outros poderiam ver como editou a foto
export-metadata-custom-fields = Campos de metadados personalizados
export-metadata-no-custom-fields = Ainda não há campos personalizados. Pode adicioná-los nas Definições, na página Metadados.
export-metadata-select-all = Selecionar tudo
export-metadata-select-none = Selecionar nada
export-watermark-copy-hint = Uma cópia do original não tem marca de água.
export-watermark-project-hint = O projeto destas fotos tem a sua própria marca de água, que é usada em vez desta.
export-save-to = Guardar em
export-destination = { $destination ->
    [folder] Uma pasta
    [library-folders] Pastas como na Biblioteca
   *[originals] Junto aos originais
}
export-destination-library-folders-hint = Cada foto vai para uma pasta como a sua virtual, dentro da pasta escolhida. Uma foto em várias pastas virtuais é exportada uma vez.
export-destination-originals-hint = Cada foto vai para a pasta do seu original. Ficheiros aí nunca são substituídos.
export-if-file-exists = Se o ficheiro existir
export-folder = Pasta
export-choose-folder = Escolher…
export-no-folder-chosen = Nenhuma pasta escolhida
export-only-for-project = Só para estas fotos, porque o seu projeto tem a sua própria pasta no disco.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Resolução completa
    [long-edge] Bordo longo { $pixels } px
    [width] Largura { $pixels } px
    [height] Altura { $pixels } px
   *[percent] { $percent }% do tamanho
}
export-own-size-long-edge = Bordo longo…
export-own-size-width = Largura…
export-own-size-height = Altura…
export-own-size-percent = Percentagem…
export-resize-drag-hint-enlarged = Clique para introducir um número ou arraste. Fotos mais pequenas são ampliadas com IA
export-resize-drag-hint-not-enlarged = Clique para introduzir um número ou arraste. Fotos mais pequenas não são ampliadas

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = A aguardar
export-state-not-exported = Não exportada
export-state-stopped-hint = A exportação foi parada
export-state-exporting = A exportar…
export-state-exported = Exportada
export-state-skipped-hint = O ficheiro existe: { $path }
export-state-skipped = Ignorada
export-state-failed = Falhou
export-status-exported-file = Exportada: { $path }
export-status-skipped-file = Não exportada, ficheiro existe: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Exportação parada
   *[finished] Exportação terminada
}: { $written } exportadas{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } ignoradas
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } falharam
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } não exportadas
}
export-progress-photos = { $done } de { $total }
export-progress-enlarging = { $done } de { $total }, a ampliar { $percent }%
error-export-failed = A exportação falhou: { $technical-details }
error-export-folder-missing = A exportação falhou: a pasta { $path } não foi encontrada. Ligue o seu disco ou escolha outra
export-status-exporting = { $count ->
    [one] A exportar { $count } foto…
    [many] A exportar { $count } fotos…
   *[other] A exportar { $count } fotos…
}
export-stopping = A parar…
export-stop = Parar exportação
export-show = Mostrar
export-continue = Continuar exportação
export-continue-hint = Exportar o resto com as mesmas definições e nomes
export-left-to-export = { $count ->
    [one] { $count } foto por exportar
    [many] { $count } fotos por exportar
   *[other] { $count } fotos por exportar
}
error-export-queue-save = Falha ao manter a fila de exportação: { $technical-details }
export-stopping-after-current = A parar depois da foto atual…
export-cancel-hint = Parar depois da foto atual ou enquanto é ampliada. Ficheiros já exportados ficam
export-retry-failed = Tentar novamente { $count } que falharam
export-retry-remaining = Exportar as { $count } restantes
export-retry-hint = Deixa de fora as fotos que estão terminadas. Usa as definições acima

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG de pares RAW+JPEG
export-preset-summary-enlarges = Fotos mais pequenas são ampliadas com IA
export-preset-summary-watermark = Marca de água: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Guardar em: Uma pasta
    [library-folders] Guardar em: Pastas como na Biblioteca
   *[originals] Guardar em: Junto aos originais
}
export-preset-summary-folder = Pasta: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Original
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Imprimir
    [print-jpeg] Imprimir (JPEG)
    [email] Email
   *[dng-archive] DNG (Arquivo)
}
export-builtin-preset-description = { $preset ->
    [original] Resolução completa, compressão mínima
    [instagram] JPEG de 1080px, otimizado para redes sociais
    [web] JPEG de 2048px para galerias web
    [web-webp] WebP de 2048px para navegadores modernos
    [print] TIFF de 16 bits em resolução completa em Adobe RGB
    [print-jpeg] JPEG q95 em resolução completa em Adobe RGB
    [email] JPEG de 1024px para partilhar
   *[dng-archive] Copiar o ficheiro RAW original como DNG
}
export-presets-title = Predefinições
export-my-presets = As minhas predefinições
export-no-presets = Ainda nenhuma. Escolha as definições à direita e guarde-as.
export-save-as-preset = Guardar como predefinição…
export-save-as-preset-hint = Guardar as definições à direita para as usar novamente
status-export-preset-deleted = Predefinição de exportação "{ $name }" eliminada
error-export-presets-save = Falha ao guardar predefinições: { $technical-details }
status-export-preset-saved = Predefinição de exportação "{ $name }" guardada
export-preset-new-name = Novo nome de "{ $name }"
export-preset-name-label = Nome da predefinição
export-preset-destination-hover = { $destination ->
    [folder] Uma pasta
    [library-folders] Pastas como na Biblioteca
   *[originals] Junto aos originais
}: { $folder }
export-preset-include-destination = Incluir onde guardar
export-preset-name-taken = Outra predefinição tem este nome
status-export-preset-renamed = Predefinição de exportação mudada para "{ $name }"
error-export-preset-rename = Falha ao mudar o nome da predefinição: { $technical-details }
export-preset-update = Atualizar com as definições atuais
export-preset-rename-menu = Mudar o nome…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = As definições mudaram desde então. Clique para usar a predefinição novamente.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Em 7 dias
    [month] Em 30 dias
    [three-months] Em 90 dias
    [year] Num ano
   *[date] Numa data
}
gallery-visitors-may = Os visitantes podem
gallery-rights = { $rights ->
   *[view] Ver
    [comment] Comentar
    [comment-and-rate] Comentar e classificar
}
gallery-rights-view-hint = Ver as fotos. Ninguém as pode editar.
gallery-rights-comment-hint = Ver as fotos e escrever comentários. Ninguém as pode editar.
gallery-rights-comment-and-rate-hint = Ver as fotos, escrever comentários e dar estrelas e marcas de cor. Ninguém as pode editar.
gallery-bring-back = Trazer de volta para o Lumenark
gallery-bring-back-comments = Comentários
gallery-bring-back-comments-disabled = Os visitantes não podem comentar
gallery-bring-back-ratings = Estrelas e cores
gallery-bring-back-ratings-disabled = Os visitantes não podem classificar
gallery-link-ends = A ligação termina
# The order of year, month, and day must stay.
gallery-date-hint = AAAA-MM-DD
gallery-date-invalid = Introduza um dia no futuro, como 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publicar { $count } foto
    [many] Publicar { $count } fotos
   *[other] Publicar { $count } fotos
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Nenhuma. Os visitantes podem descarregar as imagens sem uma
gallery-publish = Publicar
gallery-publish-disabled-hint = Introduza primeiro um nome e o fim da ligação
gallery-section = Galeria
gallery-new-gallery = Nova galeria
gallery-name = Nome
gallery-name-hint = Os visitantes vêem-no
gallery-send-with = Enviar com as fotos
gallery-send-with-hint = Tudo o resto fica neste computador. Isto não pode ser mudado depois.
gallery-metadata-title = Título
gallery-metadata-caption = Legenda
gallery-metadata-capture-time = Hora de captura
gallery-metadata-camera = Câmara e exposição
gallery-metadata-copyright = Criador e direitos de autor
gallery-metadata-copyright-hint = Dentro das imagens. A galeria não o mostra
gallery-metadata-location = Localização
gallery-metadata-location-hint = Os visitantes podem ver onde as fotos foram tiradas
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Os visitantes podem: { $rights ->
    [view] Ver
    [comment] Comentar
   *[comment-and-rate] Comentar e classificar
}. A ligação termina em { $end }.
gallery-existing-location-shown = Esta galeria mostra a localização das suas fotos.
gallery-existing-location-not-shown = Esta galeria não mostra a localização das suas fotos.
gallery-existing-photos-hint = Fotos que já estão nesta galeria recebem a sua nova imagem e mantêm os comentários. Títulos e outros metadados ficam como foram publicados.
gallery-estimate-now = Pode continuar a trabalhar enquanto as fotos são enviadas.
gallery-estimate-minutes = { $minutes ->
    [one] Demora cerca de um minuto se o Hub tiver o limite usual de pedidos. Pode continuar a trabalhar e fechar o Lumenark. Continua no próximo início.
    [many] Demora cerca de { $minutes } minutos se o Hub tiver o limite usual de pedidos. Pode continuar a trabalhar e fechar o Lumenark. Continua no próximo início.
   *[other] Demora cerca de { $minutes } minutos se o Hub tiver o limite usual de pedidos. Pode continuar a trabalhar e fechar o Lumenark. Continua no próximo início.
}
gallery-export-to = Exportar para
gallery-export-to-choice = { $choice ->
   *[files] Ficheiros
    [gallery] Galeria
    [both] Ambos
}
gallery-show-galleries = Mostrar galerias
gallery-pictures = Imagens da galeria
gallery-colors-hint = As cores são sRGB. Os originais nunca são enviados para uma galeria.
gallery-status-watermark-location = A marca de água está no módulo Exportar à direita
error-gallery-edits-save = As fotos não foram publicadas, porque as edições não podem ser guardadas: { $technical-details }
gallery-status-connect-hub = Ligue-se primeiro a um Lumenark Hub
error-gallery-publish = As fotos não foram publicadas: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} adicionadas à galeria “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] A publicar, { $count } foto restante
    [many] A publicar, { $count } fotos restantes
   *[other] A publicar, { $count } fotos restantes
}
gallery-state-not-finished = Não terminada
gallery-state-ended = A ligação foi terminada
gallery-state-link-ended-on = A ligação terminou em { $end }
gallery-state-link-works-until = A ligação funciona até { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } foto
    [many] { $photos } fotos
   *[other] { $photos } fotos
} · Os visitantes podem: { $rights ->
    [view] Ver
    [comment] Comentar
   *[comment-and-rate] Comentar e classificar
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Um comentário ou classificação
        [many] { $feedback } comentários e classificações
       *[other] { $feedback } comentários e classificações
    }
}
gallery-copy-link = Copiar ligação
gallery-open = Abrir
gallery-stop-publishing = Parar publicação
gallery-continue = Continuar
gallery-change-terms = Alterar…
gallery-change-terms-hint = O que os visitantes podem fazer e quando a ligação termina
gallery-change-terms-disabled-hint = Possível quando a ligação existir
gallery-end-link = Terminar ligação…
gallery-give-up = Desistir…
gallery-hide-photos = Esconder fotos
gallery-photos = Fotos
gallery-retry-failed = Tentar novamente { $count } que falharam
gallery-retry-hint = Usa as edições atuais
gallery-take-out = Retirar…
gallery-take-out-disabled-hint = Pare primeiro a publicação
gallery-status-ended = A galeria foi terminada. Os visitantes já não a podem abrir
error-gallery-store-change = Falha ao guardar uma alteração de uma galeria: { $technical-details }
gallery-window-title = Galerias
gallery-no-galleries = Ainda não há galerias.
gallery-no-galleries-hint = Escolha “Galeria” no módulo Exportar para publicar fotos.
gallery-on-server = Em { $server }
gallery-other-computers = De outros computadores
gallery-other-computers-hint = Os seus nomes, ligações e fotos só são conhecidos aí.
gallery-share-dates = Criada em { $created }, termina em { $ends }
gallery-question-end-title = Terminar “{ $name }”?
gallery-question-end-body = Os visitantes já não podem abrir a galeria. Isto não pode ser anulado, mas pode publicar as fotos novamente com uma nova ligação.
gallery-question-end-accept = Terminar
gallery-question-end-share-title = Terminar esta ligação?
gallery-question-end-share-body = Os visitantes já não podem abrir a galeria. Isto não pode ser anulado.
gallery-question-end-share-accept = Terminar ligação
gallery-question-take-out-title = Retirar esta foto da galeria?
gallery-question-take-out-body = Os visitantes já não a veem. A foto fica na sua biblioteca.
gallery-question-take-out-accept = Retirar
gallery-change-title = Alterar a galeria

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” está publicada
publishing-notice-not-finished = “{ $name }” não está terminada
error-galleries-read = Falha ao ler as galerias: { $technical-details }
error-gallery-read = Falha ao ler uma galeria: { $technical-details }
error-publishing-failed = A publicação falhou: { $technical-details }
error-publishing-stop = Falha ao parar a publicação: { $technical-details }
error-publishing-pause-backup = Falha ao pausar as galerias da cópia de segurança: { $technical-details }
publishing-stop-hint = Pode continuar mais tarde, em “Galerias” no menu
publishing-progress = { $done } de { $total }
publishing-continues-in = Continua em { $seconds } s
publishing-publishing = A publicar
publishing-hide-message = Esconder esta mensagem

# Shared shell controls and Settings child pages in this increment.
action-reset = Repor
action-export = Exportar…
action-import = Importar…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Anular as alterações em { $name }
settings-name-label = Nome

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = Guardar como…
theme-save-as-hint = Guardar o aspeto atual com um nome
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Voltar a “{ $name }”
theme-update = Atualizar
# { $name } is the raw built-in or user theme name.
theme-update-hint = Guardar o aspeto atual em “{ $name }”
theme-rename = Mudar o nome…
theme-delete-hint = O aspeto atual fica
theme-export-hint = Guardar o aspeto atual como um ficheiro para outro computador
theme-import-hint = Adicionar um tema de um ficheiro e usá-lo
theme-name-hint = Nome
theme-save-anyway = Guardar mesmo assim
theme-name-disabled-hint = Escolha um nome que nenhum outro tema tem
theme-faint-warning = ⚠ Algum texto é demasiado fraco para ler facilmente. Veja a lista abaixo.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Tema “{ $name }” guardado
# { $name } is the raw new theme name.
status-theme-renamed = Tema mudado para “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Tema “{ $name }” eliminado
error-themes-save = Falha ao guardar os temas: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exportado para { $path }
error-theme-export = Falha ao exportar o tema: { $technical-details }
error-theme-import = Falha ao importar o tema: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Tema “{ $name }” importado
theme-file-filter = Temas
theme-accent-color = Cor de destaque
theme-choose-color-hint = Escolha qualquer cor
theme-other-color = Outra
theme-around-photo = À volta da foto
theme-around-photo-hint = Só cinzento, porque um matiz mudaria como vê as cores
theme-spacing = Espaçamento
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Confortável
   *[compact] Compacto
}
theme-text-size = Tamanho do texto
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Ou prima { $key } com +, − ou 0
theme-legibility = Legibilidade
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } para 1
theme-contrast-good = Boa
theme-contrast-too-faint = ⚠ Demasiado fraca
theme-contrast-minimum = O contraste deve ser pelo menos 4.5 para 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Laranja
    [yellow] Amarelo
    [green] Verde
    [teal] Verde-ázul
    [blue] Azul
    [violet] Violeta
   *[pink] Rosa
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Preto
    [near-black] Quase preto
    [dark-gray] Cinzento escuro
    [middle-gray] Cinzento médio
    [light-gray] Cinzento claro
   *[white] Branco
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Texto nos painéis
    [secondary-text-on-panels] Texto secundário nos painéis
    [accent-on-panels] Cor de destaque nos painéis
   *[text-on-accent] Texto na cor de destaque
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Campos para informação que não tem outro lugar, como um cliente ou um número de trabalho. Preencha-os junto às fotos na Biblioteca. Também fazem parte dos ficheiros laterais XMP e das exportações com todos os metadados.
custom-fields-library-unavailable = A biblioteca não está disponível.
custom-field-new-name-hint = Nome de um novo campo
custom-field-delete-hint = Eliminar este campo
custom-field-delete-disabled-hint = Fotos ou modelos usam este campo ou usaram-no uma vez. Só pode mudar o seu nome.
custom-field-not-used = Não usado
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Não usado, de { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
}, de { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Campo personalizado não encontrado no catálogo: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = O campo personalizado ainda é usado por valores ou modelos: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Modelo de metadados personalizados não encontrado no catálogo: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = O nome de metadados personalizados { $name } já é usado aqui
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Metadados personalizados inválidos: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Textos que são muitas vezes os mesmos, como os de um cliente. Use um modelo junto às fotos na Biblioteca ou quando importar fotos. Nunca substitui um valor.
custom-templates-add-field-first = Adicione primeiro um campo personalizado.
custom-template-name-hint = Cliente X
custom-template-value-hint = Não preenchido
custom-template-save = Guardar modelo
custom-template-save-disabled-hint = Introduza um nome e um texto para pelo menos um campo
custom-template-edit = Editar…
custom-template-edit-hint = Alterar este modelo. As fotos mantêm os seus valores
custom-template-delete-hint = Eliminar este modelo. As fotos mantêm os seus valores
custom-template-new = Novo modelo…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = O nome de exibição com que os comentários novos são assinados. Mudar isto não muda comentários existentes. O nome é local a este utilizador e computador; perfis de definições e ficheiros de perfil exportados não o contêm. Se ligar um Lumenark Hub, outros veem este nome aí.
collaboration-name-title = Nome para comentários novos
collaboration-save-name = Guardar nome
collaboration-reset-os-name = Repor para o nome do SO
collaboration-reset-os-name-hint = Usar novamente o nome da conta de utilizador deste computador
status-collaboration-name-os = O nome é novamente o nome da conta do SO
status-collaboration-name-saved = O nome de colaboração está guardado
collaboration-name-error-empty = Comentário inválido: o autor de um comentário não pode estar vazio
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Comentário inválido: o autor de um comentário não pode exceder { $max } caracteres
collaboration-name-error-control = Comentário inválido: o autor de um comentário contém um caráter de controlo não suportado

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Anular
    [redo] Refazer
    [copy-adjustments] Copiar ajustes
    [paste-adjustments] Colar ajustes
    [new-layer] Nova camada
    [group-layers] Agrupar camadas
    [ungroup-layers] Desagrupar camadas
    [duplicate-layer] Duplicar camada
    [toggle-layer] Mostrar ou esconder camada
    [brush-size-down] Diminuir tamanho do pincel
    [brush-size-up] Aumentar tamanho do pincel
    [previous-photo] Foto anterior
    [next-photo] Foto seguinte
    [show-before] Mostrar antes
    [toggle-compare] Comparar antes e depois
    [toggle-filmstrip] Tira de filme
    [toggle-mask-overlay] Sobreposição de máscara
    [toggle-focus-points] Pontos de foco
    [show-camera-jpeg] JPEG da câmara
    [toggle-focus-mode] Modo de foco
    [toggle-second-window] Segunda janela
    [tool-cursor] Ferramenta cursor
    [tool-crop] Ferramenta de corte
    [tool-brush] Ferramenta pincel
    [tool-dodge-burn] Clarear e escurecer
    [tool-repair] Ferramenta de reparação
    [tool-grey] Escolher cinzento neutro
    [show-grid] Grelha
    [show-loupe] Lupa
    [compare-photos] Comparar duas fotos
    [select-all] Selecionar todas as fotos
    [open-photo] Abrir foto
    [rating-0] Classificação: sem estrelas
    [rating-1] Classificação: 1 estrela
    [rating-2] Classificação: 2 estrelas
    [rating-3] Classificação: 3 estrelas
    [rating-4] Classificação: 4 estrelas
    [rating-5] Classificação: 5 estrelas
    [flag-pick] Bandeira: escolher
    [flag-reject] Bandeira: rejeitar
    [flag-none] Bandeira: nenhuma
    [label-red] Etiqueta: vermelha
    [label-orange] Etiqueta: laranja
    [label-yellow] Etiqueta: amarela
    [label-green] Etiqueta: verde
    [label-blue] Etiqueta: azul
    [label-purple] Etiqueta: roxa
    [label-magenta] Etiqueta: magenta
    [capture] Tirar uma foto com a câmara
    [delete] Eliminar (camada, reparação ou foto)
    [cancel] Cancelar ou fechar
    [import] Importar fotos
    [export] Exportar fotos
   *[settings] Definições
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Geral
    [library] Biblioteca
    [rating-flags-labels] Classificação, bandeiras e etiquetas
    [edit] Editar
    [tools] Ferramentas
    [layers] Camadas
   *[view] Ver
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] na Biblioteca
    [develop] na Revelação
   *[everywhere] { "" }
}
shortcut-search = Procurar
shortcut-reset-all = Repor tudo
shortcut-export-hint = Guardar os atalhos como um ficheiro para outro computador
shortcut-same-key-hint = A mesma tecla pode fazer coisas diferentes na Biblioteca e na Revelação.
shortcut-nothing-found = Nada encontrado
shortcut-press-key = Prima uma tecla…
shortcut-no-key = Sem tecla
shortcut-no-binding = Nenhum
shortcut-choose-key-hint = Clique para escolher outra tecla
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Também usado para { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } já é usado para { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Depois não há tecla para { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Usá-lo para “{ $action }”
shortcut-choose-another-key = Escolher outra tecla
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” e “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” e { $rest }
shortcut-file-filter = Atalhos de teclado
# { $path } is the raw export destination.
status-shortcuts-exported = Exportados para { $path }
error-shortcuts-export = Falha ao exportar os atalhos: { $technical-details }
status-shortcuts-imported = Atalhos importados
error-shortcuts-import = Falha ao importar os atalhos: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automática
settings-screen-colors-hint = As cores que o seu ecrã pode mostrar
settings-screen-colors-profile-button = Perfil…
settings-screen-colors-profile-hint = Usar o perfil de um ecrã calibrado (ficheiro ICC)
settings-screen-colors-each-screen = Cada ecrã tem a sua própria escolha. Para outro, mova primeiro a janela do Lumenark para aí.
settings-screen-colors-note = { $kind ->
    [from-display-p3] O macOS converte as cores para cada um dos seus ecrãs, por isso não há nada para escolher. Recebe-as em Display P3, que contém mais cores do que sRGB.
    [from-srgb-macos] O macOS converte as cores para cada um dos seus ecrãs, por isso não há nada para escolher.
    [from-srgb] HDR ou gestão de cor automática está ligado para este ecrã, por isso o Windows converte as cores. A sua própria escolha é usada novamente quando ambos estão desligados.
    [own-choice] Esta é a sua própria escolha, qualquer que esteja definida no sistema.
    [probably-from-srgb] O seu ambiente de trabalho converte as cores para o ecrã e espera sRGB. Só escolha outra coisa se souber que o seu não faz isso.
    [no-profile] Nenhum perfil de cor está definido para este ecrã no sistema, por isso sRGB é usado.
    [unusable] O perfil de cor definido no sistema não pode ser usado, por isso sRGB é usado.
   *[system-profile] O perfil de cor definido para este ecrã no sistema é usado.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Mostrar realces mais claros do que o branco
screens-hdr-problem = { $kind ->
    [no-brighter] Este ecrã não mostra nada mais claro do que o branco.
    [off-windows] Este ecrã não tem HDR ou está desligado nas definições do Windows, em Sistema > Ecrã.
    [needs-wayland] No Linux isto precisa de um ambiente de trabalho com Wayland, por exemplo GNOME 48 ou KDE Plasma 6.3 e posterior.
    [desktop-unsupported] O seu ambiente de trabalho não suporta isto. Precisa de GNOME 48 ou KDE Plasma 6.3 e posterior.
    [driver-too-old] HDR está desligado para este ecrã ou o controlador da placa gráfica é demasiado antigo. Precisa de Mesa 25.1 e posterior ou de um recente da NVIDIA.
   *[off-system] HDR está desligado nas definições do sistema, em Ecrãs, ou o ecrã não tem nenhum.
}
screens-hdr-peak-label = Realces mais claros do ecrã
screens-hdr-peak-unknown = Desconhecido
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = O seu ambiente de trabalho não o diz. Está nos dados técnicos do ecrã, por exemplo 600 para DisplayHDR 600.
screens-hdr-headroom-note = Os realces são até { $headroom } vezes mais claros do que o branco. Provas de cor, miniaturas e ficheiros para ecrãs comuns não têm realces mais claros.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = O perfil de cor do ecrã não pode ser usado: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Onde o ambiente de trabalho o coloca
screens-second-screen-missing = { $screen }, não ligado
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = A janela preenche este ecrã quando abre
status-second-screen-disconnected = O ecrã da segunda janela foi desligado

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Mostrar a foto numa janela para outro ecrã
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Segunda janela – Lumenark
error-second-window-update = Falha ao atualizar a segunda janela: { $technical-details }
screens-second-window-full-screen-hint = Sem moldura
screens-second-window-full-screen = Ecrã inteiro
screens-second-window-leave-full-screen = Sair do ecrã inteiro

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Nada
    [size] Tamanho
    [strength] Força
   *[both] Tamanho e força
}
pen-pressure-use-hint = O que premir a caneta com mais força altera. Traços terminados ficam como estão.
pen-settings-brush-title = Pincel
pen-settings-pressure-changes = A pressão altera
pen-settings-feel = Sensação
pen-settings-feel-soft = Suave
pen-settings-feel-firm = Firme
pen-settings-feel-hint = Quão duro tem de premir. Duplo clique para o meio.
pen-settings-smallest-size = Menor tamanho
pen-settings-smallest-size-hint = Tamanho do pincel com pressão muito leve
pen-settings-smallest-size-disabled = A pressão não altera o tamanho
pen-settings-smallest-strength = Menor força
pen-settings-smallest-strength-hint = Força do pincel com pressão muito leve
pen-settings-smallest-strength-disabled = A pressão não altera a força
pen-settings-smooth-strokes = Suavizar traços
pen-settings-smooth-strokes-hint = Uniformiza uma mão trémula. A linha segue a caneta mais tarde.
pen-settings-try-title = Experimentar a caneta
pen-settings-second-window-title = Segunda janela
pen-settings-touch-title = Toque
pen-settings-fingers-move = Os dedos movem e ampliam a foto
pen-settings-fingers-move-hint = Caso contrário, pintam. A palma é ignorada enquanto uma caneta é usada.
pen-settings-found-tablets-title = Tabletes encontrados
pen-settings-tablet-keys-title = Teclas e seletor do tablete

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Nenhum tablete encontrado. As canetas funcionam como um rato no Windows; a pressão precisa de "Windows Ink" no controlador do tablete.
    [macos] Nenhum tablete encontrado. No macOS, o Lumenark ainda não consegue ler canetas; funcionam como um rato.
   *[other] Nenhum tablete encontrado. No Wayland, o ambiente de trabalho tem de suportar o protocolo de tablete. No X11, as canetas funcionam como um rato. Se o ambiente de trabalho não mostrar nenhum tablete nas suas definições, o controlador pode apresentar a caneta como um rato.
}
pen-device-capabilities = { $capabilities ->
    [none] nenhuma capacidade relatada
    [pressure] pressão
    [tilt] inclinação
    [eraser] borracha
    [pressure-tilt] pressão, inclinação
    [pressure-eraser] pressão, borracha
    [tilt-eraser] inclinação, borracha
   *[pressure-tilt-eraser] pressão, inclinação, borracha
}
pen-now-label = Caneta agora:
pen-now-away = longe
pen-now-tip = ponta
pen-now-eraser = borracha
pen-button-name = { $button ->
    [tip] Ponta
    [lower] Botão inferior
   *[upper] Botão superior
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Desenhe aqui. Nenhuma foto muda.
pen-trial-clear = Limpar
pen-trial-pressure = Pressão { $percent } %
pen-trial-no-pressure = Nenhuma pressão encontrada
pen-no-pressure-help = { $platform ->
    [windows] Isto foi um rato ou uma caneta sem pressão. Para uma caneta, ligue "Windows Ink" nas definições do controlador do tablete.
    [macos] No macOS, o Lumenark ainda não consegue ler a pressão das canetas.
   *[other] Isto foi um rato ou uma caneta sem pressão. O Lumenark lê a pressão no Wayland, ainda não no X11. Se o ambiente de trabalho não mostrar nenhum tablete nas suas definições, o controlador pode apresentar a caneta como um rato.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Quando uma caneta é usada aí
    [always] Sempre
   *[never] Nunca
}
pen-tablet-move-photo-hint = Mover a foto
pen-tablet-brush-hint = Pintar a máscara da camada
pen-tablet-erase-hint = Apagar da máscara
pen-tablet-slider-size = Tamanho
pen-tablet-slider-strength = Força
pen-tablet-mask-hint = Colorir a máscara da camada selecionada de vermelho

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Mostra a mesma foto, para um tablete com ecrã ou qualquer outro. O ambiente de trabalho tem de estender o ecrã principal, não o espelhar.
pen-second-window-screen = Ecrã
pen-second-window-tools = Ferramentas
pen-second-window-tools-hint = Pincel, borracha e reparação na segunda janela
pen-second-window-side-label = Lado das ferramentas
pen-second-window-side-left = Esquerda
pen-second-window-side-right = Direita
pen-second-window-open-with-app = Abri-la com a aplicação se o ecrã estiver ligado
pen-second-window-open-with-app-disabled = Escolha primeiro um ecrã
pen-second-window-show-pen = Mostrar a caneta também na janela principal
pen-second-window-main-follows = A janela principal mostra a mesma parte da foto
pen-second-window-main-follows-hint = Ampliar e mover na segunda janela faz o mesmo na principal
pen-second-window-close = Fechar a segunda janela
pen-second-window-open = Abrir a segunda janela

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Nada
    [brush-size] Tamanho do pincel
    [brush-strength] Força do pincel
    [zoom] Ampliação
    [photos] Foto seguinte e anterior
   *[history] Refazer e anular
}
pen-no-keys-help = { $platform ->
    [linux] O ambiente de trabalho não relata teclas nem seletor. Fá-lo no Wayland para tabletes que conhece, desde que não tenham outro uso nas suas definições. Se um controlador enviar atalhos de teclado para eles, escolha estes no controlador e procure-os ou mude-os aqui:
   *[other] Neste sistema, o controlador do tablete envia atalhos de teclado para as suas teclas e seletor. Escolha estes no controlador e procure-os ou mude-os aqui:
}
pen-tablet-keys-shortcuts-button = Atalhos…
pen-tablet-keys-hint = Prima uma tecla ou rode o seletor para o encontrar aqui. Entretanto, não fazem mais nada.
pen-tablet-fallback-name = Tablete
pen-dial-kind-name = { $kind ->
    [dial] Seletor
    [ring] Anel
   *[strip] Faixa
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Seletor { $number }
    [ring] Anel { $number }
   *[strip] Faixa { $number }
}
pen-key-name = Tecla { $number }
pen-key-action-nothing = Nada

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Reduzir ruído
    [sharpen] Nitidez
    [super-resolution] Super Resolução
    [subject-masking] Mascaramento de Assunto
    [sky-masking] Mascaramento de Céu
    [background-masking] Mascaramento de Fundo
    [auto-tagging] Etiquetagem Automática
    [culling-assist] Assistente de Seleção
    [content-aware-remove] Remover com Consciência de Conteúdo
    [natural-language-edit] Edição em Linguagem Natural
   *[other] { $capability }
}
ai-feature-suggest-keywords = Sugerir palavras-chave
ai-provider-choice = { $provider ->
    [ollama-local] Com Ollama
    [mistral-cloud] Com Mistral AI ☁
    [claude-cloud] Com Anthropic Claude ☁
    [openai-compatible] Com outro servidor (compatível com OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Desligado
ai-settings-empty-hint = As palavras-chave sugeridas são adicionadas com “Sugerir palavras-chave” na Biblioteca.
ai-introduction-ollama = Ollama é uma aplicação gratuita que executa modelos de IA no seu computador. Instale-a de ollama.com e depois um modelo que veja fotos, como llava.
ai-introduction-mistral = Precisa de uma conta na Mistral AI, uma empresa em França, e de uma chave API de console.mistral.ai. A Mistral AI pode cobrar por cada foto.
ai-introduction-anthropic = Precisa de uma conta na Anthropic, uma empresa nos EUA, e de uma chave API de platform.claude.com. A Anthropic cobra por cada foto. O modelo claude-haiku-5-5 custa muito menos do que o predefinido.
ai-introduction-openai-compatible = OpenAI e muitos outros fornecedores, e também programas para o seu próprio computador como LM Studio. A maioria dos fornecedores precisa de uma chave API e cobra por cada foto.
ai-settings-address = Endereço
ai-settings-model = Modelo
ai-settings-endpoint-hint = Como https://api.openai.com/v1
ai-settings-model-hint = Um modelo que veja fotos
ai-permission-local = As fotos ficam neste computador.
ai-permission-remote = ☁ As fotos são enviadas para { $server }
ai-permission-explanation = Só quando pede palavras-chave ou um assistente que permite abaixo. São cópias reduzidas sem localização e outros metadados. O fornecedor decide quanto tempo as mantém.
ai-permission-allow = Permitir enviar fotos para aí
ai-permission-assistants = Os assistentes também podem enviar fotos para aí
ai-permission-assistants-hint = Para assistentes que ligou em Assistentes. Eles escolhem as fotos e o fornecedor pode cobrar por cada uma
ai-api-key-label = Chave API
ai-api-key-temporary = ✔ Guardada até fechar o Lumenark
ai-api-key-keychain = ✔ No porta-chaves deste computador
ai-api-key-remove = Remover chave
ai-api-key-save = Guardar chave
ai-check-connection = Verificar ligação
ai-check-no-photo-hint = Não envia fotos
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Pronto a usar o modelo { $model }
    [reachable-unknown] { $provider } pode ser contactado, mas não diz se tem { $model }
    [model-missing] { $provider } não tem o modelo { $model }
    [model-cannot-see] O modelo { $model } não consegue ver fotos
    [ollama-status] Ollama devolveu o estado { $status }
    [ollama-missing] Ollama não tem o modelo { $model }. Instale-o com: ollama pull { $model }{"\u000A"}Modelos instalados: { $installed-kind ->
        [none] nenhum
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Escolha primeiro como sugerir palavras-chave nas definições
ai-allow-photos-first = Permita primeiro enviar fotos para o fornecedor nas definições
ai-no-catalog-open = Nenhum catálogo aberto
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Não é possível sugerir palavras-chave: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = A chave API não pôde ser eliminada do porta-chaves: { $kind ->
    [missing] A chave API não está neste computador. Introduza-a novamente nas definições
    [locked] O porta-chaves deste computador está bloqueado ou não disponível
    [not-working] O porta-chaves deste computador não funciona
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Introduza primeiro o endereço
ai-config-invalid-address = Isto não é um endereço
ai-config-invalid-endpoint = { $endpoint } não é um endereço
ai-config-enter-model = Introduza o nome de um modelo que veja fotos
ai-config-invalid-model = Isto não é o nome de um modelo
ai-config-enter-api-key = Introduza primeiro a sua chave API
ai-config-insecure-api-key-address = O endereço tem de começar com https://, porque outros podiam ler a chave API caso contrário
ai-config-invalid-api-key-characters = A chave API contém caracteres inválidos
ai-config-provider-not-set-up = O fornecedor { $provider } não está configurado
ai-keychain-missing = A chave API não está neste computador. Introduza-a novamente nas definições
ai-keychain-locked = O porta-chaves deste computador está bloqueado ou não disponível
ai-keychain-not-working = O porta-chaves deste computador não funciona
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Não há foto
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } não respondeu a tempo
    [unreachable] { $server } não pode ser contactado. Verifique o endereço e a ligação à internet
    [too-much-data] { $server } enviou demasiados dados
    [no-usable-answer] { $provider } não enviou uma resposta utilizável
    [declined] { $provider } recusou esta foto
    [key-required] { $provider } precisa de uma chave API. Introduza-a nas definições
    [key-rejected] { $provider } não aceita a chave API. Verifique-a nas definições
    [no-credit] A sua conta em { $provider } não tem crédito{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } não permite isto com a sua chave API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } não tem o modelo { $model } ou o endereço está errado{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } recebeu demasiados pedidos ou o seu crédito esgotou{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } mudou. Introduza o seu novo endereço nas definições
    [server-problem] { $provider } tem um problema neste momento ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } rejeitou a foto ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Não é possível contactar Ollama em { $endpoint }. Instale-o de ollama.com e inicie-o
    [ollama-health-invalid-response] Resposta inválida de Ollama: { $technical-details }
    [ollama-generate-unreachable] Falha ao contactar Ollama em { $endpoint }: { $technical-details }. `ollama serve` está a correr?
    [ollama-model-missing] Erro Ollama { $status }: { $technical-details }
    [ollama-provider-status] Erro Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON inválido de Ollama: { $technical-details }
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
ai-error-unsupported-capability = o fornecedor '{ $provider }' não suporta a capacidade { $capability ->
    [denoise] Reduzir ruído
    [sharpen] Nitidez
    [super-resolution] Super Resolução
    [subject-masking] Mascaramento de Assunto
    [sky-masking] Mascaramento de Céu
    [background-masking] Mascaramento de Fundo
    [auto-tagging] Etiquetagem Automática
    [culling-assist] Assistente de Seleção
    [content-aware-remove] Remover com Consciência de Conteúdo
    [natural-language-edit] Edição em Linguagem Natural
   *[other] { $capability }
}
ai-error-no-keywords = A resposta não tem palavras-chave
ai-error-cancelled = operação cancelada
ai-error-no-provider = nenhum fornecedor atribuído para a capacidade { $capability ->
    [denoise] Reduzir ruído
    [sharpen] Nitidez
    [super-resolution] Super Resolução
    [subject-masking] Mascaramento de Assunto
    [sky-masking] Mascaramento de Céu
    [background-masking] Mascaramento de Fundo
    [auto-tagging] Etiquetagem Automática
    [culling-assist] Assistente de Seleção
    [content-aware-remove] Remover com Consciência de Conteúdo
    [natural-language-edit] Edição em Linguagem Natural
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Aguarde pelas outras fotos ou pare de procurar palavras-chave
ai-keyword-start = A procurar palavras-chave para { $count ->
    [one] { $count } foto
    [many] { $count } fotos
   *[other] { $count } fotos
} com { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Não foram adicionadas palavras-chave
   *[nonzero] Palavras-chave adicionadas a { $tagged ->
        [one] { $tagged } foto
        [many] { $tagged } fotos
       *[other] { $tagged } fotos
    }
}{ $stopped-kind ->
    [stopped] , e parou antes de todas as { $total } estarem feitas
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } foto
        [many] { $failed } fotos
       *[other] { $failed } fotos
    } falharam: { $problem }
}
ai-keyword-progress-hint = A procurar palavras-chave com { $provider }
ai-keyword-progress-count = { $done } de { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = As fotos são enviadas para { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Alterações por assistentes
assistant-log-description = O que os assistentes fizeram nesta biblioteca, os mais recentes primeiro. As edições de uma foto podem ser anuladas na Revelação.
assistant-log-read-error = Falha ao ler as alterações: { $technical-details }
assistant-log-empty = Os assistentes ainda não alteraram nada
assistant-log-only-last = Só os últimos { $count } são mostrados.
assistant-log-title = { $tool ->
    [rating] Classificação
    [color-label] Etiqueta de cor
    [flag] Bandeira
    [keywords] Palavras-chave
    [new-folder] Nova pasta
    [custom-fields] Campos personalizados
    [preset] Predefinição
    [new-layer] Nova camada
    [layer] Camada
    [import-started] Importação iniciada
    [import-stopped] Importação parada
    [import-ended] Importação terminada
    [asked-for-keywords] Pediu palavras-chave
    [ai-keywords] Palavras-chave IA
    [ai-denoise] Remoção de ruído IA
    [server-settings] Definições do servidor
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Classificação: { $value }
    [color-label] Etiqueta de cor: { $value }
    [flag] Bandeira: { $value }
    [keywords] Palavras-chave: { $value }
    [new-folder] Nova pasta: { $value }
    [preset] Predefinição: { $value }
    [new-layer] Nova camada: { $value }
    [layer] Camada: { $value }
    [import-started] Importação iniciada: { $value }
    [import-ended] Importação terminada: { $value }
    [asked-for-keywords] Pediu palavras-chave: { $value }
    [ai-keywords] Palavras-chave IA: { $value }
    [ai-denoise] Remoção de ruído IA: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Ainda não terminada
    [partial] Só uma parte funcionou
    [error] Falhou
    [rejected] Recusada, nada mudou
    [unknown] Interrompida, pode ter alterado algo
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } foto ou mais
    [many] { $count } fotos ou mais
   *[other] { $count } fotos ou mais
}
assistant-log-show = Mostrar
assistant-log-show-hint = Selecionar estas fotos na Biblioteca
assistant-log-disabled-import = Termine primeiro a importação ou a comparação
assistant-log-disabled-missing = A biblioteca já não tem estas fotos
assistant-log-no-photos = Sem fotos
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Um servidor operado por si ou por alguém que conhece, para galerias e projetos partilhados. O Lumenark funciona totalmente sem ele.
hub-settings-toggle = Usar um Lumenark Hub
hub-status-waiting = A aguardar o Hub…
hub-field-server = Servidor
hub-field-port = Porta
hub-address-https-hint = O Lumenark liga-se com HTTPS. Deixe a porta vazia se não a souber.
hub-button-connect = Ligar
hub-setup-found = ✔ Hub { $version } encontrado. Como quer ligar este computador?
hub-setup-kind-first = O Hub é novo
hub-setup-kind-add = Tenho outro computador
hub-setup-kind-join = Fui convidado
hub-setup-kind-recover = Perdi os meus computadores
hub-setup-desc-first = Este torna-se o primeiro computador do Hub. Recebe um código de recuperação que precisa de guardar num lugar seguro.
hub-setup-desc-add = Abra esta página num computador que já está ligado, escolha “Adicionar um computador” e introduza o código aqui. Este computador recebe depois todos os seus direitos.
hub-setup-desc-join = Introduza o código que alguém lhe deu para o seu projeto. Os códigos funcionam uma vez e por 15 minutos.
hub-setup-desc-recover = Introduza o seu código de recuperação. Todos os seus outros computadores perdem o acesso. O código só funciona uma vez e recebe um novo.
hub-field-recovery-code = Código de recuperação
hub-field-code = Código
hub-field-computer-name = Nome deste computador
hub-field-your-name = O seu nome
hub-field-your-name-hint = Outros vêem-no
hub-button-set-up = Configurar o Hub
hub-button-connect-computer = Ligar este computador
hub-button-join-project = Juntar-se ao projeto
hub-button-recover = Recuperar acesso
hub-connected-server = Servidor: { $server }
hub-button-change-server = Mudar…
hub-status-connected = ✔ Ligado, versão { $version }
hub-guest-description = Este Hub pertence a outra pessoa. Pode participar nos seus projetos, mas não partilhar os seus próprios nem publicar galerias.
hub-computers-guest = Os seus computadores com acesso:
hub-computers-owner = Computadores com acesso:
hub-computer-since = desde { $date }
hub-computer-this = Este computador
hub-warning-lost-code = Não tem um código de recuperação que funcione, porque a resposta do Hub com ele se perdeu. Crie um novo para não perder o seu acesso.
hub-button-add-computer = Adicionar um computador
hub-button-add-computer-hint = Para outra pessoa, partilhe um projeto e convide-a aí
hub-button-new-recovery-code = Novo código de recuperação…
hub-button-new-recovery-code-hint = Se não encontrar o seu ou outra pessoa o viu
hub-button-disconnect = Desligar este computador
hub-button-disconnect-local = Desligar sem avisar o Hub
hub-button-disconnect-local-hint = Elimina a chave deste computador. O Hub continua a listar o computador até o remover noutro
hub-pairing-code-label = Introduza este código no outro computador:
hub-pairing-code-expiry = Funciona uma vez e por mais { $minutes } minutos.
hub-pairing-code-warning = Só para os seus próprios computadores: quem tiver este código recebe todos os seus direitos.
hub-question-remove-title = Remover “{ $name }”?
hub-question-remove-text = Perde imediatamente o acesso ao Hub. As suas fotos e edições ficam nele.
hub-question-disconnect-title = Desligar este computador?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Este computador perde o acesso ao Hub. As suas fotos e edições ficam aqui.{ $only-kind ->
    [only] { " " }É o único computador com acesso, por isso só pode voltar com o código de recuperação.
   *[other] { "" }
}
hub-question-change-server-title = Mudar o servidor?
hub-question-change-server-text = Outro servidor precisa da sua própria configuração e os projetos partilhados param de sincronizar. Este computador mantém o acesso ao atual. Se não quer isso, desligue-o primeiro.
hub-question-new-recovery-code-title = Criar um novo código de recuperação?
hub-question-new-recovery-code-text = O que tem agora para de funcionar imediatamente. Todos os computadores mantêm o acesso.
hub-button-disconnect-confirm = Desligar
hub-button-create-confirm = Criar
hub-recovery-code-title = Guarde o seu código de recuperação
hub-recovery-code-description = Se alguma vez perder todos os seus computadores, este código é o único caminho de volta para o seu Hub. Os anteriores já não funcionam. Não é mostrado novamente e o Lumenark não o guarda.
hub-recovery-code-saved-toggle = Guardei o código num lugar seguro
hub-button-done = Feito
hub-status-disconnected = Este computador está desligado do Hub
hub-status-disconnected-removal = Desligado. Remova também este computador da lista noutro
hub-status-connected-success = Este computador está ligado ao Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Pode ter funcionado mesmo assim, por isso tente novamente
hub-problem-name-not-saved = O Hub não recebeu o seu nome. Guarde-o novamente. { $problem }
hub-problem-key-refused-access-lost = O Hub já não aceita a chave deste computador. Ligue-o novamente. As suas fotos e edições ainda estão aqui

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Introduza o endereço do servidor
    [invalid] “{ $server }” não é o endereço de um servidor
    [has-credentials] O endereço não deve conter um nome de utilizador ou palavra-passe
    [has-extra] Introduza só o servidor, como { $host }, sem o que vem depois
    [needs-https] O Lumenark só se liga com HTTPS, porque outros na rede poderiam ler a chave caso contrário. O Hub precisa de um certificado
    [invalid-port] A porta tem de ser de 1 a 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } terminou a ligação
    [certificate] Este computador não confia no certificado de { $server }. Instale o certificado no sistema operativo ou verifique o endereço
    [timeout] { $server } não respondeu a tempo
    [unreachable] { $server } não pode ser contactado. Verifique o endereço e a ligação
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Não há um Lumenark Hub em { $server }. Verifique o endereço e a porta
hub-error-hub-is-newer = Este Hub é demasiado recente para esta versão do Lumenark. Atualize o Lumenark (Hub { $version })
hub-error-hub-is-older = Este Hub é demasiado antigo para esta versão do Lumenark. Atualize o Hub (Hub { $version })
hub-error-key-refused = O Hub já não aceita a chave deste computador. Ligue-o novamente
hub-error-already-set-up = Este Hub já está configurado. Adicione este computador com um código de um ligado
hub-error-invalid-code = O código está errado, foi usado ou expirou. Peça um novo
hub-error-not-allowed = Não tem permissão para fazer isto. Pergunte ao dono do Hub
hub-error-needs-https = O Hub não aceita ligações sem HTTPS
hub-error-busy = O Hub recebeu demasiados pedidos. Tente novamente em { $seconds } segundos
hub-error-not-found = O Hub já não tem isto
hub-error-access-ended = Já não tem acesso a este projeto
hub-error-not-ready = O ficheiro ainda não está no Hub
hub-error-too-large = O Hub não aceita ficheiros deste tamanho
hub-error-refused = O Hub não pôde fazer isto: { $technical-details }
hub-error-hub = O Hub tem um problema: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Os plugins adicionam efeitos, que usa como camadas. Não podem ler os seus ficheiros nem usar a rede.
plugin-install = Instalar…
plugin-install-hint = Escolher um ficheiro .wasm
plugin-none-installed = Não há plugins instalados.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Plugin “{ $name }” instalado
plugin-status-updated = Plugin “{ $name }” atualizado
plugin-effect-menu = Efeito
plugin-effect-menu-empty = Os efeitos vêm dos plugins
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Este efeito não funciona: { $technical-details }. A foto é mostrada sem ele. Para exportar a foto, esconda esta camada.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Falha ao alterar o efeito: { $technical-details }
plugin-enabled-hint = Se o plugin pode ser usado
plugin-remove-confirmation = Fotos com este efeito são depois mostradas sem ele. Só podem ser exportadas se a camada estiver escondida.
plugin-remove-confirm = Remover plugin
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
plugin-file-filter = Plugins
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = O plugin não pode ser usado: isto não é um plugin para o Lumenark
plugin-error-manifest = O plugin não pode ser usado: a descrição do plugin está errada: { $technical-details }
plugin-error-too-new = O plugin não pode ser usado: o plugin precisa de uma versão mais recente do Lumenark
plugin-error-access = O plugin não pode ser usado: o plugin quer acesso a algo que o Lumenark não permite: { $technical-details }
plugin-error-incomplete = O plugin não pode ser usado: o plugin está incompleto: { $technical-details }
plugin-error-damaged = O plugin não pode ser usado: o plugin está danificado: { $technical-details }
plugin-error-too-slow = O plugin não pode ser usado: o plugin demorou demasiado
plugin-error-stopped = O plugin não pode ser usado: o plugin parou com um erro: { $technical-details }
