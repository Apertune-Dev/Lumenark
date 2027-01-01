# lumenark: tag = zh-hans
# lumenark: autonym = 简体中文
# lumenark: script = Hans
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark（开发版）

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark 必须关闭：{ $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = 就绪

# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = 正在使用较慢的 CPU 渲染（{ $technical-details }）
status-without-effect = 无法使用效果“{ $name }”：{ $technical-details }
error-folder-open = 无法打开文件夹：{ $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = 版本 { $version }
settings-label = 设置
shortcut-hint = { $action }（{ $shortcut }）
menu-settings = 设置…
menu-plugins = 插件…
menu-galleries = 画廊…
menu-shared-projects = 共享项目…
menu-import-history = 导入历史…
menu-assistant-changes = 助手所做的更改…
menu-catalog-backup = 目录备份…
menu-about = 关于…
menu-exit = 退出
menu-tooltip = 菜单
module-library = 图库
module-develop = 修改
module-export = 导出
module-print = 打印
module-export-hint-library = 请先选择要导出的照片
module-export-hint-photo = 请先打开一张照片
about-title = 关于 Lumenark
about-credits = 致谢
about-license = 许可证：
about-home-page = 主页
device-lost-saved = 显卡停止响应，Lumenark 必须关闭。您的编辑已保存。请重新启动 Lumenark。
device-lost-unsaved = 显卡停止响应，Lumenark 必须关闭。您最近的编辑未能保存。请重新启动 Lumenark。
exit-save-error = 无法保存您最近的编辑：{ $technical-details }
status-photo-count = { $count } 张照片
status-video-opened = 视频已在默认播放器中打开
error-video-play = 无法播放视频：{ $technical-details }
error-thumbnail-create = 无法创建缩略图：{ $technical-details }
error-catalog-read = 无法读取目录：{ $technical-details }
status-other-edits = { $author } 也编辑了这张照片。这些编辑保存在历史记录中
status-other-edits-assistant = 助手也编辑了这张照片。这些编辑保存在历史记录中
status-edits-saved-again = 编辑已恢复保存
error-edits-save-retry = 无法保存编辑，正在重试：{ $technical-details }
status-shared-photo-read-only = 您无权编辑共享项目中的这张照片。请创建虚拟副本后再编辑
error-edits-read = 无法读取编辑：{ $technical-details }
error-soft-proof = 软打样已关闭：{ $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = 正在检查图库…
recovery-repairing = 正在修复图库。这可能需要几分钟…
recovery-replacing = 正在打开图库…

# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason =
    详细信息：{ $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
recovery-damaged-title = 您的图库已损坏
recovery-damaged-text = 保存图库和编辑的文件有一部分无法读取。您的照片不受影响。Lumenark 可以尝试修复，并会保留损坏的文件。
recovery-damaged-open = 您可以不修复而继续使用，但照片可能会缺失，损坏可能会加重，现在所做的更改也可能丢失。
recovery-wait = 要进行修复，请等待导入、导出和其他任务结束。
recovery-repair = 尝试修复
recovery-show-backups = 显示备份…
recovery-not-now = 暂不
recovery-close = 关闭 Lumenark
recovery-try-again = 重试
recovery-incomplete-title = 图库只能部分修复
recovery-saved-photos = 可以挽救 { $count } 张照片。
recovery-lost-photos = 图库中至少丢失 { $count } 张照片。它们的文件不受影响，您可以重新导入。
recovery-lost-edits = { $count } 张照片将恢复到较早的编辑，或没有编辑。
recovery-lost-others = 至少丢失 { $count } 个其他条目，例如历史记录步骤、文件夹或关键字。
recovery-left-projects = 共享项目会断开连接，以免删除其他人的任何内容。您可以重新加入。
recovery-lost-files = 丢失照片的文件
recovery-copy-files = 复制列表
recovery-backup = 最近的完好备份来自 { $time }，包含 { $count } 张照片。
recovery-no-backup = 备份文件夹中没有完好的备份。
recovery-kept = 无论您如何选择，损坏的文件都会保留。
recovery-use-repaired = 使用修复后的图库
recovery-restore = 恢复此备份
recovery-failed-title = 图库无法修复
recovery-empty = 使用空图库开始…
recovery-empty-title = 要使用空图库开始吗？
recovery-empty-text = 照片会留在原处，您可以重新导入。新图库不包含您的编辑、星级、文件夹和关键字。损坏的文件会保留。
recovery-empty-accept = 使用空图库
recovery-status-repaired = 图库已修复，未发现任何丢失。其中有 { $count } 张照片。损坏的文件保存为 { $path }
recovery-status-replaced = 图库已就绪。损坏的文件保存为 { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = 设置
settings-page-general = 常规
settings-page-appearance = 外观
settings-page-import = 导入
settings-page-metadata = 元数据
settings-page-collaboration = 协作
settings-page-color = 屏幕和打印
settings-page-pen = 手写笔和数位板
settings-page-export = 导出
settings-page-codecs = 编解码器

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability =
    { $status ->
        [built-in] 内置
        [installed] 已安装
        [fallback] 兼容性后备
        [not-offered] 不提供
       *[missing] 缺失
    }
codec-operation =
    { $operation ->
        [opening] 打开
       *[exporting] 导出
    }
codec-provider-built-in = 内置
codec-provider-original-file-copy = 复制原始文件

# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = 自带的 { $provider }

# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC 照片需要带有 HEVC 解码器的 libheif。在 Fedora 上，请从 RPM Fusion 安装 libheif-freeworld；在 Ubuntu 和 Debian 上，请安装 libheif1 和 libheif-plugin-libde265。然后重新启动应用

# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail =
    { $detail ->
        [always-available] 始终可用
        [installed] 已安装
        [jxl-installed] 已安装。不支持动画、CMYK 和专色
        [avif-installed] 已安装。10 位 HDR 导出使用自带的编码器
        [avif-fallback] 兼容性后备：未找到系统的 AV1 编码器。10 位 HDR 导出始终使用自带的编码器
        [dng-copy] DNG 导出会复制原始文件
        [not-offered] 不提供此操作
        [jxl-export-not-offered] 不提供 JPEG XL 导出
        [heic-export-not-offered] 不提供 HEIC 导出
        [raw-export-not-offered] 不提供 RAW 导出。请导出为 JPEG、PNG、TIFF、WebP 或 AVIF
        [video-opening-not-offered] 视频与照片一起保存，由其他程序播放
       *[video-export-not-offered] 不提供视频导出
    }
codec-format-video = 视频

# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG、PNG、TIFF 和 RAW 照片由应用内置支持。HEIC、AVIF、WebP 和 JPEG XL 使用这台计算机上安装的编解码器库，因此能打开哪些照片取决于已安装的内容。Apple ProRAW 使用 Lumenark 自带的 JPEG XL 解码器，不需要 libjxl。安装编解码器后，请点击“重新扫描”。
codec-settings-rescan = 重新扫描
codec-settings-rescan-hint = 重新加载编解码器库，例如在安装新的编解码器之后
codec-settings-rescan-status = 已重新扫描编解码器库
codec-settings-format-header = 格式
codec-settings-operation-header = 操作
codec-settings-status-header = 状态
codec-settings-provider-header = 提供者和说明
settings-page-backup = 备份
settings-page-ai = AI
settings-page-plugins = 插件
settings-page-shortcuts = 快捷键
settings-metadata-creator = 作者和版权
settings-metadata-custom-fields = 自定义字段
settings-metadata-custom-templates = 自定义字段的模板
settings-metadata-sidecars = XMP 附属文件
settings-color-screen = 屏幕的颜色
settings-color-hdr = 高动态范围
settings-color-soft-proof = 软打样
settings-export-defaults-hint = 这些选项与“导出”中的相同。不使用预设导出照片时，会采用这些选项。
language-title = 语言
language-system-default = 系统默认
catalog-label-source = { $autonym } · 原文
catalog-label-ai-draft = { $autonym } · AI 草稿
catalog-label-ai-assisted-reviewed = { $autonym } · AI 辅助 · 已审校
catalog-label-unreviewed = { $autonym } · 未审校
catalog-label-reviewed = { $autonym } · 已审校
language-catalog-not-loaded = 无法加载语言“{ $requested }”。
language-explicit-fallback = “{ $requested }”不可用，正在使用 { $active-name }（{ $active-tag }）。
language-explicit-matched = “{ $requested }”对应 { $active-name }（{ $active-tag }）。
language-system-fallback = 没有与系统语言对应的语言，正在使用 { $active-name }（{ $active-tag }）。

# The button opens the folder where users put language files.
language-open-folder = 打开语言文件夹
language-open-folder-hint = 将语言文件（.ftl）放入此文件夹，即可添加或更正语言，然后重新选择该语言
language-progress = 已翻译 { $total } 条文本中的 { $translated } 条。其余显示为英文。

# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = 无法使用“{ $file }”：{ $technical-details }
language-file-says-english = “{ $file }”仍标明为英文。请更改文件开头以“# lumenark:”开始的各行
language-file-right-to-left = 无法使用“{ $file }”：Lumenark 尚不能显示从右到左的文字
language-file-outdated = “{ $file }”中有 { $count } 条文本不适用于此版本的 Lumenark，将显示为英文。
language-system-effective = 当前语言：{ $active-name }（{ $active-tag }）。
settings-profiles-title = 设置配置
settings-profiles-description = 不同的设置组合，例如分别用于家中和工作室。
settings-start-with = 启动时打开
settings-show-filmstrip = 在照片下方显示胶片条
settings-read-ahead = 预先读取下一张和上一张照片
settings-read-ahead-hint = 照片会打开得更快，但最多需要 1 GB 内存
settings-histogram = 直方图
histogram-brightness = 亮度
settings-show-photo-map = 为带有位置的照片显示地图
settings-map-privacy = 地图来自 OpenStreetMap，该服务可以看到您浏览的区域。不显示地图时，Lumenark 不会与其连接，但仍会显示坐标和地点。
settings-restore-panel-layout = 恢复面板布局
settings-restore-panel-layout-hint = 将照片旁边的面板放回最初的位置
status-panels-restored = 面板已回到最初的位置
settings-interface-title = 界面
settings-reset-interface = 重置界面…
settings-reset-interface-hint = 恢复到首次启动 Lumenark 时的外观
settings-reset-confirmation = 这会重置主题、文字大小、面板及其大小、胶片条、直方图、缩略图大小、启动时打开的模块，并将语言恢复为“系统默认”。未保存的主题更改将会丢失。
settings-reset-preserved = 照片、编辑、已保存的主题、设置配置、快捷键和所有其他设置都会保留。
settings-reset-confirm = 重置
dialog-cancel = 取消
status-interface-reset = 界面已恢复到最初的外观
settings-import-description = 导入照片时的建议选项。您每次都可以更改。
settings-import-photos = 导入照片
settings-new-raw = 新的 RAW 照片
settings-sharpen-new-raw = 默认应用锐化和降噪
settings-sharpen-new-raw-hint = 相机对其 JPEG 照片也会这样处理。降噪强度取决于 ISO 值。图库中已有的照片不会改变。
settings-correct-lens-new-raw = 默认应用镜头校正
settings-correct-lens-new-raw-hint = 使用镜头数据库，或相机保存在照片中的数据。图库中已有的照片不会改变。
settings-watched-folder = 监视的文件夹
settings-files = 文件
settings-tethered-sessions = 联机拍摄

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = 另存为配置…
profile-none = 无
profile-selected-changed = { $name }（已更改）
profile-no-profiles = 尚无配置
profile-save-as = 另存为…
profile-save-as-hint = 用一个名称保存所有设置和面板布局
profile-import = 导入…
profile-import-hint = 从文件添加配置并使用
profile-undo-switch = 撤销切换
profile-undo-switch-hint = 恢复之前的设置
profile-always-start = 始终使用此配置启动
profile-always-start-hint = 之后，只有更新配置才会保留对设置的更改
profile-name-hint = 名称
profile-rename = 重命名
profile-rename-menu = 重命名…
profile-replace = 替换
profile-save = 保存
status-profile-previous-restored = 已恢复之前的设置
status-profile-renamed = 已将配置重命名为“{ $name }”
status-profile-deleted = 已删除配置“{ $name }”
status-profile-start-with = Lumenark 启动时使用配置“{ $name }”
status-profile-start-last = Lumenark 启动时使用上次的设置
error-profile-use = 无法使用配置：{ $technical-details }
profile-rejected-settings = 此版本的 Lumenark 无法使用：{ $names }
error-profile-save = 无法保存配置：{ $technical-details }
status-profile-applied = 正在使用“{ $name }”的设置
status-profile-saved = 已保存配置“{ $name }”
error-profiles-save = 无法保存配置：{ $technical-details }
status-profile-exported = 已导出到 { $path }
error-profile-export = 无法导出配置：{ $technical-details }
error-profile-import = 无法导入配置：{ $technical-details }
status-profile-imported = 已导入配置“{ $name }”
profile-import-missing-header = 以下内容不在这台计算机上，因此保留您自己的设置：

# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path =
    { $kind ->
        [screen-profile] 屏幕的颜色配置文件：{ $path }
        [soft-proof-profile] 软打样的配置文件：{ $path }
        [export-color-profile] 导出的颜色配置文件：{ $path }
        [export-folder] 导出文件夹：{ $path }
        [import-folder] 导入文件夹：{ $path }
        [watched-folder] 监视的文件夹：{ $path }
        [watched-destination] 监视文件夹中照片的目标文件夹：{ $path }
        [tether-folder] 联机拍摄文件夹：{ $path }
       *[profile-import-missing-path-raw] { $path }
    }
profile-update = 更新
profile-update-hint = 将当前设置保存到“{ $name }”
profile-update-disabled-hint = 设置与配置中的相同
profile-more = 更多
profile-export-menu = 导出…
profile-export-hint = 保存为文件，供另一台计算机使用。其中包含您的作者和版权文本以及文件夹名称，但不包含备份设置
profile-delete = 删除
profile-delete-hint = 当前设置保持不变
profile-file-filter = 设置配置

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = 黑场补偿
settings-black-point-compensation-hint = 由于印刷品无法像屏幕那样深，此选项会略微提亮阴影。不使用时，很深的阴影中的细节会丢失。较新配置文件（版本 4）的可感知表始终会这样做。
settings-soft-proof-enabled = 显示照片打印后的效果
settings-soft-proof-no-profile = 配置文件：无
settings-soft-proof-profile = 配置文件：{ $file-name }
settings-soft-proof-profile-hint = 打印机和纸张的 ICC 配置文件，RGB 或 CMYK
file-filter-color-profiles = 颜色配置文件
settings-soft-proof-intent = 渲染方法
rendering-intent =
    { $intent ->
       *[perceptual] 可感知
        [relative-colorimetric] 相对比色
    }
settings-gamut-warning = 色域警告
settings-gamut-warning-hint = 突出显示打印机无法再现的颜色。
settings-watermark-enabled = 导出时添加水印
settings-watermark-enabled-hint = 应用于所有导出。项目的水印优先于此设置。
settings-watermark-text = 文字
settings-watermark-position = 位置
settings-watermark-size = 大小
settings-watermark-size-value = 宽度的 { $scale }
settings-watermark-opacity = 不透明度
settings-watermark-color = 颜色
watermark-position =
    { $position ->
       *[top-center] 顶部居中
        [top-left] 左上
        [top-right] 右上
        [center-left] 左侧居中
        [center] 居中
        [center-right] 右侧居中
        [bottom-left] 左下
        [bottom-center] 底部居中
        [bottom-right] 右下
    }
watermark-color =
    { $color ->
       *[white] 白色
        [black] 黑色
    }

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = 助手更改了图库
status-assistant-changed = 助手更改了 { $count } 张照片
status-assistant-edited-photo = { $author } 编辑了这张照片。您可以撤销
status-assistant-edited-photo-default = 助手编辑了这张照片。您可以撤销
error-assistant-read-edits = 无法读取在别处所做的编辑：{ $technical-details }
error-edited-elsewhere = 这张照片同时在别处被编辑
settings-assistants-title = 助手
settings-assistants-description = 支持 MCP 的助手（例如 Claude）可以导入照片、搜索图库，以及为照片评星和编辑照片。Lumenark 打开时也可以使用。
settings-assistants-allow-changes = 允许更改
settings-assistants-allow-changes-hint = 助手永远无法删除照片或更改原始文件
settings-assistants-install-instructions = 将以下内容添加到助手的 MCP 设置中，然后重新启动助手：
action-copy = 复制
status-assistant-settings-copied = 已复制助手的设置
settings-assistants-privacy = 助手可能会将其看到的内容发送给提供商，包括照片预览。
settings-assistants-show-changes-hint = 助手在此图库中所做的操作
settings-assistants-show-changes = 显示更改…
status-compare-on = 修改前后对比已开启 — 拖动分隔线
status-compare-off = 修改前后对比已关闭

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = 照片
error-open-photo = 无法打开照片：{ $technical-details }
status-opening-photo = 正在打开 { $path }…
status-needs-original = 此操作需要原始文件，它在另一台计算机上，尚未传到这里
error-open-image = 无法打开图像：{ $technical-details }
status-photo-loaded = 已加载：{ $filename }（{ $width }x{ $height }）
status-photo-loaded-foreign-edits = 已加载：{ $filename }（{ $width }x{ $height }）。发现其他程序的编辑：{ $fields }。兼容的全局字段会被导入
opening-report-title =
    { $report-kind ->
       *[develop] { $filename } 的编辑兼容性
        [combined] { $filename } 的导入报告
        [comments] { $filename } 的评论导入问题
    }
status-project-preset-applied = 已应用项目预设“{ $preset-name }”
error-open-compare-photo = 无法打开对比照片：{ $technical-details }
dialog-edits-save-confirm = 无法保存您最近的编辑：{ $technical-details }{ "\u000A\u000A" }要继续并放弃这些编辑吗？
error-file-missing = 文件不存在，或其驱动器未连接：{ $path }
error-photo-missing = 照片不存在，或其驱动器未连接
error-file-changed = 该文件在导入后被其他程序更改：{ $path }
error-project-folder-not-found = 未找到项目“{ $project }”在磁盘上的文件夹：{ $path }。请连接其驱动器，或在项目设置中选择另一个文件夹
error-image-not-in-catalog = 该照片不在目录中：{ $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = 备份已不存在：{ $path }
error-restore-from-itself = 该文件就是目录本身。请选择一个备份
error-damaged-copy = 副本与原始文件不一致
error-would-overwrite-original = 拒绝覆盖原始图像：{ $path }
error-destination-exists = 目标文件已存在：{ $path }
error-destination-required = 相机或存储卡上的照片必须复制到文件夹
error-folder-missing = 此文件夹不存在：{ $path }
error-source-missing = 源文件夹不存在，或其驱动器未连接：{ $path }
error-destination-missing = 目标文件夹不存在，或其驱动器未连接：{ $path }
error-copy-changed = 图库中有这张照片，但其文件不存在或已被更改：{ $path }
error-camera-locked = 相机未显示任何照片。请将其解锁，并在询问时允许访问文件
error-camera-in-use = 其他程序正在使用相机。请关闭显示其照片的程序，然后重新连接
error-camera-not-allowed = 系统不允许访问相机
error-camera-disconnected = 与相机的连接已断开
error-camera-missing = 此相机未连接：{ $camera }。请连接并打开相机，然后继续
error-photo-not-on-camera = 照片已不在相机上
error-job-missing = 此导入已不存在
error-job-running = 此导入已在进行中
error-job-not-startable = 此导入已完成
error-job-version = 此导入由其他版本的应用保存（格式 { $version }）

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = 该项目仍在共享
error-no-camera-jpeg = 这张照片没有相机生成的 JPEG
error-destination-on-camera = 目标文件夹位于相机或存储卡上
error-camera-not-watchable = 只能监视文件夹，不能监视相机
error-relative-destination = 目标文件夹需要完整路径
error-nested-rule = 智能文件夹不能基于另一个智能文件夹
error-no-repair-source = 照片中没有其他足够大的区域。请使用较小的尺寸
error-repair-not-found = 该修复已不存在
error-unknown-denoise-network = 这张照片的降噪由更新版本的应用完成
error-cancelled = 已取消
error-no-subject = 那里没有突出的主体。请将框画得更贴近主体，或使用画笔
error-no-people = 照片中未找到所选内容。人物必须足够大且清晰可见
error-no-faces = 照片中未找到人脸。人脸必须足够大且清晰可见
error-no-sky = 这张照片中未找到天空。请改用画笔或渐变
error-lens-profile-library-full = 镜头配置文件库已达到文件数量或解码大小的上限
error-no-lines = 清晰的线条不够多。请沿墙壁或边缘画几条
error-nothing-to-group = 没有可编组的图层
error-reimport-changed = 重新导入预览之后，附属文件或目录状态发生了变化：{ $path }。请重新预览
error-file-of-other-photo = 该文件属于图库中的另一张照片：{ $path }
error-different-file = 内容不同，因此这不是同一张照片：{ $path }
error-different-kind = RAW 文件不能与其他格式互相替换：{ $path }
error-preset-missing = 编辑预设“{ $preset }”已不存在
error-camera-ambiguous = 连接了多台此型号的相机：{ $camera }。请只连接要使用的那台
error-not-a-brush = 蒙版组件 { $index } 不是画笔
error-mask-index-out-of-bounds = 蒙版组件索引 { $index } 超出范围
error-layer-not-found = 未找到图层：{ $layer }
error-not-a-group = 图层 { $layer } 不是组
error-merged-not-added = 合并的照片已保存，但无法添加到图库：{ $technical-details }（{ $path }）
error-camera-reported = 相机报告错误：{ $technical-details }
error-job-store = 无法保存导入进度：{ $technical-details }
error-job-damaged = 此导入的文件已损坏：{ $technical-details }
error-network = AI 网络失败：{ $technical-details }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file =
    无法使用模板文件：{ $problem-kind ->
        [no-templates-to-export] 没有可导出的模板
        [export-serialization] { $technical-details }
        [import-json-parse] { $technical-details }
        [import-deserialization] { $technical-details }
        [not-json-object] 该文件不是 JSON 对象
        [no-valid-format] 该文件没有有效的格式
        [wrong-file-kind] 这是其他类型的文件
        [no-valid-version] 该文件没有有效的版本
        [unsupported-version] 不支持图层模板文件版本 { $problem-version }，应为 { $problem-expected }
        [no-template-array] 该文件没有模板数组
        [no-templates] 该文件不包含模板
        [template-not-object] 模板 { $problem-index } 不是 JSON 对象
        [template-unknown-fields] 模板 { $problem-index } 有未知或缺少的字段
        [name-empty-or-whitespace] 模板 { $problem-index } { $problem-name-debug }：名称为空或首尾有空格
        [source-size-invalid] 模板 { $problem-index } { $problem-name-debug }：源尺寸必须是有限的正数
        [mask-image]
            模板 { $problem-index } { $problem-name-debug }：{ $mask-kind ->
                [no-image] 主体蒙版没有图像
                [not-an-object] 主体蒙版图像不是对象
                [no-valid-width] 主体蒙版没有有效的宽度
                [no-valid-height] 主体蒙版没有有效的高度
                [invalid-dimensions] 主体蒙版尺寸无效 { $mask-width }×{ $mask-height }
                [no-valid-runs] 主体蒙版没有有效的游程
                [incomplete-run] 主体蒙版的游程不完整
                [invalid-value] 主体蒙版的值无效
                [invalid-run-length] 主体蒙版的游程长度无效
                [too-large] 主体蒙版过大
                [runs-dont-match-dimensions] 主体蒙版的游程与其尺寸不符
                [expanded-masks-too-large] 展开后的蒙版过大
                [expanded-masks-exceed-limit] 展开后的主体蒙版超过 64 MiB
               *[mask-image-raw] { $technical-details }
            }
        [edit-graph-parse] 模板 { $problem-index } { $problem-name-debug }：{ $technical-details }
        [settings-outside-layers] 模板 { $problem-index } { $problem-name-debug }：编辑图包含图层堆栈以外的设置
        [no-layers] 模板 { $problem-index } { $problem-name-debug }：模板不包含图层
        [layer-count-mismatch] 模板 { $problem-index } { $problem-name-debug }：图层数量与编辑图不符
        [edit-graph-validation] 模板 { $problem-index } { $problem-name-debug }：{ $technical-details }
       *[template-file-raw] { $technical-details }
    }
error-look-file = 无法使用“{ $name }”：{ $technical-details }
error-lens-profile-file = 无法将“{ $name }”用作镜头配置文件：{ $technical-details }
error-invalid-parameter = 参数无效：{ $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = 无法解码图像 { $path }：{ $technical-details }
error-image-heif = 无法打开 { $path }：{ $technical-details }
error-image-codec = 对 { $path }（{ $format }）执行 { $operation } 失败：{ $technical-details }
error-image-unsupported-format = 不支持的图像格式：{ $format }
error-image-lens-correction = 镜头校正超出支持的数值范围
error-image-io = 读写错误：{ $technical-details }
error-image-invalid-dimensions = 图像尺寸无效：{ $width }x{ $height }
error-image-raw = 无法读取 RAW 文件 { $path }：{ $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 请选择 2 到 { $count } 张照片
error-merge-not-raw = 只能合并 RAW 照片。{ $name } 不是 RAW
error-merge-other-camera = { $name } 来自另一台相机
error-merge-other-size = { $name } 的尺寸不同
error-merge-unknown-exposure = { $name } 没有曝光信息
error-merge-other-scene = { $name } 拍摄的内容与其他照片不同
error-merge-same-exposure = 这些照片的曝光相同
error-merge-other-focal-length = { $name } 使用了不同的焦距拍摄
error-merge-no-overlap = { $name } 与其他照片的重叠不足
error-merge-moved = 这些照片无法拼合。相机可能在拍摄之间移动了位置
error-merge-write = 无法保存合并的照片：{ $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = 数据库错误：{ $technical-details }
error-catalog-not-found = 在此路径未找到目录：{ $path }
error-catalog-unsupported-version = 目录的架构版本 { $found } 高于支持的版本 { $supported }
error-catalog-name-exists = 此处已使用名称 { $name }
error-catalog-entry-not-found = 目录中未找到该文件夹或关键字
error-catalog-inside-itself = 不能将任何内容移动到其自身之中
error-catalog-smart-folder = 智能文件夹只包含符合其规则的照片
error-catalog-project-nesting = 项目必须位于顶层，不能移动到文件夹中
error-catalog-rule = 无法读取或写入智能文件夹的规则：{ $technical-details }
error-catalog-invalid-keyword = 关键字需要一个不含 / 的名称
error-catalog-damaged = 目录已损坏：{ $technical-details }
error-catalog-invalid-comment = 评论无效：{ $technical-details }
error-catalog-edits-serialization = 无法读取或写入编辑：序列化错误：{ $technical-details }
error-catalog-edits-unsupported-edit-version = 无法读取或写入编辑：编辑使用格式版本 { $found }，但此应用最高支持 { $supported }
error-catalog-edits-unsupported-capture-time-version = 无法读取或写入编辑：拍摄时间信息使用版本 { $found }，但此应用支持 { $supported }
error-catalog-edits-invalid-capture-time-details = 无法读取或写入编辑：拍摄时间信息无效：{ $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = 无法使用模板：序列化错误：{ $technical-details }
error-template-unsupported-edit-version = 无法使用模板：编辑使用格式版本 { $found }，但此应用最高支持 { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = 搜索照片失败：{ $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = 使用 AI 放大
print-enlarge-hint = 对于像素少于打印所需的照片，由这台计算机上的网络生成新的细节，宽度最多放大到四倍。有显卡时每张照片需要几秒，没有显卡时需要几分钟。预览中不会显示效果
print-enlarge-count = 将放大 { $count } 张照片
print-enlarge-none = 所有照片的像素都足以用于此打印
print-progress-photo = 第 { $current } 张照片，共 { $total } 张
print-progress-photo-part = 第 { $current } 张照片，共 { $total } 张，{ $percent }%
print-progress-pages = 正在准备页面
print-cancel = 取消
print-cancel-hint = 停止，不打印也不写入文件

# A button in the status bar. It stops preparing the current print.
print-stop = 停止打印
print-stopping = 正在停止…
status-print-saved = 已保存到 { $path }
status-print-sent = 已发送到 { $printer }
status-print-stopped = 打印已停止
error-print = 打印失败：{ $technical-details }
error-printer-list = 无法列出打印机：{ $technical-details }

# The question when the app is closed while a print is prepared.
closing-print-title = 仍在准备打印
closing-print-waiting = Lumenark 会在打印后关闭
closing-print-hint = 如果现在停止，则不会打印或保存任何内容。

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = 目录备份
backup-content = 备份包含您的图库、所有编辑、预设和设置，还包含导入的外观、相机和镜头配置文件、插件以及您选择的颜色配置文件，但不包含照片本身。
backup-file-filter-catalogs = 目录

# { $interval } is a stable BackupInterval key.
backup-interval-name =
    { $interval ->
        [always] 每次
        [daily] 每天一次
        [weekly] 每周一次
       *[never] 从不
    }
backup-interval-hint = 仅在上次备份后有更改时

# { $kind } is a stable BackupKind key.
backup-kind-name =
    { $kind ->
        [on-exit] 关闭时
        [manual] 手动
        [before-restore] 恢复之前
       *[before-update] 更新之前
    }

# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name =
    { $kind ->
        [look] 外观
        [camera-profile] 相机配置文件
       *[plugin] 插件
    }

# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = 关闭时询问
backup-ask-me = 询问
backup-and-keep = 并保留
backup-keep-hint = 较早的备份会被删除，但您在此手动创建的除外
backup-folder-button = 文件夹…
backup-folder-hint = 请选择另一个驱动器上的文件夹，以防此驱动器出现故障
backup-default-folder = 默认
backup-back-up-now = 立即备份
backup-no-backups = 此文件夹中没有备份。
backup-restore-button = 恢复…
backup-restore-from-file = 从文件恢复…
backup-restore-from-file-hint = 例如在更换到另一台计算机之后
backup-restore-page-button = 恢复备份…
backup-progress = 正在备份目录…
backup-restoring-progress = 正在恢复目录…
backup-update-progress = 更新图库之前正在备份…
backup-status-backed-up = 已备份到 { $path }
backup-status-updated = 图库已针对此版本更新。备份位于 { $path }
backup-close-hub-recovery = 请在关闭 Lumenark 之前保存 Hub 的恢复代码
backup-catalog-restore-hint = 请恢复一个备份以继续。损坏的目录会保留。

# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update =
    { $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-closing =
    { $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-create =
    无法备份目录：{ $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-list =
    无法读取备份文件夹：{ $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-restore =
    目录未恢复：{ $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-catalog-open-status =
    目录不可用，编辑将不会保存：{ $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-catalog-open-problem =
    无法打开目录：{ $kind ->
        [restore-from-itself] 该文件就是目录本身。请选择一个备份
        [backup-missing] 备份已不存在：{ $path }
        [damaged-copy] 副本与原始文件不一致
        [catalog-unsupported-version] 目录的架构版本 { $found } 高于支持的版本 { $supported }
        [catalog-not-found] 在此路径未找到目录：{ $path }
        [catalog-in-use] 目录正在使用中
        [catalog-damaged] 目录已损坏：{ $technical-details }
       *[raw] { $technical-details }
    }
closing-backup-question = 关闭前要备份目录吗？
closing-backup-accept = 备份并关闭
closing-backup-without = 不备份直接关闭
closing-backup-failed-title = 目录未备份
closing-backup-close-anyway = 仍然关闭
closing-export-title = 仍在导出照片
closing-export-waiting-current = Lumenark 会在当前照片完成后关闭
closing-export-waiting = Lumenark 会在导出后关闭
closing-export-hint = 如果现在停止，下次可以继续导出其余照片。
closing-work-finish = 完成后关闭
closing-work-stop = 停止并关闭
closing-work-cancel-hint = 不关闭
updating-failed-title = 图库未备份
updating-warning = 此版本的 Lumenark 需要更新您的图库。更新后旧版本将无法打开它，没有备份就无法恢复。
updating-continue = 不备份直接更新
updating-close = 关闭 Lumenark

# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = 要恢复 { $name } 吗？
backup-restore-list-question = 要恢复 { $time } 的备份吗？
backup-restore-question-text = 图库和所有编辑都会恢复到当时的状态。此后的更改将会丢失，除非您恢复现在创建的备份。照片文件不会改变。导入历史会被清除，包括未完成的导入。
backup-restore-accept = 恢复
backup-restore-with-settings = 同时恢复设置和预设
backup-restore-with-settings-hint = 还会添加缺失的颜色配置文件（ICC）。备份设置保持不变
backup-restore-missing-add-ons = 缺失的外观、相机配置文件和插件始终会被添加。

# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary =
    目录已恢复，包含 { $count } 张照片{ $damaged-kind ->
        [zero] { "" }
       *[nonzero] 。损坏的目录保存为 { $damaged }
    }{ $settings-kind ->
        [missing] 。备份中没有设置和预设
       *[other] { "" }
    }{ $problem-kind ->
        [none] { "" }
       *[present] 。{ $problem }
    }{ $added-kind ->
        [zero] { "" }
       *[nonzero] 。已添加 { $added } 个外观、配置文件或插件
    }
backup-settings-restore-failed = 设置和预设未恢复：{ $technical-details }
backup-add-ons-title = 部分照片的外观可能不同
backup-add-ons-missing-label = 照片使用了以下内容，但它们不在这台计算机上：
backup-add-ons-missing-help = 请在“修改”的“外观”中导入外观和相机配置文件，并在设置中安装插件。照片的编辑会保留，之后外观会恢复原样。
backup-add-ons-failed-label = 以下内容在备份中已损坏，或无法保存：
backup-add-ons-other-versions-label = 这些插件已安装其他版本，并保留了该版本：
backup-add-on-failure-look-list = 外观列表
backup-add-on-failure-plugin-disabled-list = 已停用插件的列表

# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }，{ $second }
backup-add-on-list-many = { $first }，{ $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = 技术详细信息：{ $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue =
    { $property }：{ $kind ->
        [invalid-value] 值无效
        [out-of-range] 超出支持的范围
        [duplicate-property] 属性重复
        [unsupported-process-version] 不支持的处理版本
        [missing-process-version] 缺少处理版本
        [conflicting-settings] 设置互相冲突
        [native-graph-present] 优先使用 Lumenark 自身的编辑图
        [catalog-conflict] 目录中的编辑需要明确确认
       *[unsupported-field] 不支持的编辑字段
    }{ $value-kind ->
        [zero] { "" }
       *[nonzero] （{ $value }）
    }

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count } 个视频
status-photo-and-video-count = { $photos } 张照片和 { $videos } 个视频

# Generic action labels shared by several Library dialogs.
action-save = 保存
action-add = 添加
action-delete = 删除
action-edit = 编辑
action-remove = 移除
action-replace = 替换
action-rename = 重命名
action-change = 更改
action-stop = 停止
action-merge = 合并
library-stopping = 正在停止…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = 无法读取图库：{ $technical-details }
library-error-change = 无法更改图库：{ $technical-details }
library-status-opening-video = 正在视频播放器中打开 { $filename }…
library-status-removed-from-folder = 已从文件夹移除：{ $count } 张照片
library-status-keyword-removed = 已移除关键字：{ $count } 张照片
library-not-available = 图库不可用。您仍可以打开单张照片。
library-open-photo = 打开照片…
library-no-match = 没有符合筛选条件的照片。
library-no-photos-here = 这里没有照片。请将照片拖到文件夹上以添加。
library-empty = 您的图库是空的
library-import-photos = 导入照片…
library-copy-badge = 副本 { $variant }
library-new-feedback-badge = 💬 { $count } 条新评论
library-missing = 缺失
library-open = 打开
library-export = 导出…
library-export-hint = 导出所选照片
library-edits-menu = 编辑
library-edits-menu-hint = 复制和粘贴编辑、使用预设或重置
library-folders-menu = 文件夹
library-change-capture-time = 更改拍摄时间…
library-change-capture-time-hint = 用于相机时钟不准确的情况
library-remove-from-library = 从图库移除…
library-delete-from-disk = ⚠ 从磁盘删除…
library-delete-from-disk-hint = 将原始文件、XMP 附属文件和 RAW+JPEG 配套文件移到系统回收站。这不仅仅是从目录中移除
library-open-hint-video = 在系统的默认播放器中播放此视频
library-open-hint-awaited = 显示这张照片的预览
library-open-hint-edit = 编辑这张照片
library-no-preview = 无预览
library-missing-codec-heic =
    { $os ->
        [linux] HEIC 照片需要带有 HEVC 解码器的 libheif。在 Fedora 上，请从 RPM Fusion 安装 libheif-freeworld；在 Ubuntu 和 Debian 上，请安装 libheif1 和 libheif-plugin-libde265。然后重新启动应用
        [windows] HEIC 照片需要 Microsoft Store 中的“HEIF Image Extensions”和“HEVC Video Extensions”。然后重新启动应用
        [macos] HEIC 照片需要系统的 HEVC 解码器。然后重新启动应用
       *[other] 此系统无法打开 HEIC 照片
    }
library-missing-codec-avif =
    { $os ->
        [linux] AVIF 照片需要带有 AV1 解码器的 libheif。请安装 libheif 及其 AV1 解码器插件（软件包名称因发行版而异）。然后重新启动应用
        [windows] AVIF 照片需要安装带有 AV1 解码器的 libheif。然后重新启动应用
        [macos] AVIF 照片需要安装带有 AV1 解码器的 libheif。然后重新启动应用
       *[other] AVIF 照片需要安装带有 AV1 解码器的 libheif。然后重新启动应用
    }
library-missing-codec-jxl =
    { $os ->
        [linux] JPEG XL 照片需要 libjxl。在 Fedora 上，请安装 libjxl；在 Ubuntu 和 Debian 上，请安装 libjxl0.7 或 libjxl0.11。然后重新启动应用
        [windows] JPEG XL 照片需要 libjxl。请安装适用于您操作系统的 JPEG XL 库，然后重新启动应用
        [macos] JPEG XL 照片需要 libjxl。请安装 JPEG XL 库，例如使用 Homebrew。然后重新启动应用
       *[other] JPEG XL 照片需要 libjxl。请安装适用于您操作系统的 JPEG XL 库，然后重新启动应用
    }
library-missing-codec-webp-decode =
    { $os ->
        [linux] WebP 照片需要 libwebp。在 Fedora 上，请安装 libwebp；在 Ubuntu 和 Debian 上，请安装 libwebp7。然后重新启动应用
        [windows] WebP 照片需要 libwebp。请安装适用于您操作系统的 WebP 库，然后重新启动应用
        [macos] WebP 照片需要 libwebp。请安装 WebP 库，例如使用 Homebrew。然后重新启动应用
       *[other] WebP 照片需要 libwebp。请安装适用于您操作系统的 WebP 库，然后重新启动应用
    }
library-missing-codec-webp-export =
    { $os ->
        [linux] WebP 导出需要 libwebp 和 libwebpmux。在 Fedora 上，请安装 libwebp；在 Ubuntu 和 Debian 上，请安装 libwebp7 和 libwebpmux3。然后重新启动应用
        [windows] WebP 导出需要 libwebp 和 libwebpmux。请安装适用于您操作系统的这两个 WebP 库，然后重新启动应用
        [macos] WebP 导出需要 libwebp 和 libwebpmux。请安装这两个 WebP 库，例如使用 Homebrew。然后重新启动应用
       *[other] WebP 导出需要 libwebp 和 libwebpmux。请安装适用于您操作系统的这两个 WebP 库，然后重新启动应用
    }
library-not-for-videos = 此功能仅适用于照片。双击视频即可播放
library-back-to-grid = 返回网格（Esc）
library-no-reference-photo = 没有参考照片
library-loading = 正在加载…
library-reference = 参考
library-candidate = 候选
library-previous-candidate = 上一张候选照片（向左箭头键）
library-next-candidate = 下一张候选照片（向右箭头键）
library-right-filename = 右侧：{ $filename }
library-no-photo-selected = 未选择照片
library-back-to-grid-button = 返回网格
library-previous-photo = 上一张照片（向左箭头键）
library-next-photo = 下一张照片（向右箭头键）
library-position-of = 第 { $position } 张，共 { $total } 张
library-grid = 网格
library-error-compare-preview = 无法更新对比预览：{ $technical-details }
library-error-preview-update = 无法更新预览：{ $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = 监视文件夹…
library-watch-folder-hint = 文件夹中一出现新照片就立即导入，例如在使用已连接的相机拍摄时
library-find-similar = 查找相似照片…
library-find-similar-hint = 比较当前显示的照片的外观，例如用于查找较小的副本。每张照片都会读取一次，可能需要很长时间，但在您决定之前不会有任何更改
library-all-photos = 所有照片
library-unsorted = 不在任何文件夹中
library-projects = 项目
library-folders = 文件夹
library-keywords = 关键字
library-projects-empty = 创建项目以归纳一组作品。
library-folders-empty = 创建文件夹，然后将照片拖到上面。
library-keywords-empty = 选择照片即可添加关键字。
library-project-settings-title = 项目设置
library-default-develop-preset = 默认编辑预设
library-default-develop-preset-hint = 在此项目中打开没有编辑的照片时应用
library-export-preset = 导出预设
library-export-preset-hint = 导出此项目的照片时应用
library-project-disk-folder = 磁盘上的文件夹
library-project-disk-folder-hint = 用于存放此项目的文件，例如新照片和导出文件。已有的文件会留在原处
library-project-disk-folder-none = 无。请选择文件夹或输入其路径
library-project-disk-folder-note = 其中只包含文件。编辑、星级和关键字保存在图库中，因此文件夹的副本不包含这些内容。
library-project-originals-name = 新照片的子文件夹
library-project-exports-name = 导出文件的子文件夹
library-project-folder-used = 此文件夹属于项目“{ $project }”、位于其文件夹内，或包含其文件夹。请选择另一个文件夹。
library-project-folder-names = 两个子文件夹需要不同的名称，且不能包含 / 或 : 等字符
library-project-folder-missing = 此文件夹及其上级文件夹不存在，或其驱动器未连接。
library-project-folder-relative = 请输入文件夹的完整路径。
library-project-folder-on-camera = 此文件夹位于相机或存储卡上。请选择这台计算机或其他驱动器上的文件夹。
library-project-folder-failed = 无法创建文件夹：{ $technical-details }
library-project-folder-lost = 未找到此项目的文件夹，可能是其驱动器未连接。如果文件夹已移动或重命名，请选择新位置并保存：内容相同的照片会在那里重新找到。
library-project-all-inside = 此项目的所有照片都存放在其中
library-project-elsewhere = { $total } 张照片中有 { $count } 张存放在其他位置
library-show-them = 显示这些照片
library-only-elsewhere = 仅显示位于项目磁盘文件夹之外的照片
library-show-all-again = 全部显示
library-status-already-in = 已在 { $name } 中
library-status-added-to = 已将 { $count } 张照片添加到 { $name }
library-delete-smart-folder-title = 要删除智能文件夹 { $name } 吗？
library-delete-smart-folder-text =
    { $shared ->
        [yes] 所有照片都会留在图库中。此文件夹在这里不再同步，但仍保留在 Hub 和其他计算机上。在关闭 Lumenark 之前，您可以撤销此操作。
       *[no] 所有照片都会留在图库中。在关闭 Lumenark 之前，您可以撤销此操作。
    }
library-delete-folder-title = 要删除文件夹 { $name } 吗？
library-delete-folder-text =
    { $shared ->
        [yes] 其子文件夹也会被删除。所有照片都会留在图库中。此文件夹在这里不再同步，但仍保留在 Hub 和其他计算机上。在关闭 Lumenark 之前，您可以撤销此操作。
       *[no] 其子文件夹也会被删除。所有照片都会留在图库中。在关闭 Lumenark 之前，您可以撤销此操作。
    }
library-delete-keyword-title = 要删除关键字 { $name } 吗？
library-delete-keyword-text = 此关键字及其下级关键字会从所有照片中移除。照片会留在图库中。在关闭 Lumenark 之前，您可以撤销此操作。
library-folders-hint = 文件夹只存在于 Lumenark 中。一张照片可以位于多个文件夹中，其文件永远不会被移动
library-keywords-hint = 搜索上级关键字时，也会找到带有下级关键字的照片
library-header-menu-hint = 更改下方所选的内容
library-header-menu-disabled-hint = 请先在下方选择内容
library-new-folder-hint = 新建文件夹
library-new-keyword-hint = 新建关键字
library-shared-project-locked = 您无权更改此共享项目
library-shared-project-menu = 共享项目…
library-invite-members = 邀请和成员…
library-members = 成员…
library-sync-now = 立即同步
library-stop-sharing = 停止共享…
library-leave = 退出项目…
library-share = 共享…
library-edit-rule = 编辑规则
library-project-settings-menu = 项目设置…
library-import-into-folder = 导入到文件夹…
library-new-subfolder = 新建子文件夹
library-new-keyword-inside = 新建下级关键字
library-move-to = 移动到
library-top-level = 顶层
library-merge-into = 合并到
library-merge-into-hint = 在所有照片中用另一个关键字替换此关键字
library-delete-menu = 删除…
library-none-choice = — 无 —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = 搜索
library-at-least = 至少
library-flag-picks = 选中的照片
library-flag-none = 无旗标
library-flag-rejects = 排除的照片
library-flag-pick = 选中
library-flag-reject = 排除
library-date-from = 从
library-date-to = 至
library-any-time = 任何时间
library-last-days = 最近 { $days } 天
library-any-camera = 任何相机
library-any-lens = 任何镜头
library-selected-cameras = { $count } 台相机
library-selected-lenses = { $count } 支镜头
library-clear-filter = 清除筛选
library-shown-selected = 显示 { $shown } 张，共 { $total } 张，已选择 { $selected } 张
library-select-all = 全选
library-select-none = 取消全选
library-save-as-smart-folder = 存为智能文件夹
library-save-as-smart-folder-hint = 始终包含当前显示的照片以及符合条件的新照片的文件夹
library-rule-of = { $name } 的规则：
library-rule-hint = 请在左侧选择文件夹或关键字，并在上方设置筛选。
library-save-rule = 保存规则
library-save-rule-disabled-hint = 智能文件夹不能基于另一个智能文件夹
library-match-all = 全部
library-match-all-hint = 必须满足所有条件（与）
library-match-any = 任一
library-match-any-hint = 满足任一条件即可（或）
library-photo-size-hint = 照片的大小
library-second-window-hint = 在另一个屏幕上放大显示所选照片
library-second-window = 第二窗口
library-focus-mode-hint = 仅显示照片，不显示面板
library-focus-mode = 专注模式
library-select-photo-first = 请先选择一张照片
library-compare = 对比
library-compare-hint = 并排对比两张照片
library-loupe = 放大
library-loupe-hint = 放大显示所选照片
library-grid-hint = 显示小照片
library-date-hint = 年-月-日
library-color-label =
    { $color ->
        [red] 红色
        [orange] 橙色
        [yellow] 黄色
        [green] 绿色
        [blue] 蓝色
        [purple] 紫色
       *[magenta] 洋红
    }

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = 选择照片即可评星或添加到文件夹。
library-double-click-hint = 双击照片即可编辑，双击视频即可播放。
library-edits-menu-button = 编辑 ⏷
library-folders-menu-button = 文件夹 ⏷
library-shared-no-edit = 您无权编辑共享项目中的部分照片。
library-suggest-keywords = 建议关键字
library-suggest-keywords-hint = 让 AI 为所选照片查找关键字
library-file-missing = 文件不存在
library-file = 文件
library-jpeg = JPEG
library-taken = 拍摄时间
library-size = 大小

# An example of a keyword below another one.
library-keyword-example-hint = 地点/意大利
library-keyword-remove-hint = { $path }{ "\u000A" }点击即可移除
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name }（{ $count }）✖
library-new-folder-button = + 新建文件夹
library-remove-from-folder = 从此文件夹移除
library-remove-from-folder-hint = 照片会留在图库和其他文件夹中

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = 更改 { $count } 张照片的拍摄时间
library-capture-time-originals-stay = 原始文件保持不变。
library-capture-time-local-unchanged = 当地日期和时间的值保持不变。
library-unknown = 未知
library-new-utc-offset = 新的 UTC 时差：{ $offset }
library-capture-time-restore-original = 恢复原始文件中的值，包括其时差和时区。
library-capture-time-offset-error = 请输入 +02:00 或 -05:30 形式的时差，或留空
library-capture-time-exact-error = 请输入 2025-12-31 18:30:00 形式的日期和时间
library-reset-to-original = 恢复为原始值
library-move-by-amount = 按时长移动
library-move-by-amount-hint = 例如在旅行时使用了错误的时区
library-later = 推后
library-earlier = 提前
library-days = 天
library-hours = 小时
library-minutes = 分钟
library-seconds = 秒
library-exact-time-of-photo = 输入一张照片的准确时间
library-exact-time-hint = 例如照片中时钟的时间，或另一台相机的时间
library-others-move-same = 其他照片会移动相同的时长。
library-year-month-day-hours-minutes = 年-月-日 时:分
library-change-utc-offset = 更改 UTC 时差
library-change-utc-offset-hint = 例如 +02:00 或 -05:30。不会转换以名称表示的时区。
library-offset-empty-hint = 时差未知时请留空。当地时间保持不变。
library-same-offset-all = 所有选定的照片都会应用相同的时差。
library-previous-photo-hint = 上一张照片
library-next-photo-hint = 下一张照片
library-photo = 照片
library-now = 现在
library-new = 新
library-stays-as-it-is = 保持不变
library-and-more = 另有 { $count } 张
library-no-time-to-change = 没有可更改的时间，因此保持不变：{ $count } 张照片
library-status-capture-time-changed = 已更改拍摄时间：{ $count } 张照片
library-status-capture-time-offset-changed = 已更改拍摄时间的时差：{ $count } 张照片
library-status-capture-time-reset = 已重置拍摄时间：{ $count } 张照片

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
        [offset-zone] { $time } — { $offset }，{ $zone }
        [provenance]
            { $time } — { $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根据文件修改时间估算
                [edited] 已编辑
               *[legacy] 来自旧版本
            }
        [offset-provenance]
            { $time } — { $offset }，{ $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根据文件修改时间估算
                [edited] 已编辑
               *[legacy] 来自旧版本
            }
        [zone-provenance]
            { $time } — { $zone }，{ $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根据文件修改时间估算
                [edited] 已编辑
               *[legacy] 来自旧版本
            }
       *[offset-zone-provenance]
            { $time } — { $offset }，{ $zone }，{ $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根据文件修改时间估算
                [edited] 已编辑
               *[legacy] 来自旧版本
            }
    }

# Library comment thread. Author names and comment bodies are user content.
library-comments = 评论
library-comments-multiple = 评论需要逐张编辑。请选择一张照片以阅读和撰写评论。
library-comments-video = 此版本不支持对视频评论。
library-no-comments-yet = 尚无评论。
library-comment-signed-hint = 新评论会署名为“{ $author }”。可以在“协作”设置中更改名称。
library-write-comment = 撰写评论
library-delete-comment-question = 要删除此评论吗？
library-status-comment-added = 已添加评论
library-status-comment-saved = 已保存评论
library-status-comment-deleted = 已删除评论

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field =
    { $field ->
        [title] 标题
        [caption] 说明
        [creator] 作者
       *[copyright] 版权
    }
library-description-field-in-text =
    { $field ->
        [title] 标题
        [caption] 说明
        [creator] 作者
       *[copyright] 版权
    }
library-gps-location-in-text = GPS 位置
library-custom-field = 自定义字段
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = 移除{ $field }
library-status-description-changed =
    已更改{ $field-kind ->
        [fixed]
            { $field ->
                [title] 标题
                [caption] 说明
                [creator] 作者
                [location] GPS 位置
               *[copyright] 版权
            }
        [custom] “{ $name }”
       *[custom-missing] 自定义字段
    }：{ $count } 张照片
library-remove-field-question = 要移除 { $count } 张照片的{ $field }吗？
library-replace-field-question = 要替换 { $count } 张照片的{ $field }吗？
library-description-question-text = 其中一些照片已有内容。
library-fill-creator-copyright = 填写作者和版权
library-fill-creator-copyright-hint = 在缺少作者和版权的照片中使用设置中的文本
library-status-creator-copyright-changed = 作者和版权：已更改 { $count } 张照片
library-custom-fields-button = 自定义字段…
library-custom-fields-hint = 为其他信息添加字段，例如客户或作业编号
library-fill-in-menu = 填写 ⏷
library-fill-in-hint = 为尚无内容的自定义字段使用模板
library-status-template-nothing = { $name }：没有可填写的内容
library-status-template-changed = { $name }：已更改 { $count } 张照片
library-error-gps-location = 这不是 GPS 位置：请使用 48.505, 2.26 形式的度数
library-different-values = 值不同
library-location-hint = 例如 48.505, 2.26
library-error-find-photos-without-metadata = 无法查找没有元数据的照片：{ $technical-details }
library-error-read-photos-metadata = 无法读取照片的元数据：{ $technical-details }
library-template-added-hint = 会添加到没有作者或版权的导入照片中。
library-your-name-hint = 您的姓名
library-copyright-hint = © { "{year}" } 您的姓名
library-year-hint = { "{year}" } 代表照片的拍摄年份。

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = 合并为 HDR…
library-merge-to-hdr-hint = 将同一场景中不同曝光的 RAW 照片合成一张。合成的照片在亮部和暗部都有细节，并可以像 RAW 照片一样编辑
library-merge-to-panorama = 合并为全景图…
library-merge-to-panorama-hint = 将互相重叠的 RAW 照片合成一张宽幅照片，并可以像 RAW 照片一样编辑
library-status-merge-wait = 请等待其他照片合并完成
library-status-merge-select-two = 请至少选择两张不同的照片
library-merge-title =
    将 { $count } 张照片合并为{ $kind ->
        [hdr] { " " }HDR
       *[panorama] 全景图
    }
library-merge-saved-as = 结果会以 DNG 文件的形式保存在照片旁边。原来的照片保持不变。
library-merge-problem-raw-only = 只能合并 RAW 照片
library-merge-problem-too-many = 最多选择 { $max } 张照片
library-merge-problem-cameras = 照片来自不同的相机
library-status-merging = 正在合并照片…
library-status-merging-stopped = 合并已停止
library-error-merge = 无法合并照片：{ $technical-details }
library-merge-progress = 正在合并照片
library-hdr-description = 新照片看起来与中间曝光的照片相同，但保留了亮部和暗部的细节。在“修改”中降低“曝光”并提高“阴影”即可显示这些细节。
library-hdr-align = 对齐照片
library-hdr-align-hint = 适用于未使用三脚架拍摄的照片
library-hdr-remove-movement = 消除移动
library-hdr-remove-movement-hint = 在有物体移动的地方只使用一张照片，例如人物或树叶
library-panorama-description = 照片必须互相重叠（最好达到三分之一），并在同一位置拍摄。顺序无关紧要。
library-projection = 投影
library-projection-name =
    { $projection ->
        [automatic] 自动
        [perspective] 透视
        [cylinder] 圆柱
       *[sphere] 球面
    }
library-projection-hint =
    { $projection ->
        [automatic] 根据照片的视野范围选择投影
        [perspective] 所有直线都保持笔直。适合较窄的视野
        [cylinder] 垂直线保持笔直。适合较宽的视野
       *[sphere] 适合又宽又高的视野，直至全方位
    }
library-panorama-crop = 裁剪空白边缘
library-panorama-crop-hint = 全景图的边缘不是平直的。不使用此选项时，周围的空白部分为黑色
library-status-merged =
    已合并为 { $name }{ $not-aligned-kind ->
        [zero] { "" }
       *[nonzero] 。{ $not-aligned } 张照片无法对齐
    }

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = 查找缺失的文件…
library-find-missing-file-hint = 选择文件现在的位置。以相同方式移动的其他缺失照片也会一并找到
library-search-folder-button = 在文件夹中搜索缺失的文件…
library-search-folder-hint = 按名称和内容，在文件夹及其子文件夹中查找图库的所有缺失文件
library-missing-files = 缺失的文件：{ $count }
library-missing-files-hint = 这些文件已被移动、重命名或删除，或其磁盘未连接
library-show-only-these = 仅显示这些
library-status-wait-search-import = 请等待当前的搜索或导入完成
library-status-looking-for-missing = 正在查找缺失的文件…
library-error-check-files = 无法检查文件：{ $technical-details }
library-error-no-file-found = 未找到任何文件：{ $technical-details }
library-stop-search = 停止搜索
library-progress-of = { $done } / { $total }
library-status-search-result =
    { $state ->
        [stopped] 搜索已停止
       *[finished] 搜索已完成
    }：重新找到 { $found } 张照片{ $companions-kind ->
        [zero] { "" }
       *[nonzero] ，{ $companions } 个 RAW 照片的 JPEG
    }{ $missing-kind ->
        [zero] { "" }
       *[nonzero] ，仍缺失 { $missing } 张
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 张无法读取
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-find-file-dialog-title = 查找 { $name }
library-search-folder-dialog-title = 在文件夹中搜索缺失的文件

# Library RAW+JPEG pairs.
library-combine-pairs = 组合 RAW 和 JPEG
library-combine-pairs-hint = 名称相同的所选 RAW 和 JPEG 或 HEIC 照片，如果位于同一文件夹或拍摄于同一时间，会组合为一张照片。文件留在原处
library-separate-pairs = 分离 RAW 和 JPEG
library-separate-pairs-hint = JPEG 成为单独的照片，具有相同的元数据，但没有编辑
library-error-find-pairs = 无法查找 RAW 和 JPEG 组合：{ $technical-details }
library-status-pairs-not-combined-copies = 未组合，因为 JPEG 有虚拟副本。请先移除虚拟副本
library-status-pairs-none-selected = 未选择名称相同的 RAW 和 JPEG 照片
library-status-pairs-combined = 已组合 RAW 和 JPEG：{ $count } 张照片
library-error-combine-pairs = 无法组合 RAW 和 JPEG：{ $technical-details }
library-pair-question-title = 要组合 { $count } 张照片的 RAW 和 JPEG 吗？
library-pair-question-text = RAW 照片和 JPEG 照片的星级、色标、旗标或文本不同，或 JPEG 有编辑。您要保留哪一方？两者的关键字和文件夹都会保留。
action-combine = 组合
library-pair-raw-choice = RAW 照片的
library-pair-raw-hint = JPEG 照片的编辑会被删除。此操作无法撤销。
library-pair-jpeg-choice = JPEG 照片的
library-pair-jpeg-hint = 如果有编辑，会替换 RAW 照片的编辑，后者保留在历史记录中。这些编辑在 RAW 照片上的效果可能不同。
library-error-separate-pairs = 无法分离 RAW 和 JPEG：{ $technical-details }
library-status-pairs-separated =
    已分离 RAW 和 JPEG：{ $count } 张照片{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 张失败
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = 正在查找相似照片…
library-error-find-similar = 无法查找相似照片：{ $technical-details }
library-similar-photos-button = 相似照片：{ $count } 组…
library-show-kept-button = 显示之前保留的 { $count } 张照片…
library-show-kept-hint = 重新决定您之前选择保留的相似照片
library-similar-stop-hint = 已比较过的照片下次不会再次读取
library-similar-progress-hint = 正在查找相似照片
library-status-similar-found =
    { $state ->
        [stopped] 相似照片的搜索已停止。下次会从该处继续
        [no-new] { $count } 张照片中没有新的相似照片
        [none] { $count } 张照片中没有相似照片
       *[found] { $count } 张照片中有 { $groups } 组相似照片
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero] ，{ $kept } 张之前已保留
    }{ $left-out-kind ->
        [zero] { "" }
       *[nonzero] ，{ $left-out } 张无法比较
    }
library-similar-choice-name =
    { $choice ->
        [skip] 移除
        [replace] 替换
       *[keep-both] 两者都保留
    }
library-similar-choice-description =
    { $choice ->
        [skip] 仅保留左侧的照片
        [replace] 使用右侧照片的文件和左侧照片的编辑
       *[keep-both] 两张都保留，并且不再一同列为相似照片
    }
library-similar-choice-key-hint =
    { $choice ->
        [skip] 应用时，右侧的照片会从图库移除。
        [replace] 左侧的照片保留除文件以外的所有内容。右侧的条目及其编辑会被移除。之前的文件留在磁盘上。
       *[keep-both] 直到其中一张更换文件为止。
    }快捷键 { $number }
library-similar-choice-disabled-hint = RAW 文件不能与其他格式互相替换，由 RAW 和 JPEG 文件组成的照片也不能
library-similar-kept-before = 之前已保留
library-similar-undecided = 未决定
library-similar-stays = 保留
library-similar-similar = 相似
library-similar-better-hint = 用这张照片代替左侧的照片，稍后再决定左侧那张
library-similar-remove-rest = 移除其余照片
library-similar-remove-rest-hint = 移除此组中您尚未决定的所有照片。在应用选择之前不会有任何更改
library-similar-measuring = 正在比较清晰度…
library-similar-undecided-count = { $count } 张未决定
library-similar-apply = 应用选择
library-similar-apply-confirm = 应用选择…
library-similar-apply-disabled-hint = 尚未做出选择。未决定的照片会保留
library-similar-decisions-summary = 移除：{ $removed } · 替换：{ $replaced } · 保留：{ $kept }
library-status-similar-applied =
    相似照片：{ $replaced-kind ->
        [zero] { "" }
       *[nonzero] 已替换 { $replaced } 张
    }{ $removed-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-removed ->
                [yes] ，
               *[no] { "" }
            }已移除 { $removed } 张
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-kept ->
                [yes] ，
               *[no] { "" }
            }已保留 { $kept } 张
    }
library-similar-question-text =
    { $replaced-kind ->
        [zero] { "" }
       *[nonzero] { $replaced } 张照片会使用另一个文件，并保留编辑。
    }{ $removed-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-removed ->
                [yes] { "" }
               *[no] { "" }
            }{ $removed } 张照片会被移除，包括虚拟副本、编辑、星级和关键字。
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-kept ->
                [yes] { "" }
               *[no] { "" }
            }{ $kept } 张照片会保留，并且不再列为相似照片。
    }
library-similar-close-question = 要关闭而不应用 { $count } 个选择吗？
library-similar-close-text = 所有照片保持不变。
action-close = 关闭
library-similar-apply-question = 要应用 { $count } 个选择吗？
action-apply = 应用
library-similar-undo-hint = 在关闭 Lumenark 之前，您可以撤销此操作。
library-similar-undo-hover-hint = 在关闭 Lumenark 之前，您可以撤销此操作
library-similar-show-kept-button = 显示之前保留的 { $count } 张…
library-similar-show-kept-hint = 重新搜索，并包含您之前选择保留的相似照片
library-similar-keep-files = 在磁盘上保留已移除的文件
library-similar-trash-files = 将已移除的文件移到回收站
library-similar-trash-warning = ⚠ 原始文件、XMP 附属文件和 RAW 照片的 JPEG 文件会离开其文件夹。此操作无法撤销，之后也无法再撤销图库中更早的更改
library-status-similar-wait-loaded = 请等待两张照片都加载完成，然后重试
library-error-similar-save-edits = 由于无法保存编辑，未做任何更改：{ $technical-details }
library-similar-all-photos = 所有照片
library-similar-all-photos-hint = 返回所有照片（Esc）
library-similar-group-of = 第 { $group } 组，共 { $groups } 组，{ $count } 张照片
library-similar-identical = 文件完全相同
library-similar-look-alike = 它们看起来相似。可能是副本，也可能是同一主体的另一张照片
library-similar-not-compared = 未比较：{ $count } 张照片
library-similar-missing-files = 缺失的文件：{ $count }
library-similar-not-read = 未读取
library-similar-apply-first = 请先应用您的选择
library-similar-video = 视频

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = 撤销
library-redo = 重做
library-undo-hint =
    { $travel ->
        [undo] 撤销
       *[redo] 重做
    }：{ $step ->
        [add-to-folder] 添加到文件夹
        [remove-from-folder] 从文件夹移除
        [create-folder] 创建文件夹
        [create-smart-folder] 创建智能文件夹
        [create-project] 创建项目
        [project-settings] 项目设置
        [change-smart-folder] 更改智能文件夹
        [move-folder] 移动文件夹
        [rename-folder] 重命名文件夹
        [delete-folder] 删除文件夹
        [add-keyword] 添加关键字
        [create-keyword] 创建关键字
        [remove-keyword] 移除关键字
        [rename-keyword] 重命名关键字
        [move-keyword] 移动关键字
        [merge-keywords] 合并关键字
        [delete-keyword] 删除关键字
        [custom-field] 自定义字段
        [metadata-template] 元数据模板
        [remove-from-library] 从图库移除
        [resolve-similar] 处理相似照片
        [rating] 星级
        [label] 色标
        [flag] 旗标
        [title] 标题
        [caption] 说明
        [creator] 作者
        [copyright] 版权
        [location] 位置
        [creator-and-copyright] 作者和版权
        [capture-time] 拍摄时间
        [capture-time-offset] 拍摄时间的时差
        [import] 导入
       *[reset-capture-time] 重置拍摄时间
    }
library-nothing-to-undo =
    { $travel ->
        [undo] 没有可撤销的操作
       *[redo] 没有可重做的操作
    }
library-status-nothing-to-travel =
    { $travel ->
        [undo] 图库中没有可撤销的操作
       *[redo] 图库中没有可重做的操作
    }
library-status-travel =
    { $verb ->
        [undo] 已撤销
       *[redo] 已重做
    }：{ $step ->
        [add-to-folder] 添加到文件夹
        [remove-from-folder] 从文件夹移除
        [create-folder] 创建文件夹
        [create-smart-folder] 创建智能文件夹
        [create-project] 创建项目
        [project-settings] 项目设置
        [change-smart-folder] 更改智能文件夹
        [move-folder] 移动文件夹
        [rename-folder] 重命名文件夹
        [delete-folder] 删除文件夹
        [add-keyword] 添加关键字
        [create-keyword] 创建关键字
        [remove-keyword] 移除关键字
        [rename-keyword] 重命名关键字
        [move-keyword] 移动关键字
        [merge-keywords] 合并关键字
        [delete-keyword] 删除关键字
        [custom-field] 自定义字段
        [metadata-template] 元数据模板
        [remove-from-library] 从图库移除
        [resolve-similar] 处理相似照片
        [rating] 星级
        [label] 色标
        [flag] 旗标
        [title] 标题
        [caption] 说明
        [creator] 作者
        [copyright] 版权
        [location] 位置
        [creator-and-copyright] 作者和版权
        [capture-time] 拍摄时间
        [capture-time-offset] 拍摄时间的时差
        [import] 导入
       *[reset-capture-time] 重置拍摄时间
    }{ $count-kind ->
        [nodes] { "" }
        [nothing] ，没有剩余可更改的内容
       *[count] ，{ $count } 张照片
    }

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = 要撤销 { $count } 张照片的导入吗？
library-undo-import-text =
    这些照片会从图库移除，包括导入后所做的所有更改。它们的文件留在磁盘上，图库中原有的照片保持不变。在您更改图库中的其他内容或关闭 Lumenark 之前，“重做”可以恢复所有内容。{ $note-kind ->
        [zero] { "" }
        [told] 共享项目的其他成员会收到通知，他们的文件也会保留。
       *[told-and-deleted] 共享项目的其他成员会收到通知，他们收到的文件会移到他们的回收站。
    }
library-undo-import-confirm = 撤销导入
library-undo-import-decline = 保留照片
library-remove-question = 要从图库移除 { $count } 张照片吗？
library-remove-text =
    它们的编辑、星级和关键字会被删除。在关闭 Lumenark 之前，您可以撤销此操作。文件留在磁盘上。如果只想在此处隐藏照片，请改为将其从文件夹移除。{ $note-kind ->
        [zero] { "" }
        [told] 共享项目的其他成员会收到通知，他们的文件也会保留。
       *[told-and-deleted] 共享项目的其他成员会收到通知，他们收到的文件会移到他们的回收站。
    }
library-remove-confirm = 从图库移除
library-status-removed-from-library = 已从图库移除 { $count } 张照片
library-error-save-edits = 无法保存编辑：{ $technical-details }
library-trash-question = 要将 { $count } 张照片移到回收站吗？
library-trash-text =
    原始照片、现有的 XMP 附属文件（两种命名方式）以及 RAW+JPEG 配套文件及其附属文件会移到系统的回收站，而不是永久删除。一张照片的所有文件都成功移动后，其目录条目、编辑、星级和关键字会被移除。如果原始文件还有未选择的虚拟副本，则会跳过。如果正在进行导入、监视文件夹、导出、写入附属文件或加载照片，Lumenark 会请您等待并重试。Lumenark 无法撤销此操作，并会清除图库的撤销/重做历史。如果某个文件失败，之前的文件可能已在回收站中；报告会列出这些文件。请通过系统恢复并重新导入{ $note-kind ->
        [zero] { "" }
        [told] 共享项目的其他成员会收到通知，他们的文件也会保留。
       *[told-and-deleted] 共享项目的其他成员会收到通知，他们收到的文件会移到他们的回收站。
    }
action-move-to-trash = 移到回收站
library-trash-warning = ⚠ 文件会离开其当前文件夹。这与仅从目录中移除不同
library-error-trash-save-edits = 由于无法保存编辑，文件未移动：{ $technical-details }
library-error-files-not-moved-busy = 文件未移动：请等待导入、监视文件夹、导出、写入附属文件和加载照片完成，然后重试
library-status-trash =
    { $removed-kind ->
        [zero] 未从图库移除任何照片
       *[nonzero] 已将 { $removed } 张照片移到回收站
    }{ $failed-kind ->
        [zero] （{ $files } 个文件）
       *[nonzero] ；{ $failed } 张照片失败
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero]
            ：{ $problem-kind ->
                [refresh-failed] 文件已移动，但无法刷新图库：{ $technical-details }
                [recheck-photo-failed] 处理前无法重新检查照片：{ $technical-details }
                [changed-before-processing] 目录或文件在处理前发生了变化。条目已保留，请重新移到回收站
                [catalog-changed-during-move] 移动文件时目录发生了变化。条目已保留，未再移动其他文件
                [recheck-catalog-failed] 移动文件时无法重新检查目录：{ $technical-details }。条目已保留，未再移动其他文件
                [move-failed] 无法将 { $problem-path } 移到回收站：{ $technical-details }
                [catalog-changed-retry] 移动文件时目录发生了变化。条目已保留，请重新移到回收站
                [catalog-remove-failed] 文件已移到回收站，但无法移除目录中的条目：{ $technical-details }
                [same-file-as-companion] 原始文件和配套文件是同一个文件
                [compare-companion-failed] 无法比较原始文件和配套文件：{ $technical-details }
                [inspect-sidecars-failed] 无法检查 { $problem-path } 的附属文件：{ $technical-details }
                [sidecar-cataloged-as-photo] 附属文件 { $problem-path } 同时也是目录中的照片 { $problem-other }
                [check-sidecar-cataloged-failed] 无法检查附属文件 { $problem-path } 是否在目录中：{ $technical-details }
                [check-sidecar-ownership-failed] 无法检查附属文件 { $problem-path } 的归属：{ $technical-details }
                [sidecar-shared] { $problem-other } 也在使用附属文件 { $problem-path }。请选择使用它的所有照片
                [file-shared] { $problem-other }（目录 ID { $problem-catalog-id }）也在使用 { $problem-path }。请先选择所有虚拟副本和引用，再移到回收站
                [not-regular-file] { $problem-path } 不是普通文件
                [file-missing] { $problem-path } 不存在
                [file-inaccessible] 无法访问 { $problem-path }：{ $technical-details }
                [check-shared-failed] 无法检查 { $problem-path } 是否被共用：{ $technical-details }
                [duplicate-path-in-plan] { $problem-path } 在删除计划中有多个路径。未移动相关照片的任何文件
                [same-file-check-failed] 无法检查 { $problem-path } 和 { $problem-other } 是否为同一个文件：{ $technical-details }。未移动相关照片的任何文件
               *[raw] { $technical-details }
            }
    }
library-trash-report-title = ⚠ 移到回收站时出现问题
library-trash-report-text = 失败的照片仍在图库中。已移动的文件在系统回收站中，Lumenark 无法将其恢复
library-trash-failure =
    { $path }{ "\u000A" }技术详细信息：{ $problem-kind ->
        [refresh-failed] 文件已移动，但无法刷新图库：{ $technical-details }
        [recheck-photo-failed] 处理前无法重新检查照片：{ $technical-details }
        [changed-before-processing] 目录或文件在处理前发生了变化。条目已保留，请重新移到回收站
        [catalog-changed-during-move] 移动文件时目录发生了变化。条目已保留，未再移动其他文件
        [recheck-catalog-failed] 移动文件时无法重新检查目录：{ $technical-details }。条目已保留，未再移动其他文件
        [move-failed] 无法将 { $problem-path } 移到回收站：{ $technical-details }
        [catalog-changed-retry] 移动文件时目录发生了变化。条目已保留，请重新移到回收站
        [catalog-remove-failed] 文件已移到回收站，但无法移除目录中的条目：{ $technical-details }
        [same-file-as-companion] 原始文件和配套文件是同一个文件
        [compare-companion-failed] 无法比较原始文件和配套文件：{ $technical-details }
        [inspect-sidecars-failed] 无法检查 { $problem-path } 的附属文件：{ $technical-details }
        [sidecar-cataloged-as-photo] 附属文件 { $problem-path } 同时也是目录中的照片 { $problem-other }
        [check-sidecar-cataloged-failed] 无法检查附属文件 { $problem-path } 是否在目录中：{ $technical-details }
        [check-sidecar-ownership-failed] 无法检查附属文件 { $problem-path } 的归属：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附属文件 { $problem-path }。请选择使用它的所有照片
        [file-shared] { $problem-other }（目录 ID { $problem-catalog-id }）也在使用 { $problem-path }。请先选择所有虚拟副本和引用，再移到回收站
        [not-regular-file] { $problem-path } 不是普通文件
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 无法访问 { $problem-path }：{ $technical-details }
        [check-shared-failed] 无法检查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在删除计划中有多个路径。未移动相关照片的任何文件
        [same-file-check-failed] 无法检查 { $problem-path } 和 { $problem-other } 是否为同一个文件：{ $technical-details }。未移动相关照片的任何文件
       *[raw] { $technical-details }
    }{ $moved-kind ->
        [zero] { "" }
       *[nonzero] { "\u000A" }已移到回收站：{ $moved }
    }
library-trash-see-report = 请查看报告

# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text =
    技术详细信息：{ $problem-kind ->
        [refresh-failed] 文件已移动，但无法刷新图库：{ $technical-details }
        [recheck-photo-failed] 处理前无法重新检查照片：{ $technical-details }
        [changed-before-processing] 目录或文件在处理前发生了变化。条目已保留，请重新移到回收站
        [catalog-changed-during-move] 移动文件时目录发生了变化。条目已保留，未再移动其他文件
        [recheck-catalog-failed] 移动文件时无法重新检查目录：{ $technical-details }。条目已保留，未再移动其他文件
        [move-failed] 无法将 { $problem-path } 移到回收站：{ $technical-details }
        [catalog-changed-retry] 移动文件时目录发生了变化。条目已保留，请重新移到回收站
        [catalog-remove-failed] 文件已移到回收站，但无法移除目录中的条目：{ $technical-details }
        [same-file-as-companion] 原始文件和配套文件是同一个文件
        [compare-companion-failed] 无法比较原始文件和配套文件：{ $technical-details }
        [inspect-sidecars-failed] 无法检查 { $problem-path } 的附属文件：{ $technical-details }
        [sidecar-cataloged-as-photo] 附属文件 { $problem-path } 同时也是目录中的照片 { $problem-other }
        [check-sidecar-cataloged-failed] 无法检查附属文件 { $problem-path } 是否在目录中：{ $technical-details }
        [check-sidecar-ownership-failed] 无法检查附属文件 { $problem-path } 的归属：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附属文件 { $problem-path }。请选择使用它的所有照片
        [file-shared] { $problem-other }（目录 ID { $problem-catalog-id }）也在使用 { $problem-path }。请先选择所有虚拟副本和引用，再移到回收站
        [not-regular-file] { $problem-path } 不是普通文件
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 无法访问 { $problem-path }：{ $technical-details }
        [check-shared-failed] 无法检查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在删除计划中有多个路径。未移动相关照片的任何文件
        [same-file-check-failed] 无法检查 { $problem-path } 和 { $problem-other } 是否为同一个文件：{ $technical-details }。未移动相关照片的任何文件
       *[raw] { $technical-details }
    }

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = 将编辑和元数据保存到附属文件
library-save-sidecars-hint = 在每张照片旁边创建或更新 XMP 文件。其他应用可以从中读取星级、关键字、标题等。其中也包含编辑，但只有 Lumenark 能识别
library-reimport-sidecars = 从附属文件重新导入元数据…
library-error-find-sidecar-changes = 无法查找附属文件的更改：{ $technical-details }
library-error-write-sidecars = 无法写入附属文件：{ $technical-details }
library-status-sidecars-not-written =
    有 { $count } 个附属文件未写入，请查看设置{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-status-sidecars-unread = 有 { $count } 个附属文件包含其他元数据，未被覆盖，请查看设置
library-error-sidecars-save-edits = 由于无法保存编辑，附属文件未保存：{ $technical-details }
library-status-saving-sidecars = 正在保存附属文件…
library-error-save-sidecars = 无法保存附属文件：{ $technical-details }
library-status-sidecars-saved =
    附属文件：已保存 { $saved } 个{ $empty-kind ->
        [zero] { "" }
       *[nonzero] ，{ $empty } 个没有可保存的内容
    }{ $copies-kind ->
        [zero] { "" }
       *[nonzero] ，{ $copies } 个未保存，因为虚拟副本没有附属文件
    }{ $unread-kind ->
        [zero] { "" }
       *[nonzero] ，{ $unread } 个包含其他元数据，未被覆盖
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 个失败
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-overwrite-question = 要覆盖 { $count } 张照片的附属文件吗？
library-overwrite-text = 这些文件包含图库中没有的星级、关键字、标题或编辑。覆盖文件可能会丢失这些标准值。如要保留，请取消并先重新导入元数据。其他应用的编辑会留在文件中。未知或较新的评论仍会阻止覆盖；请明确重新导入这些评论，以便合并讨论。
action-overwrite = 覆盖
library-error-overwrite-sidecars = 无法覆盖附属文件：{ $technical-details }
library-overwrite-sidecars-question = 要覆盖附属文件吗？
library-overwrite-sidecars-text = 只存在于这些文件中的星级、关键字、标题和其他标准值可能会丢失。其他应用的编辑会留在文件中。未知或较新的评论仍会阻止覆盖，需要明确重新导入，以便合并讨论。
library-reimport-question = 要从附属文件重新导入元数据吗？
library-reimport-text = 图库中的标准元数据（例如星级和关键字）会替换为 XMP 附属文件中的内容。此操作无法撤销。只有由 Lumenark 写入的编辑才会被替换，并会保留在历史记录中。评论会按固定 ID 和修订版本合并，而不是替换；无法读取的评论数据会被报告，不会部分导入。
action-reimport = 重新导入
library-reimport-preview-question = 要重新导入 { $count } 张照片吗？
library-reimport-preview-text = 此次重新导入会替换标准元数据和自定义元数据。评论会按固定 ID 和修订版本合并，因此任何一方独有的条目都会保留；无法读取的评论数据会被报告，其条目不会部分导入。请检查其他程序的编辑映射和所有兼容性问题。确认的映射只会更改对应的全局控件；无关的编辑和其他程序的 XMP 会保留。
library-error-preview-reimport = 无法预览重新导入：{ $technical-details }
library-error-reimport = 无法重新导入元数据：{ $technical-details }
library-status-reimport =
    元数据：已重新导入 { $replaced } 项{ $without-kind ->
        [zero] { "" }
       *[nonzero] ，{ $without } 项没有附属文件
    }{ $orphaned-kind ->
        [zero] { "" }
       *[nonzero] ，{ $orphaned } 项没有编辑，因其属于已移除的副本
    }{ $developed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $developed } 项其他程序的编辑映射
    }{ $comments-kind ->
        [zero] { "" }
       *[nonzero] ，{ $comments } 项有未导入的评论
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 项失败
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-sidecar-native-graph = Lumenark 自身的编辑图优先于其他程序的设置。
library-sidecar-custom-metadata = 自定义元数据
library-sidecar-custom-metadata-issue =
    { $field }：{ $kind ->
        [invalid-envelope] 自定义元数据无效
        [unsupported-version] 不支持的自定义元数据版本
        [invalid-definition] 自定义字段定义无效
        [unsupported-definition] 不支持的自定义字段定义
        [definition-conflict] 自定义字段定义冲突
        [duplicate-field] 自定义字段重复
       *[invalid-value] 自定义字段的值无效
    }
library-sidecar-comments-not-imported = 评论未导入：{ $reason }
library-sidecar-assumed-process = 假定为处理版本 2012
library-sidecar-unknown-process = 未知
library-sidecar-mapping-summary = { $source } — 映射 v{ $mapping-version }，处理版本 { $process }。参数映射不保证像素完全一致。
library-sidecar-not-read = 附属文件未读取
library-sidecar-settings-text = 在照片旁边写入 XMP 附属文件
library-sidecar-settings-hint = 其他应用可以从中读取星级、关键字、标题等。其中也包含编辑，但只有 Lumenark 能识别。此选项也会为图库中已有的照片创建文件。
library-sidecar-naming = 新文件的名称
library-sidecar-naming-with-extension = photo.cr3.xmp（darktable、digiKam）
library-sidecar-naming-without-extension = photo.xmp（Lightroom、Capture One）
library-sidecar-writing = 正在写入附属文件…
library-sidecar-missing-photos = 未找到 { $count } 张照片。请连接其驱动器以写入附属文件。
library-sidecar-not-written = 未写入
library-sidecar-unread-title = 包含图库中没有的元数据
library-sidecar-unread-hint = 如要保留，请在图库中选择这些照片，然后重新导入其元数据。
action-try-again = 重试
library-sidecar-overwrite = 覆盖…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = 来自画廊的新反馈：{ $count } 张照片
library-error-feedback-ask = 无法获取画廊的反馈：{ $technical-details }
library-error-feedback-store = 无法保存更改：{ $technical-details }
library-status-feedback-hidden = 访客不会再看到它
library-status-feedback-shown = 访客可以再次看到它
library-error-feedback-change-visible = 无法更改访客可见的内容：{ $technical-details }
library-error-feedback-change-visible-not-found = 无法更改访客可见的内容：Hub 无法执行此操作：Hub 中没有该内容
library-status-feedback-one-new = 您的画廊有一条新评论或评分
library-status-feedback-new = 您的画廊有 { $count } 条新评论或评分
library-error-feedback-store-gallery = 无法保存画廊的反馈：{ $technical-details }
library-error-feedback-read = 无法读取画廊的反馈：{ $technical-details }
library-error-feedback-store-seen = 无法保存您已查看的内容：{ $technical-details }
library-status-feedback-busy = Lumenark 正在查询 Hub。请稍后再试
library-status-feedback-connect-hub = 请先在“设置”的“协作”页面连接 Hub
library-feedback-from-galleries = 来自画廊
library-feedback-average = ★ { $average }，来自 { $count } 位访客
action-use = 使用
library-feedback-use-hint = 自己给照片相同的评价
library-feedback-used-hint = 您已给照片相同的评价
library-feedback-visitor = 访客
library-feedback-author-hint = “{ $author }”，画廊“{ $gallery }”的访客，{ $time }
library-feedback-new-badge = 新
library-feedback-gallery = 画廊“{ $gallery }”
library-feedback-hidden = 已隐藏
action-show-again = 重新显示
library-feedback-show-again-hint = 画廊的所有访客都可以再次看到
action-hide = 隐藏
library-feedback-hide-hint = 画廊的访客都不会再看到

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = 您已无权访问“{ $name }”。它会留在这台计算机上，直到您将其删除
library-status-received-changes = 已收到“{ $name }”中 { $count } 张照片的更改
library-status-removed-for-everyone = 有人为所有成员移除了 { $count } 张照片。文件在回收站中
library-error-read-shared-projects = 无法读取共享项目：{ $technical-details }
library-error-shared-not-synced = 共享项目未同步：{ $technical-details }
library-shared-removed-by = { $by } 从共享项目中移除了这张照片
library-shared-removed-note = 它仍在这台计算机上。您对它的操作不会发送给其他人。
library-shared-removed-hint = 其共享的编辑、星级和说明已被重置
library-shared-bring-back = 恢复编辑
library-shared-remove-here = 在这里也移除…
library-shared-newer-edits = 有人使用更新版本的 Lumenark 编辑了这张照片。请更新 Lumenark 以查看。在此之前，您的编辑会留在这台计算机上。
library-error-bring-edits-back = 无法恢复编辑：{ $technical-details }
library-status-edits-back = 编辑已恢复。您可以在历史记录中撤销
library-shared-limits-view = 您只能查看共享项目中的这张照片。如要编辑，请创建其他人看不到的虚拟副本，或向项目所有者申请权限。
library-shared-limits-comment = 您可以对共享项目中的这张照片发表评论和评星。如要编辑，请创建其他人看不到的虚拟副本，或向项目所有者申请权限。
library-note-for-others-delete = 共享项目的其他成员会收到通知，他们收到的文件会移到他们的回收站。
library-note-for-others-keep = 共享项目的其他成员会收到通知，他们的文件也会保留。
library-error-retry-sync = 重试失败：{ $technical-details }
library-sign-synced = 已共享，已同步
library-sign-busy = 已共享，正在同步
library-sign-off = 已共享，离线
library-sign-attention = 已共享，需要处理
library-sign-ended = 您已无权访问此项目。它会留在这台计算机上，直到您将其删除
library-sign-conflict-one = 您和其他人更改了同一个值。点击以决定
library-sign-conflicts = 您和其他人更改了相同的 { $count } 个值。点击以决定
library-sign-refused = Hub 未接受 { $count } 项更改
library-sign-too-new = 有人使用更新版本的 Lumenark 编辑了照片。请更新以查看
library-sign-hub-off =
    Lumenark Hub 已关闭，或此项目位于另一个 Hub 上{ $waiting-kind ->
        [zero] { "" }
        [one] 。有 1 张照片或文件夹等待发送
       *[many] 。有 { $waiting } 张照片或文件夹等待发送
    }
library-sign-problem =
    { $problem }{ $waiting-kind ->
        [zero] { "" }
        [one] 。有 1 张照片或文件夹等待发送
       *[many] 。有 { $waiting } 张照片或文件夹等待发送
    }
library-sign-trash-problem =
    有人为所有成员移除了照片，但是：{ $problem-kind ->
        [refresh-failed] 文件已移动，但无法刷新图库：{ $technical-details }
        [recheck-photo-failed] 处理前无法重新检查照片：{ $technical-details }
        [changed-before-processing] 目录或文件在处理前发生了变化。条目已保留，请重新移到回收站
        [catalog-changed-during-move] 移动文件时目录发生了变化。条目已保留，未再移动其他文件
        [recheck-catalog-failed] 移动文件时无法重新检查目录：{ $technical-details }。条目已保留，未再移动其他文件
        [move-failed] 无法将 { $problem-path } 移到回收站：{ $technical-details }
        [catalog-changed-retry] 移动文件时目录发生了变化。条目已保留，请重新移到回收站
        [catalog-remove-failed] 文件已移到回收站，但无法移除目录中的条目：{ $technical-details }
        [same-file-as-companion] 原始文件和配套文件是同一个文件
        [compare-companion-failed] 无法比较原始文件和配套文件：{ $technical-details }
        [inspect-sidecars-failed] 无法检查 { $problem-path } 的附属文件：{ $technical-details }
        [sidecar-cataloged-as-photo] 附属文件 { $problem-path } 同时也是目录中的照片 { $problem-other }
        [check-sidecar-cataloged-failed] 无法检查附属文件 { $problem-path } 是否在目录中：{ $technical-details }
        [check-sidecar-ownership-failed] 无法检查附属文件 { $problem-path } 的归属：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附属文件 { $problem-path }。请选择使用它的所有照片
        [file-shared] { $problem-other }（目录 ID { $problem-catalog-id }）也在使用 { $problem-path }。请先选择所有虚拟副本和引用，再移到回收站
        [not-regular-file] { $problem-path } 不是普通文件
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 无法访问 { $problem-path }：{ $technical-details }
        [check-shared-failed] 无法检查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在删除计划中有多个路径。未移动相关照片的任何文件
        [same-file-check-failed] 无法检查 { $problem-path } 和 { $problem-other } 是否为同一个文件：{ $technical-details }。未移动相关照片的任何文件
       *[raw] { $technical-details }
    }
library-sign-waiting-files = 已共享。正在等待另一台计算机上 { $count } 张照片的文件
library-sign-synced-time =
    已共享。所有内容均已同步{ $time-kind ->
        [zero] { "" }
       *[nonzero] ，上次同步于 { $time }
    }
library-sign-syncing =
    已共享。正在同步{ $waiting-kind ->
        [zero] { "" }
        [one] 。有 1 张照片或文件夹等待发送
       *[many] 。有 { $waiting } 张照片或文件夹等待发送
    }

# Library awaited-photo previews.
library-awaited-video-short = 不在这台计算机上
library-awaited-video-long = 此视频在另一台计算机上。此项目仅共享照片的预览
library-awaited-no-file-short = 文件尚未到达
library-awaited-no-file-long = 文件在另一台计算机上。那台计算机打开 Lumenark 后，文件就会传来
library-awaited-outdated-short = 正在等待新的预览
library-awaited-outdated-long = 生成预览后，有人编辑了这张照片。有原始文件的计算机打开 Lumenark 后，新的预览就会传来
library-awaited-preview-short = 预览
library-awaited-preview-original-long = 原始文件正在传输。到达后即可编辑照片
library-awaited-preview-only-long = 此项目仅共享预览。您可以为照片评星和添加说明，但不能编辑

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name =
    { $rights ->
        [owner] 您的项目
        [edit] 您可以编辑
        [comment-and-rate] 您可以评论和评星
       *[view] 您可以查看
    }
library-connect-hub = 请先在“设置”的“协作”页面连接 Hub
library-connect-hub-page = 请先在“设置”的“协作”页面连接 Hub。
library-shared-projects-title = 共享项目
library-shared-on-this-computer = 在这台计算机上
library-shared-none-can-share = 无。如要共享项目，请在其菜单中选择“共享…”。
library-shared-none-cannot-share = 无。如要参与项目，请输入邀请代码。
library-waiting-for-hub = 正在等待 Hub…
library-shared-too-large = { $count } 张照片无法发送，因为 Hub 不接受这种大小的文件
library-shared-show-photos = 显示照片
library-shared-decide = 决定…
library-shared-delete-received = 删除收到的文件…
library-shared-keep-normal = 保留为普通项目…
library-shared-keep-only-here = 仅保留在这里
library-shared-keep-only-here-hint = 不发送 Hub 未接受的更改。其他人看不到这些更改
library-shared-only-in-hub = 仅在 Hub 中
library-shared-none-other = 无。您在另一台计算机上共享或加入的项目会显示在这里。
library-shared-add-to-computer = 添加到这台计算机
library-shared-join-with-code = 使用代码加入
library-shared-code-hint = 邀请代码
library-shared-join = 加入
library-share-question = 要共享“{ $name }”吗？
library-share-question-text = { $count } 张照片及其编辑、星级、关键字、说明、位置和评论会发送到 { $server }，以后的更改也会发送。运行此 Hub 的人可以看到这些内容。
library-share-send-originals = 发送原始文件
library-share-originals-hint = 其他人可以编辑照片，并立即看到所有编辑。
library-share-previews-hint = 其他人只会收到较小的图片，可以为其评星和添加说明。
library-share-files-hint = Lumenark 在这台计算机上打开时才会发送文件。
action-share = 共享
library-stop-sharing-question = 要停止共享吗？
library-stop-sharing-text =
    它会成为这台计算机上的普通项目，包含所有照片和编辑。尚未发送的更改只保留在这里。{ $without-kind ->
        [zero] { "" }
       *[nonzero] { "\u000A\u000A" }有 { $without } 张照片的原始文件不在这台计算机上。它们不会再传来，之后也没有预览。
    }
library-stop-sharing-accept = 停止共享
library-stop-for-everybody = 对所有人停止
library-stop-for-everybody-hint = 其他人保留已有的内容，但不会再收到更改。
library-leave-question = 要退出此项目吗？
library-leave-text = 您的所有计算机都不会再收到更改。所有者可以再次邀请您。您尚未发送的更改只保留在这里。
action-leave = 退出
library-leave-delete-received = 删除我收到的内容
library-leave-delete-hint = 其他人的文件会移到回收站，他们的照片和您对其所做的编辑会从图库移除。此操作无法在 Lumenark 中撤销。您添加的照片会保留。
library-leave-keep-hint = 它会成为这台计算机上的普通项目，包含所有照片和编辑。
library-delete-received-question = 要删除收到的文件吗？
library-delete-received-text = 来自其他人的 { $count } 张照片的文件会移到回收站。这些照片和您对其所做的编辑会从图库移除。此操作无法在 Lumenark 中撤销。您添加的照片会保留。
library-keep-normal-question = 要将其保留为普通项目吗？
library-keep-normal-text = 所有照片和编辑都会保留。它将不再与共享项目关联。
action-keep = 保留
library-status-project-shared = 已共享“{ $name }”
library-error-share-project = 无法共享项目：{ $technical-details }
library-status-project-not-shared = 此项目在这台计算机上已不再共享
library-error-stop-sharing = 无法停止共享：{ $technical-details }
library-status-project-already-here = 此项目已在这台计算机上
library-status-receiving-project = 正在接收“{ $name }”
library-error-add-project = 无法添加项目：{ $technical-details }
library-error-leave-project = 无法退出项目：{ $technical-details }
library-status-moving-received-files = 正在将收到的文件移到回收站…
library-error-delete-received-files = 无法删除收到的文件：{ $technical-details }
library-error-received-not-deleted =
    { $count } 张照片无法删除，仍留在图库中：{ $problem-kind ->
        [refresh-failed] 文件已移动，但无法刷新图库：{ $technical-details }
        [recheck-photo-failed] 处理前无法重新检查照片：{ $technical-details }
        [changed-before-processing] 目录或文件在处理前发生了变化。条目已保留，请重新移到回收站
        [catalog-changed-during-move] 移动文件时目录发生了变化。条目已保留，未再移动其他文件
        [recheck-catalog-failed] 移动文件时无法重新检查目录：{ $technical-details }。条目已保留，未再移动其他文件
        [move-failed] 无法将 { $problem-path } 移到回收站：{ $technical-details }
        [catalog-changed-retry] 移动文件时目录发生了变化。条目已保留，请重新移到回收站
        [catalog-remove-failed] 文件已移到回收站，但无法移除目录中的条目：{ $technical-details }
        [same-file-as-companion] 原始文件和配套文件是同一个文件
        [compare-companion-failed] 无法比较原始文件和配套文件：{ $technical-details }
        [inspect-sidecars-failed] 无法检查 { $problem-path } 的附属文件：{ $technical-details }
        [sidecar-cataloged-as-photo] 附属文件 { $problem-path } 同时也是目录中的照片 { $problem-other }
        [check-sidecar-cataloged-failed] 无法检查附属文件 { $problem-path } 是否在目录中：{ $technical-details }
        [check-sidecar-ownership-failed] 无法检查附属文件 { $problem-path } 的归属：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附属文件 { $problem-path }。请选择使用它的所有照片
        [file-shared] { $problem-other }（目录 ID { $problem-catalog-id }）也在使用 { $problem-path }。请先选择所有虚拟副本和引用，再移到回收站
        [not-regular-file] { $problem-path } 不是普通文件
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 无法访问 { $problem-path }：{ $technical-details }
        [check-shared-failed] 无法检查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在删除计划中有多个路径。未移动相关照片的任何文件
        [same-file-check-failed] 无法检查 { $problem-path } 和 { $problem-other } 是否为同一个文件：{ $technical-details }。未移动相关照片的任何文件
       *[raw] { $technical-details }
    }
library-status-removed-others = 已从这台计算机移除其他人的 { $count } 张照片
library-status-changes-stay-here = 这些更改只保留在这台计算机上
library-error-keep-changes = 无法保留更改：{ $technical-details }
library-error-store-project-settings = 无法保存项目设置：{ $technical-details }
library-member-rights =
    { $rights ->
        [view] 查看
        [comment-and-rate] 评论和评星
        [edit] 编辑
       *[owner] 所有者
    }
library-member-rights-hint =
    { $rights ->
        [view] 可以看到照片及所有编辑，并获得文件。
        [comment-and-rate] 还可以撰写评论、评星和设置色标。
       *[edit] 可以更改所有内容，也可以添加和移除照片。
    }
library-members-owner-only = 只有项目所有者可以邀请和移除成员。
library-members-delete-files = 为所有人删除文件
library-members-delete-files-hint = 如果有人从项目中移除照片，其他人收到的文件会移到他们的回收站。他们自己添加的文件，以及带有尚未发送的更改的照片，始终会保留。不使用此选项时，收到的文件永远不会被删除。
library-members-header = 成员
action-refresh = 刷新
library-members-nobody = 没有其他人有权访问。
library-members-since = 自 { $date } 起
library-members-remove = 移除…
library-members-invite = 邀请他人
library-members-no-permissions = 此版本的 Hub 没有权限功能，因此您邀请的每个人都可以更改所有内容。请更新 Hub 以选择他们的权限。
library-members-they-can = 权限
library-members-create-code = 创建代码
library-members-invitation-text = 供一人使用，权限为“{ $rights }”。{ $minutes } 分钟内有效。
library-members-invitation-hint = 对方还需要 Hub 的地址。请在“设置”的“协作”页面输入两者；如果对方已在使用此 Hub，只需在“共享项目”中输入代码。
library-members-title = “{ $name }”的成员
library-members-remove-question = 要从项目中移除 { $name } 吗？
library-members-remove-text = 对方的所有计算机都不会再收到更改。对方已收到的文件和编辑会保留，任何人都无法收回。
library-conflict-field =
    { $field ->
        [edits] 编辑
        [rating] 星级
        [color] 色标
        [flag] 旗标
        [title] 标题
        [caption] 说明
        [creator] 作者
        [copyright] 版权
        [location] 位置
        [capture-time] 拍摄时间
        [custom] 自定义字段
        [name] 名称
       *[value] 值
    }
library-conflict-value-none = 无
library-conflict-value-rating = { $value } 星（共 5 星）
library-conflict-value-rejected = 已排除
library-conflict-value-picked = 已选中
library-conflict-value-removed = 已移除
library-conflicts-title = 您和其他人都更改过
library-conflicts-text = 您和其他人同时更改了这些值。在您决定之前，您的照片保留您的值，其他人保留他们的值。
library-conflicts-keep-mine = 全部保留我的…
library-conflicts-use-theirs = 全部使用对方的…
library-conflicts-field-of = { $name } 的{ $field }
library-conflicts-you = 您
library-conflicts-keep-mine-button = 保留我的
library-conflicts-use-theirs-button = 使用对方的
library-conflicts-use-all-question = 要使用其他人的 { $count } 个值吗？
library-conflicts-keep-all-question = 要保留您的 { $count } 个值吗？
library-conflicts-use-all-text = 您的值会被替换。您的编辑会留在照片的历史记录中，但您的星级、色标和说明无法恢复。
library-conflicts-keep-all-text = 您的值会替换所有计算机上其他人的值。编辑会留在照片的历史记录中。
library-conflicts-use-for-all = 用于所有人
library-error-read-conflicts = 无法读取需要您决定的内容：{ $technical-details }
library-error-store-decision = 无法保存您的决定：{ $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary =
    { $state ->
        [pending] 导入未开始
        [running] 正在导入
        [interrupted] 导入已中断
        [failed] 导入失败
        [cancelled] 导入已停止
       *[completed] 导入已完成
    }：已添加 { $added } 张{ $combined-kind ->
        [zero] { "" }
       *[nonzero] ，{ $combined } 个 JPEG 已与 RAW 组合
    }{ $duplicates-kind ->
        [zero] { "" }
       *[nonzero] ，{ $duplicates } 张已在图库中
    }{ $found-again-kind ->
        [zero] { "" }
       *[nonzero] ，重新找到 { $found-again } 张
    }{ $replaced-kind ->
        [zero] { "" }
       *[nonzero] ，已替换 { $replaced } 张
    }{ $with-sidecar-kind ->
        [zero] { "" }
       *[nonzero] ，{ $with-sidecar } 张带有 XMP 附属文件
    }{ $unsupported-kind ->
        [zero] { "" }
       *[nonzero] ，跳过 { $unsupported } 个其他格式的文件
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 张失败
    }{ $not-removed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $not-removed } 张未从来源移除
    }{ $developed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $developed } 张带有其他程序的编辑映射
    }{ $left-kind ->
        [zero] { "" }
       *[nonzero] ，剩余 { $left } 张
    }
import-report-title = 导入报告
import-report-not-imported = 未导入
import-report-not-removed = 已导入，但仍在相机或存储卡上
import-report-failed-sidecars = 已导入，但没有 XMP 附属文件
import-report-comment-issues = 已导入，但没有评论（标准元数据已保留）
import-report-foreign-edits-title = 发现其他应用的编辑
import-report-foreign-edits-description = 尽可能导入支持的全局字段。其他程序的 XMP 留在文件中。
import-report-foreign-edit-count = { $name }：{ $count } 张照片
import-report-develop-title = 与其他程序编辑的兼容性
import-report-develop-summary =
    { $image } — { $source }（映射 v{ $mapping-version }，处理版本 { $process-kind ->
        [version] { $process }
        [assumed-2012] 2012（假定）
       *[unknown] 未知
    }）
import-report-develop-counts =
    已映射 { $mapped } 项，已更改 { $changed } 项；{ $applied ->
        [applied] 已应用
       *[not-applied] 未应用
    }
status-importing-photos = 正在导入照片…
status-import-stopping = 正在停止…
import-action-stop = 停止导入
import-stop-question = 要停止此导入吗？
import-stop-text = 已完成 { $total } 个文件中的 { $done } 个。已导入的照片会留在图库中，其余照片可以稍后继续导入。在您决定之前，导入会继续进行。
import-stop-decline = 继续导入
import-progress = { $done } / { $total }
import-job-problem =
    { $state ->
        [pending] 导入未开始
        [running] 正在导入
        [interrupted] 导入已中断
        [failed] 导入失败
        [cancelled] 导入已停止
       *[completed] 导入已完成
    }：{ $technical-details }
error-import-not-finished = 导入未完成：{ $technical-details }
error-import-history-read = 无法读取最近的导入：{ $technical-details }
error-import-history = 无法更新导入历史：{ $technical-details }
import-interrupted = 有一次导入被中断
import-left-to-import = 还有 { $count } 张照片要导入
import-action-show = 显示
import-action-continue = 继续
import-action-continue-import = 继续导入
import-continue-hint = 使用相同的选项导入其余照片
import-interrupted-count = 有 { $count } 次导入被中断
import-history-title = 导入历史
import-history-preserved = 从此列表中移除导入时，照片会留在图库中。
import-history-empty = 尚无导入
import-history-running = 正在导入。状态栏会显示进度
import-history-unreadable = 无法读取以下内容
import-action-retry-failed = 重试失败的文件
import-retry-hint = 重新导入失败的文件，例如在您腾出磁盘空间之后
import-action-show-report = 显示报告
import-report-hint = 列出有问题的文件
import-action-remove = 移除
import-remove-hint = 不再记录此导入。照片会留在图库中
import-wait-finished = 请等待当前的导入完成
import-none = 无
import-button =
    导入 { $files-kind ->
        [photos] { $photos } 张照片
        [videos] { $videos } 个视频
       *[both] { $photos } 张照片和 { $videos } 个视频
    }{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] ，跳过 { $skipped } 个
    }
import-folder-in-library = 图库中的文件夹
import-create-folder-inside = 在其中创建新文件夹
import-create-folder = 创建新文件夹
import-folder-name-hint = 文件夹名称
import-missing-select-photos = 请先选择要导入的照片
import-missing-destination = 请先选择存放照片的文件夹
import-missing-folder-name = 请先输入新文件夹的名称
import-from = 从
import-folder-with-photos = 包含照片的文件夹
import-memory-card = 存储卡：{ $name }
import-camera = 相机：{ $name }
import-looking-for-devices = 正在查找相机和存储卡…
import-no-devices = 未连接相机或存储卡。
import-search-again = 重新搜索
import-include-subfolders = 包括子文件夹
import-create-source-folders = 创建来源中的文件夹
import-only-new-photos = 仅新照片
import-only-show-new-photos = 仅显示新照片
import-all-formats = 所有格式
import-select-all = 全选
import-select-none = 取消全选
import-photo-size-hint = 照片的大小
import-compare-library = 将 { $count } 张照片与图库比较…
import-compare-library-hint = 图库中可能已有这些照片。请选择跳过、替换图库中的照片，或两者都保留
import-filter-shown = 显示 { $shown } 张，共 { $all } 张，已选择 { $selected } 张
import-comparing-library = 正在与图库比较：{ $checked } / { $all }
import-looking-similar = 正在查找相似照片：剩余 { $count } 张
import-library-not-compared = 图库中尚有 { $count } 张照片未比较
import-unsupported-count = 其他格式：{ $count }
import-exports-left-out = 包含导出文件的文件夹，未显示：{ $count }
import-exports-left-out-hint = 项目的导出文件不是要导入的照片。如要导入，请直接选择该文件夹。
import-unreadable-folders = 无法读取的文件夹：{ $count }
import-not-read = 未读取
import-looking-for-photos = 正在查找照片…
import-choose-source = 请选择相机或包含照片的文件夹。
import-no-photos = 这里没有照片。
import-no-filter-match = 没有符合筛选条件的照片。
import-compare-with-library = 与图库比较
import-compare-with-similar-new = 与相似的新照片比较
import-compare-with-similar-new-ellipsis = 与相似的新照片比较…
import-compare-with-library-ellipsis = 与图库比较…
import-choose = 选择…
import-combine-raw-jpeg = 组合 RAW 和 JPEG
import-combine-raw-jpeg-hint = 同一文件夹中名称相同的 RAW 和 JPEG 或 HEIC 文件会组合为一张照片。Lumenark 编辑 RAW 文件，并一起保留另一个文件
import-include-videos = 包括视频
import-include-videos-hint = 视频可以像照片一样拥有星级、关键字和文件夹。它们在系统的默认播放器中打开
import-look-for-similar = 查找相似照片
import-look-for-similar-hint = 比较新照片与图库中照片的外观，例如用于查找较小的副本。每张照片都会完整读取，因此需要更长时间。除非您另行决定，否则相似照片会被导入
import-similar-library-hint = 只有事先比较过图库，才能找到相似照片。请使用图库中的“查找相似照片…”
import-similar-disabled-camera = 不适用于相机，因为相机的预览过小
import-leave-files = 保留在原处
import-camera-copy-disabled-hint = 相机或存储卡上的照片必须复制，因为它们不会始终连接
import-copy-to-folder = 复制到文件夹
import-source-stays = 来源保持不变
import-move-to-folder = 移动到文件夹
import-move-hint = 检查副本后，会从来源删除每张照片
import-destination-folder = 存放照片的文件夹
import-by-date = 使用年、月、日子文件夹
import-back-to-library-hint = 返回图库（Esc）
import-folder-missing = 此文件夹不存在：{ $path }
import-project-folder = 放入项目在磁盘上的文件夹
import-project-folder-hint = 由于这些照片用于此项目，因此建议此选项。已在项目文件夹中的文件会留在原处。如选择其他选项，仅本次有效。
import-new-photos = 新照片
import-preset = 预设
import-edits = 编辑
import-keywords = 关键字
import-keywords-example-hint = 客户甲, 地点/意大利
import-keywords-separator-hint = 用逗号分隔。使用 / 可将关键字放入另一个关键字之下
import-metadata = 元数据
import-template-deleted = 已删除的模板
import-custom-template-hint = 填写照片中尚无内容的自定义字段
import-same-as-previous = 与上一张照片相同
import-previous-edits-hint = 上一张照片的调整，不包括图层、修复和裁剪
import-no-develop-presets = 请在“修改”中保存预设，以便在此处选择
import-only-watched-folder = 仅用于监视的文件夹
import-delete = 删除
import-delete-preset-hint = 图库不会改变
import-save-ellipsis = 保存…
import-save-preset-hint = 保存下方的选项以便再次使用
import-preset-name-hint = 预设名称
import-action-save = 保存
import-action-replace = 替换
import-save-presets-error = 无法保存预设：{ $technical-details }
import-edits-as-imported = 按导入时的状态
import-edits-from-library = 使用图库中照片的编辑
import-choice-name =
    { $choice ->
        [skip] 跳过
        [replace] 替换
        [keep-both] 两者都保留
       *[undecided] 未决定
    }
import-choice-description =
    { $choice ->
        [skip] 仅保留图库中的照片
        [replace] 使用新文件，保留图库中的编辑和星级
       *[keep-both] 将新文件作为另一张照片导入
    }
import-badge =
    { $kind ->
        [replaces] 将替换
        [keep-both] 两者都保留
        [keep] 保留
        [in-library] 已在图库中
        [same-shot] 图库中有同一次拍摄
        [similar-in-library] 图库中有相似照片
        [similar-new] 相似的新照片
        [sharpest] 更清晰
        [stays] 保留
       *[similar] 相似
    }
import-review-title =
    { $side ->
        [new-file] 新文件
        [in-library] 图库中
        [stays] 保留
       *[similar] 相似
    }
import-facts-label =
    { $field ->
        [name] 名称
        [pixels] 像素
        [file-size] 文件大小
        [taken] 拍摄时间
        [folder] 文件夹
       *[edits] 编辑
    }
import-edits-text =
    { $state ->
        [edited] 已编辑
       *[not-edited] 未编辑
    }{ $rating-kind ->
        [zero] { "" }
       *[nonzero] ，{ $rating }
    }{ $variant-kind ->
        [zero] { "" }
       *[nonzero] ，虚拟副本 { $variant }
    }
import-loading = 正在加载…
import-only-small-preview = 导入之前只有小预览
import-all-photos = 所有照片
import-back-to-all-photos-hint = 返回所有照片（Esc）
import-previous-photo-hint = 上一张照片（向左箭头键）
import-next-photo-hint = 下一张照片（向右箭头键）
import-review-similar-look = 看起来相似。可能是副本，也可能是同一主体的另一张照片
import-review-same-shot = 名称和时间相同，但文件不同
import-review-camera-same = 名称、大小和时间相同
import-review-identical = 文件完全相同
import-copy-number = 副本 { $number }
import-choice-shortcut-hint =
    { $choice ->
        [skip] 快捷键 { $number }
        [replace] 之前的文件不会被删除。虚拟副本也会使用新文件。快捷键 { $number }
       *[keep-both] 图库中的照片不会改变。快捷键 { $number }
    }
import-choice-disabled-hint = 图库将此文件作为某张 RAW 照片的 JPEG，或者两者中只有一个是 RAW 文件。相同的编辑并不适用
import-use-choice-for-all =
    对所有 { $count } 张{ $kind ->
        [identical] 完全相同
       *[matching] 匹配
    }的照片使用“{ $choice ->
        [skip] 跳过
        [replace] 替换
       *[keep-both] 两者都保留
    }”
import-duplicate-counts =
    { $skip-kind ->
        [zero] { "" }
       *[nonzero] 跳过：{ $skip }
    }{ $replace-kind ->
        [zero] { "" }
       *[nonzero]
            { $skip-kind ->
                [zero] { "" }
               *[nonzero] { " · " }
            }替换：{ $replace }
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
            }两者都保留：{ $keep-both }
    }
import-watch-folder-with-new-photos = 新照片所在的文件夹
import-watch-combine-hint = 同一次拍摄的 RAW 和 JPEG 文件会组合为一张照片
import-watch-show-each-large = 放大显示每张新照片
import-watch-description = 此文件夹中的新照片会立即导入。请选择相机软件保存照片的文件夹。
import-watch-folder-to-watch = 要监视的文件夹
import-watch-import-existing = 导入文件夹中已有的照片
import-watch-missing-folder = 请先选择要监视的文件夹
import-watch-title = 监视文件夹
import-watch-start = 开始监视
import-watching = 正在监视 { $folder }
import-watching-without-exports = 正在监视 { $folder }，不包括项目的导出文件
import-watch-session-ended = 拍摄已结束：已添加 { $count } 张照片
import-watch-stopped = 已停止监视文件夹：已添加 { $count } 张照片
import-watch-internal-error = 已停止监视文件夹：发生内部错误
import-watch-new-photos = 新照片：{ $count } 张
import-watch-stop = 停止监视
import-watch-show-new-photos = 显示新照片
import-watch-show-new-photos-hint = 图库打开时，放大显示每张新照片
import-watch-not-imported = { $count } 张未导入
import-watch-retry-hint = 会自动重试
import-watch-unavailable = 监视的文件夹不可用
import-watch-session-count = { $name }：{ $count } 张新照片
import-watch-folder-count = 正在监视 { $name }：{ $count } 张新照片

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = 存放所有拍摄的文件夹
import-tether-subfolders =
    { $subfolders ->
        [none] 不使用子文件夹
        [by-hour] 每小时一个子文件夹
       *[by-shot-number] 每 100 次拍摄一个子文件夹
    }
import-tether-missing-library = 请先安装 libgphoto2
import-tether-missing-session-name = 请先输入拍摄名称
import-tether-missing-folder = 请先选择照片的保存位置
import-tether-install-macos = 使用 Homebrew 安装：brew install libgphoto2
import-tether-install-linux = 安装软件包 libgphoto2（Fedora）或 libgphoto2-6（Debian 和 Ubuntu）
import-tether-library-missing = 控制相机需要自由软件库 libgphoto2，但未找到该库。
import-tether-error-library-missing = 未安装 libgphoto2：{ $technical-details }
import-tether-error-in-use = 其他程序正在使用相机。请关闭显示其照片的程序
import-tether-error-disconnected = 与相机的连接已断开
import-tether-error-busy = 相机正忙
import-tether-error-not-supported = 相机不支持此功能
import-tether-check-again = 重新检查
import-tether-watch-works = “监视文件夹…”不需要该库即可使用。
import-tether-description = 每次拍摄的照片都会保存在单独的文件夹中并导入。
import-tether-session-label = 拍摄
import-tether-session-name-hint = 拍摄名称
import-tether-save-folder-in = 将其文件夹保存在
import-tether-session-exists = 此拍摄已存在，将继续进行。
import-tether-session-title = 联机拍摄
import-tether-start-session = 开始拍摄
import-tether-next-photos-title = 接下来的照片
import-tether-next-photos-description = 此次拍摄中接下来的照片在导入时应用的内容。
import-tether-use-for-next = 用于接下来的照片
import-tether-setting-name =
    { $kind ->
        [shutter-speed] 快门速度
        [aperture] 光圈
        [iso] ISO
        [exposure-compensation] 曝光补偿
        [white-balance] 白平衡
        [focus-mode] 对焦模式
       *[storage] 照片保存位置
    }
import-tether-setting-short-name =
    { $kind ->
        [iso] ISO
        [exposure-compensation] ±
        [white-balance] 白平衡
        [focus-mode] 对焦
       *[storage] 保存到
    }
import-tether-setting-fixed-hint = { $name }，由相机选择
import-tether-storage-choice =
    { $storage ->
        [internal-ram] 仅这台计算机
       *[memory-card] 同时保存到存储卡
    }
import-tether-capturing = 正在拍摄…
import-tether-capture = 拍摄
import-tether-take-photo = 拍摄一张照片
import-tether-firmware = 固件 { $version }
import-tether-firmware-unknown = 固件未知
import-tether-live-view = 实时取景
import-tether-connecting = 正在连接…
import-tether-disconnect = 断开连接
import-tether-session-ellipsis = 联机拍摄…
import-tether-button-hint = 控制通过 USB 连接的相机，并立即导入其照片
import-tether-session-started = 已开始“{ $name }”
import-tether-camera-lost = { $model }：{ $technical-details }
import-tether-saving = 正在保存最后的照片…
import-tether-connect-hint = 请使用 USB 线连接相机，并将其打开。
import-tether-connect-camera = 连接 { $model }
import-tether-next-photos-hint = 选择接下来的照片应用的编辑和关键字
import-tether-next-photos-ellipsis = 接下来的照片…
import-tether-end-session = 结束拍摄
import-tether-live-view-of = { $model } 的实时取景
import-tether-close-live-view = 关闭实时取景

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = 堆叠相似照片
import-stacks-toggle-hint = 将看起来相似的新照片显示为一张。除非您另行决定，否则会全部导入
import-groups-decided = { $groups } 组，已决定 { $decided } 组
import-groups-review = 查看各组…
import-groups-review-hint = 并排比较相似的新照片，并选择要导入的照片

# Short labels on a small photo.
import-stack-identical = 相同文件
import-stack-burst = 连拍 · { $seconds } 秒
import-stack-same-time = 时间相同
import-stack-similar = 相似

# The same for the title of an open stack.
import-stack-title-identical = { $count } 个完全相同的文件
import-stack-title-burst = 连拍 · { $seconds } 秒内 { $count } 张照片
import-stack-title-same-time = { $count } 张时间相同的相似照片
import-stack-title-similar = { $count } 张相似照片

# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }
import-stack-library = 图库中有 { $count } 张相似
import-stack-open-hint = 点击以显示全部
import-stack-close-hint = 点击以重新隐藏
import-stack-compare = 比较…
import-stack-compare-hint = 并排比较这些照片（空格键）
import-stack-keep-all = 全部保留
import-stack-keep-all-hint = 全部导入，包括完全相同的文件，并且不再一同列为相似照片
import-stack-collapse = 折叠
import-stack-collapse-hint = 重新显示为一个堆叠（Esc）

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = 目前最佳
import-group-number = 第 { $number } 组，共 { $total } 组
import-group-counts = { $kept } 张保留 · { $skipped } 张跳过 · { $undecided } 张未决定
import-group-previous-hint = 上一组（向上箭头键）
import-group-next-hint = 下一组（向下箭头键）
import-group-skip = 跳过
import-group-skip-text = 不导入右侧的照片
import-group-skip-hint = 文件留在原处
import-group-keep = 保留
import-group-keep-text = 两张都导入，并且不再一同列为相似照片
import-group-keep-hint = 未决定的照片也会导入，但图库会再次找到它们
import-group-better = 更好
import-group-better-text = 将其他照片与右侧的照片比较
import-group-better-hint = 它会成为目前最佳的照片。稍后再决定之前那张
import-group-undecided = 未决定
import-group-skip-rest = 跳过其余照片
import-group-skip-rest-hint = 只导入此组中最佳的照片以及您保留的照片
import-group-keep-rest = 保留其余照片
import-group-keep-rest-hint = 保留此组中您尚未决定的所有照片
import-group-undo = 撤销
import-group-undo-hint = 撤回上一个决定（Ctrl+Z，在 Mac 上为 Cmd+Z）

# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action }（{ $key }）

# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · 更清晰
import-sharpest-hint = 明显比此组的其他照片清晰。请自行检查人脸，因为清晰的背景也会计算在内
import-group-identical-hint = 除非您保留更多，否则只会导入其中一个文件
import-groups-all-decided = 您已决定所有组

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = 外观
develop-tab-light = 光线
develop-tab-color = 颜色
develop-tab-detail = 细节
develop-tab-mask = 蒙版
develop-tab-lens = 镜头
develop-tab-crop = 裁剪
develop-tab-history = 历史记录
develop-tab-looks-help = 相机配置文件、外观和预设
develop-tab-light-help = 曝光、对比度和曲线
develop-tab-color-help = 白平衡、饱和度、黑白、单个颜色和颜色分级
develop-tab-detail-help = 锐化、降噪、平滑皮肤、暗角和颗粒
develop-tab-mask-help = 所选图层的不透明度、混合模式和区域
develop-tab-lens-help = 校正畸变、彩色边缘和暗角
develop-tab-crop-help = 裁剪、拉直、校正透视、旋转或翻转照片
develop-tab-history-photo-help = 快照、编辑步骤和照片信息

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = 信息
develop-info-file = 文件
develop-info-format = 格式
develop-info-size = 大小
develop-info-cropped = 裁剪后
develop-info-hdr = HDR

# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = 高光最高比白色高 { $stops } 档
develop-info-taken = 拍摄时间
develop-info-camera = 相机
develop-info-lens = 镜头
develop-info-focal-length = 焦距
develop-info-aperture = 光圈
develop-info-iso = ISO
develop-info-shutter = 快门
develop-info-location = 位置
develop-info-focus-area = 对焦区域
develop-info-focus-distance = 对焦距离

# Develop history panel chrome.
develop-history-snapshot-name-hint = 快照名称
develop-history-new-snapshot = 新建快照
develop-history-rename-snapshot = 重命名快照
develop-history-snapshots-section = 快照
develop-history-steps-section = 步骤

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = 未编辑
develop-history-first-edits = 首次编辑
develop-history-back = 返回到较早的步骤
develop-history-one-part = { $part }
develop-history-two-parts = { $first }，{ $second }
develop-history-count = { $count } 项更改
develop-history-author = { $author }：{ $step }
develop-history-part-camera-profile = 相机配置文件
develop-history-part-ai-noise-removal = AI 降噪
develop-history-part-repair = 修复
develop-history-part-lens-correction = 镜头校正
develop-history-part-crop = 裁剪

# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name =
    { $kind ->
        [noise-reduction] 降噪
        [skin] 皮肤
        [white-balance] 白平衡
        [light] 光线
        [curves] 曲线
        [mixer] 混色器
        [black-white] 黑白
        [color] 颜色
        [grading] 颜色分级
        [sharpening] 锐化
        [vignette] 暗角
       *[grain] 颗粒
    }

# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name =
    { $slider ->
        [exposure] 曝光度
        [brightness] 亮度
        [contrast] 对比度
        [highlights] 高光
        [shadows] 阴影
        [whites] 白色色阶
       *[blacks] 黑色色阶
    }

# { $name } is the raw look name.
develop-history-part-look = 外观“{ $name }”
develop-history-part-no-look = 无外观

# { $name } is the raw layer name.
develop-history-part-layer-added-one = 添加“{ $name }”
develop-history-part-layer-added-count = 添加 { $count } 个图层
develop-history-part-layer-removed-one = 删除“{ $name }”
develop-history-part-layer-removed-count = 删除 { $count } 个图层
develop-history-part-layers-changed = 图层
develop-history-part-layer-one = 图层“{ $name }”
develop-history-part-layer-order = 图层顺序

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = 图层
develop-variant-original = 原始
develop-variant-copy = 副本 { $number }
develop-variant-new-copy = 新建虚拟副本
develop-variant-new-copy-hint = 以另一种方式编辑同一张照片。不会复制文件
develop-status-variant-created = 已创建虚拟副本 { $number }
develop-error-variant-create = 无法创建虚拟副本：{ $technical-details }

# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown =
    { $kind ->
        [original] 当前显示：原始
       *[copy] 当前显示：副本 { $number }
    }
develop-error-variant-open = 无法打开副本：{ $technical-details }
develop-error-histogram = 无法计算直方图：{ $technical-details }
develop-no-photo-open = 未打开照片
develop-background-title = 背景
develop-background-hint = 更改整张照片。如要更改其中一部分，请添加图层。
develop-dust-repair-count = { $count } 处修复
develop-error-preview-update = 无法更新预览：{ $technical-details }
develop-error-preview-before-update = 无法更新修改前的预览：{ $technical-details }
develop-error-mask-edit = 无法编辑蒙版：{ $technical-details }
develop-status-no-mixer-color = 没有可更改的颜色。请点击不太灰的地方
develop-error-mixer-color-pick = 无法选取混色器颜色：{ $technical-details }

# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen =
    { $color ->
        [red] 已在混色器中选择红色
        [orange] 已在混色器中选择橙色
        [yellow] 已在混色器中选择黄色
        [green] 已在混色器中选择绿色
        [aqua] 已在混色器中选择浅绿色
        [blue] 已在混色器中选择蓝色
        [purple] 已在混色器中选择紫色
       *[magenta] 已在混色器中选择洋红
    }

# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = 这张照片在编辑它的计算机上看起来不同。这台计算机上没有：{ $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = 选取灰色
develop-wb-pick-gray-hint = 点击照片中应为灰色的地方
develop-wb-kelvin = 开尔文
develop-wb-presets = 预设：

# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name =
    { $preset ->
        [daylight] 日光
        [cloudy] 阴天
        [shade] 阴影
        [tungsten] 钨丝灯
        [fluorescent] 荧光灯
        [flash] 闪光灯
       *[other] { $name }
    }
develop-wb-temperature = 色温
develop-wb-tint = 色调

# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name =
    { $channel ->
        [rgb] RGB
        [red] 红
        [green] 绿
       *[blue] 蓝
    }

# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = 移除控制点
develop-curve-remove-point-hint = 点击曲线以添加或选择控制点
develop-mixer-not-used-bw = 黑白模式下不使用
develop-sharpening-amount = 数量
develop-sharpening-radius = 半径
develop-sharpening-threshold = 阈值
develop-sharpening-hint = 半径：细节的大小。阈值：排除噪点和平滑区域。
develop-noise-luminance = 明亮度
develop-noise-keep-detail = 保留细节
develop-noise-color = 颜色
develop-skin-smoothness = 平滑度
develop-skin-even-color = 均匀肤色
develop-skin-keep-pores = 保留毛孔
develop-skin-size = 大小
develop-skin-hint = 适用于选择了皮肤的图层。均匀肤色：减弱发红的区域。大小：照片中最大的不均匀处的大小，约为一颗痘痘的宽度。
develop-vignette-amount = 数量
develop-vignette-midpoint = 中点
develop-vignette-roundness = 圆度
develop-vignette-feather = 羽化
develop-vignette-hint = 中点：与中心的距离。圆度：左侧为矩形，右侧为圆形。羽化：边缘的柔和程度。
develop-grain-amount = 数量
develop-grain-size = 大小
develop-grain-roughness = 粗糙度
develop-grain-hint = 请缩放到 100% 进行判断。小图片上不太明显。
develop-color-vibrance = 自然饱和度
develop-color-saturation = 饱和度
develop-slider-reset-hint = 双击即可重置

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name =
    { $color ->
        [red] 红色
        [orange] 橙色
        [yellow] 黄色
        [green] 绿色
        [aqua] 浅绿色
        [blue] 蓝色
        [purple] 紫色
       *[magenta] 洋红
    }
develop-pick-from-photo = 从照片中选取
develop-mixer-pick-hint = 点击照片中的颜色，即可在此处选择
develop-mixer-hue = 色相

# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint =
    向左：更偏{ $before ->
        [red] 红色
        [orange] 橙色
        [yellow] 黄色
        [green] 绿色
        [aqua] 浅绿色
        [blue] 蓝色
        [purple] 紫色
       *[magenta] 洋红
    }。向右：更偏{ $after ->
        [red] 红色
        [orange] 橙色
        [yellow] 黄色
        [green] 绿色
        [aqua] 浅绿色
        [blue] 蓝色
        [purple] 紫色
       *[magenta] 洋红
    }。
develop-mixer-saturation = 饱和度
develop-mixer-luminance = 明亮度

# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name =
    { $tone ->
        [shadows] 阴影
        [midtones] 中间调
       *[highlights] 高光
    }
develop-grading-wheel-hint = 在色轮中拖动以添加颜色。双击可将其移除
develop-grading-hue = 色相
develop-grading-saturation = 饱和度
develop-grading-luminance = 明亮度
develop-grading-blending = 混合
develop-grading-balance = 平衡
develop-grading-hint = 混合：色调范围重叠的程度。平衡：向左将更多色调计为阴影，向右计为高光。
develop-bw-remove-color = 去除颜色
develop-bw-remove-color-hint = 颜色分级仍然有效，例如用于棕褐色调
develop-bw-filter = 滤镜

# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name =
    { $filter ->
        [none] 无
        [yellow] 黄色
        [orange] 橙色
        [red] 红色
        [green] 绿色
        [blue] 蓝色
       *[other] { $name }
    }
develop-bw-filter-custom = 自定义
develop-bw-filter-hint = 如同在镜头前加装彩色滤镜

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = 点击照片中的颜色，即可将范围移动到该颜色
develop-hue-wheel-hint = 将范围拖动到其他颜色，拖动两侧可加宽范围，拖动弧线可选择颜色的饱和程度。{ "\u000A" }中间为灰色。点击范围外即可将其移动到该处
develop-hue-hue = 色相
develop-hue-width = 宽度
develop-hue-least-saturated = 最低饱和度
develop-hue-most-saturated = 最高饱和度
develop-hue-smoothness = 平滑度
develop-error-hue-pick = 无法选取颜色：{ $technical-details }
develop-status-hue-gray = 这里是灰色。请点击有颜色的地方

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = 无法选取白平衡：{ $technical-details }
develop-status-grey-too-dark = 该处太暗，看不出颜色。请点击较亮的灰色
develop-status-grey-too-bright = 该处太亮，颜色已丢失。请点击较暗的灰色
develop-status-grey-out-of-range = 此颜色太强，无法变为灰色。白平衡已达到极限
develop-status-grey-set = 已设置白平衡
develop-grey-hint-too-dark = 太暗
develop-grey-hint-too-bright = 太亮
develop-grey-hint-gray = 已经是灰色
develop-grey-hint-colorful = 颜色太鲜艳
develop-grey-hint-click = 点击以变为灰色

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = 点击可在颜色和亮度之间切换

# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = 点击可在颜色和亮度之间切换{ "\u000A" }亮线右侧：比白色更亮的高光，最高 { $stops } 档

# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping =
    { $kind ->
        [shadows] 阴影
       *[highlights] 高光
    } { $percent }
develop-histogram-clipping-shadows-hint = 阴影：照片中至少有一个颜色通道丢失细节的部分
develop-histogram-clipping-highlights-hint = 高光：照片中至少有一个颜色通道丢失细节的部分
develop-histogram-clipping-highlights-hdr-hint = 高光：照片中亮度超出此屏幕显示能力的部分

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI 降噪
develop-denoise-toggle-hint = 适用于弱光下拍摄的照片。由这台计算机上的神经网络去除噪点并保留细节。照片不会发送到任何地方
develop-denoise-amount = 数量

# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = 正在降噪… { $percent }%
develop-error-denoise = 无法降噪：{ $technical-details }
develop-status-denoise-fallback = 已在不使用显卡的情况下完成降噪，速度较慢（{ $technical-details }）

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = 减淡和加深

# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change =
    { $change ->
        [dodge] 减淡
       *[burn] 加深
    }
develop-dodge-burn-dodge-hint = 使照片的局部变亮
develop-dodge-burn-burn-hint = 使照片的局部变暗
develop-dodge-burn-change-label = 更改

# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones =
    { $tones ->
        [all] 所有色调
        [shadows] 阴影
        [midtones] 中间调
       *[highlights] 高光
    }
develop-dodge-burn-tones-hint = 根据未编辑照片中的亮度，决定哪些部分受影响
develop-dodge-burn-hint = 在同一处再次涂抹可加强效果。按住 Alt 可减弱效果。

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = 使用色卡新建配置文件…
develop-chart-new-profile-hint = 使用 24 色块色卡（例如 Calibrite ColorChecker Passport Photo 2）的照片，为您的相机创建配置文件
develop-chart-not-found = 未找到色卡。请将四角移动到色块处
develop-error-chart-search = 无法查找色卡：{ $technical-details }
develop-chart-title = 使用色卡创建配置文件
develop-chart-searching = 正在查找色卡…

# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = 这张照片的平均色差：不使用配置文件为 { $before }，使用配置文件为 { $after }
develop-chart-difference-hint = 在校正白平衡后，对 24 个色块进行测量（CIEDE2000）。约为 1 时几乎看不出差别

# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ 相机的白平衡与此光线不符。如果在相机中设置后重新拍摄，色差可降至 { $best }

# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem =
    { $kind ->
        [not-found] ⚠ 色卡不在此位置。请将四角移动到 24 个色块的四角
        [too-bright] ⚠ 白色色块过亮，无法测量。请减少曝光后拍摄
        [too-dark] ⚠ 色卡太暗。请增加曝光后拍摄
        [unusable] ⚠ 没有适合这些颜色的配置文件。请在均匀且无反光的光线下拍摄
       *[other] ⚠ { $technical-details }
    }
develop-chart-move-corners = 请将四角移动到 24 个色块的四角
develop-chart-name = 名称
develop-chart-set-wb = 设置白平衡
develop-chart-set-wb-hint = 使这张照片中的灰色色块呈现为灰色
develop-chart-set-exposure = 设置曝光
develop-chart-set-exposure-hint = 使灰色色块具有其实际反射的亮度，中灰为 18%
develop-chart-make-profile = 创建配置文件
develop-chart-find-again = 重新查找

# { $name } is the raw made-profile name.
develop-chart-profile-made = 已创建配置文件“{ $name }”。您可以将其复制到此光线下的其他照片

# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile =
    { $kind ->
        [not-found] 无法创建配置文件：色卡不在此位置。请将四角移动到 24 个色块的四角
        [too-bright] 无法创建配置文件：白色色块过亮，无法测量。请减少曝光后拍摄
        [too-dark] 无法创建配置文件：色卡太暗。请增加曝光后拍摄
        [unusable] 无法创建配置文件：没有适合这些颜色的配置文件。请在均匀且无反光的光线下拍摄
       *[other] 无法创建配置文件：{ $technical-details }
    }

# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = 无法创建配置文件：{ $technical-details }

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
        [standard] 标准
        [neutral] 中性
        [flat] 平淡
        [linear] 线性
        [embedded] 来自照片
       *[file] { $name }
    }
develop-profile-hint =
    { $profile ->
        [standard] 适合此相机的颜色和对比度
        [neutral] 对比度较低，暗部和亮部细节更多
        [flat] 对比度很低，可作为您自行编辑的起点
        [linear] 测量到的原始光线，看起来较暗
        [embedded] 相机或其他应用保存的配置文件
       *[file] 导入的配置文件
    }

# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint =
    { $camera-kind ->
        [known] 为 { $camera } 导入的配置文件
       *[any] 适用于任何相机的导入配置文件
    }

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = 复制编辑
develop-copy-edits-hint = 复制这张照片的调整、外观和相机配置文件。不包括图层、裁剪、镜头校正和修复
develop-paste-edits = 粘贴编辑
develop-paste-edits-hint = 将复制的调整用于这张照片
develop-paste-edits-disabled-hint = 请先复制另一张照片的编辑
develop-paste-edits-hint-selection = 将复制的编辑用于所有选定的照片
develop-paste-edits-disabled-hint-selection = 请先复制一张照片的编辑
develop-paste-repairs = 粘贴修复
develop-use-preset-menu = 使用预设
develop-reset-edits = 重置编辑…
develop-camera-profile-menu = 相机配置文件
develop-camera-profile-disabled-hint = 只有 RAW 照片才有相机配置文件

# { $count } is the numeric number of copied settings.
develop-status-copied-settings = 已复制 { $count } 项设置
develop-status-nothing-to-copy = 这张照片没有可复制的调整
develop-error-copy-edits = 无法复制调整：{ $technical-details }
develop-status-nothing-to-paste = 没有可粘贴的内容。请先复制一张照片的编辑
develop-error-change-edits = 无法更改编辑：{ $technical-details }

# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = 正在检查 { $count } 张照片的相机配置文件…
develop-error-check-profile = 无法检查相机配置文件：{ $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted =
    已将 { $settings } 项设置粘贴到 { $changed } 张照片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 张照片无法使用该相机配置文件
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 张照片失败
    }
develop-status-profile-used =
    已将相机配置文件“{ $name }”用于 { $changed } 张照片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 张照片无法使用该相机配置文件
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 张照片失败
    }
develop-status-preset-used =
    已将“{ $name }”用于 { $changed } 张照片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 张照片无法使用该相机配置文件
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 张照片失败
    }
develop-status-reset =
    已重置 { $changed } 张照片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 张照片无法使用该相机配置文件
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 张照片失败
    }

# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed =
    { $unfit-kind ->
        [zero] 没有任何更改。照片已经是这样的效果
       *[nonzero] 没有任何更改。{ $unfit } 张照片无法使用该相机配置文件
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 张照片失败
    }

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = 要重置 { $count } 张照片的编辑吗？
develop-reset-text = 调整、图层、裁剪和修复会被移除。“修改”中每张照片的历史记录会保留之前的编辑。
develop-reset-accept = 重置编辑

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = 预设
develop-save-as-preset = 存为预设…
develop-save-as-preset-hint = 保存调整和外观，供其他照片使用
develop-save-as-preset-disabled-hint = 这张照片没有可保存的调整
develop-rename-or-delete = 重命名或删除…
develop-no-presets = 没有已保存的预设
develop-save-preset-title = 存为预设
develop-preset-name-hint = 名称
develop-preset-replace-warning = 这会替换同名的预设
develop-action-save = 保存
develop-action-replace = 替换
develop-action-rename = 重命名
develop-action-delete = 删除
develop-action-close = 关闭
develop-action-import = 导入…
develop-action-export = 导出…
develop-action-export-all = 全部导出…

# { $name } is the raw preset name.
develop-status-preset-saved = 已保存预设“{ $name }”

# { $name } is the raw new preset name.
develop-status-preset-renamed = 已将预设重命名为“{ $name }”
develop-status-preset-name-taken = 已有同名的预设
develop-error-preset-rename = 无法重命名预设：{ $technical-details }

# { $name } is the raw deleted preset name.
develop-status-preset-deleted = 已删除预设“{ $name }”
develop-error-import-presets-save = 无法保存导入预设：{ $technical-details }
develop-error-presets-save = 无法保存预设：{ $technical-details }

# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count } 项设置

# The shared manage list of preset_dialog.rs.
develop-manage-empty = 没有保存任何内容
develop-rename-disabled-hint = 请输入尚未使用的名称

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = 添加图层模板
develop-templates-menu = 模板
develop-templates-menu-hint = 在多张照片中使用相同的图层
develop-no-templates = 尚无模板
develop-save-as-template = 存为模板…
develop-save-as-template-hint = 保存图层及其蒙版，以便在其他照片中使用
develop-save-as-template-disabled-hint = 这张照片没有图层
develop-manage-templates = 管理模板…

# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = 添加 { $count } 个图层

# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count } 个图层

# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint =
    { $doubt ->
        [painted] 此蒙版是为另一张照片绘制的。请检查是否合适
        [found-subject] 已在这张照片中重新搜索。请检查区域是否正确
       *[missing-subject] 这张照片中未找到合适的内容，因此图层已隐藏。请选择其区域，然后显示图层
    }。{ "\u000A" }点击即可移除此标记。

# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added =
    已添加 { $added } 个图层{ $missing-kind ->
        [zero] { "" }
       *[nonzero] 。{ $missing } 个没有匹配区域的图层已隐藏
    }{ $check-kind ->
        [zero] { "" }
       *[nonzero] 。请检查标有 ⚠ 的蒙版
    }
develop-layer-templates-title = 图层模板

# { $name } is the raw template name.
develop-status-template-saved = 已保存模板“{ $name }”

# { $name } is the raw new template name.
develop-status-template-renamed = 已将模板重命名为“{ $name }”

# { $name } is the raw deleted template name.
develop-status-template-deleted = 已删除模板“{ $name }”
develop-status-no-layers-to-save = 没有可保存的图层
develop-error-template-save = 无法保存模板：{ $technical-details }
develop-error-templates-save = 无法保存模板：{ $technical-details }
develop-error-templates-import = 无法导入图层模板：{ $technical-details }

# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported =
    已从 { $path } 导入 { $count } 个模板{ $renamed-kind ->
        [zero] { "" }
       *[nonzero] 。有冲突的模板已重命名，最终名称：{ $names }
    }{ $mask-check-kind ->
        [zero] { "" }
       *[nonzero] 。应用后请检查标有 ⚠ 的蒙版
    }
develop-status-template-gone = 有一个模板已不存在

# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = 已将 { $count } 个模板导出到 { $path }
develop-error-templates-export = 无法导出图层模板：{ $technical-details }

# { $name } is the raw template name.
develop-status-adding-template = 正在添加“{ $name }”…

# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = 正在将“{ $name }”添加到 { $count } 张照片…
develop-error-add-layers = 无法添加图层：{ $technical-details }

# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added =
    已将图层添加到 { $changed } 张照片{ $check-kind ->
        [zero] { "" }
       *[nonzero] 。请在“修改”中检查 { $check } 张标有 ⚠ 的照片的蒙版
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 张照片失败
    }

# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = 图层模板
develop-save-template-title = 将图层存为模板
develop-template-name-hint = 名称，例如“人像”

# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = 仅所选图层（{ $count }）

# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = 整个图层堆栈（{ $count }）
develop-template-masks-note = 蒙版也会保存。主体、人物和天空会在每张照片中重新搜索。
develop-template-replace-warning = 这会替换同名的模板

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = 校正镜头
develop-lens-correct-hint = 关闭可进行对比。设置会保留。
develop-lens-profile-title = 配置文件
develop-lens-manual-title = 手动
develop-lens-reset = 重置
develop-lens-fringes-title = 明亮边缘处的彩边
develop-lens-zoom-hint = 请缩放到 100% 进行判断。
develop-lens-applies-hint = 应用于整张照片，先于所有图层。

# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = 畸变
develop-lens-corners = 暗角
develop-lens-red-cyan = 红色 / 青色
develop-lens-blue-yellow = 蓝色 / 黄色
develop-lens-purple = 紫色
develop-lens-green = 绿色
develop-lens-use-profile = 使用镜头配置文件
develop-lens-use-profile-hint = 来自 Lensfun、导入的 XML 配置文件或照片本身
develop-lens-choose = 选择镜头…

# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = 导入 Lensfun XML 或 XML.GZ 镜头配置文件
develop-lens-source-database = 数据库
develop-lens-source-database-hint = 来自 Lensfun，或来自您导入的配置文件
develop-lens-source-embedded = 来自照片

# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = 由相机保存在照片中

# { $name } is the raw detected lens name.
develop-lens-found = 已找到：{ $name }
develop-lens-photo-contains-profile = 照片包含配置文件。

# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found =
    { $stored-kind ->
        [known] 无法确定：{ $lens }
       *[unknown] 照片不包含镜头的名称。
    }
develop-lens-finished-photo-hint = 许多相机已校正过成品照片。请先检查直线。
develop-lens-search-hint = 搜索，例如：24-70 2.8

# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name =
    { $source ->
        [imported] { $name }（已导入）
       *[lensfun] { $name }
    }

# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count =
    { $found-kind ->
        [none] 未找到镜头
        [some] 找到 { $count } 支
       *[capped] 显示 { $shown } 支，共 { $count } 支
    }
develop-lens-focal-length-hint = 焦距
develop-lens-aperture-hint = 光圈。校正暗角时需要

# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint =
    { $profile-kind ->
        [embedded] 照片不包含此信息，或其形式未知
       *[database] 此镜头没有测量数据
    }
develop-lens-remove-fringes = 去除彩色边缘
develop-error-lens-correction = 无法使用此镜头校正：{ $technical-details }
develop-status-lens-profile-unusable = 此镜头配置文件无法用于这张照片
develop-error-lens-profiles-import = 无法导入镜头配置文件：{ $technical-details }

# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML 配置文件
develop-status-lens-profile-already-imported = 此镜头配置文件已导入

# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported =
    已导入 { $added } 个镜头配置文件条目{ $renamed-shape ->
        [none] { "" }
        [one] ；已重命名“{ $old-1 }”→“{ $new-1 }”
        [two] ；已重命名“{ $old-1 }”→“{ $new-1 }”，“{ $old-2 }”→“{ $new-2 }”
        [three] ；已重命名“{ $old-1 }”→“{ $new-1 }”，“{ $old-2 }”→“{ $new-2 }”，“{ $old-3 }”→“{ $new-3 }”
       *[more] ；已重命名“{ $old-1 }”→“{ $new-1 }”，“{ $old-2 }”→“{ $new-2 }”，“{ $old-3 }”→“{ $new-3 }”，以及另外 { $more } 个
    }

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = 相机配置文件
develop-look-profile-label-hint = 相机测得的光线如何转换为颜色

# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ 未使用此配置文件：{ $technical-details }

# { $camera } is the raw camera name.
develop-look-default-for-camera = 用于 { $camera } 的新照片

# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group =
    { $group ->
        [color] 彩色
        [film] 胶片
        [cinema] 电影
        [black-white] 黑白
       *[imported] 已导入
    }
develop-look-empty-hint = 导入颜色查找表（.cube）即可在此处使用。

# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = 颜色查找表（.cube）和相机配置文件（.dcp）

# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ 未使用“{ $name }”：{ $technical-details }
develop-look-amount = 数量

# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = 无

# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title =
    { $look-kind ->
        [none] 外观
       *[some] 外观：{ $name }
    }
develop-look-remove-from-list = 从列表移除

# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = 从列表移除“{ $name }”。使用它的照片保持不变，您也可以重新导入
develop-error-look-previews = 无法显示外观：{ $technical-details }
develop-error-look-list-store = 无法保存外观列表：{ $technical-details }
develop-error-look-import = 无法导入外观：{ $technical-details }

# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported =
    { $kind ->
        [look] 已导入外观“{ $name }”
        [profile-camera] 已为 { $camera } 导入配置文件“{ $name }”
       *[profile] 已导入配置文件“{ $name }”
    }

# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = 外观和相机配置文件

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
develop-layers-add-menu = + 图层
develop-layers-add-question = 要更改哪个区域？
develop-layers-whole-photo = 整张照片
develop-layers-add-menu-hint = 为整张照片或其一部分添加包含所有调整的图层
develop-layers-action-group = 编组
develop-layers-action-duplicate = 复制图层
develop-layers-action-ungroup = 取消编组
develop-layers-save-as-template = 存为模板…

# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = 将所选图层编组
develop-layers-duplicate-hint = 复制所选图层
develop-layers-delete-hint = 删除所选图层
develop-layers-select-first-hint = 请先选择图层
develop-layers-nodes-toggle = 节点
develop-layers-nodes-toggle-hint = 将图层和蒙版显示为相连的节点，以便在图层之间移动蒙版

# Also the hover text of the background node in the node view.
develop-layers-background-hint = 调整整张照片

# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = 显示或隐藏

# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint =
    { $collapsed-kind ->
        [collapsed] 展开此组中的图层
       *[expanded] 折叠此组中的图层
    }
develop-layers-color-tag-hint = 更改颜色
develop-layers-move-down-hint = 下移
develop-layers-move-up-hint = 上移

# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = 双击可重命名，右键点击可查看更多选项。{ "\u000A" }{ $modifiers }+点击和 Shift+点击可选择多个图层。
develop-layers-opacity = 不透明度
develop-layers-blend-mode = 混合模式

# { $count } is the numeric number of layers in the group.
develop-layers-group-count = 包含 { $count } 个图层的组
develop-layers-add-for = 添加图层，用于

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + 区域
develop-layers-add-area-hint = 向此图层的蒙版添加区域
develop-layers-show-mask = 显示蒙版
develop-layers-show-mask-hint = 将蒙版区域显示为红色。没有任何更改的图层始终会显示
develop-layers-whole-photo-mask-note = 此图层更改整张照片。
develop-layers-edit-mask-hint = 编辑此蒙版
develop-layers-remove-hint = 移除
develop-layers-feather = 羽化
develop-layers-edge-smoothness = 边缘平滑度
develop-layers-edge-smoothness-hint = 忽略亮度和颜色范围中的噪点和细小纹理
develop-layers-density = 密度
develop-layers-invert = 反相
develop-layers-linear-gradient-note = 拖动照片上的控制柄。从绿色开始为完整效果。
develop-layers-radial-gradient-note = 拖动照片上的控制柄：绿色移动，红色调整大小，蓝色旋转。
develop-layers-brush-paint = 绘制
develop-layers-brush-paint-hint = 添加到蒙版
develop-layers-brush-erase = 擦除
develop-layers-brush-erase-hint = 从蒙版移除（或在绘制时按住 Alt）
develop-layers-brush-clear = 清除
develop-layers-darkest = 最暗
develop-layers-brightest = 最亮

# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = 平滑度

# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = 从照片中选取
develop-layers-pick-luminance-hint = 点击照片即可选择该处的亮度

# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = 根据颜色选择。如有遗漏，请使用主体工具再画一个框，或使用画笔绘制。

# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = 如有遗漏或多余，请添加画笔。
develop-layers-brush-size = 大小
develop-layers-brush-hardness = 硬度
develop-layers-brush-strength = 强度
develop-layers-pen-pressure = 笔压
develop-layers-brush-note = 在照片上拖动以绘制。[ 和 ] 可更改大小。

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = 点击即可移除
develop-areas-pick-color-hint = 点击照片中的颜色。Shift+点击可添加其他颜色
develop-areas-tolerance = 容差

# { $note } is a stable select key of the canvas note.
develop-canvas-note =
    { $note ->
        [camera-jpeg] 相机生成的 JPEG
        [before] 修改前
        [guides] 沿应为垂直或水平的边缘画线
        [repair] 点击斑点或红眼，或在上面涂抹
        [brush-dodge] 涂抹即可变亮。按住 Alt 可还原
        [brush-burn] 涂抹即可变暗。按住 Alt 可还原
        [brush] 绘制。按住 Alt 可擦除
        [linear] 从完整效果处拖动到效果结束处
        [radial] 从中心拖动到边缘
        [luminance] 点击要选择的亮度
        [range-color] 点击要选择的颜色。Shift+点击可添加其他颜色
        [hue] 点击颜色，或在色轮中选择
        [subject] 围绕整个主体拖出一个框
        [mixer-color] 点击要更改的颜色
        [grey] 点击应为灰色的地方
       *[color-chart] 请将四角移动到 24 个色块的四角
    }

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name =
    { $part ->
        [person] 整个人物
        [head] 头部
        [hair] 头发
        [clothes] 衣服
        [face-skin] 面部皮肤
        [body-skin] 身体皮肤
        [eyes] 眼睛
        [irises] 虹膜
        [eyebrows] 眉毛
        [lips] 嘴唇
       *[teeth] 牙齿
    }

# { $part } is a stable select key of a person part.
develop-person-part-hint =
    { $part ->
        [person] 包括衣服和手持的物品
        [head] 头发、脸、帽子和眼镜，不包括颈部
        [hair] 也包括较长的胡须
        [clothes] 身上穿戴的所有物品
        [face-skin] 不包括眼睛、眉毛和嘴，例如用于平滑皮肤
        [body-skin] 颈部、手臂、手和腿
        [eyes] 双眼眼睑之间的所有部分
        [irises] 双眼的有色部分，包括瞳孔
        [eyebrows] 两侧眉毛
        [lips] 不包括口腔内部
       *[teeth] 张开的嘴的内部
    }

# Also the "People" menu button of the layers panel.
develop-people-name = 人物
develop-people-retouch-label = 修饰
develop-people-remove-blemishes = 去除瑕疵
develop-people-remove-blemishes-hint = 修复脸上的痘痘和小斑点。之后您可以更改每一处修复
develop-people-remove-red-eyes = 去除红眼
develop-people-remove-red-eyes-hint = 将因闪光灯而变红的瞳孔变暗

# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name =
    { $retouch ->
        [smooth-skin] 平滑皮肤
        [brighten-eyes] 提亮眼睛
       *[whiten-teeth] 美白牙齿
    }

# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint =
    { $retouch ->
        [smooth-skin] 添加一个使皮肤更均匀并保留毛孔的图层。可以在“细节”标签中更改
        [brighten-eyes] 添加一个使所有眼睛更明亮清晰的图层
       *[whiten-teeth] 添加一个使牙齿更亮、更少泛黄的图层
    }
develop-people-choose = 选择人物…
develop-people-choose-hint = 重新查找这张照片中的人物，以便只选择其中几个
develop-people-everyone = 所有人
develop-people-everyone-hint = 选择所有人物的这些部位
develop-people-person-hint = 仅选择此人。点击其他人可一并添加

# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = 人物 { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = 节点
develop-nodes-photo = 照片
develop-nodes-look = 外观
develop-nodes-result = 结果
develop-nodes-mask = 蒙版
develop-nodes-drag-layer-hint = 拖动到另一个图层上即可更改顺序
develop-nodes-drag-mask-hint = 拖动到另一个图层上即可在该处使用。如果该图层已有蒙版，则会互换

# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }

# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count } 个图层
develop-nodes-mask-empty = 空

# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name =
    { $mode ->
        [normal] 正常
        [multiply] 正片叠底
        [screen] 滤色
        [overlay] 叠加
        [soft-light] 柔光
        [hard-light] 强光
        [color] 颜色
        [luminosity] 明度
        [hue] 色相
        [saturation] 饱和度
        [difference] 差值
        [lighter-color] 浅色
       *[darker-color] 深色
    }

# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name =
    { $combine ->
        [add] 添加
        [subtract] 减去
       *[intersect] 相交
    }

# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name =
    { $shape ->
        [linear-gradient] 线性渐变
        [radial-gradient] 径向渐变
        [brightness-range] 亮度范围
        [color-range] 颜色范围
        [color-wheel] 色轮
        [brush] 画笔
        [subject] 主体
        [people] { $parts }
        [sky] 天空
        [ai-subject] AI 主体
       *[ai-sky] AI 天空
    }

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = 已删除 { $count } 个图层

# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = 已复制 { $count } 个图层

# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = 已将 { $count } 个图层编组
develop-status-group-dissolved = 已取消编组

# { $name } is the raw name of the added layer.
develop-status-layer-added = 已添加图层：{ $name }
develop-status-looking-for-subject = 正在查找主体…
develop-status-subject-selected = 已选择主体。可以使用更多的框或画笔进行改进
develop-status-looking-for-sky = 正在查找天空…
develop-status-sky-selected = 已选择天空。可以使用画笔进行改进

# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = 正在查找人物…

# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found =
    { $found-kind ->
        [none] 未找到人脸
        [one] 找到 1 张人脸
       *[many] 找到 { $count } 张人脸
    }
develop-status-no-face-found = 未找到人脸。请检查所选内容是否正确

# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = 已选择：{ $name }。可以在右侧选择更多部位

# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved =
    { $moved-kind ->
        [exchanged] 已互换两个图层的蒙版
       *[moved] 已将蒙版移动到另一个图层
    }

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = 无法删除图层：{ $technical-details }
develop-error-layers-duplicate = 无法复制图层：{ $technical-details }
develop-error-layers-toggle = 无法显示或隐藏图层：{ $technical-details }
develop-error-layers-group = 无法将图层编组：{ $technical-details }
develop-error-layers-ungroup = 无法取消编组：{ $technical-details }

# Shared by the layers panel and the node view.
develop-error-layer-toggle = 无法显示或隐藏图层：{ $technical-details }

# Shared by the layers panel and the node view.
develop-error-layer-move = 无法移动图层：{ $technical-details }
develop-error-layer-color-tag = 无法设置颜色标记：{ $technical-details }
develop-error-layer-thumbnail = 无法生成图层缩略图：{ $technical-details }
develop-error-layer-rename = 无法重命名图层：{ $technical-details }
develop-error-layer-opacity = 无法设置不透明度：{ $technical-details }
develop-error-layer-blend-mode = 无法设置混合模式：{ $technical-details }
develop-error-layer-adjustments = 无法更改调整：{ $technical-details }
develop-error-mask-combine = 无法设置组合模式：{ $technical-details }
develop-error-mask-remove = 无法移除蒙版：{ $technical-details }
develop-error-mask-feather = 无法设置羽化：{ $technical-details }
develop-error-mask-edge-smoothness = 无法设置边缘平滑度：{ $technical-details }
develop-error-mask-density = 无法设置密度：{ $technical-details }
develop-error-mask-invert = 无法反相蒙版：{ $technical-details }

# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = 无法更改蒙版：{ $technical-details }
develop-error-mask-clear-strokes = 无法清除笔触：{ $technical-details }
develop-error-mask-add = 无法添加蒙版：{ $technical-details }
develop-error-layer-add = 无法添加图层：{ $technical-details }
develop-error-range-color-pick = 无法选取范围颜色：{ $technical-details }

# Shared by the area tools and the people tool.
develop-error-nothing-selected = 未选择任何内容：{ $technical-details }
develop-error-nothing-changed = 没有任何更改：{ $technical-details }
develop-error-mask-move = 无法移动蒙版：{ $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = 比例
develop-crop-ratio-free = 自由
develop-crop-ratio-original = 原始
develop-crop-swap = 互换
develop-crop-swap-hint = 互换宽度和高度
develop-crop-straighten = 拉直
develop-crop-perspective-vertical = 垂直
develop-crop-perspective-horizontal = 水平

# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ 向左
develop-crop-turn-left-hint = 逆时针旋转 90°
develop-crop-turn-right = ⟳ 向右
develop-crop-turn-right-hint = 顺时针旋转 90°
develop-crop-flip = 翻转
develop-crop-flip-hint = 左右互换
develop-crop-reset = 重置
develop-crop-reset-hint = 显示拍摄时的整张照片

# Shared by the crop and the repair tool.
develop-done = 完成
develop-crop-done-hint = 关闭裁剪工具（Enter）
develop-crop-straighten-by-lines = 根据线条拉直

# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name =
    { $upright ->
        [level] 水平
        [vertical] 垂直
       *[full] 完整
    }
develop-crop-upright-hint =
    { $upright ->
        [level] 根据照片中找到的线条，仅旋转照片
        [vertical] 根据照片中找到的线条，使墙壁和其他垂直线平行
       *[full] 根据照片中找到的线条，使垂直线和水平线平行
    }
develop-crop-draw-lines = 绘制线条

# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = 沿应为垂直或水平的边缘画线。一条线会旋转照片，两条同方向的线还会校正透视
develop-crop-remove-lines = 移除线条
develop-crop-remove-lines-hint = 照片保持不变
develop-status-crop-line-too-strong = 此线条需要的校正过强
develop-status-looking-for-lines = 正在查找线条…
develop-status-photo-straightened = 已拉直照片

# The repair tool.
develop-error-repairs-place = 无法放置修复：{ $technical-details }
develop-error-repair-move = 无法移动修复：{ $technical-details }
develop-error-repair-source-move = 无法移动取样来源：{ $technical-details }
develop-error-nothing-repaired = 未修复任何内容：{ $technical-details }
develop-error-repair-delete = 无法删除修复：{ $technical-details }
develop-status-repair-deleted = 已删除修复
develop-error-repair-change = 无法更改修复：{ $technical-details }

# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = 修复 { $number }，共 { $count } 处
develop-repair-new = 新的修复

# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name =
    { $kind ->
        [heal] 修复
        [clone] 仿制
       *[red-eye] 红眼
    }
develop-repair-kind-hint =
    { $kind ->
        [heal] 使用另一区域的结构，以及斑点周围的颜色和亮度
        [clone] 原样复制另一区域
       *[red-eye] 将红色瞳孔变暗。圆圈内的其他内容保持不变
    }
develop-repair-size = 大小
develop-repair-softness = 柔和度
develop-repair-other-source = 其他来源
develop-repair-other-source-hint = 使用照片的另一区域。您也可以拖动白色圆圈

# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = 删除此修复
develop-repair-delete-all = 全部删除
develop-error-repairs-delete = 无法删除修复：{ $technical-details }

# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = 已删除 { $count } 处修复
develop-repair-note = 修复会更改位于所有图层和调整之下的照片。

# The repair search.
develop-repair-search-dust = 灰尘
develop-repair-search-sensitivity = 灵敏度
develop-repair-search-dust-hint = 修复平滑区域上的小黑点，例如天空中的黑点
develop-repair-search-find-dust = 查找灰尘
develop-repair-search-skin = 皮肤

# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = 修复脸上的痘痘和小斑点。深色的痣会保留。点击圆圈即可更改或删除修复
develop-repair-search-find-blemishes = 查找瑕疵
develop-repair-search-eyes = 眼睛
develop-repair-search-red-eyes-hint = 将因闪光灯而变红的瞳孔变暗。如要手动校正，请在上方选择“红眼”，然后点击瞳孔
develop-repair-search-find-red-eyes = 查找红眼
develop-repair-search-all = 所有修复
develop-repair-search-copy = 复制
develop-repair-search-copy-hint = 用于有相同灰尘的其他照片。如要粘贴到多张照片，请在图库中选择它们，然后右键点击其中一张
develop-repair-search-paste = 粘贴
develop-repair-search-paste-hint = 在这张照片中修复相机传感器上的相同位置
develop-status-looking-for-dust = 正在查找灰尘…
develop-status-looking-for-blemishes = 正在查找瑕疵…
develop-status-looking-for-red-eyes = 正在查找红眼…
develop-status-pasting-repairs = 正在粘贴修复…
develop-status-no-repairs-to-copy = 没有可复制的内容。红眼在其他照片中位于不同的位置

# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = 已复制 { $count } 处修复
develop-error-repairs-find = 无法查找修复：{ $technical-details }

# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = 未找到红眼
develop-status-no-red-eyes-found-with-outside = 未找到红眼。{ $outside } 处不在这张照片的范围内
develop-status-nothing-new-to-repair = 没有新的修复内容
develop-status-nothing-new-to-repair-with-outside = 没有新的修复内容。{ $outside } 处不在这张照片的范围内
develop-status-repairs-added = 已添加 { $count } 处修复
develop-status-repairs-added-with-outside = 已添加 { $count } 处修复。{ $outside } 处不在这张照片的范围内

# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = 正在修复 { $count } 张照片…

# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = 无法粘贴修复：{ $technical-details }

# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = 已修复 { $changed } 张照片
develop-status-repairs-pasted-with-outside = 已修复 { $changed } 张照片。{ $outside } 处修复不在照片范围内
develop-status-repairs-pasted-with-failed = 已修复 { $changed } 张照片。{ $failed } 张照片失败
develop-status-repairs-pasted-with-outside-and-failed = 已修复 { $changed } 张照片。{ $outside } 处修复不在照片范围内。{ $failed } 张照片失败

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom =
    { $kind ->
        [fit] 适合窗口 { $percent }%
       *[scale] { $percent }%
    }
develop-canvas-zoom-in-hint = 放大（滚轮）
develop-canvas-fit-hint = 适合窗口（双击照片）
develop-canvas-zoom-out-hint = 缩小（滚轮）

# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = 请在图库中选择一张

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  正在打开…

# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = 修改前
develop-focus-before-hint = 显示没有编辑的照片
develop-focus-compare-hint = 左侧为未编辑，右侧为已编辑

# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = 重新显示面板

# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = 退出
develop-focus-exit-hint = { $hint } 或 Esc

# The focus points.
develop-focus-points-name = 对焦点
develop-focus-points-hint = 显示相机的对焦位置
develop-focus-points-unavailable = 相机未在这张照片中保存对焦点

# The camera JPEG.
develop-camera-jpeg-name = 相机 JPEG
develop-camera-jpeg-hint = 显示相机生成的 JPEG，不包含您的编辑
develop-camera-jpeg-opening = 正在打开 JPEG…
develop-error-camera-jpeg-cannot-show = 无法显示 JPEG：{ $technical-details }
develop-error-camera-jpeg-show = 无法显示 JPEG：{ $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = 拖动即可查看其他区域，或点击照片
develop-error-loupe-update = 无法更新 100% 视图：{ $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = 图库未显示任何照片

# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = 第 { $position } 张，共 { $count } 张

# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }，副本 { $variant }

# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size =
    { $cropped ->
        [cropped] { $width } × { $height }，已裁剪
       *[neutral] { $width } × { $height }
    }

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name =
    { $tool ->
        [cursor] 光标
        [repair] 修复
        [gray] 灰色
        [brush] 画笔
        [linear] 线性
        [radial] 径向
        [brightness] 亮度
        [color] 颜色
        [wheel] 色轮
        [subject] 主体
        [dodge] 减淡
        [sky] 天空
       *[filmstrip] 胶片条
    }

# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = 选择图层并拖动蒙版控制柄
develop-tool-repair-help = 去除灰尘、瑕疵和细线
develop-tool-grey-help = 点击应为中性灰的地方以设置白平衡
develop-tool-dodge-help = 减淡和加深：逐步将照片的局部涂亮或涂暗
develop-tool-compare-hint = 拆分视图：左侧为未编辑，右侧为已编辑。可拖动分隔线
develop-tool-filmstrip-hint = 在下方显示图库中的照片
develop-tool-export-hint = 将打开的照片添加到导出队列
develop-tool-export-name = 导出
develop-tool-mask-name = 蒙版
develop-tool-people-select-label = 选择

# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help =
    绘制图层要更改的区域（{ $shortcut }）。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-brush-help-no-shortcut =
    绘制图层要更改的区域。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-linear-help =
    在照片上拖动，创建从一侧到另一侧的渐变。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-radial-help =
    在照片上拖动，创建圆形渐变。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-brightness-help =
    点击照片，选择具有该亮度的所有内容。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-color-help =
    点击照片，选择具有该颜色的所有内容。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-wheel-help =
    在色轮中选择颜色范围。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-subject-help =
    围绕对象画一个框即可将其选中。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-sky-help =
    选择天空，不包括其倒影。
    会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-people-help =
    修饰人物，或选择其头发、皮肤、眼睛或其他部位。
    选择的内容会添加到所选图层的蒙版。如果选择了背景，则会创建图层（{ $command }+Z 可将其移除）。
develop-tool-mask-help =
    将所选图层的蒙版显示为红色（{ $shortcut }）。
    没有任何更改的图层始终会显示。
develop-tool-mask-help-no-shortcut =
    将所选图层的蒙版显示为红色。
    没有任何更改的图层始终会显示。

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = 请在图库中选择照片，或在“修改”中打开一张照片以进行打印。
print-photos-not-loaded = 无法加载所选照片。
print-photos-to-print = 要打印的照片：
print-photo-number = 照片 { $number }
print-save-as-pdf = 存为 PDF…
print-print = 打印
print-presets-title = 预设
print-my-presets = 我的预设
print-save-as-preset = 存为预设…
print-save-as-preset-hint = 保存当前设置以便再次使用

# { $name } is the raw preset name.
status-print-preset-deleted = 已删除打印预设“{ $name }”
error-print-presets-save = 无法保存预设：{ $technical-details }
status-print-preset-saved = 已保存打印预设“{ $name }”
print-preset-new-name = “{ $name }”的新名称
print-preset-name-label = 预设名称
print-preset-name-taken = 另一个预设已使用此名称
status-print-preset-renamed = 已将打印预设重命名为“{ $name }”
print-printer = 打印机
print-no-printers = 未找到打印机。请改为存为 PDF。
print-choose-printer = 选择打印机
print-printer-default = { $name }（默认）
print-copies = 份数：
print-layout = 布局
print-template = 模板
print-layout-template =
    { $template ->
        [single-image] 单张图像
        [contact-sheet] 照片小样
       *[picture-package] 图片包
    }
print-rotate-to-fit = 旋转以适合
print-alignment = 对齐
print-alignment-value =
    { $alignment ->
       *[center] 居中
        [top-left] 左上
    }

# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "行数：" }
print-columns-prefix = { "列数：" }
print-spacing-prefix = { "间距：" }
print-cells = 单元格：
print-cell-size = { $width }×{ $height } 毫米
print-add-cell = + 添加单元格
print-page = 页面
print-paper = 纸张
print-paper-custom = 自定义
print-orientation = 方向
print-orientation-value =
    { $orientation ->
       *[portrait] 纵向
        [landscape] 横向
    }
print-margins = 边距（毫米）：
print-margin-side =
    { $side ->
        [top] { "上 " }
        [right] { "右 " }
        [bottom] { "下 " }
       *[left] { "左 " }
    }
print-output = 输出
print-dpi-prefix = { "DPI：" }
print-sharpening = 锐化
print-sharpening-value =
    { $preset ->
        [none] 无
        [print-glossy] 光面打印
        [print-matte] 哑光打印
       *[screen] 屏幕
    }
print-sharpening-amount = 数量
print-nothing-to-preview = 没有可预览的内容。
print-page-of = 第 { $current } 页，共 { $total } 页
print-guides = 参考线
print-choose-printer-first = 请先选择打印机。
print-printer-gone = 该打印机已不存在。请选择其他打印机。
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = 使用当前设置更新
print-preset-rename-menu = 重命名…
print-preset-changed-hint = 设置之后有更改。点击即可重新使用该预设。
print-preset-apply-hint = 点击以应用此预设

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG（复制原始文件）
export-format-unknown = 未知
export-overwrite-policy =
    { $policy ->
       *[ask] 询问
        [rename] 重命名
        [skip] 跳过
        [overwrite] 覆盖
    }
export-status-wait-finished = 请等待当前的导出完成，或将其停止
export-status-dropped = 之前的 { $count } 张照片尚无文件，已不在队列中
export-status-preset-missing = 项目的导出预设“{ $name }”已不存在

# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued =
    已将 { $filename }{ $copy-kind ->
        [zero] { "" }
       *[nonzero] （副本 { $copy }）
    }添加到导出队列：{ $count } 张照片{ $project-kind ->
        [same] { "" }
        [folder] 。第一张照片所属的项目决定文件夹和水印
       *[different] 。第一张照片所属的项目决定水印
    }
export-status-queued-already =
    { $filename }{ $copy-kind ->
        [zero] { "" }
       *[nonzero] （副本 { $copy }）
    }已在导出队列中
export-status-left-over = 上次导出还剩余 { $count } 张照片。如要导出其他照片，请清除队列
export-queue-header = 队列中有 { $count } 张照片
export-queue-clear = 清除
export-queue-empty = 队列中没有照片。请在“修改”或“图库”中选择“导出”。
export-queue-remove-hint = 从队列移除。照片会留在图库中
export-queue-photo-label-copy = { $filename }，副本 { $number }
export-action-publish = 发布…
export-action-export-and-publish = 导出并发布…
export-action-publish-hint = 会先询问画廊和访客权限
export-action-not-ready-hint = 请先将照片加入队列并选择保存位置
export-action-export = 导出
export-action-export-hint = 导出队列中的照片
export-camera-jpeg = RAW+JPEG 组合的相机 JPEG
export-camera-jpeg-publish-hint = 发布相机生成的 JPEG，不包含您的编辑
export-camera-jpeg-hint = 导出相机生成的 JPEG，不包含您的编辑，但会应用下方的所有设置。其他照片照常导出。
export-camera-jpeg-disabled-hint = 原始文件的副本始终为 RAW 文件
export-watermark = 水印
export-file = 文件
export-format = 格式
export-quality = 质量
export-lossless = 无损
export-lossless-hint = 原样保留每个像素。文件会大得多
export-bit-depth = 位深度
export-bit-depth-value =
    { $depth ->
        [bits-8] 8 位
       *[bits-16] 16 位
    }
export-hdr-color-space-hint = 色彩空间：Rec. 2020，10 位
export-hdr-jpeg-hint = 文件中也包含普通照片，因此在任何地方都能正确显示。支持 HDR 的应用和屏幕会显示更亮的高光（Ultra HDR、ISO 21496-1）。
export-hdr-avif-hint = 文件中只包含更亮的照片（HDR10）。不支持 HDR 的应用可能会显示得过暗或过亮。JPEG 文件在任何地方都能正确显示。
export-hdr = HDR：比白色更亮的高光
export-hdr-disabled-hint = 请先选择色彩空间，而不是您自己的配置文件
export-color-space = 色彩空间
export-profile = 配置文件…
export-profile-hint = 使用 RGB 或 CMYK 的 ICC 文件，例如您的冲印店提供的文件。
export-intent = 渲染方法
export-intent-hint = 如何处理无法打印的颜色。“可感知”会压缩所有颜色以腾出空间，“相对比色”则只会截去这些颜色。没有查找表的配置文件始终采用后者。
export-status-cmyk-profile = 此配置文件用于 CMYK。它适用于 JPEG 和 TIFF 文件
error-export-profile = 无法使用此配置文件：{ $technical-details }
export-size = 大小
export-resize = 调整大小
export-enlarge-hint = 对于小于所选大小的照片，由这台计算机上的网络生成新的细节，宽度最多放大到四倍。有显卡时每张照片需要几秒，没有显卡时需要几分钟
export-enlarge-no-size = 请选择大小以放大照片
export-sharpen-for = 锐化用途
export-sharpen-preset =
    { $preset ->
        [off] 关闭
        [screen] 屏幕
        [print-glossy] 光面打印
       *[print-matte] 哑光打印
    }
export-amount = 数量
export-metadata = 元数据
export-metadata-copy-hint = 原始文件的副本保留其所有元数据，包括自定义字段和位置。导出的元数据选项不会应用。
error-export-metadata-fields = 无法列出自定义元数据字段：{ $technical-details }
export-metadata-include = 包含
export-metadata-choice =
    { $choice ->
       *[all] 全部
        [none] 无
        [custom] 自定义
    }
export-metadata-camera = 相机、曝光和日期
export-metadata-location = 位置（GPS）
export-metadata-description = 标题和说明
export-metadata-comments = 评论
export-metadata-copyright = 版权和作者
export-metadata-keywords = 关键字
export-metadata-rating = 星级和色标
export-metadata-edits = Lumenark 的编辑
export-metadata-edits-hint = 其他人可能会看到您如何编辑照片
export-metadata-custom-fields = 自定义元数据字段
export-metadata-no-custom-fields = 尚无自定义字段。您可以在“设置”的“元数据”页面添加。
export-metadata-select-all = 全选
export-metadata-select-none = 取消全选
export-watermark-copy-hint = 原始文件的副本没有水印。
export-watermark-project-hint = 这些照片所属的项目有自己的水印，将改用该水印。
export-save-to = 保存到
export-destination =
    { $destination ->
        [folder] 一个文件夹
        [library-folders] 与图库相同的文件夹
       *[originals] 原始文件旁边
    }
export-destination-library-folders-hint = 每张照片会放入所选文件夹中与其虚拟文件夹对应的文件夹。位于多个虚拟文件夹中的照片只导出一次。
export-destination-originals-hint = 每张照片会放入其原始文件所在的文件夹。其中的文件永远不会被替换。
export-if-file-exists = 如果文件已存在
export-folder = 文件夹
export-choose-folder = 选择…
export-no-folder-chosen = 未选择文件夹
export-only-for-project = 仅用于这些照片，因为其项目在磁盘上有自己的文件夹。

# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label =
    { $kind ->
        [full] 完整分辨率
        [long-edge] 长边 { $pixels } 像素
        [width] 宽度 { $pixels } 像素
        [height] 高度 { $pixels } 像素
       *[percent] 大小的 { $percent }%
    }
export-own-size-long-edge = 长边…
export-own-size-width = 宽度…
export-own-size-height = 高度…
export-own-size-percent = 百分比…
export-resize-drag-hint-enlarged = 点击以输入数字，或拖动。较小的照片会使用 AI 放大
export-resize-drag-hint-not-enlarged = 点击以输入数字，或拖动。较小的照片不会放大

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = 等待中
export-state-not-exported = 未导出
export-state-stopped-hint = 导出已停止
export-state-exporting = 正在导出…
export-state-exported = 已导出
export-state-skipped-hint = 文件已存在：{ $path }
export-state-skipped = 已跳过
export-state-failed = 失败
export-status-exported-file = 已导出：{ $path }
export-status-skipped-file = 未导出，文件已存在：{ $path }

# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary =
    { $start ->
        [stopped] 导出已停止
       *[finished] 导出已完成
    }：已导出 { $written } 张{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] ，已跳过 { $skipped } 张
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 张失败
    }{ $remaining-kind ->
        [zero] { "" }
       *[nonzero] ，{ $remaining } 张未导出
    }
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }，正在放大 { $percent }%
error-export-failed = 导出失败：{ $technical-details }
error-export-folder-missing = 导出失败：未找到文件夹 { $path }。请连接其驱动器，或选择另一个文件夹
export-status-exporting = 正在导出 { $count } 张照片…
export-stopping = 正在停止…
export-stop = 停止导出
export-show = 显示
export-continue = 继续导出
export-continue-hint = 使用相同的设置和名称导出其余照片
export-left-to-export = 还有 { $count } 张照片要导出
error-export-queue-save = 无法保留导出队列：{ $technical-details }
export-stopping-after-current = 将在当前照片完成后停止…
export-cancel-hint = 在当前照片完成后或放大过程中停止。已导出的文件会保留
export-retry-failed = 重试失败的 { $count } 张
export-retry-remaining = 导出其余 { $count } 张
export-retry-hint = 不包括已完成的照片。使用上方的设置

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG 组合的 JPEG
export-preset-summary-enlarges = 较小的照片会使用 AI 放大
export-preset-summary-watermark = 水印：{ $text }
export-preset-summary-destination =
    { $destination ->
        [folder] 保存到：一个文件夹
        [library-folders] 保存到：与图库相同的文件夹
       *[originals] 保存到：原始文件旁边
    }
export-preset-summary-folder = 文件夹：{ $folder }

# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name =
    { $preset ->
        [original] 原始
        [instagram] Instagram
        [web] 网页
        [web-webp] 网页（WebP）
        [print] 打印
        [print-jpeg] 打印（JPEG）
        [email] 电子邮件
       *[dng-archive] DNG（存档）
    }
export-builtin-preset-description =
    { $preset ->
        [original] 完整分辨率，最低压缩
        [instagram] 1080 像素 JPEG，针对社交媒体优化
        [web] 2048 像素 JPEG，用于网页画廊
        [web-webp] 2048 像素 WebP，用于现代浏览器
        [print] 完整分辨率的 16 位 TIFF，Adobe RGB
        [print-jpeg] 完整分辨率的 JPEG（质量 95），Adobe RGB
        [email] 1024 像素 JPEG，用于分享
       *[dng-archive] 将原始 RAW 文件复制为 DNG
    }
export-presets-title = 预设
export-my-presets = 我的预设
export-no-presets = 尚无预设。请在右侧选择设置并保存。
export-save-as-preset = 存为预设…
export-save-as-preset-hint = 保存右侧的设置以便再次使用
status-export-preset-deleted = 已删除导出预设“{ $name }”
error-export-presets-save = 无法保存预设：{ $technical-details }
status-export-preset-saved = 已保存导出预设“{ $name }”
export-preset-new-name = “{ $name }”的新名称
export-preset-name-label = 预设名称
export-preset-destination-hover =
    { $destination ->
        [folder] 一个文件夹
        [library-folders] 与图库相同的文件夹
       *[originals] 原始文件旁边
    }：{ $folder }
export-preset-include-destination = 包含保存位置
export-preset-name-taken = 另一个预设已使用此名称
status-export-preset-renamed = 已将导出预设重命名为“{ $name }”
error-export-preset-rename = 无法重命名预设：{ $technical-details }
export-preset-update = 使用当前设置更新
export-preset-rename-menu = 重命名…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = 设置之后有更改。点击即可重新使用该预设。

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end =
    { $end ->
        [week] 7 天后
        [month] 30 天后
        [three-months] 90 天后
        [year] 一年后
       *[date] 指定日期
    }
gallery-visitors-may = 访客可以
gallery-rights =
    { $rights ->
       *[view] 查看
        [comment] 评论
        [comment-and-rate] 评论和评星
    }
gallery-rights-view-hint = 查看照片。任何人都不能编辑。
gallery-rights-comment-hint = 查看照片并撰写评论。任何人都不能编辑。
gallery-rights-comment-and-rate-hint = 查看照片、撰写评论、评星和添加颜色标记。任何人都不能编辑。
gallery-bring-back = 带回 Lumenark
gallery-bring-back-comments = 评论
gallery-bring-back-comments-disabled = 访客不能评论
gallery-bring-back-ratings = 星级和颜色
gallery-bring-back-ratings-disabled = 访客不能评星
gallery-link-ends = 链接到期

# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = 请输入将来的日期，例如 2027-01-31
gallery-publish-heading = 发布 { $count } 张照片
gallery-watermark-value = “{ $text }”
gallery-watermark-none = 无。访客可以下载没有水印的图片
gallery-publish = 发布
gallery-publish-disabled-hint = 请先输入名称和链接到期时间
gallery-section = 画廊
gallery-new-gallery = 新建画廊
gallery-name = 名称
gallery-name-hint = 访客可以看到
gallery-send-with = 随照片发送
gallery-send-with-hint = 其他所有内容都留在这台计算机上。以后无法更改此设置。
gallery-metadata-title = 标题
gallery-metadata-caption = 说明
gallery-metadata-capture-time = 拍摄时间
gallery-metadata-camera = 相机和曝光
gallery-metadata-copyright = 作者和版权
gallery-metadata-copyright-hint = 保存在图片内。画廊不会显示
gallery-metadata-location = 位置
gallery-metadata-location-hint = 访客可以看到照片的拍摄地点

# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms =
    访客可以：{ $rights ->
        [view] 查看
        [comment] 评论
       *[comment-and-rate] 评论和评星
    }。链接将于 { $end } 到期。
gallery-existing-location-shown = 此画廊会显示照片的位置。
gallery-existing-location-not-shown = 此画廊不显示照片的位置。
gallery-existing-photos-hint = 已在此画廊中的照片会更新图片，并保留评论。标题和其他元数据保持发布时的内容。
gallery-estimate-now = 发送照片时您可以继续工作。
gallery-estimate-minutes = 如果 Hub 采用通常的请求限制，大约需要 { $minutes } 分钟。您可以继续工作，也可以关闭 Lumenark。下次启动时会继续。
gallery-export-to = 导出到
gallery-export-to-choice =
    { $choice ->
       *[files] 文件
        [gallery] 画廊
        [both] 两者
    }
gallery-show-galleries = 显示画廊
gallery-pictures = 画廊图片
gallery-colors-hint = 颜色为 sRGB。原始文件永远不会发送到画廊。
gallery-status-watermark-location = 水印位于右侧的“导出”模块中
error-gallery-edits-save = 由于无法保存编辑，照片未发布：{ $technical-details }
gallery-status-connect-hub = 请先连接 Lumenark Hub
error-gallery-publish = 照片未发布：{ $technical-details }
status-gallery-added = 已将 { $count } 张照片添加到画廊“{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = 正在发布，剩余 { $count } 张照片
gallery-state-not-finished = 未完成
gallery-state-ended = 链接已被终止
gallery-state-link-ended-on = 链接已于 { $end } 到期
gallery-state-link-works-until = 链接有效期至 { $end }

# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary =
    { $photos } 张照片 · 访客可以：{ $rights ->
        [view] 查看
        [comment] 评论
       *[comment-and-rate] 评论和评星
    }{ $feedback-kind ->
        [zero] { "" }
       *[nonzero] { " · " }{ $feedback } 条评论和评分
    }
gallery-copy-link = 复制链接
gallery-open = 打开
gallery-stop-publishing = 停止发布
gallery-continue = 继续
gallery-change-terms = 更改…
gallery-change-terms-hint = 访客的权限以及链接的到期时间
gallery-change-terms-disabled-hint = 链接创建后即可更改
gallery-end-link = 终止链接…
gallery-give-up = 放弃…
gallery-hide-photos = 隐藏照片
gallery-photos = 照片
gallery-retry-failed = 重试失败的 { $count } 张
gallery-retry-hint = 使用当前的编辑
gallery-take-out = 移出…
gallery-take-out-disabled-hint = 请先停止发布
gallery-status-ended = 画廊已终止。访客无法再打开
error-gallery-store-change = 无法保存画廊的更改：{ $technical-details }
gallery-window-title = 画廊
gallery-no-galleries = 尚无画廊。
gallery-no-galleries-hint = 如要发布照片，请在“导出”模块中选择“画廊”。
gallery-on-server = 位于 { $server }
gallery-other-computers = 来自其他计算机
gallery-other-computers-hint = 其名称、链接和照片只有那些计算机才知道。
gallery-share-dates = 创建于 { $created }，到期于 { $ends }
gallery-question-end-title = 要终止“{ $name }”吗？
gallery-question-end-body = 访客将无法再打开此画廊。此操作无法撤销，但您可以使用新链接重新发布照片。
gallery-question-end-accept = 终止
gallery-question-end-share-title = 要终止此链接吗？
gallery-question-end-share-body = 访客将无法再打开此画廊。此操作无法撤销。
gallery-question-end-share-accept = 终止链接
gallery-question-take-out-title = 要将这张照片移出画廊吗？
gallery-question-take-out-body = 访客将不会再看到它。照片会留在您的图库中。
gallery-question-take-out-accept = 移出
gallery-change-title = 更改画廊

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }”已发布
publishing-notice-not-finished = “{ $name }”未完成
error-galleries-read = 无法读取画廊：{ $technical-details }
error-gallery-read = 无法读取画廊：{ $technical-details }
error-publishing-failed = 发布失败：{ $technical-details }
error-publishing-stop = 无法停止发布：{ $technical-details }
error-publishing-pause-backup = 无法暂停备份中的画廊：{ $technical-details }
publishing-stop-hint = 您可以稍后在菜单的“画廊”中继续
publishing-progress = { $done } / { $total }
publishing-continues-in = { $seconds } 秒后继续
publishing-publishing = 正在发布
publishing-hide-message = 隐藏此消息

# Shared shell controls and Settings child pages in this increment.
action-reset = 重置
action-export = 导出…
action-import = 导入…

# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = 撤销“{ $name }”中的更改
settings-name-label = 名称

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = 主题
theme-save-as = 另存为…
theme-save-as-hint = 用一个名称保存当前外观

# { $name } is the raw built-in or user theme name.
theme-reset-hint = 恢复为“{ $name }”
theme-update = 更新

# { $name } is the raw built-in or user theme name.
theme-update-hint = 将当前外观保存到“{ $name }”
theme-rename = 重命名…
theme-delete-hint = 当前外观会保留
theme-export-hint = 将当前外观保存为文件，供另一台计算机使用
theme-import-hint = 从文件添加主题并使用
theme-name-hint = 名称
theme-save-anyway = 仍然保存
theme-name-disabled-hint = 请选择其他主题未使用的名称
theme-faint-warning = ⚠ 部分文字颜色太淡，不易阅读。请查看下方列表。

# { $name } is the raw built-in or user theme name.
status-theme-saved = 已保存主题“{ $name }”

# { $name } is the raw new theme name.
status-theme-renamed = 已将主题重命名为“{ $name }”

# { $name } is the raw deleted theme name.
status-theme-deleted = 已删除主题“{ $name }”
error-themes-save = 无法保存主题：{ $technical-details }

# { $path } is the raw export destination.
status-theme-exported = 已导出到 { $path }
error-theme-export = 无法导出主题：{ $technical-details }
error-theme-import = 无法导入主题：{ $technical-details }

# { $name } is the raw imported theme name.
status-theme-imported = 已导入主题“{ $name }”
theme-file-filter = 主题
theme-accent-color = 强调色
theme-choose-color-hint = 选择任意颜色
theme-other-color = 其他
theme-around-photo = 照片周围
theme-around-photo-hint = 仅限灰色，因为带有色调会影响您对颜色的判断
theme-spacing = 间距

# { $density } is a stable select key, not display text.
theme-density =
    { $density ->
        [comfortable] 宽松
       *[compact] 紧凑
    }
theme-text-size = 文字大小

# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size }%

# { $key } is the technical platform modifier token.
theme-text-size-shortcut = 或按 { $key } 加 +、− 或 0
theme-legibility = 易读性

# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } 比 1
theme-contrast-good = 良好
theme-contrast-too-faint = ⚠ 太淡
theme-contrast-minimum = 对比度应至少为 4.5 比 1。

# { $accent } is a stable service descriptor key, not display text.
theme-accent-name =
    { $accent ->
        [orange] 橙色
        [yellow] 黄色
        [green] 绿色
        [teal] 蓝绿色
        [blue] 蓝色
        [violet] 紫罗兰色
       *[pink] 粉色
    }

# { $gray } is a stable app descriptor key, not display text.
theme-gray-name =
    { $gray ->
        [black] 黑色
        [near-black] 近黑色
        [dark-gray] 深灰色
        [middle-gray] 中灰色
        [light-gray] 浅灰色
       *[white] 白色
    }

# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name =
    { $contrast ->
        [text-on-panels] 面板上的文字
        [secondary-text-on-panels] 面板上的次要文字
        [accent-on-panels] 面板上的强调色
       *[text-on-accent] 强调色上的文字
    }

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = 用于没有其他合适位置的信息，例如客户或作业编号。请在图库的照片旁填写。这些字段也包含在 XMP 附属文件以及带有全部元数据的导出中。
custom-fields-library-unavailable = 图库不可用。
custom-field-new-name-hint = 新字段的名称
custom-field-delete-hint = 删除此字段
custom-field-delete-disabled-hint = 有照片或模板正在使用或曾经使用此字段。您只能重命名。
custom-field-not-used = 未使用

# { $source } is the raw field namespace.
custom-field-not-used-from-source = 未使用，来自 { $source }

# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count } 张照片，来自 { $source }

# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = 目录中未找到自定义字段：{ $id }

# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = 仍有值或模板在使用此自定义字段：{ $id }

# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = 目录中未找到自定义元数据模板：{ $id }

# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = 此处已使用自定义元数据名称 { $name }

# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = 自定义元数据无效：{ $technical-details }

# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = 经常相同的文本，例如某个客户的文本。可以在图库的照片旁或导入照片时使用模板。模板永远不会替换已有的值。
custom-templates-add-field-first = 请先添加自定义字段。
custom-template-name-hint = 客户甲
custom-template-value-hint = 未填写
custom-template-save = 保存模板
custom-template-save-disabled-hint = 请输入名称，并至少为一个字段输入文本
custom-template-edit = 编辑…
custom-template-edit-hint = 更改此模板。照片保留其值
custom-template-delete-hint = 删除此模板。照片保留其值
custom-template-new = 新建模板…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = 新评论署名所用的显示名称。更改名称不会改变现有评论。该名称只属于此用户和这台计算机；设置配置和导出的设置文件不包含它。如果您连接 Lumenark Hub，其他人会在那里看到此名称。
collaboration-name-title = 新评论的名称
collaboration-save-name = 保存名称
collaboration-reset-os-name = 恢复为系统名称
collaboration-reset-os-name-hint = 重新使用这台计算机的用户账户名称
status-collaboration-name-os = 名称已恢复为系统账户名称
status-collaboration-name-saved = 已保存协作名称
collaboration-name-error-empty = 评论无效：评论作者不能为空

# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = 评论无效：评论作者不能超过 { $max } 个字符
collaboration-name-error-control = 评论无效：评论作者包含不支持的控制字符

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name =
    { $action ->
        [undo] 撤销
        [redo] 重做
        [copy-adjustments] 复制调整
        [paste-adjustments] 粘贴调整
        [new-layer] 新建图层
        [group-layers] 图层编组
        [ungroup-layers] 取消图层编组
        [duplicate-layer] 复制图层
        [toggle-layer] 显示或隐藏图层
        [brush-size-down] 减小画笔
        [brush-size-up] 增大画笔
        [previous-photo] 上一张照片
        [next-photo] 下一张照片
        [show-before] 显示修改前
        [toggle-compare] 对比修改前后
        [toggle-filmstrip] 胶片条
        [toggle-mask-overlay] 蒙版叠加
        [toggle-focus-points] 对焦点
        [show-camera-jpeg] 相机 JPEG
        [toggle-focus-mode] 专注模式
        [toggle-second-window] 第二窗口
        [tool-cursor] 光标工具
        [tool-crop] 裁剪工具
        [tool-brush] 画笔工具
        [tool-dodge-burn] 减淡和加深
        [tool-repair] 修复工具
        [tool-grey] 选取中性灰
        [show-grid] 网格
        [show-loupe] 放大
        [compare-photos] 对比两张照片
        [select-all] 选择所有照片
        [open-photo] 打开照片
        [rating-0] 星级：无星
        [rating-1] 星级：1 星
        [rating-2] 星级：2 星
        [rating-3] 星级：3 星
        [rating-4] 星级：4 星
        [rating-5] 星级：5 星
        [flag-pick] 旗标：选中
        [flag-reject] 旗标：排除
        [flag-none] 旗标：无
        [label-red] 色标：红色
        [label-orange] 色标：橙色
        [label-yellow] 色标：黄色
        [label-green] 色标：绿色
        [label-blue] 色标：蓝色
        [label-purple] 色标：紫色
        [label-magenta] 色标：洋红
        [capture] 使用相机拍摄照片
        [delete] 删除（图层、修复或照片）
        [cancel] 取消或关闭
        [import] 导入照片
        [export] 导出照片
       *[settings] 设置
    }

# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name =
    { $category ->
        [general] 常规
        [library] 图库
        [rating-flags-labels] 星级、旗标和色标
        [edit] 编辑
        [tools] 工具
        [layers] 图层
       *[view] 视图
    }

# { $context } is a stable shortcut-context key.
shortcut-context =
    { $context ->
        [library] 在图库中
        [develop] 在“修改”中
       *[everywhere] { "" }
    }
shortcut-search = 搜索
shortcut-reset-all = 全部重置
shortcut-export-hint = 将快捷键保存为文件，供另一台计算机使用
shortcut-same-key-hint = 同一个按键在图库和“修改”中可以执行不同的操作。
shortcut-nothing-found = 未找到任何内容
shortcut-press-key = 请按下一个键…
shortcut-no-key = 无按键
shortcut-no-binding = 无
shortcut-choose-key-hint = 点击以选择另一个按键

# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = 同时用于{ $names }

# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } 已用于{ $names }。

# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = 之后{ $names }将没有按键

# { $action } is the freshly rendered action label.
shortcut-conflict-take = 用于“{ $action }”
shortcut-choose-another-key = 选择另一个按键

# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”

# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }”和“{ $second }”

# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }”和{ $rest }
shortcut-file-filter = 键盘快捷键

# { $path } is the raw export destination.
status-shortcuts-exported = 已导出到 { $path }
error-shortcuts-export = 无法导出快捷键：{ $technical-details }
status-shortcuts-imported = 已导入快捷键
error-shortcuts-import = 无法导入快捷键：{ $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = 自动
settings-screen-colors-hint = 您的屏幕可以显示的颜色
settings-screen-colors-profile-button = 配置文件…
settings-screen-colors-profile-hint = 使用经过校准的屏幕的配置文件（ICC 文件）
settings-screen-colors-each-screen = 每个屏幕都有自己的选择。如要设置另一个屏幕，请先将 Lumenark 窗口移到该屏幕上。
settings-screen-colors-note =
    { $kind ->
        [from-display-p3] macOS 会为您的每个屏幕转换颜色，因此无需选择。Lumenark 以 Display P3 提供颜色，其包含的颜色多于 sRGB。
        [from-srgb-macos] macOS 会为您的每个屏幕转换颜色，因此无需选择。
        [from-srgb] 此屏幕已开启 HDR 或自动颜色管理，因此由 Windows 转换颜色。两者都关闭后，会重新使用您自己的选择。
        [own-choice] 这是您自己的选择，与系统设置无关。
        [probably-from-srgb] 您的桌面环境会为屏幕转换颜色，并要求使用 sRGB。只有在确定您的桌面环境不会转换时，才选择其他选项。
        [no-profile] 系统中没有为此屏幕设置颜色配置文件，因此使用 sRGB。
        [unusable] 无法使用系统中设置的颜色配置文件，因此使用 sRGB。
       *[system-profile] 使用系统中为此屏幕设置的颜色配置文件。
    }

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = 显示比白色更亮的高光
screens-hdr-problem =
    { $kind ->
        [no-brighter] 此屏幕无法显示比白色更亮的内容。
        [off-windows] 此屏幕没有 HDR，或 HDR 已在 Windows 设置的“系统”>“屏幕”中关闭。
        [needs-wayland] 在 Linux 上，此功能需要使用 Wayland 的桌面环境，例如 GNOME 48 或 KDE Plasma 6.3 及更高版本。
        [desktop-unsupported] 您的桌面环境不支持此功能。需要 GNOME 48 或 KDE Plasma 6.3 及更高版本。
        [driver-too-old] 此屏幕的 HDR 已关闭，或显卡驱动程序过旧。需要 Mesa 25.1 及更高版本，或较新的 NVIDIA 驱动程序。
       *[off-system] HDR 已在系统设置的“显示器”中关闭，或屏幕没有 HDR。
    }
screens-hdr-peak-label = 屏幕的最亮高光
screens-hdr-peak-unknown = 未知
screens-hdr-peak-nits = { $peak } 尼特
screens-hdr-peak-hint = 您的桌面环境没有提供此信息。请查看屏幕的技术数据，例如 DisplayHDR 600 为 600。
screens-hdr-headroom-note = 高光最高可达白色亮度的 { $headroom } 倍。软打样、缩略图和用于普通屏幕的文件没有更亮的高光。

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = 无法使用屏幕的颜色配置文件：{ $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = 由桌面环境决定
screens-second-screen-missing = { $screen }，未连接
screens-second-screen-label = { $name }（{ $connector }）
screens-second-screen-size = { $screen }，{ $width } × { $height }
screens-second-screen-hint = 窗口打开时会占满此屏幕
status-second-screen-disconnected = 第二窗口所在的屏幕已断开连接

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = 在另一个屏幕的窗口中显示照片
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = 第二窗口 – Lumenark
error-second-window-update = 无法更新第二窗口：{ $technical-details }
screens-second-window-full-screen-hint = 无边框
screens-second-window-full-screen = 全屏
screens-second-window-leave-full-screen = 退出全屏

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use =
    { $use ->
        [nothing] 无
        [size] 大小
        [strength] 强度
       *[both] 大小和强度
    }
pen-pressure-use-hint = 笔压增大时改变的内容。已完成的笔触保持不变。
pen-settings-brush-title = 画笔
pen-settings-pressure-changes = 笔压改变
pen-settings-feel = 手感
pen-settings-feel-soft = 柔软
pen-settings-feel-firm = 坚硬
pen-settings-feel-hint = 需要用多大的力。双击可恢复为中间值。
pen-settings-smallest-size = 最小大小
pen-settings-smallest-size-hint = 笔压很轻时画笔的大小
pen-settings-smallest-size-disabled = 笔压不会改变大小
pen-settings-smallest-strength = 最小强度
pen-settings-smallest-strength-hint = 笔压很轻时画笔的强度
pen-settings-smallest-strength-disabled = 笔压不会改变强度
pen-settings-smooth-strokes = 平滑笔触
pen-settings-smooth-strokes-hint = 减轻手抖的影响。线条会稍晚跟随手写笔。
pen-settings-try-title = 试用手写笔
pen-settings-second-window-title = 第二窗口
pen-settings-touch-title = 触控
pen-settings-fingers-move = 用手指移动和缩放照片
pen-settings-fingers-move-hint = 否则手指用于绘制。使用手写笔时会忽略手掌。
pen-settings-found-tablets-title = 找到的数位板
pen-settings-tablet-keys-title = 数位板的按键和拨盘

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help =
    { $platform ->
        [windows] 未找到数位板。在 Windows 上，手写笔的使用方式与鼠标相同；笔压需要在数位板驱动程序中开启“Windows Ink”。
        [macos] 未找到数位板。在 macOS 上，Lumenark 尚不能读取手写笔；其使用方式与鼠标相同。
       *[other] 未找到数位板。在 Wayland 上，桌面环境必须支持数位板协议。在 X11 上，手写笔的使用方式与鼠标相同。如果桌面环境的设置中没有显示数位板，驱动程序可能将手写笔作为鼠标提供。
    }
pen-device-capabilities =
    { $capabilities ->
        [none] 未报告任何功能
        [pressure] 笔压
        [tilt] 倾斜
        [eraser] 橡皮擦
        [pressure-tilt] 笔压、倾斜
        [pressure-eraser] 笔压、橡皮擦
        [tilt-eraser] 倾斜、橡皮擦
       *[pressure-tilt-eraser] 笔压、倾斜、橡皮擦
    }
pen-now-label = 手写笔当前状态：
pen-now-away = 离开
pen-now-tip = 笔尖
pen-now-eraser = 橡皮擦
pen-button-name =
    { $button ->
        [tip] 笔尖
        [lower] 下方按钮
       *[upper] 上方按钮
    }
pen-now-buttons-one = （{ $first }）
pen-now-buttons-two = （{ $first }、{ $second }）
pen-now-buttons-three = （{ $first }、{ $second }、{ $third }）

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = 请在此处绘制。不会更改任何照片。
pen-trial-clear = 清除
pen-trial-pressure = 笔压 { $percent }%
pen-trial-no-pressure = 未检测到笔压
pen-no-pressure-help =
    { $platform ->
        [windows] 这是鼠标，或没有笔压的手写笔。如果是手写笔，请在数位板驱动程序的设置中开启“Windows Ink”。
        [macos] 在 macOS 上，Lumenark 尚不能读取手写笔的笔压。
       *[other] 这是鼠标，或没有笔压的手写笔。Lumenark 可以在 Wayland 上读取笔压，但在 X11 上尚不能。如果桌面环境的设置中没有显示数位板，驱动程序可能将手写笔作为鼠标提供。
    }

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools =
    { $tools ->
        [with-pen] 在该处使用手写笔时
        [always] 始终
       *[never] 从不
    }
pen-tablet-move-photo-hint = 移动照片
pen-tablet-brush-hint = 绘制图层的蒙版
pen-tablet-erase-hint = 从蒙版擦除
pen-tablet-slider-size = 大小
pen-tablet-slider-strength = 强度
pen-tablet-mask-hint = 将所选图层的蒙版显示为红色

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = 显示同一张照片，用于数位屏或任何其他屏幕。桌面必须扩展主屏幕，而不是镜像。
pen-second-window-screen = 屏幕
pen-second-window-tools = 工具
pen-second-window-tools-hint = 第二窗口中的画笔、橡皮擦和修复
pen-second-window-side-label = 工具所在的一侧
pen-second-window-side-left = 左
pen-second-window-side-right = 右
pen-second-window-open-with-app = 如果屏幕已连接，随应用一起打开
pen-second-window-open-with-app-disabled = 请先选择屏幕
pen-second-window-show-pen = 在主窗口中也显示手写笔
pen-second-window-main-follows = 主窗口显示照片的相同区域
pen-second-window-main-follows-hint = 在第二窗口中缩放和移动时，主窗口也会同步
pen-second-window-close = 关闭第二窗口
pen-second-window-open = 打开第二窗口

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use =
    { $use ->
        [nothing] 无
        [brush-size] 画笔大小
        [brush-strength] 画笔强度
        [zoom] 缩放
        [photos] 下一张和上一张照片
       *[history] 重做和撤销
    }
pen-no-keys-help =
    { $platform ->
        [linux] 桌面环境没有报告按键或拨盘。在 Wayland 上，只有桌面环境能识别数位板，且其设置中没有为它们指定其他用途时，才会报告。如果驱动程序为它们发送键盘快捷键，请在驱动程序中选择，并在此处查看或更改：
       *[other] 在此系统上，数位板的驱动程序会为其按键和拨盘发送键盘快捷键。请在驱动程序中选择，并在此处查看或更改：
    }
pen-tablet-keys-shortcuts-button = 快捷键…
pen-tablet-keys-hint = 按下按键或转动拨盘，即可在此处找到它。在此期间它们不会执行其他操作。
pen-tablet-fallback-name = 数位板
pen-dial-kind-name =
    { $kind ->
        [dial] 拨盘
        [ring] 触控环
       *[strip] 触控条
    }
pen-dial-kind-name-numbered =
    { $kind ->
        [dial] 拨盘 { $number }
        [ring] 触控环 { $number }
       *[strip] 触控条 { $number }
    }
pen-key-name = 按键 { $number }
pen-key-action-nothing = 无

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name =
    { $capability ->
        [denoise] 降噪
        [sharpen] 锐化
        [super-resolution] 超分辨率
        [subject-masking] 主体蒙版
        [sky-masking] 天空蒙版
        [background-masking] 背景蒙版
        [auto-tagging] 自动添加关键字
        [culling-assist] 选片辅助
        [content-aware-remove] 内容识别移除
        [natural-language-edit] 自然语言编辑
       *[other] { $capability }
    }
ai-feature-suggest-keywords = 建议关键字
ai-provider-choice =
    { $provider ->
        [ollama-local] 使用 Ollama
        [mistral-cloud] 使用 Mistral AI ☁
        [claude-cloud] 使用 Anthropic Claude ☁
        [openai-compatible] 使用其他服务器（兼容 OpenAI）☁
       *[other] { $provider }
    }
ai-provider-off = 关闭
ai-settings-empty-hint = 在图库中使用“建议关键字”即可添加建议的关键字。
ai-introduction-ollama = Ollama 是一款在您的计算机上运行 AI 模型的免费应用。请从 ollama.com 安装，然后安装一个可以识别照片的模型，例如 llava。
ai-introduction-mistral = 您需要法国公司 Mistral AI 的账户，以及来自 console.mistral.ai 的 API 密钥。Mistral AI 可能会对每张照片收费。
ai-introduction-anthropic = 您需要美国公司 Anthropic 的账户，以及来自 platform.claude.com 的 API 密钥。Anthropic 会对每张照片收费。模型 claude-haiku-5-5 的费用远低于默认模型。
ai-introduction-openai-compatible = OpenAI 和许多其他提供商，以及在您自己的计算机上运行的程序，例如 LM Studio。大多数提供商需要 API 密钥，并对每张照片收费。
ai-settings-address = 地址
ai-settings-model = 模型
ai-settings-endpoint-hint = 例如 https://api.openai.com/v1
ai-settings-model-hint = 可以识别照片的模型
ai-permission-local = 照片留在这台计算机上。
ai-permission-remote = ☁ 照片会发送到 { $server }
ai-permission-explanation = 仅在您请求关键字，或您在下方允许的助手请求时才会发送。发送的是缩小的副本，不包含位置和其他元数据。保留多长时间由提供商决定。
ai-permission-allow = 允许将照片发送到那里
ai-permission-assistants = 助手也可以将照片发送到那里
ai-permission-assistants-hint = 适用于您在“助手”中连接的助手。由助手选择照片，提供商可能会对每张照片收费
ai-api-key-label = API 密钥
ai-api-key-temporary = ✔ 保留到您关闭 Lumenark 为止
ai-api-key-keychain = ✔ 已保存在这台计算机的钥匙串中
ai-api-key-remove = 移除密钥
ai-api-key-save = 保存密钥
ai-check-connection = 检查连接
ai-check-no-photo-hint = 不会发送照片

# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health =
    { $works-kind ->
        [healthy] { "✔ " }
       *[unavailable] { "" }
    }{ $health-kind ->
        [ready] 可以使用模型 { $model }
        [reachable-unknown] 可以连接 { $provider }，但它没有说明是否提供 { $model }
        [model-missing] { $provider } 没有模型 { $model }
        [model-cannot-see] 模型 { $model } 无法识别照片
        [ollama-status] Ollama 返回状态 { $status }
        [ollama-missing]
            Ollama 没有模型 { $model }。请使用以下命令安装：ollama pull { $model }{ "\u000A" }已安装的模型：{ $installed-kind ->
                [none] 无
               *[present] { $installed }
            }
       *[raw] { $technical-details }
    }
ai-choose-provider-first = 请先在设置中选择建议关键字的方式
ai-allow-photos-first = 请先在设置中允许将照片发送给提供商
ai-no-catalog-open = 未打开目录

# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error =
    无法建议关键字：{ $problem-kind ->
        [none] { "" }
       *[present] { $problem }
    }
ai-key-remove-failed =
    无法从钥匙串删除 API 密钥：{ $kind ->
        [missing] API 密钥不在这台计算机上。请在设置中重新输入
        [locked] 这台计算机的钥匙串已锁定或不可用
        [not-working] 这台计算机的钥匙串无法工作
       *[raw] { $technical-details }
    }

# Stable app-owned configuration and keychain failures.
ai-config-enter-address = 请先输入地址
ai-config-invalid-address = 这不是地址
ai-config-invalid-endpoint = { $endpoint } 不是地址
ai-config-enter-model = 请输入可以识别照片的模型的名称
ai-config-invalid-model = 这不是模型的名称
ai-config-enter-api-key = 请先输入您的 API 密钥
ai-config-insecure-api-key-address = 地址必须以 https:// 开头，否则其他人可能会读取 API 密钥
ai-config-invalid-api-key-characters = API 密钥包含无效字符
ai-config-provider-not-set-up = 尚未设置提供商 { $provider }
ai-keychain-missing = API 密钥不在这台计算机上。请在设置中重新输入
ai-keychain-locked = 这台计算机的钥匙串已锁定或不可用
ai-keychain-not-working = 这台计算机的钥匙串无法工作
ai-keychain-raw = { $technical-details }
ai-error-no-photo = 没有照片

# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error =
    { $kind ->
        [timeout] { $server } 未及时响应
        [unreachable] 无法连接 { $server }。请检查地址和互联网连接
        [too-much-data] { $server } 发送的数据过多
        [no-usable-answer] { $provider } 没有返回可用的回答
        [declined] { $provider } 拒绝处理这张照片
        [key-required] { $provider } 需要 API 密钥。请在设置中输入
        [key-rejected] { $provider } 不接受此 API 密钥。请在设置中检查
        [no-credit]
            您在 { $provider } 的账户没有余额{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [not-allowed]
            { $provider } 不允许使用您的 API 密钥执行此操作{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [model-or-address-wrong]
            { $provider } 没有模型 { $model }，或地址有误{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [too-many-requests]
            { $provider } 收到的请求过多，或您的余额已用完{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [moved] { $provider } 的地址已更改。请在设置中输入新地址
        [server-problem]
            { $provider } 目前出现问题（{ $status }）{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [rejected-photo]
            { $provider } 拒绝了这张照片（{ $status }）{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [ollama-health-unreachable] 无法通过 { $endpoint } 连接 Ollama。请从 ollama.com 安装并启动
        [ollama-health-invalid-response] Ollama 的响应无效：{ $technical-details }
        [ollama-generate-unreachable] 无法通过 { $endpoint } 连接 Ollama：{ $technical-details }。`ollama serve` 是否正在运行？
        [ollama-model-missing] Ollama 错误 { $status }：{ $technical-details }
        [ollama-provider-status] Ollama 错误 { $status }：{ $technical-details }
        [ollama-invalid-json] Ollama 返回的 JSON 无效：{ $technical-details }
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
    提供商“{ $provider }”不支持此功能：{ $capability ->
        [denoise] 降噪
        [sharpen] 锐化
        [super-resolution] 超分辨率
        [subject-masking] 主体蒙版
        [sky-masking] 天空蒙版
        [background-masking] 背景蒙版
        [auto-tagging] 自动添加关键字
        [culling-assist] 选片辅助
        [content-aware-remove] 内容识别移除
        [natural-language-edit] 自然语言编辑
       *[other] { $capability }
    }
ai-error-no-keywords = 回答中没有关键字
ai-error-cancelled = 操作已取消
ai-error-no-provider =
    没有为此功能指定提供商：{ $capability ->
        [denoise] 降噪
        [sharpen] 锐化
        [super-resolution] 超分辨率
        [subject-masking] 主体蒙版
        [sky-masking] 天空蒙版
        [background-masking] 背景蒙版
        [auto-tagging] 自动添加关键字
        [culling-assist] 选片辅助
        [content-aware-remove] 内容识别移除
        [natural-language-edit] 自然语言编辑
       *[other] { $capability }
    }

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = 请等待其他照片完成，或停止查找关键字
ai-keyword-start = 正在使用 { $provider } 为 { $count } 张照片查找关键字…
ai-tag-summary =
    { $tagged-kind ->
        [zero] 未添加关键字
       *[nonzero] 已为 { $tagged } 张照片添加关键字
    }{ $stopped-kind ->
        [stopped] ，并在全部 { $total } 张完成之前停止
       *[running] { "" }
    }{ $problem-kind ->
        [none] { "" }
       *[present] 。{ $failed } 张照片失败：{ $problem }
    }
ai-keyword-progress-hint = 正在使用 { $provider } 查找关键字
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = 照片会发送到 { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = 助手所做的更改
assistant-log-description = 助手在此图库中所做的操作，最新的在最前面。照片的编辑可以在“修改”中撤销。
assistant-log-read-error = 无法读取更改：{ $technical-details }
assistant-log-empty = 助手尚未更改任何内容
assistant-log-only-last = 仅显示最近的 { $count } 项。
assistant-log-title =
    { $tool ->
        [rating] 星级
        [color-label] 色标
        [flag] 旗标
        [keywords] 关键字
        [new-folder] 新建文件夹
        [custom-fields] 自定义字段
        [preset] 预设
        [new-layer] 新建图层
        [layer] 图层
        [import-started] 导入已开始
        [import-stopped] 导入已停止
        [import-ended] 导入已结束
        [asked-for-keywords] 已请求关键字
        [ai-keywords] AI 关键字
        [ai-denoise] AI 降噪
        [server-settings] 服务器设置
       *[other] { $tool }
    }
assistant-log-title-value =
    { $tool ->
        [rating] 星级：{ $value }
        [color-label] 色标：{ $value }
        [flag] 旗标：{ $value }
        [keywords] 关键字：{ $value }
        [new-folder] 新建文件夹：{ $value }
        [preset] 预设：{ $value }
        [new-layer] 新建图层：{ $value }
        [layer] 图层：{ $value }
        [import-started] 导入已开始：{ $value }
        [import-ended] 导入已结束：{ $value }
        [asked-for-keywords] 已请求关键字：{ $value }
        [ai-keywords] AI 关键字：{ $value }
        [ai-denoise] AI 降噪：{ $value }
       *[other] { $tool }：{ $value }
    }
assistant-log-outcome =
    { $outcome ->
        [started] 尚未完成
        [partial] 仅部分成功
        [error] 失败
        [rejected] 已拒绝，未做任何更改
        [unknown] 已中断，可能已更改部分内容
       *[other] { $outcome }
    }
assistant-log-photos-more = { $count } 张或更多照片
assistant-log-show = 显示
assistant-log-show-hint = 在图库中选择这些照片
assistant-log-disabled-import = 请先完成导入或比较
assistant-log-disabled-missing = 图库中已没有这些照片
assistant-log-no-photos = 没有照片
assistant-log-details = { $tool }{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = 由您或您认识的人运行的服务器，用于画廊和共享项目。没有它，Lumenark 也可以完整使用。
hub-settings-toggle = 使用 Lumenark Hub
hub-status-waiting = 正在等待 Hub…
hub-field-server = 服务器
hub-field-port = 端口
hub-address-https-hint = Lumenark 使用 HTTPS 连接。如果不知道端口，请留空。
hub-button-connect = 连接
hub-setup-found = ✔ 已找到 Hub { $version }。您要如何连接这台计算机？
hub-setup-kind-first = 这是新的 Hub
hub-setup-kind-add = 我有另一台计算机
hub-setup-kind-join = 我收到了邀请
hub-setup-kind-recover = 我失去了所有计算机
hub-setup-desc-first = 这台计算机将成为该 Hub 的第一台计算机。您会获得一个恢复代码，请将其保存在安全的地方。
hub-setup-desc-add = 请在已连接的计算机上打开此页面，选择“添加计算机”，然后在此处输入代码。之后，这台计算机将拥有您的所有权限。
hub-setup-desc-join = 请输入他人为其项目提供给您的代码。代码只能使用一次，有效期为 15 分钟。
hub-setup-desc-recover = 请输入您的恢复代码。您的所有其他计算机都会失去访问权限。代码只能使用一次，之后您会获得新的代码。
hub-field-recovery-code = 恢复代码
hub-field-code = 代码
hub-field-computer-name = 这台计算机的名称
hub-field-your-name = 您的姓名
hub-field-your-name-hint = 其他人可以看到
hub-button-set-up = 设置 Hub
hub-button-connect-computer = 连接这台计算机
hub-button-join-project = 加入项目
hub-button-recover = 恢复访问权限
hub-connected-server = 服务器：{ $server }
hub-button-change-server = 更改…
hub-status-connected = ✔ 已连接，版本 { $version }
hub-guest-description = 此 Hub 属于其他人。您可以参与其项目，但不能共享自己的项目或发布画廊。
hub-computers-guest = 您有访问权限的计算机：
hub-computers-owner = 有访问权限的计算机：
hub-computer-since = 自 { $date } 起
hub-computer-this = 这台计算机
hub-warning-lost-code = 由于包含恢复代码的 Hub 响应已丢失，您没有有效的恢复代码。请创建新的代码，以免失去访问权限。
hub-button-add-computer = 添加计算机
hub-button-add-computer-hint = 如果是其他人，请共享项目并在项目中邀请对方
hub-button-new-recovery-code = 新的恢复代码…
hub-button-new-recovery-code-hint = 用于您找不到恢复代码，或他人已看到恢复代码的情况
hub-button-disconnect = 断开这台计算机
hub-button-disconnect-local = 断开连接而不通知 Hub
hub-button-disconnect-local-hint = 从这台计算机删除密钥。Hub 仍会列出这台计算机，直到您在另一台计算机上将其移除
hub-pairing-code-label = 请在另一台计算机上输入此代码：
hub-pairing-code-expiry = 只能使用一次，{ $minutes } 分钟内有效。
hub-pairing-code-warning = 仅用于您自己的计算机：任何拥有此代码的人都会获得您的所有权限。
hub-question-remove-title = 要移除“{ $name }”吗？
hub-question-remove-text = 它会立即失去对 Hub 的访问权限。其中的照片和编辑会保留。
hub-question-disconnect-title = 要断开这台计算机吗？

# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text =
    这台计算机会失去对 Hub 的访问权限。您的照片和编辑会留在这里。{ $only-kind ->
        [only] 这是唯一有访问权限的计算机，因此您只能使用恢复代码重新连接。
       *[other] { "" }
    }
hub-question-change-server-title = 要更改服务器吗？
hub-question-change-server-text = 另一个服务器需要单独设置，共享项目会停止同步。这台计算机会保留对当前服务器的访问权限。如果不希望这样，请先断开连接。
hub-question-new-recovery-code-title = 要创建新的恢复代码吗？
hub-question-new-recovery-code-text = 您现有的恢复代码会立即失效。所有计算机都会保留其访问权限。
hub-button-disconnect-confirm = 断开连接
hub-button-create-confirm = 创建
hub-recovery-code-title = 请保存您的恢复代码
hub-recovery-code-description = 如果您失去了所有计算机，此代码是重新访问您的 Hub 的唯一途径。之前的代码已失效。此代码不会再次显示，Lumenark 也不会保存它。
hub-recovery-code-saved-toggle = 我已将代码保存在安全的地方
hub-button-done = 完成
hub-status-disconnected = 这台计算机已与 Hub 断开连接
hub-status-disconnected-removal = 已断开连接。请在另一台计算机上也将这台计算机从列表中移除
hub-status-connected-success = 这台计算机已连接到 Hub

# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }。操作可能已经成功，请重试
hub-problem-name-not-saved = Hub 未收到您的名称。请重新保存。{ $problem }
hub-problem-key-refused-access-lost = Hub 不再接受这台计算机的密钥。请重新连接。您的照片和编辑仍在这里

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address =
    { $kind ->
        [empty] 请输入服务器的地址
        [invalid] “{ $server }”不是服务器的地址
        [has-credentials] 地址不能包含用户名或密码
        [has-extra] 请只输入服务器，例如 { $host }，不要输入其后的内容
        [needs-https] Lumenark 仅使用 HTTPS 连接，否则网络中的其他人可能会读取密钥。Hub 需要证书
        [invalid-port] 端口必须在 1 到 65535 之间
       *[other] { $kind }
    }

# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection =
    { $kind ->
        [disconnected] { $server } 已断开连接
        [certificate] 这台计算机不信任 { $server } 的证书。请在操作系统中安装该证书，或检查地址
        [timeout] { $server } 未及时响应
        [unreachable] 无法连接 { $server }。请检查地址和网络连接
       *[raw] { $technical-details }
    }
hub-error-not-a-hub = { $server } 上没有 Lumenark Hub。请检查地址和端口
hub-error-hub-is-newer = 此 Hub 对于这个版本的 Lumenark 来说太新。请更新 Lumenark（Hub { $version }）
hub-error-hub-is-older = 此 Hub 对于这个版本的 Lumenark 来说太旧。请更新 Hub（Hub { $version }）
hub-error-key-refused = Hub 不再接受这台计算机的密钥。请重新连接
hub-error-already-set-up = 此 Hub 已设置。请使用已连接计算机上的代码添加这台计算机
hub-error-invalid-code = 代码有误、已被使用或已过期。请索取新的代码
hub-error-not-allowed = 您没有执行此操作的权限。请联系 Hub 的所有者
hub-error-needs-https = Hub 不接受未使用 HTTPS 的连接
hub-error-busy = Hub 收到的请求过多。请在 { $seconds } 秒后重试
hub-error-not-found = Hub 中已没有该内容
hub-error-access-ended = 您已无权访问此项目
hub-error-not-ready = 文件尚未到达 Hub
hub-error-too-large = Hub 不接受这种大小的文件
hub-error-refused = Hub 无法执行此操作：{ $technical-details }
hub-error-hub = Hub 出现问题：{ $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = 插件可添加效果，您可以将其作为图层使用。插件无法读取您的文件或使用网络。
plugin-install = 安装…
plugin-install-hint = 选择 .wasm 文件
plugin-none-installed = 未安装插件。

# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }：{ $technical-details }

# name is the raw manifest name supplied by the plugin.
plugin-status-installed = 已安装插件“{ $name }”
plugin-status-updated = 已更新插件“{ $name }”
plugin-effect-menu = 效果
plugin-effect-menu-empty = 效果来自插件

# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = 此效果无法工作：{ $technical-details }。照片在没有此效果的情况下显示。如要导出照片，请隐藏此图层。

# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name }（{ $id }）
plugin-error-change-effect = 无法更改效果：{ $technical-details }
plugin-enabled-hint = 是否可以使用此插件
plugin-remove-confirmation = 之后，使用此效果的照片在显示时不会有该效果。只有隐藏该图层才能导出这些照片。
plugin-remove-confirm = 移除插件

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
plugin-file-filter = 插件

# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }

# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }

# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = 无法使用此插件：这不是 Lumenark 的插件
plugin-error-manifest = 无法使用此插件：插件的描述有误：{ $technical-details }
plugin-error-too-new = 无法使用此插件：插件需要更新版本的 Lumenark
plugin-error-access = 无法使用此插件：插件要求访问 Lumenark 不允许的内容：{ $technical-details }
plugin-error-incomplete = 无法使用此插件：插件不完整：{ $technical-details }
plugin-error-damaged = 无法使用此插件：插件已损坏：{ $technical-details }
plugin-error-too-slow = 无法使用此插件：插件耗时过长
plugin-error-stopped = 无法使用此插件：插件因错误而停止：{ $technical-details }
