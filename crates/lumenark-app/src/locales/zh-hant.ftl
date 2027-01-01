# lumenark: tag = zh-hant
# lumenark: autonym = 繁體中文
# lumenark: script = Hant
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark（開發版）

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark 必須關閉：{ $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = 就緒

# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = 正在使用較慢的 CPU 算圖（{ $technical-details }）
status-without-effect = 無法使用效果「{ $name }」：{ $technical-details }
error-folder-open = 無法開啟資料夾：{ $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = 版本 { $version }
settings-label = 設定
shortcut-hint = { $action }（{ $shortcut }）
menu-settings = 設定…
menu-plugins = 外掛…
menu-galleries = 畫廊…
menu-shared-projects = 共享專案…
menu-import-history = 匯入記錄…
menu-assistant-changes = 助理所做的變更…
menu-catalog-backup = 目錄備份…
menu-about = 關於…
menu-exit = 結束
menu-tooltip = 選單
module-library = 圖庫
module-develop = 編修
module-export = 匯出
module-print = 列印
module-export-hint-library = 請先選擇要匯出的相片
module-export-hint-photo = 請先開啟一張相片
about-title = 關於 Lumenark
about-credits = 致謝
about-license = 授權條款：
about-home-page = 首頁
device-lost-saved = 顯示卡停止回應，Lumenark 必須關閉。您的編輯已儲存。請重新啟動 Lumenark。
device-lost-unsaved = 顯示卡停止回應，Lumenark 必須關閉。您最近的編輯未能儲存。請重新啟動 Lumenark。
exit-save-error = 無法儲存您最近的編輯：{ $technical-details }
status-photo-count = { $count } 張相片
status-video-opened = 影片已在預設播放器中開啟
error-video-play = 無法播放影片：{ $technical-details }
error-thumbnail-create = 無法建立縮圖：{ $technical-details }
error-catalog-read = 無法讀取目錄：{ $technical-details }
status-other-edits = { $author } 也編輯了這張相片。這些編輯儲存在歷史記錄中
status-other-edits-assistant = 助理也編輯了這張相片。這些編輯儲存在歷史記錄中
status-edits-saved-again = 編輯已可再次儲存
error-edits-save-retry = 無法儲存編輯，正在重試：{ $technical-details }
status-shared-photo-read-only = 您無權編輯共享專案中的這張相片。請建立虛擬副本後再編輯
error-edits-read = 無法讀取編輯：{ $technical-details }
error-soft-proof = 螢幕校樣已關閉：{ $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = 正在檢查圖庫…
recovery-repairing = 正在修復圖庫。這可能需要幾分鐘…
recovery-replacing = 正在開啟圖庫…

# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason =
    詳細資訊：{ $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
recovery-damaged-title = 您的圖庫已損壞
recovery-damaged-text = 儲存圖庫和編輯的檔案有一部分無法讀取。您的相片不受影響。Lumenark 可以嘗試修復，並會保留損壞的檔案。
recovery-damaged-open = 您可以不修復而繼續使用，但相片可能會遺失，損壞可能會加重，現在所做的變更也可能遺失。
recovery-wait = 要進行修復，請等待匯入、匯出和其他任務結束。
recovery-repair = 嘗試修復
recovery-show-backups = 顯示備份…
recovery-not-now = 暫不
recovery-close = 關閉 Lumenark
recovery-try-again = 重試
recovery-incomplete-title = 圖庫只能部分修復
recovery-saved-photos = 可以挽救 { $count } 張相片。
recovery-lost-photos = 圖庫中至少遺失 { $count } 張相片。它們的檔案不受影響，您可以重新匯入。
recovery-lost-edits = { $count } 張相片將還原到較早的編輯，或沒有編輯。
recovery-lost-others = 至少遺失 { $count } 個其他條目，例如歷史記錄步驟、資料夾或關鍵字。
recovery-left-projects = 共享專案會中斷連線，以免刪除其他人的任何內容。您可以重新加入。
recovery-lost-files = 遺失相片的檔案
recovery-copy-files = 複製清單
recovery-backup = 最近的完好備份來自 { $time }，包含 { $count } 張相片。
recovery-no-backup = 備份資料夾中沒有完好的備份。
recovery-kept = 無論您如何選擇，損壞的檔案都會保留。
recovery-use-repaired = 使用修復後的圖庫
recovery-restore = 還原此備份
recovery-failed-title = 圖庫無法修復
recovery-empty = 使用空圖庫開始…
recovery-empty-title = 要使用空圖庫開始嗎？
recovery-empty-text = 相片會留在原處，您可以重新匯入。新圖庫不包含您的編輯、星級、資料夾和關鍵字。損壞的檔案會保留。
recovery-empty-accept = 使用空圖庫
recovery-status-repaired = 圖庫已修復，未發現任何遺失。其中有 { $count } 張相片。損壞的檔案儲存為 { $path }
recovery-status-replaced = 圖庫已就緒。損壞的檔案儲存為 { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = 設定
settings-page-general = 一般
settings-page-appearance = 外觀
settings-page-import = 匯入
settings-page-metadata = 中繼資料
settings-page-collaboration = 協作
settings-page-color = 螢幕和列印
settings-page-pen = 手寫筆和繪圖板
settings-page-export = 匯出
settings-page-codecs = 編解碼器

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability =
    { $status ->
        [built-in] 內建
        [installed] 已安裝
        [fallback] 相容性後備
        [not-offered] 不提供
       *[missing] 遺失
    }
codec-operation =
    { $operation ->
        [opening] 開啟
       *[exporting] 匯出
    }
codec-provider-built-in = 內建
codec-provider-original-file-copy = 複製原始檔案

# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = 內附的 { $provider }

# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC 相片需要帶有 HEVC 解碼器的 libheif。在 Fedora 上，請從 RPM Fusion 安裝 libheif-freeworld；在 Ubuntu 和 Debian 上，請安裝 libheif1 和 libheif-plugin-libde265。然後重新啟動應用程式

# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail =
    { $detail ->
        [always-available] 始終可用
        [installed] 已安裝
        [jxl-installed] 已安裝。不支援動畫、CMYK 和特別色
        [avif-installed] 已安裝。10 位元 HDR 匯出使用內附的編碼器
        [avif-fallback] 相容性後備：未找到系統的 AV1 編碼器。10 位元 HDR 匯出始終使用內附的編碼器
        [dng-copy] DNG 匯出會複製原始檔案
        [not-offered] 不提供此操作
        [jxl-export-not-offered] 不提供 JPEG XL 匯出
        [heic-export-not-offered] 不提供 HEIC 匯出
        [raw-export-not-offered] 不提供 RAW 匯出。請匯出為 JPEG、PNG、TIFF、WebP 或 AVIF
        [video-opening-not-offered] 影片與相片一起儲存，由其他程式播放
       *[video-export-not-offered] 不提供影片匯出
    }
codec-format-video = 影片

# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG、PNG、TIFF 和 RAW 相片由應用程式內建支援。HEIC、AVIF、WebP 和 JPEG XL 使用這台電腦上安裝的編解碼器程式庫，因此能開啟哪些相片取決於已安裝的內容。Apple ProRAW 使用 Lumenark 內附的 JPEG XL 解碼器，不需要 libjxl。安裝編解碼器後，請點選「重新掃描」。
codec-settings-rescan = 重新掃描
codec-settings-rescan-hint = 重新載入編解碼器程式庫，例如在安裝新的編解碼器之後
codec-settings-rescan-status = 已重新掃描編解碼器程式庫
codec-settings-format-header = 格式
codec-settings-operation-header = 操作
codec-settings-status-header = 狀態
codec-settings-provider-header = 提供者和說明
settings-page-backup = 備份
settings-page-ai = AI
settings-page-plugins = 外掛
settings-page-shortcuts = 快速鍵
settings-metadata-creator = 作者和版權
settings-metadata-custom-fields = 自訂欄位
settings-metadata-custom-templates = 自訂欄位的範本
settings-metadata-sidecars = XMP 附屬檔案
settings-color-screen = 螢幕的顏色
settings-color-hdr = 高動態範圍
settings-color-soft-proof = 螢幕校樣
settings-export-defaults-hint = 這些選項與「匯出」中的相同。不使用預設集匯出相片時，會採用這些選項。
language-title = 語言
language-system-default = 系統預設
catalog-label-source = { $autonym } · 原文
catalog-label-ai-draft = { $autonym } · AI 草稿
catalog-label-ai-assisted-reviewed = { $autonym } · AI 輔助 · 已校閱
catalog-label-unreviewed = { $autonym } · 未校閱
catalog-label-reviewed = { $autonym } · 已校閱
language-catalog-not-loaded = 無法載入語言「{ $requested }」。
language-explicit-fallback = 「{ $requested }」無法使用，正在使用 { $active-name }（{ $active-tag }）。
language-explicit-matched = 「{ $requested }」對應 { $active-name }（{ $active-tag }）。
language-system-fallback = 沒有與系統語言對應的語言，正在使用 { $active-name }（{ $active-tag }）。

# The button opens the folder where users put language files.
language-open-folder = 開啟語言資料夾
language-open-folder-hint = 將語言檔案（.ftl）放入此資料夾，即可新增或更正語言，然後重新選擇該語言
language-progress = 已翻譯 { $total } 條文字中的 { $translated } 條。其餘顯示為英文。

# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = 無法使用「{ $file }」：{ $technical-details }
language-file-says-english = 「{ $file }」仍標明為英文。請變更檔案開頭以「# lumenark:」開始的各行
language-file-right-to-left = 無法使用「{ $file }」：Lumenark 尚不能顯示從右到左的文字
language-file-outdated = 「{ $file }」中有 { $count } 條文字不適用於此版本的 Lumenark，將顯示為英文。
language-system-effective = 目前語言：{ $active-name }（{ $active-tag }）。
settings-profiles-title = 設定檔
settings-profiles-description = 不同的設定組合，例如分別用於家中和工作室。
settings-start-with = 啟動時開啟
settings-show-filmstrip = 在相片下方顯示底片條
settings-read-ahead = 預先讀取下一張和上一張相片
settings-read-ahead-hint = 相片會開啟得更快，但最多需要 1 GB 記憶體
settings-histogram = 直方圖
histogram-brightness = 亮度
settings-show-photo-map = 為帶有位置的相片顯示地圖
settings-map-privacy = 地圖來自 OpenStreetMap，該服務可以看到您瀏覽的區域。不顯示地圖時，Lumenark 不會與其連接，但仍會顯示座標和地點。
settings-restore-panel-layout = 還原面板配置
settings-restore-panel-layout-hint = 將相片旁邊的面板放回最初的位置
status-panels-restored = 面板已回到最初的位置
settings-interface-title = 介面
settings-reset-interface = 重設介面…
settings-reset-interface-hint = 還原到首次啟動 Lumenark 時的外觀
settings-reset-confirmation = 這會重設主題、文字大小、面板及其大小、底片條、直方圖、縮圖大小、啟動時開啟的模組，並將語言還原為「系統預設」。未儲存的主題變更將會遺失。
settings-reset-preserved = 相片、編輯、已儲存的主題、設定檔、快速鍵和所有其他設定都會保留。
settings-reset-confirm = 重設
dialog-cancel = 取消
status-interface-reset = 介面已還原到最初的外觀
settings-import-description = 匯入相片時的建議選項。您每次都可以變更。
settings-import-photos = 匯入相片
settings-new-raw = 新的 RAW 相片
settings-sharpen-new-raw = 預設套用銳利化和減少雜訊
settings-sharpen-new-raw-hint = 相機對其 JPEG 相片也會這樣處理。降噪強度取決於 ISO 值。圖庫中已有的相片不會改變。
settings-correct-lens-new-raw = 預設套用鏡頭校正
settings-correct-lens-new-raw-hint = 使用鏡頭資料庫，或相機儲存在相片中的資料。圖庫中已有的相片不會改變。
settings-watched-folder = 監看的資料夾
settings-files = 檔案
settings-tethered-sessions = 連線拍攝

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = 另存為設定檔…
profile-none = 無
profile-selected-changed = { $name }（已變更）
profile-no-profiles = 尚無設定檔
profile-save-as = 另存為…
profile-save-as-hint = 用一個名稱儲存所有設定和面板配置
profile-import = 匯入…
profile-import-hint = 從檔案新增設定檔並使用
profile-undo-switch = 復原切換
profile-undo-switch-hint = 還原之前的設定
profile-always-start = 始終使用此設定檔啟動
profile-always-start-hint = 之後，只有更新設定檔才會保留對設定的變更
profile-name-hint = 名稱
profile-rename = 重新命名
profile-rename-menu = 重新命名…
profile-replace = 取代
profile-save = 儲存
status-profile-previous-restored = 已還原之前的設定
status-profile-renamed = 已將設定檔重新命名為「{ $name }」
status-profile-deleted = 已刪除設定檔「{ $name }」
status-profile-start-with = Lumenark 啟動時使用設定檔「{ $name }」
status-profile-start-last = Lumenark 啟動時使用上次的設定
error-profile-use = 無法使用設定檔：{ $technical-details }
profile-rejected-settings = 此版本的 Lumenark 無法使用：{ $names }
error-profile-save = 無法儲存設定檔：{ $technical-details }
status-profile-applied = 正在使用「{ $name }」的設定
status-profile-saved = 已儲存設定檔「{ $name }」
error-profiles-save = 無法儲存設定檔：{ $technical-details }
status-profile-exported = 已匯出到 { $path }
error-profile-export = 無法匯出設定檔：{ $technical-details }
error-profile-import = 無法匯入設定檔：{ $technical-details }
status-profile-imported = 已匯入設定檔「{ $name }」
profile-import-missing-header = 以下內容不在這台電腦上，因此保留您自己的設定：

# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path =
    { $kind ->
        [screen-profile] 螢幕的色彩描述檔：{ $path }
        [soft-proof-profile] 螢幕校樣的描述檔：{ $path }
        [export-color-profile] 匯出的色彩描述檔：{ $path }
        [export-folder] 匯出資料夾：{ $path }
        [import-folder] 匯入資料夾：{ $path }
        [watched-folder] 監看的資料夾：{ $path }
        [watched-destination] 監看資料夾中相片的目標資料夾：{ $path }
        [tether-folder] 連線拍攝資料夾：{ $path }
       *[profile-import-missing-path-raw] { $path }
    }
profile-update = 更新
profile-update-hint = 將目前設定儲存到「{ $name }」
profile-update-disabled-hint = 設定與設定檔中的相同
profile-more = 更多
profile-export-menu = 匯出…
profile-export-hint = 儲存為檔案，供另一台電腦使用。其中包含您的作者和版權文字以及資料夾名稱，但不包含備份設定
profile-delete = 刪除
profile-delete-hint = 目前設定保持不變
profile-file-filter = 設定檔

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = 黑點補正
settings-black-point-compensation-hint = 由於印刷品無法像螢幕那樣深，此選項會略微提亮陰影。不使用時，很深的陰影中的細節會遺失。較新描述檔（版本 4）的感應式表始終會這樣做。
settings-soft-proof-enabled = 顯示相片列印後的效果
settings-soft-proof-no-profile = 描述檔：無
settings-soft-proof-profile = 描述檔：{ $file-name }
settings-soft-proof-profile-hint = 印表機和紙張的 ICC 描述檔，RGB 或 CMYK
file-filter-color-profiles = 色彩描述檔
settings-soft-proof-intent = 演算方式
rendering-intent =
    { $intent ->
       *[perceptual] 感應式
        [relative-colorimetric] 相對色度
    }
settings-gamut-warning = 色域警告
settings-gamut-warning-hint = 突出顯示印表機無法再現的顏色。
settings-watermark-enabled = 匯出時新增浮水印
settings-watermark-enabled-hint = 套用於所有匯出。專案的浮水印優先於此設定。
settings-watermark-text = 文字
settings-watermark-position = 位置
settings-watermark-size = 大小
settings-watermark-size-value = 寬度的 { $scale }
settings-watermark-opacity = 不透明度
settings-watermark-color = 顏色
watermark-position =
    { $position ->
       *[top-center] 頂部置中
        [top-left] 左上
        [top-right] 右上
        [center-left] 左側置中
        [center] 置中
        [center-right] 右側置中
        [bottom-left] 左下
        [bottom-center] 底部置中
        [bottom-right] 右下
    }
watermark-color =
    { $color ->
       *[white] 白色
        [black] 黑色
    }

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = 助理變更了圖庫
status-assistant-changed = 助理變更了 { $count } 張相片
status-assistant-edited-photo = { $author } 編輯了這張相片。您可以復原
status-assistant-edited-photo-default = 助理編輯了這張相片。您可以復原
error-assistant-read-edits = 無法讀取在別處所做的編輯：{ $technical-details }
error-edited-elsewhere = 這張相片同時在別處被編輯
settings-assistants-title = 助理
settings-assistants-description = 支援 MCP 的助理（例如 Claude）可以匯入相片、搜尋圖庫，以及為相片評分和編輯相片。Lumenark 開啟時也可以使用。
settings-assistants-allow-changes = 允許變更
settings-assistants-allow-changes-hint = 助理永遠無法刪除相片或變更原始檔案
settings-assistants-install-instructions = 將以下內容新增到助理的 MCP 設定中，然後重新啟動助理：
action-copy = 複製
status-assistant-settings-copied = 已複製助理的設定
settings-assistants-privacy = 助理可能會將其看到的內容傳送給供應商，包括相片預覽。
settings-assistants-show-changes-hint = 助理在此圖庫中所做的操作
settings-assistants-show-changes = 顯示變更…
status-compare-on = 前後比較已開啟 — 拖曳分隔線
status-compare-off = 前後比較已關閉

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = 相片
error-open-photo = 無法開啟相片：{ $technical-details }
status-opening-photo = 正在開啟 { $path }…
status-needs-original = 此操作需要原始檔案，它在另一台電腦上，尚未傳到這裡
error-open-image = 無法開啟影像：{ $technical-details }
status-photo-loaded = 已載入：{ $filename }（{ $width }x{ $height }）
status-photo-loaded-foreign-edits = 已載入：{ $filename }（{ $width }x{ $height }）。發現其他程式的編輯：{ $fields }。相容的全域欄位會被匯入
opening-report-title =
    { $report-kind ->
       *[develop] { $filename } 的編輯相容性
        [combined] { $filename } 的匯入報告
        [comments] { $filename } 的評論匯入問題
    }
status-project-preset-applied = 已套用專案預設集「{ $preset-name }」
error-open-compare-photo = 無法開啟比較相片：{ $technical-details }
dialog-edits-save-confirm = 無法儲存您最近的編輯：{ $technical-details }{ "\u000A\u000A" }要繼續並放棄這些編輯嗎？
error-file-missing = 檔案不存在，或其磁碟機未連接：{ $path }
error-photo-missing = 相片不存在，或其磁碟機未連接
error-file-changed = 該檔案在匯入後被其他程式變更：{ $path }
error-project-folder-not-found = 未找到專案「{ $project }」在磁碟上的資料夾：{ $path }。請連接其磁碟機，或在專案設定中選擇另一個資料夾
error-image-not-in-catalog = 該相片不在目錄中：{ $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = 備份已不存在：{ $path }
error-restore-from-itself = 該檔案就是目錄本身。請選擇一個備份
error-damaged-copy = 副本與原始檔案不一致
error-would-overwrite-original = 拒絕覆寫原始影像：{ $path }
error-destination-exists = 目標檔案已存在：{ $path }
error-destination-required = 相機或記憶卡上的相片必須複製到資料夾
error-folder-missing = 此資料夾不存在：{ $path }
error-source-missing = 來源資料夾不存在，或其磁碟機未連接：{ $path }
error-destination-missing = 目標資料夾不存在，或其磁碟機未連接：{ $path }
error-copy-changed = 圖庫中有這張相片，但其檔案不存在或已被變更：{ $path }
error-camera-locked = 相機未顯示任何相片。請將其解鎖，並在詢問時允許存取檔案
error-camera-in-use = 其他程式正在使用相機。請關閉顯示其相片的程式，然後重新連接
error-camera-not-allowed = 系統不允許存取相機
error-camera-disconnected = 與相機的連線已中斷
error-camera-missing = 此相機未連接：{ $camera }。請連接並開啟相機，然後繼續
error-photo-not-on-camera = 相片已不在相機上
error-job-missing = 此匯入已不存在
error-job-running = 此匯入已在進行中
error-job-not-startable = 此匯入已完成
error-job-version = 此匯入由其他版本的應用程式儲存（格式 { $version }）

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = 該專案仍在共享
error-no-camera-jpeg = 這張相片沒有相機產生的 JPEG
error-destination-on-camera = 目標資料夾位於相機或記憶卡上
error-camera-not-watchable = 只能監看資料夾，不能監看相機
error-relative-destination = 目標資料夾需要完整路徑
error-nested-rule = 智慧資料夾不能基於另一個智慧資料夾
error-no-repair-source = 相片中沒有其他足夠大的區域。請使用較小的尺寸
error-repair-not-found = 該修復已不存在
error-unknown-denoise-network = 這張相片的降噪由更新版本的應用程式完成
error-cancelled = 已取消
error-no-subject = 那裡沒有突出的主體。請將框畫得更貼近主體，或使用筆刷
error-no-people = 相片中未找到所選內容。人物必須足夠大且清晰可見
error-no-faces = 相片中未找到人臉。人臉必須足夠大且清晰可見
error-no-sky = 這張相片中未找到天空。請改用筆刷或漸層
error-lens-profile-library-full = 鏡頭描述檔庫已達到檔案數量或解碼大小的上限
error-no-lines = 清晰的線條不夠多。請沿牆壁或邊緣畫幾條
error-nothing-to-group = 沒有可群組的圖層
error-reimport-changed = 重新匯入預覽之後，附屬檔案或目錄狀態發生了變化：{ $path }。請重新預覽
error-file-of-other-photo = 該檔案屬於圖庫中的另一張相片：{ $path }
error-different-file = 內容不同，因此這不是同一張相片：{ $path }
error-different-kind = RAW 檔案不能與其他格式互相取代：{ $path }
error-preset-missing = 編輯預設集「{ $preset }」已不存在
error-camera-ambiguous = 連接了多台此型號的相機：{ $camera }。請只連接要使用的那台
error-not-a-brush = 遮罩元件 { $index } 不是筆刷
error-mask-index-out-of-bounds = 遮罩元件索引 { $index } 超出範圍
error-layer-not-found = 未找到圖層：{ $layer }
error-not-a-group = 圖層 { $layer } 不是群組
error-merged-not-added = 合併的相片已儲存，但無法新增到圖庫：{ $technical-details }（{ $path }）
error-camera-reported = 相機報告錯誤：{ $technical-details }
error-job-store = 無法儲存匯入進度：{ $technical-details }
error-job-damaged = 此匯入的檔案已損壞：{ $technical-details }
error-network = AI 網路失敗：{ $technical-details }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file =
    無法使用範本檔案：{ $problem-kind ->
        [no-templates-to-export] 沒有可匯出的範本
        [export-serialization] { $technical-details }
        [import-json-parse] { $technical-details }
        [import-deserialization] { $technical-details }
        [not-json-object] 該檔案不是 JSON 物件
        [no-valid-format] 該檔案沒有有效的格式
        [wrong-file-kind] 這是其他類型的檔案
        [no-valid-version] 該檔案沒有有效的版本
        [unsupported-version] 不支援圖層範本檔案版本 { $problem-version }，應為 { $problem-expected }
        [no-template-array] 該檔案沒有範本陣列
        [no-templates] 該檔案不包含範本
        [template-not-object] 範本 { $problem-index } 不是 JSON 物件
        [template-unknown-fields] 範本 { $problem-index } 有未知或缺少的欄位
        [name-empty-or-whitespace] 範本 { $problem-index } { $problem-name-debug }：名稱為空或首尾有空格
        [source-size-invalid] 範本 { $problem-index } { $problem-name-debug }：來源尺寸必須是有限的正數
        [mask-image]
            範本 { $problem-index } { $problem-name-debug }：{ $mask-kind ->
                [no-image] 主體遮罩沒有影像
                [not-an-object] 主體遮罩影像不是物件
                [no-valid-width] 主體遮罩沒有有效的寬度
                [no-valid-height] 主體遮罩沒有有效的高度
                [invalid-dimensions] 主體遮罩尺寸無效 { $mask-width }×{ $mask-height }
                [no-valid-runs] 主體遮罩沒有有效的遊程
                [incomplete-run] 主體遮罩的遊程不完整
                [invalid-value] 主體遮罩的值無效
                [invalid-run-length] 主體遮罩的遊程長度無效
                [too-large] 主體遮罩過大
                [runs-dont-match-dimensions] 主體遮罩的遊程與其尺寸不符
                [expanded-masks-too-large] 展開後的遮罩過大
                [expanded-masks-exceed-limit] 展開後的主體遮罩超過 64 MiB
               *[mask-image-raw] { $technical-details }
            }
        [edit-graph-parse] 範本 { $problem-index } { $problem-name-debug }：{ $technical-details }
        [settings-outside-layers] 範本 { $problem-index } { $problem-name-debug }：編輯圖包含圖層堆疊以外的設定
        [no-layers] 範本 { $problem-index } { $problem-name-debug }：範本不包含圖層
        [layer-count-mismatch] 範本 { $problem-index } { $problem-name-debug }：圖層數量與編輯圖不符
        [edit-graph-validation] 範本 { $problem-index } { $problem-name-debug }：{ $technical-details }
       *[template-file-raw] { $technical-details }
    }
error-look-file = 無法使用「{ $name }」：{ $technical-details }
error-lens-profile-file = 無法將「{ $name }」用作鏡頭描述檔：{ $technical-details }
error-invalid-parameter = 參數無效：{ $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = 無法解碼影像 { $path }：{ $technical-details }
error-image-heif = 無法開啟 { $path }：{ $technical-details }
error-image-codec = 對 { $path }（{ $format }）執行 { $operation } 失敗：{ $technical-details }
error-image-unsupported-format = 不支援的影像格式：{ $format }
error-image-lens-correction = 鏡頭校正超出支援的數值範圍
error-image-io = 讀寫錯誤：{ $technical-details }
error-image-invalid-dimensions = 影像尺寸無效：{ $width }x{ $height }
error-image-raw = 無法讀取 RAW 檔案 { $path }：{ $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 請選擇 2 到 { $count } 張相片
error-merge-not-raw = 只能合併 RAW 相片。{ $name } 不是 RAW
error-merge-other-camera = { $name } 來自另一台相機
error-merge-other-size = { $name } 的尺寸不同
error-merge-unknown-exposure = { $name } 沒有曝光資訊
error-merge-other-scene = { $name } 拍攝的內容與其他相片不同
error-merge-same-exposure = 這些相片的曝光相同
error-merge-other-focal-length = { $name } 使用了不同的焦距拍攝
error-merge-no-overlap = { $name } 與其他相片的重疊不足
error-merge-moved = 這些相片無法拼合。相機可能在拍攝之間移動了位置
error-merge-write = 無法儲存合併的相片：{ $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = 資料庫錯誤：{ $technical-details }
error-catalog-not-found = 在此路徑未找到目錄：{ $path }
error-catalog-unsupported-version = 目錄的架構版本 { $found } 高於支援的版本 { $supported }
error-catalog-name-exists = 此處已使用名稱 { $name }
error-catalog-entry-not-found = 目錄中未找到該資料夾或關鍵字
error-catalog-inside-itself = 不能將任何內容移動到其自身之中
error-catalog-smart-folder = 智慧資料夾只包含符合其規則的相片
error-catalog-project-nesting = 專案必須位於頂層，不能移動到資料夾中
error-catalog-rule = 無法讀取或寫入智慧資料夾的規則：{ $technical-details }
error-catalog-invalid-keyword = 關鍵字需要一個不含 / 的名稱
error-catalog-damaged = 目錄已損壞：{ $technical-details }
error-catalog-invalid-comment = 評論無效：{ $technical-details }
error-catalog-edits-serialization = 無法讀取或寫入編輯：序列化錯誤：{ $technical-details }
error-catalog-edits-unsupported-edit-version = 無法讀取或寫入編輯：編輯使用格式版本 { $found }，但此應用程式最高支援 { $supported }
error-catalog-edits-unsupported-capture-time-version = 無法讀取或寫入編輯：拍攝時間資訊使用版本 { $found }，但此應用程式支援 { $supported }
error-catalog-edits-invalid-capture-time-details = 無法讀取或寫入編輯：拍攝時間資訊無效：{ $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = 無法使用範本：序列化錯誤：{ $technical-details }
error-template-unsupported-edit-version = 無法使用範本：編輯使用格式版本 { $found }，但此應用程式最高支援 { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = 搜尋相片失敗：{ $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = 使用 AI 放大
print-enlarge-hint = 對於像素少於列印所需的相片，由這台電腦上的網路產生新的細節，寬度最多放大到四倍。有顯示卡時每張相片需要幾秒，沒有顯示卡時需要幾分鐘。預覽中不會顯示效果
print-enlarge-count = 將放大 { $count } 張相片
print-enlarge-none = 所有相片的像素都足以用於此列印
print-progress-photo = 第 { $current } 張相片，共 { $total } 張
print-progress-photo-part = 第 { $current } 張相片，共 { $total } 張，{ $percent }%
print-progress-pages = 正在準備頁面
print-cancel = 取消
print-cancel-hint = 停止，不列印也不寫入檔案

# A button in the status bar. It stops preparing the current print.
print-stop = 停止列印
print-stopping = 正在停止…
status-print-saved = 已儲存到 { $path }
status-print-sent = 已傳送到 { $printer }
status-print-stopped = 列印已停止
error-print = 列印失敗：{ $technical-details }
error-printer-list = 無法列出印表機：{ $technical-details }

# The question when the app is closed while a print is prepared.
closing-print-title = 仍在準備列印
closing-print-waiting = Lumenark 會在列印後關閉
closing-print-hint = 如果現在停止，則不會列印或儲存任何內容。

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = 目錄備份
backup-content = 備份包含您的圖庫、所有編輯、預設集和設定，還包含匯入的外觀、相機和鏡頭描述檔、外掛以及您選擇的色彩描述檔，但不包含相片本身。
backup-file-filter-catalogs = 目錄

# { $interval } is a stable BackupInterval key.
backup-interval-name =
    { $interval ->
        [always] 每次
        [daily] 每天一次
        [weekly] 每週一次
       *[never] 從不
    }
backup-interval-hint = 僅在上次備份後有變更時

# { $kind } is a stable BackupKind key.
backup-kind-name =
    { $kind ->
        [on-exit] 關閉時
        [manual] 手動
        [before-restore] 還原之前
       *[before-update] 更新之前
    }

# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name =
    { $kind ->
        [look] 外觀
        [camera-profile] 相機描述檔
       *[plugin] 外掛
    }

# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = 關閉時詢問
backup-ask-me = 詢問
backup-and-keep = 並保留
backup-keep-hint = 較早的備份會被刪除，但您在此手動建立的除外
backup-folder-button = 資料夾…
backup-folder-hint = 請選擇另一個磁碟機上的資料夾，以防此磁碟機出現故障
backup-default-folder = 預設
backup-back-up-now = 立即備份
backup-no-backups = 此資料夾中沒有備份。
backup-restore-button = 還原…
backup-restore-from-file = 從檔案還原…
backup-restore-from-file-hint = 例如在更換到另一台電腦之後
backup-restore-page-button = 還原備份…
backup-progress = 正在備份目錄…
backup-restoring-progress = 正在還原目錄…
backup-update-progress = 更新圖庫之前正在備份…
backup-status-backed-up = 已備份到 { $path }
backup-status-updated = 圖庫已針對此版本更新。備份位於 { $path }
backup-close-hub-recovery = 請在關閉 Lumenark 之前儲存 Hub 的復原碼
backup-catalog-restore-hint = 請還原一個備份以繼續。損壞的目錄會保留。

# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update =
    { $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-closing =
    { $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-create =
    無法備份目錄：{ $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-list =
    無法讀取備份資料夾：{ $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-error-restore =
    目錄未還原：{ $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-catalog-open-status =
    目錄無法使用，編輯將不會儲存：{ $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
backup-catalog-open-problem =
    無法開啟目錄：{ $kind ->
        [restore-from-itself] 該檔案就是目錄本身。請選擇一個備份
        [backup-missing] 備份已不存在：{ $path }
        [damaged-copy] 副本與原始檔案不一致
        [catalog-unsupported-version] 目錄的架構版本 { $found } 高於支援的版本 { $supported }
        [catalog-not-found] 在此路徑未找到目錄：{ $path }
        [catalog-in-use] 目錄正在使用中
        [catalog-damaged] 目錄已損壞：{ $technical-details }
       *[raw] { $technical-details }
    }
closing-backup-question = 關閉前要備份目錄嗎？
closing-backup-accept = 備份並關閉
closing-backup-without = 不備份直接關閉
closing-backup-failed-title = 目錄未備份
closing-backup-close-anyway = 仍然關閉
closing-export-title = 仍在匯出相片
closing-export-waiting-current = Lumenark 會在目前相片完成後關閉
closing-export-waiting = Lumenark 會在匯出後關閉
closing-export-hint = 如果現在停止，下次可以繼續匯出其餘相片。
closing-work-finish = 完成後關閉
closing-work-stop = 停止並關閉
closing-work-cancel-hint = 不關閉
updating-failed-title = 圖庫未備份
updating-warning = 此版本的 Lumenark 需要更新您的圖庫。更新後舊版本將無法開啟它，沒有備份就無法還原。
updating-continue = 不備份直接更新
updating-close = 關閉 Lumenark

# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = 要還原 { $name } 嗎？
backup-restore-list-question = 要還原 { $time } 的備份嗎？
backup-restore-question-text = 圖庫和所有編輯都會還原到當時的狀態。此後的變更將會遺失，除非您還原現在建立的備份。相片檔案不會改變。匯入記錄會被清除，包括未完成的匯入。
backup-restore-accept = 還原
backup-restore-with-settings = 同時還原設定和預設集
backup-restore-with-settings-hint = 還會新增遺失的色彩描述檔（ICC）。備份設定保持不變
backup-restore-missing-add-ons = 遺失的外觀、相機描述檔和外掛始終會被新增。

# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary =
    目錄已還原，包含 { $count } 張相片{ $damaged-kind ->
        [zero] { "" }
       *[nonzero] 。損壞的目錄儲存為 { $damaged }
    }{ $settings-kind ->
        [missing] 。備份中沒有設定和預設集
       *[other] { "" }
    }{ $problem-kind ->
        [none] { "" }
       *[present] 。{ $problem }
    }{ $added-kind ->
        [zero] { "" }
       *[nonzero] 。已新增 { $added } 個外觀、描述檔或外掛
    }
backup-settings-restore-failed = 設定和預設集未還原：{ $technical-details }
backup-add-ons-title = 部分相片的外觀可能不同
backup-add-ons-missing-label = 相片使用了以下內容，但它們不在這台電腦上：
backup-add-ons-missing-help = 請在「編修」的「外觀」中匯入外觀和相機描述檔，並在設定中安裝外掛。相片的編輯會保留，之後外觀會還原原樣。
backup-add-ons-failed-label = 以下內容在備份中已損壞，或無法儲存：
backup-add-ons-other-versions-label = 這些外掛已安裝其他版本，並保留了該版本：
backup-add-on-failure-look-list = 外觀清單
backup-add-on-failure-plugin-disabled-list = 已停用外掛的清單

# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }，{ $second }
backup-add-on-list-many = { $first }，{ $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = 技術詳細資訊：{ $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue =
    { $property }：{ $kind ->
        [invalid-value] 值無效
        [out-of-range] 超出支援的範圍
        [duplicate-property] 屬性重複
        [unsupported-process-version] 不支援的處理版本
        [missing-process-version] 缺少處理版本
        [conflicting-settings] 設定互相衝突
        [native-graph-present] 優先使用 Lumenark 自身的編輯圖
        [catalog-conflict] 目錄中的編輯需要明確確認
       *[unsupported-field] 不支援的編輯欄位
    }{ $value-kind ->
        [zero] { "" }
       *[nonzero] （{ $value }）
    }

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count } 個影片
status-photo-and-video-count = { $photos } 張相片和 { $videos } 個影片

# Generic action labels shared by several Library dialogs.
action-save = 儲存
action-add = 新增
action-delete = 刪除
action-edit = 編輯
action-remove = 移除
action-replace = 取代
action-rename = 重新命名
action-change = 變更
action-stop = 停止
action-merge = 合併
library-stopping = 正在停止…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = 無法讀取圖庫：{ $technical-details }
library-error-change = 無法變更圖庫：{ $technical-details }
library-status-opening-video = 正在影片播放器中開啟 { $filename }…
library-status-removed-from-folder = 已從資料夾移除：{ $count } 張相片
library-status-keyword-removed = 已移除關鍵字：{ $count } 張相片
library-not-available = 圖庫無法使用。您仍可以開啟單張相片。
library-open-photo = 開啟相片…
library-no-match = 沒有符合篩選條件的相片。
library-no-photos-here = 這裡沒有相片。請將相片拖到資料夾上以新增。
library-empty = 您的圖庫是空的
library-import-photos = 匯入相片…
library-copy-badge = 副本 { $variant }
library-new-feedback-badge = 💬 { $count } 條新評論
library-missing = 遺失
library-open = 開啟
library-export = 匯出…
library-export-hint = 匯出所選相片
library-edits-menu = 編輯
library-edits-menu-hint = 複製和貼上編輯、使用預設集或重設
library-folders-menu = 資料夾
library-change-capture-time = 變更拍攝時間…
library-change-capture-time-hint = 用於相機時鐘不準確的情況
library-remove-from-library = 從圖庫移除…
library-delete-from-disk = ⚠ 從磁碟刪除…
library-delete-from-disk-hint = 將原始檔案、XMP 附屬檔案和 RAW+JPEG 配套檔案移到系統資源回收筒。這不僅僅是從目錄中移除
library-open-hint-video = 在系統的預設播放器中播放此影片
library-open-hint-awaited = 顯示這張相片的預覽
library-open-hint-edit = 編輯這張相片
library-no-preview = 無預覽
library-missing-codec-heic =
    { $os ->
        [linux] HEIC 相片需要帶有 HEVC 解碼器的 libheif。在 Fedora 上，請從 RPM Fusion 安裝 libheif-freeworld；在 Ubuntu 和 Debian 上，請安裝 libheif1 和 libheif-plugin-libde265。然後重新啟動應用程式
        [windows] HEIC 相片需要 Microsoft Store 中的「HEIF Image Extensions」和「HEVC Video Extensions」。然後重新啟動應用程式
        [macos] HEIC 相片需要系統的 HEVC 解碼器。然後重新啟動應用程式
       *[other] 此係統無法開啟 HEIC 相片
    }
library-missing-codec-avif =
    { $os ->
        [linux] AVIF 相片需要帶有 AV1 解碼器的 libheif。請安裝 libheif 及其 AV1 解碼器外掛（套件名稱因發行版而異）。然後重新啟動應用程式
        [windows] AVIF 相片需要安裝帶有 AV1 解碼器的 libheif。然後重新啟動應用程式
        [macos] AVIF 相片需要安裝帶有 AV1 解碼器的 libheif。然後重新啟動應用程式
       *[other] AVIF 相片需要安裝帶有 AV1 解碼器的 libheif。然後重新啟動應用程式
    }
library-missing-codec-jxl =
    { $os ->
        [linux] JPEG XL 相片需要 libjxl。在 Fedora 上，請安裝 libjxl；在 Ubuntu 和 Debian 上，請安裝 libjxl0.7 或 libjxl0.11。然後重新啟動應用程式
        [windows] JPEG XL 相片需要 libjxl。請安裝適用於您作業系統的 JPEG XL 程式庫，然後重新啟動應用程式
        [macos] JPEG XL 相片需要 libjxl。請安裝 JPEG XL 程式庫，例如使用 Homebrew。然後重新啟動應用程式
       *[other] JPEG XL 相片需要 libjxl。請安裝適用於您作業系統的 JPEG XL 程式庫，然後重新啟動應用程式
    }
library-missing-codec-webp-decode =
    { $os ->
        [linux] WebP 相片需要 libwebp。在 Fedora 上，請安裝 libwebp；在 Ubuntu 和 Debian 上，請安裝 libwebp7。然後重新啟動應用程式
        [windows] WebP 相片需要 libwebp。請安裝適用於您作業系統的 WebP 程式庫，然後重新啟動應用程式
        [macos] WebP 相片需要 libwebp。請安裝 WebP 程式庫，例如使用 Homebrew。然後重新啟動應用程式
       *[other] WebP 相片需要 libwebp。請安裝適用於您作業系統的 WebP 程式庫，然後重新啟動應用程式
    }
library-missing-codec-webp-export =
    { $os ->
        [linux] WebP 匯出需要 libwebp 和 libwebpmux。在 Fedora 上，請安裝 libwebp；在 Ubuntu 和 Debian 上，請安裝 libwebp7 和 libwebpmux3。然後重新啟動應用程式
        [windows] WebP 匯出需要 libwebp 和 libwebpmux。請安裝適用於您作業系統的這兩個 WebP 程式庫，然後重新啟動應用程式
        [macos] WebP 匯出需要 libwebp 和 libwebpmux。請安裝這兩個 WebP 程式庫，例如使用 Homebrew。然後重新啟動應用程式
       *[other] WebP 匯出需要 libwebp 和 libwebpmux。請安裝適用於您作業系統的這兩個 WebP 程式庫，然後重新啟動應用程式
    }
library-not-for-videos = 此功能僅適用於相片。按兩下影片即可播放
library-back-to-grid = 返回格線（Esc）
library-no-reference-photo = 沒有參考相片
library-loading = 正在載入…
library-reference = 參考
library-candidate = 候選
library-previous-candidate = 上一張候選相片（向左鍵）
library-next-candidate = 下一張候選相片（向右鍵）
library-right-filename = 右側：{ $filename }
library-no-photo-selected = 未選擇相片
library-back-to-grid-button = 返回格線
library-previous-photo = 上一張相片（向左鍵）
library-next-photo = 下一張相片（向右鍵）
library-position-of = 第 { $position } 張，共 { $total } 張
library-grid = 格線
library-error-compare-preview = 無法更新比較預覽：{ $technical-details }
library-error-preview-update = 無法更新預覽：{ $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = 監看資料夾…
library-watch-folder-hint = 資料夾中一出現新相片就立即匯入，例如在使用已連接的相機拍攝時
library-find-similar = 尋找相似相片…
library-find-similar-hint = 比較目前顯示的相片的外觀，例如用於尋找較小的副本。每張相片都會讀取一次，可能需要很長時間，但在您決定之前不會有任何變更
library-all-photos = 所有相片
library-unsorted = 不在任何資料夾中
library-projects = 專案
library-folders = 資料夾
library-keywords = 關鍵字
library-projects-empty = 建立專案以歸類一組作品。
library-folders-empty = 建立資料夾，然後將相片拖到上面。
library-keywords-empty = 選擇相片即可新增關鍵字。
library-project-settings-title = 專案設定
library-default-develop-preset = 預設編輯預設集
library-default-develop-preset-hint = 在此專案中開啟沒有編輯的相片時套用
library-export-preset = 匯出預設集
library-export-preset-hint = 匯出此專案的相片時套用
library-project-disk-folder = 磁碟上的資料夾
library-project-disk-folder-hint = 用於存放此專案的檔案，例如新相片和匯出檔案。已有的檔案會留在原處
library-project-disk-folder-none = 無。請選擇資料夾或輸入其路徑
library-project-disk-folder-note = 其中只包含檔案。編輯、星級和關鍵字儲存在圖庫中，因此資料夾的副本不包含這些內容。
library-project-originals-name = 新相片的子資料夾
library-project-exports-name = 匯出檔案的子資料夾
library-project-folder-used = 此資料夾屬於專案「{ $project }」、位於其資料夾內，或包含其資料夾。請選擇另一個資料夾。
library-project-folder-names = 兩個子資料夾需要不同的名稱，且不能包含 / 或 : 等字元
library-project-folder-missing = 此資料夾及其上層資料夾不存在，或其磁碟機未連接。
library-project-folder-relative = 請輸入資料夾的完整路徑。
library-project-folder-on-camera = 此資料夾位於相機或記憶卡上。請選擇這台電腦或其他磁碟機上的資料夾。
library-project-folder-failed = 無法建立資料夾：{ $technical-details }
library-project-folder-lost = 未找到此專案的資料夾，可能是其磁碟機未連接。如果資料夾已移動或重新命名，請選擇新位置並儲存：內容相同的相片會在那裡重新找到。
library-project-all-inside = 此專案的所有相片都存放在其中
library-project-elsewhere = { $total } 張相片中有 { $count } 張存放在其他位置
library-show-them = 顯示這些相片
library-only-elsewhere = 僅顯示位於專案磁碟資料夾之外的相片
library-show-all-again = 全部顯示
library-status-already-in = 已在 { $name } 中
library-status-added-to = 已將 { $count } 張相片新增到 { $name }
library-delete-smart-folder-title = 要刪除智慧資料夾 { $name } 嗎？
library-delete-smart-folder-text =
    { $shared ->
        [yes] 所有相片都會留在圖庫中。此資料夾在這裡不再同步，但仍保留在 Hub 和其他電腦上。在關閉 Lumenark 之前，您可以復原此操作。
       *[no] 所有相片都會留在圖庫中。在關閉 Lumenark 之前，您可以復原此操作。
    }
library-delete-folder-title = 要刪除資料夾 { $name } 嗎？
library-delete-folder-text =
    { $shared ->
        [yes] 其子資料夾也會被刪除。所有相片都會留在圖庫中。此資料夾在這裡不再同步，但仍保留在 Hub 和其他電腦上。在關閉 Lumenark 之前，您可以復原此操作。
       *[no] 其子資料夾也會被刪除。所有相片都會留在圖庫中。在關閉 Lumenark 之前，您可以復原此操作。
    }
library-delete-keyword-title = 要刪除關鍵字 { $name } 嗎？
library-delete-keyword-text = 此關鍵字及其下層關鍵字會從所有相片中移除。相片會留在圖庫中。在關閉 Lumenark 之前，您可以復原此操作。
library-folders-hint = 資料夾只存在於 Lumenark 中。一張相片可以位於多個資料夾中，其檔案永遠不會被移動
library-keywords-hint = 搜尋上層關鍵字時，也會找到帶有下層關鍵字的相片
library-header-menu-hint = 變更下方所選的內容
library-header-menu-disabled-hint = 請先在下方選擇內容
library-new-folder-hint = 新增資料夾
library-new-keyword-hint = 新增關鍵字
library-shared-project-locked = 您無權變更此共享專案
library-shared-project-menu = 共享專案…
library-invite-members = 邀請和成員…
library-members = 成員…
library-sync-now = 立即同步
library-stop-sharing = 停止共享…
library-leave = 離開專案…
library-share = 共享…
library-edit-rule = 編輯規則
library-project-settings-menu = 專案設定…
library-import-into-folder = 匯入到資料夾…
library-new-subfolder = 新增子資料夾
library-new-keyword-inside = 新增下層關鍵字
library-move-to = 移動到
library-top-level = 頂層
library-merge-into = 合併到
library-merge-into-hint = 在所有相片中用另一個關鍵字取代此關鍵字
library-delete-menu = 刪除…
library-none-choice = — 無 —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = 搜尋
library-at-least = 至少
library-flag-picks = 留用的相片
library-flag-none = 無旗標
library-flag-rejects = 排除的相片
library-flag-pick = 留用
library-flag-reject = 排除
library-date-from = 從
library-date-to = 至
library-any-time = 任何時間
library-last-days = 最近 { $days } 天
library-any-camera = 任何相機
library-any-lens = 任何鏡頭
library-selected-cameras = { $count } 台相機
library-selected-lenses = { $count } 支鏡頭
library-clear-filter = 清除篩選
library-shown-selected = 顯示 { $shown } 張，共 { $total } 張，已選擇 { $selected } 張
library-select-all = 全選
library-select-none = 取消全選
library-save-as-smart-folder = 另存為智慧資料夾
library-save-as-smart-folder-hint = 始終包含目前顯示的相片以及符合條件的新相片的資料夾
library-rule-of = { $name } 的規則：
library-rule-hint = 請在左側選擇資料夾或關鍵字，並在上方設定篩選。
library-save-rule = 儲存規則
library-save-rule-disabled-hint = 智慧資料夾不能基於另一個智慧資料夾
library-match-all = 全部
library-match-all-hint = 必須滿足所有條件（與）
library-match-any = 任一
library-match-any-hint = 滿足任一條件即可（或）
library-photo-size-hint = 相片的大小
library-second-window-hint = 在另一個螢幕上放大顯示所選相片
library-second-window = 第二視窗
library-focus-mode-hint = 僅顯示相片，不顯示面板
library-focus-mode = 專注模式
library-select-photo-first = 請先選擇一張相片
library-compare = 比較
library-compare-hint = 並排比較兩張相片
library-loupe = 放大
library-loupe-hint = 放大顯示所選相片
library-grid-hint = 顯示小相片
library-date-hint = 年-月-日
library-color-label =
    { $color ->
        [red] 紅色
        [orange] 橙色
        [yellow] 黃色
        [green] 綠色
        [blue] 藍色
        [purple] 紫色
       *[magenta] 洋紅
    }

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = 選擇相片即可評分或新增到資料夾。
library-double-click-hint = 按兩下相片即可編輯，按兩下影片即可播放。
library-edits-menu-button = 編輯 ⏷
library-folders-menu-button = 資料夾 ⏷
library-shared-no-edit = 您無權編輯共享專案中的部分相片。
library-suggest-keywords = 建議關鍵字
library-suggest-keywords-hint = 讓 AI 為所選相片尋找關鍵字
library-file-missing = 檔案不存在
library-file = 檔案
library-jpeg = JPEG
library-taken = 拍攝時間
library-size = 大小

# An example of a keyword below another one.
library-keyword-example-hint = 地點/義大利
library-keyword-remove-hint = { $path }{ "\u000A" }點選即可移除
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name }（{ $count }）✖
library-new-folder-button = + 新增資料夾
library-remove-from-folder = 從此資料夾移除
library-remove-from-folder-hint = 相片會留在圖庫和其他資料夾中

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = 變更 { $count } 張相片的拍攝時間
library-capture-time-originals-stay = 原始檔案保持不變。
library-capture-time-local-unchanged = 當地日期和時間的值保持不變。
library-unknown = 未知
library-new-utc-offset = 新的 UTC 時差：{ $offset }
library-capture-time-restore-original = 還原原始檔案中的值，包括其時差和時區。
library-capture-time-offset-error = 請輸入 +02:00 或 -05:30 形式的時差，或留空
library-capture-time-exact-error = 請輸入 2025-12-31 18:30:00 形式的日期和時間
library-reset-to-original = 還原為原始值
library-move-by-amount = 按時長移動
library-move-by-amount-hint = 例如在旅行時使用了錯誤的時區
library-later = 推後
library-earlier = 提前
library-days = 天
library-hours = 小時
library-minutes = 分鐘
library-seconds = 秒
library-exact-time-of-photo = 輸入一張相片的準確時間
library-exact-time-hint = 例如相片中時鐘的時間，或另一台相機的時間
library-others-move-same = 其他相片會移動相同的時長。
library-year-month-day-hours-minutes = 年-月-日 時:分
library-change-utc-offset = 變更 UTC 時差
library-change-utc-offset-hint = 例如 +02:00 或 -05:30。不會轉換以名稱表示的時區。
library-offset-empty-hint = 時差未知時請留空。當地時間保持不變。
library-same-offset-all = 所有選定的相片都會套用相同的時差。
library-previous-photo-hint = 上一張相片
library-next-photo-hint = 下一張相片
library-photo = 相片
library-now = 現在
library-new = 新
library-stays-as-it-is = 保持不變
library-and-more = 另有 { $count } 張
library-no-time-to-change = 沒有可變更的時間，因此保持不變：{ $count } 張相片
library-status-capture-time-changed = 已變更拍攝時間：{ $count } 張相片
library-status-capture-time-offset-changed = 已變更拍攝時間的時差：{ $count } 張相片
library-status-capture-time-reset = 已重設拍攝時間：{ $count } 張相片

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
                [estimated] 根據檔案修改時間估算
                [edited] 已編輯
               *[legacy] 來自舊版本
            }
        [offset-provenance]
            { $time } — { $offset }，{ $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根據檔案修改時間估算
                [edited] 已編輯
               *[legacy] 來自舊版本
            }
        [zone-provenance]
            { $time } — { $zone }，{ $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根據檔案修改時間估算
                [edited] 已編輯
               *[legacy] 來自舊版本
            }
       *[offset-zone-provenance]
            { $time } — { $offset }，{ $zone }，{ $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] 根據檔案修改時間估算
                [edited] 已編輯
               *[legacy] 來自舊版本
            }
    }

# Library comment thread. Author names and comment bodies are user content.
library-comments = 評論
library-comments-multiple = 評論需要逐張編輯。請選擇一張相片以閱讀和撰寫評論。
library-comments-video = 此版本不支援對影片評論。
library-no-comments-yet = 尚無評論。
library-comment-signed-hint = 新評論會署名為「{ $author }」。可以在「協作」設定中變更名稱。
library-write-comment = 撰寫評論
library-delete-comment-question = 要刪除此評論嗎？
library-status-comment-added = 已新增評論
library-status-comment-saved = 已儲存評論
library-status-comment-deleted = 已刪除評論

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field =
    { $field ->
        [title] 標題
        [caption] 說明
        [creator] 作者
       *[copyright] 版權
    }
library-description-field-in-text =
    { $field ->
        [title] 標題
        [caption] 說明
        [creator] 作者
       *[copyright] 版權
    }
library-gps-location-in-text = GPS 位置
library-custom-field = 自訂欄位
library-custom-field-in-text = 「{ $name }」
library-remove-field-hint = 移除{ $field }
library-status-description-changed =
    已變更{ $field-kind ->
        [fixed]
            { $field ->
                [title] 標題
                [caption] 說明
                [creator] 作者
                [location] GPS 位置
               *[copyright] 版權
            }
        [custom] 「{ $name }」
       *[custom-missing] 自訂欄位
    }：{ $count } 張相片
library-remove-field-question = 要移除 { $count } 張相片的{ $field }嗎？
library-replace-field-question = 要取代 { $count } 張相片的{ $field }嗎？
library-description-question-text = 其中一些相片已有內容。
library-fill-creator-copyright = 填寫作者和版權
library-fill-creator-copyright-hint = 在缺少作者和版權的相片中使用設定中的文字
library-status-creator-copyright-changed = 作者和版權：已變更 { $count } 張相片
library-custom-fields-button = 自訂欄位…
library-custom-fields-hint = 為其他資訊新增欄位，例如客戶或作業編號
library-fill-in-menu = 填寫 ⏷
library-fill-in-hint = 為尚無內容的自訂欄位使用範本
library-status-template-nothing = { $name }：沒有可填寫的內容
library-status-template-changed = { $name }：已變更 { $count } 張相片
library-error-gps-location = 這不是 GPS 位置：請使用 48.505, 2.26 形式的度數
library-different-values = 值不同
library-location-hint = 例如 48.505, 2.26
library-error-find-photos-without-metadata = 無法尋找沒有中繼資料的相片：{ $technical-details }
library-error-read-photos-metadata = 無法讀取相片的中繼資料：{ $technical-details }
library-template-added-hint = 會新增到沒有作者或版權的匯入相片中。
library-your-name-hint = 您的姓名
library-copyright-hint = © { "{year}" } 您的姓名
library-year-hint = { "{year}" } 代表相片的拍攝年份。

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = 合併為 HDR…
library-merge-to-hdr-hint = 將同一場景中不同曝光的 RAW 相片合成一張。合成的相片在亮部和暗部都有細節，並可以像 RAW 相片一樣編輯
library-merge-to-panorama = 合併為全景圖…
library-merge-to-panorama-hint = 將互相重疊的 RAW 相片合成一張寬幅相片，並可以像 RAW 相片一樣編輯
library-status-merge-wait = 請等待其他相片合併完成
library-status-merge-select-two = 請至少選擇兩張不同的相片
library-merge-title =
    將 { $count } 張相片合併為{ $kind ->
        [hdr] { " " }HDR
       *[panorama] 全景圖
    }
library-merge-saved-as = 結果會以 DNG 檔案的形式儲存在相片旁邊。原來的相片保持不變。
library-merge-problem-raw-only = 只能合併 RAW 相片
library-merge-problem-too-many = 最多選擇 { $max } 張相片
library-merge-problem-cameras = 相片來自不同的相機
library-status-merging = 正在合併相片…
library-status-merging-stopped = 合併已停止
library-error-merge = 無法合併相片：{ $technical-details }
library-merge-progress = 正在合併相片
library-hdr-description = 新相片看起來與中間曝光的相片相同，但保留了亮部和暗部的細節。在「編修」中降低「曝光」並提高「陰影」即可顯示這些細節。
library-hdr-align = 對齊相片
library-hdr-align-hint = 適用於未使用三腳架拍攝的相片
library-hdr-remove-movement = 消除移動
library-hdr-remove-movement-hint = 在有物體移動的地方只使用一張相片，例如人物或樹葉
library-panorama-description = 相片必須互相重疊（最好達到三分之一），並在同一位置拍攝。順序無關緊要。
library-projection = 投影
library-projection-name =
    { $projection ->
        [automatic] 自動
        [perspective] 透視
        [cylinder] 圓柱
       *[sphere] 球面
    }
library-projection-hint =
    { $projection ->
        [automatic] 根據相片的視野範圍選擇投影
        [perspective] 所有直線都保持筆直。適合較窄的視野
        [cylinder] 垂直線保持筆直。適合較寬的視野
       *[sphere] 適合又寬又高的視野，直至全方位
    }
library-panorama-crop = 裁切空白邊緣
library-panorama-crop-hint = 全景圖的邊緣不是平直的。不使用此選項時，周圍的空白部分為黑色
library-status-merged =
    已合併為 { $name }{ $not-aligned-kind ->
        [zero] { "" }
       *[nonzero] 。{ $not-aligned } 張相片無法對齊
    }

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = 尋找遺失的檔案…
library-find-missing-file-hint = 選擇檔案現在的位置。以相同方式移動的其他遺失相片也會一併找到
library-search-folder-button = 在資料夾中搜尋遺失的檔案…
library-search-folder-hint = 按名稱和內容，在資料夾及其子資料夾中尋找圖庫的所有遺失檔案
library-missing-files = 遺失的檔案：{ $count }
library-missing-files-hint = 這些檔案已被移動、重新命名或刪除，或其磁碟未連接
library-show-only-these = 僅顯示這些
library-status-wait-search-import = 請等待目前的搜尋或匯入完成
library-status-looking-for-missing = 正在尋找遺失的檔案…
library-error-check-files = 無法檢查檔案：{ $technical-details }
library-error-no-file-found = 未找到任何檔案：{ $technical-details }
library-stop-search = 停止搜尋
library-progress-of = { $done } / { $total }
library-status-search-result =
    { $state ->
        [stopped] 搜尋已停止
       *[finished] 搜尋已完成
    }：重新找到 { $found } 張相片{ $companions-kind ->
        [zero] { "" }
       *[nonzero] ，{ $companions } 個 RAW 相片的 JPEG
    }{ $missing-kind ->
        [zero] { "" }
       *[nonzero] ，仍遺失 { $missing } 張
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 張無法讀取
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-find-file-dialog-title = 尋找 { $name }
library-search-folder-dialog-title = 在資料夾中搜尋遺失的檔案

# Library RAW+JPEG pairs.
library-combine-pairs = 組合 RAW 和 JPEG
library-combine-pairs-hint = 名稱相同的所選 RAW 和 JPEG 或 HEIC 相片，如果位於同一資料夾或拍攝於同一時間，會組合為一張相片。檔案留在原處
library-separate-pairs = 分離 RAW 和 JPEG
library-separate-pairs-hint = JPEG 成為單獨的相片，具有相同的中繼資料，但沒有編輯
library-error-find-pairs = 無法尋找 RAW 和 JPEG 組合：{ $technical-details }
library-status-pairs-not-combined-copies = 未組合，因為 JPEG 有虛擬副本。請先移除虛擬副本
library-status-pairs-none-selected = 未選擇名稱相同的 RAW 和 JPEG 相片
library-status-pairs-combined = 已組合 RAW 和 JPEG：{ $count } 張相片
library-error-combine-pairs = 無法組合 RAW 和 JPEG：{ $technical-details }
library-pair-question-title = 要組合 { $count } 張相片的 RAW 和 JPEG 嗎？
library-pair-question-text = RAW 相片和 JPEG 相片的星級、色標、旗標或文字不同，或 JPEG 有編輯。您要保留哪一方？兩者的關鍵字和資料夾都會保留。
action-combine = 組合
library-pair-raw-choice = RAW 相片的
library-pair-raw-hint = JPEG 相片的編輯會被刪除。此操作無法復原。
library-pair-jpeg-choice = JPEG 相片的
library-pair-jpeg-hint = 如果有編輯，會取代 RAW 相片的編輯，後者保留在歷史記錄中。這些編輯在 RAW 相片上的效果可能不同。
library-error-separate-pairs = 無法分離 RAW 和 JPEG：{ $technical-details }
library-status-pairs-separated =
    已分離 RAW 和 JPEG：{ $count } 張相片{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 張失敗
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = 正在尋找相似相片…
library-error-find-similar = 無法尋找相似相片：{ $technical-details }
library-similar-photos-button = 相似相片：{ $count } 組…
library-show-kept-button = 顯示之前保留的 { $count } 張相片…
library-show-kept-hint = 重新決定您之前選擇保留的相似相片
library-similar-stop-hint = 已比較過的相片下次不會再次讀取
library-similar-progress-hint = 正在尋找相似相片
library-status-similar-found =
    { $state ->
        [stopped] 相似相片的搜尋已停止。下次會從該處繼續
        [no-new] { $count } 張相片中沒有新的相似相片
        [none] { $count } 張相片中沒有相似相片
       *[found] { $count } 張相片中有 { $groups } 組相似相片
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero] ，{ $kept } 張之前已保留
    }{ $left-out-kind ->
        [zero] { "" }
       *[nonzero] ，{ $left-out } 張無法比較
    }
library-similar-choice-name =
    { $choice ->
        [skip] 移除
        [replace] 取代
       *[keep-both] 兩者都保留
    }
library-similar-choice-description =
    { $choice ->
        [skip] 僅保留左側的相片
        [replace] 使用右側相片的檔案和左側相片的編輯
       *[keep-both] 兩張都保留，並且不再一同列為相似相片
    }
library-similar-choice-key-hint =
    { $choice ->
        [skip] 套用時，右側的相片會從圖庫移除。
        [replace] 左側的相片保留除檔案以外的所有內容。右側的條目及其編輯會被移除。之前的檔案留在磁碟上。
       *[keep-both] 直到其中一張更換檔案為止。
    }快速鍵 { $number }
library-similar-choice-disabled-hint = RAW 檔案不能與其他格式互相取代，由 RAW 和 JPEG 檔案組成的相片也不能
library-similar-kept-before = 之前已保留
library-similar-undecided = 未決定
library-similar-stays = 保留
library-similar-similar = 相似
library-similar-better-hint = 用這張相片代替左側的相片，稍後再決定左側那張
library-similar-remove-rest = 移除其餘相片
library-similar-remove-rest-hint = 移除此組中您尚未決定的所有相片。在套用選擇之前不會有任何變更
library-similar-measuring = 正在比較清晰度…
library-similar-undecided-count = { $count } 張未決定
library-similar-apply = 套用選擇
library-similar-apply-confirm = 套用選擇…
library-similar-apply-disabled-hint = 尚未做出選擇。未決定的相片會保留
library-similar-decisions-summary = 移除：{ $removed } · 取代：{ $replaced } · 保留：{ $kept }
library-status-similar-applied =
    相似相片：{ $replaced-kind ->
        [zero] { "" }
       *[nonzero] 已取代 { $replaced } 張
    }{ $removed-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-removed ->
                [yes] ，
               *[no] { "" }
            }已移除 { $removed } 張
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-kept ->
                [yes] ，
               *[no] { "" }
            }已保留 { $kept } 張
    }
library-similar-question-text =
    { $replaced-kind ->
        [zero] { "" }
       *[nonzero] { $replaced } 張相片會使用另一個檔案，並保留編輯。
    }{ $removed-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-removed ->
                [yes] { "" }
               *[no] { "" }
            }{ $removed } 張相片會被移除，包括虛擬副本、編輯、星級和關鍵字。
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-kept ->
                [yes] { "" }
               *[no] { "" }
            }{ $kept } 張相片會保留，並且不再列為相似相片。
    }
library-similar-close-question = 要關閉而不套用 { $count } 個選擇嗎？
library-similar-close-text = 所有相片保持不變。
action-close = 關閉
library-similar-apply-question = 要套用 { $count } 個選擇嗎？
action-apply = 套用
library-similar-undo-hint = 在關閉 Lumenark 之前，您可以復原此操作。
library-similar-undo-hover-hint = 在關閉 Lumenark 之前，您可以復原此操作
library-similar-show-kept-button = 顯示之前保留的 { $count } 張…
library-similar-show-kept-hint = 重新搜尋，並包含您之前選擇保留的相似相片
library-similar-keep-files = 在磁碟上保留已移除的檔案
library-similar-trash-files = 將已移除的檔案移到資源回收筒
library-similar-trash-warning = ⚠ 原始檔案、XMP 附屬檔案和 RAW 相片的 JPEG 檔案會離開其資料夾。此操作無法復原，之後也無法再復原圖庫中更早的變更
library-status-similar-wait-loaded = 請等待兩張相片都載入完成，然後重試
library-error-similar-save-edits = 由於無法儲存編輯，未做任何變更：{ $technical-details }
library-similar-all-photos = 所有相片
library-similar-all-photos-hint = 返回所有相片（Esc）
library-similar-group-of = 第 { $group } 組，共 { $groups } 組，{ $count } 張相片
library-similar-identical = 檔案完全相同
library-similar-look-alike = 它們看起來相似。可能是副本，也可能是同一主體的另一張相片
library-similar-not-compared = 未比較：{ $count } 張相片
library-similar-missing-files = 遺失的檔案：{ $count }
library-similar-not-read = 未讀取
library-similar-apply-first = 請先套用您的選擇
library-similar-video = 影片

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = 復原
library-redo = 重做
library-undo-hint =
    { $travel ->
        [undo] 復原
       *[redo] 重做
    }：{ $step ->
        [add-to-folder] 新增到資料夾
        [remove-from-folder] 從資料夾移除
        [create-folder] 建立資料夾
        [create-smart-folder] 建立智慧資料夾
        [create-project] 建立專案
        [project-settings] 專案設定
        [change-smart-folder] 變更智慧資料夾
        [move-folder] 移動資料夾
        [rename-folder] 重新命名資料夾
        [delete-folder] 刪除資料夾
        [add-keyword] 新增關鍵字
        [create-keyword] 建立關鍵字
        [remove-keyword] 移除關鍵字
        [rename-keyword] 重新命名關鍵字
        [move-keyword] 移動關鍵字
        [merge-keywords] 合併關鍵字
        [delete-keyword] 刪除關鍵字
        [custom-field] 自訂欄位
        [metadata-template] 中繼資料範本
        [remove-from-library] 從圖庫移除
        [resolve-similar] 處理相似相片
        [rating] 星級
        [label] 色標
        [flag] 旗標
        [title] 標題
        [caption] 說明
        [creator] 作者
        [copyright] 版權
        [location] 位置
        [creator-and-copyright] 作者和版權
        [capture-time] 拍攝時間
        [capture-time-offset] 拍攝時間的時差
        [import] 匯入
       *[reset-capture-time] 重設拍攝時間
    }
library-nothing-to-undo =
    { $travel ->
        [undo] 沒有可復原的操作
       *[redo] 沒有可重做的操作
    }
library-status-nothing-to-travel =
    { $travel ->
        [undo] 圖庫中沒有可復原的操作
       *[redo] 圖庫中沒有可重做的操作
    }
library-status-travel =
    { $verb ->
        [undo] 已復原
       *[redo] 已重做
    }：{ $step ->
        [add-to-folder] 新增到資料夾
        [remove-from-folder] 從資料夾移除
        [create-folder] 建立資料夾
        [create-smart-folder] 建立智慧資料夾
        [create-project] 建立專案
        [project-settings] 專案設定
        [change-smart-folder] 變更智慧資料夾
        [move-folder] 移動資料夾
        [rename-folder] 重新命名資料夾
        [delete-folder] 刪除資料夾
        [add-keyword] 新增關鍵字
        [create-keyword] 建立關鍵字
        [remove-keyword] 移除關鍵字
        [rename-keyword] 重新命名關鍵字
        [move-keyword] 移動關鍵字
        [merge-keywords] 合併關鍵字
        [delete-keyword] 刪除關鍵字
        [custom-field] 自訂欄位
        [metadata-template] 中繼資料範本
        [remove-from-library] 從圖庫移除
        [resolve-similar] 處理相似相片
        [rating] 星級
        [label] 色標
        [flag] 旗標
        [title] 標題
        [caption] 說明
        [creator] 作者
        [copyright] 版權
        [location] 位置
        [creator-and-copyright] 作者和版權
        [capture-time] 拍攝時間
        [capture-time-offset] 拍攝時間的時差
        [import] 匯入
       *[reset-capture-time] 重設拍攝時間
    }{ $count-kind ->
        [nodes] { "" }
        [nothing] ，沒有剩餘可變更的內容
       *[count] ，{ $count } 張相片
    }

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = 要復原 { $count } 張相片的匯入嗎？
library-undo-import-text =
    這些相片會從圖庫移除，包括匯入後所做的所有變更。它們的檔案留在磁碟上，圖庫中原有的相片保持不變。在您變更圖庫中的其他內容或關閉 Lumenark 之前，「重做」可以還原所有內容。{ $note-kind ->
        [zero] { "" }
        [told] 共享專案的其他成員會收到通知，他們的檔案也會保留。
       *[told-and-deleted] 共享專案的其他成員會收到通知，他們收到的檔案會移到他們的資源回收筒。
    }
library-undo-import-confirm = 復原匯入
library-undo-import-decline = 保留相片
library-remove-question = 要從圖庫移除 { $count } 張相片嗎？
library-remove-text =
    它們的編輯、星級和關鍵字會被刪除。在關閉 Lumenark 之前，您可以復原此操作。檔案留在磁碟上。如果只想在此處隱藏相片，請改為將其從資料夾移除。{ $note-kind ->
        [zero] { "" }
        [told] 共享專案的其他成員會收到通知，他們的檔案也會保留。
       *[told-and-deleted] 共享專案的其他成員會收到通知，他們收到的檔案會移到他們的資源回收筒。
    }
library-remove-confirm = 從圖庫移除
library-status-removed-from-library = 已從圖庫移除 { $count } 張相片
library-error-save-edits = 無法儲存編輯：{ $technical-details }
library-trash-question = 要將 { $count } 張相片移到資源回收筒嗎？
library-trash-text =
    原始相片、現有的 XMP 附屬檔案（兩種命名方式）以及 RAW+JPEG 配套檔案及其附屬檔案會移到系統的資源回收筒，而不是永久刪除。一張相片的所有檔案都成功移動後，其目錄條目、編輯、星級和關鍵字會被移除。如果原始檔案還有未選擇的虛擬副本，則會跳過。如果正在進行匯入、監看資料夾、匯出、寫入附屬檔案或載入相片，Lumenark 會請您等待並重試。Lumenark 無法復原此操作，並會清除圖庫的復原/重做記錄。如果某個檔案失敗，之前的檔案可能已在資源回收筒中；報告會列出這些檔案。請透過系統還原並重新匯入{ $note-kind ->
        [zero] { "" }
        [told] 共享專案的其他成員會收到通知，他們的檔案也會保留。
       *[told-and-deleted] 共享專案的其他成員會收到通知，他們收到的檔案會移到他們的資源回收筒。
    }
action-move-to-trash = 移到資源回收筒
library-trash-warning = ⚠ 檔案會離開其目前資料夾。這與僅從目錄中移除不同
library-error-trash-save-edits = 由於無法儲存編輯，檔案未移動：{ $technical-details }
library-error-files-not-moved-busy = 檔案未移動：請等待匯入、監看資料夾、匯出、寫入附屬檔案和載入相片完成，然後重試
library-status-trash =
    { $removed-kind ->
        [zero] 未從圖庫移除任何相片
       *[nonzero] 已將 { $removed } 張相片移到資源回收筒
    }{ $failed-kind ->
        [zero] （{ $files } 個檔案）
       *[nonzero] ；{ $failed } 張相片失敗
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero]
            ：{ $problem-kind ->
                [refresh-failed] 檔案已移動，但無法重新整理圖庫：{ $technical-details }
                [recheck-photo-failed] 處理前無法重新檢查相片：{ $technical-details }
                [changed-before-processing] 目錄或檔案在處理前發生了變化。條目已保留，請重新移到資源回收筒
                [catalog-changed-during-move] 移動檔案時目錄發生了變化。條目已保留，未再移動其他檔案
                [recheck-catalog-failed] 移動檔案時無法重新檢查目錄：{ $technical-details }。條目已保留，未再移動其他檔案
                [move-failed] 無法將 { $problem-path } 移到資源回收筒：{ $technical-details }
                [catalog-changed-retry] 移動檔案時目錄發生了變化。條目已保留，請重新移到資源回收筒
                [catalog-remove-failed] 檔案已移到資源回收筒，但無法移除目錄中的條目：{ $technical-details }
                [same-file-as-companion] 原始檔案和配套檔案是同一個檔案
                [compare-companion-failed] 無法比較原始檔案和配套檔案：{ $technical-details }
                [inspect-sidecars-failed] 無法檢查 { $problem-path } 的附屬檔案：{ $technical-details }
                [sidecar-cataloged-as-photo] 附屬檔案 { $problem-path } 同時也是目錄中的相片 { $problem-other }
                [check-sidecar-cataloged-failed] 無法檢查附屬檔案 { $problem-path } 是否在目錄中：{ $technical-details }
                [check-sidecar-ownership-failed] 無法檢查附屬檔案 { $problem-path } 的歸屬：{ $technical-details }
                [sidecar-shared] { $problem-other } 也在使用附屬檔案 { $problem-path }。請選擇使用它的所有相片
                [file-shared] { $problem-other }（目錄 ID { $problem-catalog-id }）也在使用 { $problem-path }。請先選擇所有虛擬副本和引用，再移到資源回收筒
                [not-regular-file] { $problem-path } 不是普通檔案
                [file-missing] { $problem-path } 不存在
                [file-inaccessible] 無法存取 { $problem-path }：{ $technical-details }
                [check-shared-failed] 無法檢查 { $problem-path } 是否被共用：{ $technical-details }
                [duplicate-path-in-plan] { $problem-path } 在刪除計劃中有多個路徑。未移動相關相片的任何檔案
                [same-file-check-failed] 無法檢查 { $problem-path } 和 { $problem-other } 是否為同一個檔案：{ $technical-details }。未移動相關相片的任何檔案
               *[raw] { $technical-details }
            }
    }
library-trash-report-title = ⚠ 移到資源回收筒時出現問題
library-trash-report-text = 失敗的相片仍在圖庫中。已移動的檔案在系統資源回收筒中，Lumenark 無法將其還原
library-trash-failure =
    { $path }{ "\u000A" }技術詳細資訊：{ $problem-kind ->
        [refresh-failed] 檔案已移動，但無法重新整理圖庫：{ $technical-details }
        [recheck-photo-failed] 處理前無法重新檢查相片：{ $technical-details }
        [changed-before-processing] 目錄或檔案在處理前發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-changed-during-move] 移動檔案時目錄發生了變化。條目已保留，未再移動其他檔案
        [recheck-catalog-failed] 移動檔案時無法重新檢查目錄：{ $technical-details }。條目已保留，未再移動其他檔案
        [move-failed] 無法將 { $problem-path } 移到資源回收筒：{ $technical-details }
        [catalog-changed-retry] 移動檔案時目錄發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-remove-failed] 檔案已移到資源回收筒，但無法移除目錄中的條目：{ $technical-details }
        [same-file-as-companion] 原始檔案和配套檔案是同一個檔案
        [compare-companion-failed] 無法比較原始檔案和配套檔案：{ $technical-details }
        [inspect-sidecars-failed] 無法檢查 { $problem-path } 的附屬檔案：{ $technical-details }
        [sidecar-cataloged-as-photo] 附屬檔案 { $problem-path } 同時也是目錄中的相片 { $problem-other }
        [check-sidecar-cataloged-failed] 無法檢查附屬檔案 { $problem-path } 是否在目錄中：{ $technical-details }
        [check-sidecar-ownership-failed] 無法檢查附屬檔案 { $problem-path } 的歸屬：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附屬檔案 { $problem-path }。請選擇使用它的所有相片
        [file-shared] { $problem-other }（目錄 ID { $problem-catalog-id }）也在使用 { $problem-path }。請先選擇所有虛擬副本和引用，再移到資源回收筒
        [not-regular-file] { $problem-path } 不是普通檔案
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 無法存取 { $problem-path }：{ $technical-details }
        [check-shared-failed] 無法檢查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在刪除計劃中有多個路徑。未移動相關相片的任何檔案
        [same-file-check-failed] 無法檢查 { $problem-path } 和 { $problem-other } 是否為同一個檔案：{ $technical-details }。未移動相關相片的任何檔案
       *[raw] { $technical-details }
    }{ $moved-kind ->
        [zero] { "" }
       *[nonzero] { "\u000A" }已移到資源回收筒：{ $moved }
    }
library-trash-see-report = 請檢視報告

# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text =
    技術詳細資訊：{ $problem-kind ->
        [refresh-failed] 檔案已移動，但無法重新整理圖庫：{ $technical-details }
        [recheck-photo-failed] 處理前無法重新檢查相片：{ $technical-details }
        [changed-before-processing] 目錄或檔案在處理前發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-changed-during-move] 移動檔案時目錄發生了變化。條目已保留，未再移動其他檔案
        [recheck-catalog-failed] 移動檔案時無法重新檢查目錄：{ $technical-details }。條目已保留，未再移動其他檔案
        [move-failed] 無法將 { $problem-path } 移到資源回收筒：{ $technical-details }
        [catalog-changed-retry] 移動檔案時目錄發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-remove-failed] 檔案已移到資源回收筒，但無法移除目錄中的條目：{ $technical-details }
        [same-file-as-companion] 原始檔案和配套檔案是同一個檔案
        [compare-companion-failed] 無法比較原始檔案和配套檔案：{ $technical-details }
        [inspect-sidecars-failed] 無法檢查 { $problem-path } 的附屬檔案：{ $technical-details }
        [sidecar-cataloged-as-photo] 附屬檔案 { $problem-path } 同時也是目錄中的相片 { $problem-other }
        [check-sidecar-cataloged-failed] 無法檢查附屬檔案 { $problem-path } 是否在目錄中：{ $technical-details }
        [check-sidecar-ownership-failed] 無法檢查附屬檔案 { $problem-path } 的歸屬：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附屬檔案 { $problem-path }。請選擇使用它的所有相片
        [file-shared] { $problem-other }（目錄 ID { $problem-catalog-id }）也在使用 { $problem-path }。請先選擇所有虛擬副本和引用，再移到資源回收筒
        [not-regular-file] { $problem-path } 不是普通檔案
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 無法存取 { $problem-path }：{ $technical-details }
        [check-shared-failed] 無法檢查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在刪除計劃中有多個路徑。未移動相關相片的任何檔案
        [same-file-check-failed] 無法檢查 { $problem-path } 和 { $problem-other } 是否為同一個檔案：{ $technical-details }。未移動相關相片的任何檔案
       *[raw] { $technical-details }
    }

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = 將編輯和中繼資料儲存到附屬檔案
library-save-sidecars-hint = 在每張相片旁邊建立或更新 XMP 檔案。其他應用程式可以從中讀取星級、關鍵字、標題等。其中也包含編輯，但只有 Lumenark 能識別
library-reimport-sidecars = 從附屬檔案重新匯入中繼資料…
library-error-find-sidecar-changes = 無法尋找附屬檔案的變更：{ $technical-details }
library-error-write-sidecars = 無法寫入附屬檔案：{ $technical-details }
library-status-sidecars-not-written =
    有 { $count } 個附屬檔案未寫入，請檢視設定{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-status-sidecars-unread = 有 { $count } 個附屬檔案包含其他中繼資料，未被覆寫，請檢視設定
library-error-sidecars-save-edits = 由於無法儲存編輯，附屬檔案未儲存：{ $technical-details }
library-status-saving-sidecars = 正在儲存附屬檔案…
library-error-save-sidecars = 無法儲存附屬檔案：{ $technical-details }
library-status-sidecars-saved =
    附屬檔案：已儲存 { $saved } 個{ $empty-kind ->
        [zero] { "" }
       *[nonzero] ，{ $empty } 個沒有可儲存的內容
    }{ $copies-kind ->
        [zero] { "" }
       *[nonzero] ，{ $copies } 個未儲存，因為虛擬副本沒有附屬檔案
    }{ $unread-kind ->
        [zero] { "" }
       *[nonzero] ，{ $unread } 個包含其他中繼資料，未被覆寫
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 個失敗
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-overwrite-question = 要覆寫 { $count } 張相片的附屬檔案嗎？
library-overwrite-text = 這些檔案包含圖庫中沒有的星級、關鍵字、標題或編輯。覆寫檔案可能會遺失這些標準值。如要保留，請取消並先重新匯入中繼資料。其他應用程式的編輯會留在檔案中。未知或較新的評論仍會阻止覆寫；請明確重新匯入這些評論，以便合併討論。
action-overwrite = 覆寫
library-error-overwrite-sidecars = 無法覆寫附屬檔案：{ $technical-details }
library-overwrite-sidecars-question = 要覆寫附屬檔案嗎？
library-overwrite-sidecars-text = 只存在於這些檔案中的星級、關鍵字、標題和其他標準值可能會遺失。其他應用程式的編輯會留在檔案中。未知或較新的評論仍會阻止覆寫，需要明確重新匯入，以便合併討論。
library-reimport-question = 要從附屬檔案重新匯入中繼資料嗎？
library-reimport-text = 圖庫中的標準中繼資料（例如星級和關鍵字）會取代為 XMP 附屬檔案中的內容。此操作無法復原。只有由 Lumenark 寫入的編輯才會被取代，並會保留在歷史記錄中。評論會按固定 ID 和修訂版本合併，而不是取代；無法讀取的評論資料會被報告，不會部分匯入。
action-reimport = 重新匯入
library-reimport-preview-question = 要重新匯入 { $count } 張相片嗎？
library-reimport-preview-text = 此次重新匯入會取代標準中繼資料和自訂中繼資料。評論會按固定 ID 和修訂版本合併，因此任何一方獨有的條目都會保留；無法讀取的評論資料會被報告，其條目不會部分匯入。請檢查其他程式的編輯對應和所有相容性問題。確認的對應只會變更對應的全域控制項；無關的編輯和其他程式的 XMP 會保留。
library-error-preview-reimport = 無法預覽重新匯入：{ $technical-details }
library-error-reimport = 無法重新匯入中繼資料：{ $technical-details }
library-status-reimport =
    中繼資料：已重新匯入 { $replaced } 項{ $without-kind ->
        [zero] { "" }
       *[nonzero] ，{ $without } 項沒有附屬檔案
    }{ $orphaned-kind ->
        [zero] { "" }
       *[nonzero] ，{ $orphaned } 項沒有編輯，因其屬於已移除的副本
    }{ $developed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $developed } 項其他程式的編輯對應
    }{ $comments-kind ->
        [zero] { "" }
       *[nonzero] ，{ $comments } 項有未匯入的評論
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 項失敗
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] ：{ $technical-details }
    }
library-sidecar-native-graph = Lumenark 自身的編輯圖優先於其他程式的設定。
library-sidecar-custom-metadata = 自訂中繼資料
library-sidecar-custom-metadata-issue =
    { $field }：{ $kind ->
        [invalid-envelope] 自訂中繼資料無效
        [unsupported-version] 不支援的自訂中繼資料版本
        [invalid-definition] 自訂欄位定義無效
        [unsupported-definition] 不支援的自訂欄位定義
        [definition-conflict] 自訂欄位定義衝突
        [duplicate-field] 自訂欄位重複
       *[invalid-value] 自訂欄位的值無效
    }
library-sidecar-comments-not-imported = 評論未匯入：{ $reason }
library-sidecar-assumed-process = 假定為處理版本 2012
library-sidecar-unknown-process = 未知
library-sidecar-mapping-summary = { $source } — 對應 v{ $mapping-version }，處理版本 { $process }。參數對應不保證像素完全一致。
library-sidecar-not-read = 附屬檔案未讀取
library-sidecar-settings-text = 在相片旁邊寫入 XMP 附屬檔案
library-sidecar-settings-hint = 其他應用程式可以從中讀取星級、關鍵字、標題等。其中也包含編輯，但只有 Lumenark 能識別。此選項也會為圖庫中已有的相片建立檔案。
library-sidecar-naming = 新檔案的名稱
library-sidecar-naming-with-extension = photo.cr3.xmp（darktable、digiKam）
library-sidecar-naming-without-extension = photo.xmp（Lightroom、Capture One）
library-sidecar-writing = 正在寫入附屬檔案…
library-sidecar-missing-photos = 未找到 { $count } 張相片。請連接其磁碟機以寫入附屬檔案。
library-sidecar-not-written = 未寫入
library-sidecar-unread-title = 包含圖庫中沒有的中繼資料
library-sidecar-unread-hint = 如要保留，請在圖庫中選擇這些相片，然後重新匯入其中繼資料。
action-try-again = 重試
library-sidecar-overwrite = 覆寫…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = 來自畫廊的新回饋：{ $count } 張相片
library-error-feedback-ask = 無法取得畫廊的回饋：{ $technical-details }
library-error-feedback-store = 無法儲存變更：{ $technical-details }
library-status-feedback-hidden = 訪客不會再看到它
library-status-feedback-shown = 訪客可以再次看到它
library-error-feedback-change-visible = 無法變更訪客可見的內容：{ $technical-details }
library-error-feedback-change-visible-not-found = 無法變更訪客可見的內容：Hub 無法執行此操作：Hub 中沒有該內容
library-status-feedback-one-new = 您的畫廊有一條新評論或評分
library-status-feedback-new = 您的畫廊有 { $count } 條新評論或評分
library-error-feedback-store-gallery = 無法儲存畫廊的回饋：{ $technical-details }
library-error-feedback-read = 無法讀取畫廊的回饋：{ $technical-details }
library-error-feedback-store-seen = 無法儲存您已檢視的內容：{ $technical-details }
library-status-feedback-busy = Lumenark 正在詢問 Hub。請稍後再試
library-status-feedback-connect-hub = 請先在「設定」的「協作」頁面連接 Hub
library-feedback-from-galleries = 來自畫廊
library-feedback-average = ★ { $average }，來自 { $count } 位訪客
action-use = 使用
library-feedback-use-hint = 自己給相片相同的評價
library-feedback-used-hint = 您已給相片相同的評價
library-feedback-visitor = 訪客
library-feedback-author-hint = 「{ $author }」，畫廊「{ $gallery }」的訪客，{ $time }
library-feedback-new-badge = 新
library-feedback-gallery = 畫廊「{ $gallery }」
library-feedback-hidden = 已隱藏
action-show-again = 重新顯示
library-feedback-show-again-hint = 畫廊的所有訪客都可以再次看到
action-hide = 隱藏
library-feedback-hide-hint = 畫廊的訪客都不會再看到

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = 您已無權存取「{ $name }」。它會留在這台電腦上，直到您將其刪除
library-status-received-changes = 已收到「{ $name }」中 { $count } 張相片的變更
library-status-removed-for-everyone = 有人為所有成員移除了 { $count } 張相片。檔案在資源回收筒中
library-error-read-shared-projects = 無法讀取共享專案：{ $technical-details }
library-error-shared-not-synced = 共享專案未同步：{ $technical-details }
library-shared-removed-by = { $by } 從共享專案中移除了這張相片
library-shared-removed-note = 它仍在這台電腦上。您對它的操作不會傳送給其他人。
library-shared-removed-hint = 其共享的編輯、星級和說明已被重設
library-shared-bring-back = 還原編輯
library-shared-remove-here = 在這裡也移除…
library-shared-newer-edits = 有人使用更新版本的 Lumenark 編輯了這張相片。請更新 Lumenark 以檢視。在此之前，您的編輯會留在這台電腦上。
library-error-bring-edits-back = 無法還原編輯：{ $technical-details }
library-status-edits-back = 編輯已還原。您可以在歷史記錄中復原
library-shared-limits-view = 您只能檢視共享專案中的這張相片。如要編輯，請建立其他人看不到的虛擬副本，或向專案所有者申請權限。
library-shared-limits-comment = 您可以對共享專案中的這張相片發表評論和評分。如要編輯，請建立其他人看不到的虛擬副本，或向專案所有者申請權限。
library-note-for-others-delete = 共享專案的其他成員會收到通知，他們收到的檔案會移到他們的資源回收筒。
library-note-for-others-keep = 共享專案的其他成員會收到通知，他們的檔案也會保留。
library-error-retry-sync = 重試失敗：{ $technical-details }
library-sign-synced = 已共享，已同步
library-sign-busy = 已共享，正在同步
library-sign-off = 已共享，離線
library-sign-attention = 已共享，需要處理
library-sign-ended = 您已無權存取此專案。它會留在這台電腦上，直到您將其刪除
library-sign-conflict-one = 您和其他人變更了同一個值。點選以決定
library-sign-conflicts = 您和其他人變更了相同的 { $count } 個值。點選以決定
library-sign-refused = Hub 未接受 { $count } 項變更
library-sign-too-new = 有人使用更新版本的 Lumenark 編輯了相片。請更新以檢視
library-sign-hub-off =
    Lumenark Hub 已關閉，或此專案位於另一個 Hub 上{ $waiting-kind ->
        [zero] { "" }
        [one] 。有 1 張相片或資料夾等待傳送
       *[many] 。有 { $waiting } 張相片或資料夾等待傳送
    }
library-sign-problem =
    { $problem }{ $waiting-kind ->
        [zero] { "" }
        [one] 。有 1 張相片或資料夾等待傳送
       *[many] 。有 { $waiting } 張相片或資料夾等待傳送
    }
library-sign-trash-problem =
    有人為所有成員移除了相片，但是：{ $problem-kind ->
        [refresh-failed] 檔案已移動，但無法重新整理圖庫：{ $technical-details }
        [recheck-photo-failed] 處理前無法重新檢查相片：{ $technical-details }
        [changed-before-processing] 目錄或檔案在處理前發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-changed-during-move] 移動檔案時目錄發生了變化。條目已保留，未再移動其他檔案
        [recheck-catalog-failed] 移動檔案時無法重新檢查目錄：{ $technical-details }。條目已保留，未再移動其他檔案
        [move-failed] 無法將 { $problem-path } 移到資源回收筒：{ $technical-details }
        [catalog-changed-retry] 移動檔案時目錄發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-remove-failed] 檔案已移到資源回收筒，但無法移除目錄中的條目：{ $technical-details }
        [same-file-as-companion] 原始檔案和配套檔案是同一個檔案
        [compare-companion-failed] 無法比較原始檔案和配套檔案：{ $technical-details }
        [inspect-sidecars-failed] 無法檢查 { $problem-path } 的附屬檔案：{ $technical-details }
        [sidecar-cataloged-as-photo] 附屬檔案 { $problem-path } 同時也是目錄中的相片 { $problem-other }
        [check-sidecar-cataloged-failed] 無法檢查附屬檔案 { $problem-path } 是否在目錄中：{ $technical-details }
        [check-sidecar-ownership-failed] 無法檢查附屬檔案 { $problem-path } 的歸屬：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附屬檔案 { $problem-path }。請選擇使用它的所有相片
        [file-shared] { $problem-other }（目錄 ID { $problem-catalog-id }）也在使用 { $problem-path }。請先選擇所有虛擬副本和引用，再移到資源回收筒
        [not-regular-file] { $problem-path } 不是普通檔案
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 無法存取 { $problem-path }：{ $technical-details }
        [check-shared-failed] 無法檢查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在刪除計劃中有多個路徑。未移動相關相片的任何檔案
        [same-file-check-failed] 無法檢查 { $problem-path } 和 { $problem-other } 是否為同一個檔案：{ $technical-details }。未移動相關相片的任何檔案
       *[raw] { $technical-details }
    }
library-sign-waiting-files = 已共享。正在等待另一台電腦上 { $count } 張相片的檔案
library-sign-synced-time =
    已共享。所有內容均已同步{ $time-kind ->
        [zero] { "" }
       *[nonzero] ，上次同步於 { $time }
    }
library-sign-syncing =
    已共享。正在同步{ $waiting-kind ->
        [zero] { "" }
        [one] 。有 1 張相片或資料夾等待傳送
       *[many] 。有 { $waiting } 張相片或資料夾等待傳送
    }

# Library awaited-photo previews.
library-awaited-video-short = 不在這台電腦上
library-awaited-video-long = 此影片在另一台電腦上。此專案僅共享相片的預覽
library-awaited-no-file-short = 檔案尚未到達
library-awaited-no-file-long = 檔案在另一台電腦上。那台電腦開啟 Lumenark 後，檔案就會傳來
library-awaited-outdated-short = 正在等待新的預覽
library-awaited-outdated-long = 產生預覽後，有人編輯了這張相片。有原始檔案的電腦開啟 Lumenark 後，新的預覽就會傳來
library-awaited-preview-short = 預覽
library-awaited-preview-original-long = 原始檔案正在傳輸。到達後即可編輯相片
library-awaited-preview-only-long = 此專案僅共享預覽。您可以為相片評分和新增說明，但不能編輯

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name =
    { $rights ->
        [owner] 您的專案
        [edit] 您可以編輯
        [comment-and-rate] 您可以評論和評分
       *[view] 您可以檢視
    }
library-connect-hub = 請先在「設定」的「協作」頁面連接 Hub
library-connect-hub-page = 請先在「設定」的「協作」頁面連接 Hub。
library-shared-projects-title = 共享專案
library-shared-on-this-computer = 在這台電腦上
library-shared-none-can-share = 無。如要共享專案，請在其選單中選擇「共享…」。
library-shared-none-cannot-share = 無。如要參與專案，請輸入邀請碼。
library-waiting-for-hub = 正在等待 Hub…
library-shared-too-large = { $count } 張相片無法傳送，因為 Hub 不接受這種大小的檔案
library-shared-show-photos = 顯示相片
library-shared-decide = 決定…
library-shared-delete-received = 刪除收到的檔案…
library-shared-keep-normal = 保留為普通專案…
library-shared-keep-only-here = 僅保留在這裡
library-shared-keep-only-here-hint = 不傳送 Hub 未接受的變更。其他人看不到這些變更
library-shared-only-in-hub = 僅在 Hub 中
library-shared-none-other = 無。您在另一台電腦上共享或加入的專案會顯示在這裡。
library-shared-add-to-computer = 新增到這台電腦
library-shared-join-with-code = 使用代碼加入
library-shared-code-hint = 邀請碼
library-shared-join = 加入
library-share-question = 要共享「{ $name }」嗎？
library-share-question-text = { $count } 張相片及其編輯、星級、關鍵字、說明、位置和評論會傳送到 { $server }，以後的變更也會傳送。執行此 Hub 的人可以看到這些內容。
library-share-send-originals = 傳送原始檔案
library-share-originals-hint = 其他人可以編輯相片，並立即看到所有編輯。
library-share-previews-hint = 其他人只會收到較小的圖片，可以為其評分和新增說明。
library-share-files-hint = Lumenark 在這台電腦上開啟時才會傳送檔案。
action-share = 共享
library-stop-sharing-question = 要停止共享嗎？
library-stop-sharing-text =
    它會成為這台電腦上的普通專案，包含所有相片和編輯。尚未傳送的變更只保留在這裡。{ $without-kind ->
        [zero] { "" }
       *[nonzero] { "\u000A\u000A" }有 { $without } 張相片的原始檔案不在這台電腦上。它們不會再傳來，之後也沒有預覽。
    }
library-stop-sharing-accept = 停止共享
library-stop-for-everybody = 對所有人停止
library-stop-for-everybody-hint = 其他人保留已有的內容，但不會再收到變更。
library-leave-question = 要離開此專案嗎？
library-leave-text = 您的所有電腦都不會再收到變更。所有者可以再次邀請您。您尚未傳送的變更只保留在這裡。
action-leave = 離開
library-leave-delete-received = 刪除我收到的內容
library-leave-delete-hint = 其他人的檔案會移到資源回收筒，他們的相片和您對其所做的編輯會從圖庫移除。此操作無法在 Lumenark 中復原。您新增的相片會保留。
library-leave-keep-hint = 它會成為這台電腦上的普通專案，包含所有相片和編輯。
library-delete-received-question = 要刪除收到的檔案嗎？
library-delete-received-text = 來自其他人的 { $count } 張相片的檔案會移到資源回收筒。這些相片和您對其所做的編輯會從圖庫移除。此操作無法在 Lumenark 中復原。您新增的相片會保留。
library-keep-normal-question = 要將其保留為普通專案嗎？
library-keep-normal-text = 所有相片和編輯都會保留。它將不再與共享專案關聯。
action-keep = 保留
library-status-project-shared = 已共享「{ $name }」
library-error-share-project = 無法共享專案：{ $technical-details }
library-status-project-not-shared = 此專案在這台電腦上已不再共享
library-error-stop-sharing = 無法停止共享：{ $technical-details }
library-status-project-already-here = 此專案已在這台電腦上
library-status-receiving-project = 正在接收「{ $name }」
library-error-add-project = 無法新增專案：{ $technical-details }
library-error-leave-project = 無法離開專案：{ $technical-details }
library-status-moving-received-files = 正在將收到的檔案移到資源回收筒…
library-error-delete-received-files = 無法刪除收到的檔案：{ $technical-details }
library-error-received-not-deleted =
    { $count } 張相片無法刪除，仍留在圖庫中：{ $problem-kind ->
        [refresh-failed] 檔案已移動，但無法重新整理圖庫：{ $technical-details }
        [recheck-photo-failed] 處理前無法重新檢查相片：{ $technical-details }
        [changed-before-processing] 目錄或檔案在處理前發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-changed-during-move] 移動檔案時目錄發生了變化。條目已保留，未再移動其他檔案
        [recheck-catalog-failed] 移動檔案時無法重新檢查目錄：{ $technical-details }。條目已保留，未再移動其他檔案
        [move-failed] 無法將 { $problem-path } 移到資源回收筒：{ $technical-details }
        [catalog-changed-retry] 移動檔案時目錄發生了變化。條目已保留，請重新移到資源回收筒
        [catalog-remove-failed] 檔案已移到資源回收筒，但無法移除目錄中的條目：{ $technical-details }
        [same-file-as-companion] 原始檔案和配套檔案是同一個檔案
        [compare-companion-failed] 無法比較原始檔案和配套檔案：{ $technical-details }
        [inspect-sidecars-failed] 無法檢查 { $problem-path } 的附屬檔案：{ $technical-details }
        [sidecar-cataloged-as-photo] 附屬檔案 { $problem-path } 同時也是目錄中的相片 { $problem-other }
        [check-sidecar-cataloged-failed] 無法檢查附屬檔案 { $problem-path } 是否在目錄中：{ $technical-details }
        [check-sidecar-ownership-failed] 無法檢查附屬檔案 { $problem-path } 的歸屬：{ $technical-details }
        [sidecar-shared] { $problem-other } 也在使用附屬檔案 { $problem-path }。請選擇使用它的所有相片
        [file-shared] { $problem-other }（目錄 ID { $problem-catalog-id }）也在使用 { $problem-path }。請先選擇所有虛擬副本和引用，再移到資源回收筒
        [not-regular-file] { $problem-path } 不是普通檔案
        [file-missing] { $problem-path } 不存在
        [file-inaccessible] 無法存取 { $problem-path }：{ $technical-details }
        [check-shared-failed] 無法檢查 { $problem-path } 是否被共用：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } 在刪除計劃中有多個路徑。未移動相關相片的任何檔案
        [same-file-check-failed] 無法檢查 { $problem-path } 和 { $problem-other } 是否為同一個檔案：{ $technical-details }。未移動相關相片的任何檔案
       *[raw] { $technical-details }
    }
library-status-removed-others = 已從這台電腦移除其他人的 { $count } 張相片
library-status-changes-stay-here = 這些變更只保留在這台電腦上
library-error-keep-changes = 無法保留變更：{ $technical-details }
library-error-store-project-settings = 無法儲存專案設定：{ $technical-details }
library-member-rights =
    { $rights ->
        [view] 檢視
        [comment-and-rate] 評論和評分
        [edit] 編輯
       *[owner] 所有者
    }
library-member-rights-hint =
    { $rights ->
        [view] 可以看到相片及所有編輯，並獲得檔案。
        [comment-and-rate] 還可以撰寫評論、評分和設定色標。
       *[edit] 可以變更所有內容，也可以新增和移除相片。
    }
library-members-owner-only = 只有專案所有者可以邀請和移除成員。
library-members-delete-files = 為所有人刪除檔案
library-members-delete-files-hint = 如果有人從專案中移除相片，其他人收到的檔案會移到他們的資源回收筒。他們自己新增的檔案，以及帶有尚未傳送的變更的相片，始終會保留。不使用此選項時，收到的檔案永遠不會被刪除。
library-members-header = 成員
action-refresh = 重新整理
library-members-nobody = 沒有其他人有權存取。
library-members-since = 自 { $date } 起
library-members-remove = 移除…
library-members-invite = 邀請他人
library-members-no-permissions = 此版本的 Hub 沒有權限功能，因此您邀請的每個人都可以變更所有內容。請更新 Hub 以選擇他們的權限。
library-members-they-can = 權限
library-members-create-code = 建立代碼
library-members-invitation-text = 供一人使用，權限為「{ $rights }」。{ $minutes } 分鐘內有效。
library-members-invitation-hint = 對方還需要 Hub 的位址。請在「設定」的「協作」頁面輸入兩者；如果對方已在使用此 Hub，只需在「共享專案」中輸入代碼。
library-members-title = 「{ $name }」的成員
library-members-remove-question = 要從專案中移除 { $name } 嗎？
library-members-remove-text = 對方的所有電腦都不會再收到變更。對方已收到的檔案和編輯會保留，任何人都無法收回。
library-conflict-field =
    { $field ->
        [edits] 編輯
        [rating] 星級
        [color] 色標
        [flag] 旗標
        [title] 標題
        [caption] 說明
        [creator] 作者
        [copyright] 版權
        [location] 位置
        [capture-time] 拍攝時間
        [custom] 自訂欄位
        [name] 名稱
       *[value] 值
    }
library-conflict-value-none = 無
library-conflict-value-rating = { $value } 星（共 5 星）
library-conflict-value-rejected = 已排除
library-conflict-value-picked = 已留用
library-conflict-value-removed = 已移除
library-conflicts-title = 您和其他人都變更過
library-conflicts-text = 您和其他人同時變更了這些值。在您決定之前，您的相片保留您的值，其他人保留他們的值。
library-conflicts-keep-mine = 全部保留我的…
library-conflicts-use-theirs = 全部使用對方的…
library-conflicts-field-of = { $name } 的{ $field }
library-conflicts-you = 您
library-conflicts-keep-mine-button = 保留我的
library-conflicts-use-theirs-button = 使用對方的
library-conflicts-use-all-question = 要使用其他人的 { $count } 個值嗎？
library-conflicts-keep-all-question = 要保留您的 { $count } 個值嗎？
library-conflicts-use-all-text = 您的值會被取代。您的編輯會留在相片的歷史記錄中，但您的星級、色標和說明無法還原。
library-conflicts-keep-all-text = 您的值會取代所有電腦上其他人的值。編輯會留在相片的歷史記錄中。
library-conflicts-use-for-all = 用於所有人
library-error-read-conflicts = 無法讀取需要您決定的內容：{ $technical-details }
library-error-store-decision = 無法儲存您的決定：{ $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary =
    { $state ->
        [pending] 匯入未開始
        [running] 正在匯入
        [interrupted] 匯入已中斷
        [failed] 匯入失敗
        [cancelled] 匯入已停止
       *[completed] 匯入已完成
    }：已新增 { $added } 張{ $combined-kind ->
        [zero] { "" }
       *[nonzero] ，{ $combined } 個 JPEG 已與 RAW 組合
    }{ $duplicates-kind ->
        [zero] { "" }
       *[nonzero] ，{ $duplicates } 張已在圖庫中
    }{ $found-again-kind ->
        [zero] { "" }
       *[nonzero] ，重新找到 { $found-again } 張
    }{ $replaced-kind ->
        [zero] { "" }
       *[nonzero] ，已取代 { $replaced } 張
    }{ $with-sidecar-kind ->
        [zero] { "" }
       *[nonzero] ，{ $with-sidecar } 張帶有 XMP 附屬檔案
    }{ $unsupported-kind ->
        [zero] { "" }
       *[nonzero] ，跳過 { $unsupported } 個其他格式的檔案
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 張失敗
    }{ $not-removed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $not-removed } 張未從來源移除
    }{ $developed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $developed } 張帶有其他程式的編輯對應
    }{ $left-kind ->
        [zero] { "" }
       *[nonzero] ，剩餘 { $left } 張
    }
import-report-title = 匯入報告
import-report-not-imported = 未匯入
import-report-not-removed = 已匯入，但仍在相機或記憶卡上
import-report-failed-sidecars = 已匯入，但沒有 XMP 附屬檔案
import-report-comment-issues = 已匯入，但沒有評論（標準中繼資料已保留）
import-report-foreign-edits-title = 發現其他應用程式的編輯
import-report-foreign-edits-description = 儘可能匯入支援的全域欄位。其他程式的 XMP 留在檔案中。
import-report-foreign-edit-count = { $name }：{ $count } 張相片
import-report-develop-title = 與其他程式編輯的相容性
import-report-develop-summary =
    { $image } — { $source }（對應 v{ $mapping-version }，處理版本 { $process-kind ->
        [version] { $process }
        [assumed-2012] 2012（假定）
       *[unknown] 未知
    }）
import-report-develop-counts =
    已對應 { $mapped } 項，已變更 { $changed } 項；{ $applied ->
        [applied] 已套用
       *[not-applied] 未套用
    }
status-importing-photos = 正在匯入相片…
status-import-stopping = 正在停止…
import-action-stop = 停止匯入
import-stop-question = 要停止此匯入嗎？
import-stop-text = 已完成 { $total } 個檔案中的 { $done } 個。已匯入的相片會留在圖庫中，其餘相片可以稍後繼續匯入。在您決定之前，匯入會繼續進行。
import-stop-decline = 繼續匯入
import-progress = { $done } / { $total }
import-job-problem =
    { $state ->
        [pending] 匯入未開始
        [running] 正在匯入
        [interrupted] 匯入已中斷
        [failed] 匯入失敗
        [cancelled] 匯入已停止
       *[completed] 匯入已完成
    }：{ $technical-details }
error-import-not-finished = 匯入未完成：{ $technical-details }
error-import-history-read = 無法讀取最近的匯入：{ $technical-details }
error-import-history = 無法更新匯入記錄：{ $technical-details }
import-interrupted = 有一次匯入被中斷
import-left-to-import = 還有 { $count } 張相片要匯入
import-action-show = 顯示
import-action-continue = 繼續
import-action-continue-import = 繼續匯入
import-continue-hint = 使用相同的選項匯入其餘相片
import-interrupted-count = 有 { $count } 次匯入被中斷
import-history-title = 匯入記錄
import-history-preserved = 從此清單中移除匯入時，相片會留在圖庫中。
import-history-empty = 尚無匯入
import-history-running = 正在匯入。狀態列會顯示進度
import-history-unreadable = 無法讀取以下內容
import-action-retry-failed = 重試失敗的檔案
import-retry-hint = 重新匯入失敗的檔案，例如在您騰出磁碟空間之後
import-action-show-report = 顯示報告
import-report-hint = 列出有問題的檔案
import-action-remove = 移除
import-remove-hint = 不再記錄此匯入。相片會留在圖庫中
import-wait-finished = 請等待目前的匯入完成
import-none = 無
import-button =
    匯入 { $files-kind ->
        [photos] { $photos } 張相片
        [videos] { $videos } 個影片
       *[both] { $photos } 張相片和 { $videos } 個影片
    }{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] ，跳過 { $skipped } 個
    }
import-folder-in-library = 圖庫中的資料夾
import-create-folder-inside = 在其中建立新資料夾
import-create-folder = 建立新資料夾
import-folder-name-hint = 資料夾名稱
import-missing-select-photos = 請先選擇要匯入的相片
import-missing-destination = 請先選擇存放相片的資料夾
import-missing-folder-name = 請先輸入新資料夾的名稱
import-from = 從
import-folder-with-photos = 包含相片的資料夾
import-memory-card = 記憶卡：{ $name }
import-camera = 相機：{ $name }
import-looking-for-devices = 正在尋找相機和記憶卡…
import-no-devices = 未連接相機或記憶卡。
import-search-again = 重新搜尋
import-include-subfolders = 包括子資料夾
import-create-source-folders = 建立來源中的資料夾
import-only-new-photos = 僅新相片
import-only-show-new-photos = 僅顯示新相片
import-all-formats = 所有格式
import-select-all = 全選
import-select-none = 取消全選
import-photo-size-hint = 相片的大小
import-compare-library = 將 { $count } 張相片與圖庫比較…
import-compare-library-hint = 圖庫中可能已有這些相片。請選擇跳過、取代圖庫中的相片，或兩者都保留
import-filter-shown = 顯示 { $shown } 張，共 { $all } 張，已選擇 { $selected } 張
import-comparing-library = 正在與圖庫比較：{ $checked } / { $all }
import-looking-similar = 正在尋找相似相片：剩餘 { $count } 張
import-library-not-compared = 圖庫中尚有 { $count } 張相片未比較
import-unsupported-count = 其他格式：{ $count }
import-exports-left-out = 包含匯出檔案的資料夾，未顯示：{ $count }
import-exports-left-out-hint = 專案的匯出檔案不是要匯入的相片。如要匯入，請直接選擇該資料夾。
import-unreadable-folders = 無法讀取的資料夾：{ $count }
import-not-read = 未讀取
import-looking-for-photos = 正在尋找相片…
import-choose-source = 請選擇相機或包含相片的資料夾。
import-no-photos = 這裡沒有相片。
import-no-filter-match = 沒有符合篩選條件的相片。
import-compare-with-library = 與圖庫比較
import-compare-with-similar-new = 與相似的新相片比較
import-compare-with-similar-new-ellipsis = 與相似的新相片比較…
import-compare-with-library-ellipsis = 與圖庫比較…
import-choose = 選擇…
import-combine-raw-jpeg = 組合 RAW 和 JPEG
import-combine-raw-jpeg-hint = 同一資料夾中名稱相同的 RAW 和 JPEG 或 HEIC 檔案會組合為一張相片。Lumenark 編輯 RAW 檔案，並一起保留另一個檔案
import-include-videos = 包括影片
import-include-videos-hint = 影片可以像相片一樣擁有星級、關鍵字和資料夾。它們在系統的預設播放器中開啟
import-look-for-similar = 尋找相似相片
import-look-for-similar-hint = 比較新相片與圖庫中相片的外觀，例如用於尋找較小的副本。每張相片都會完整讀取，因此需要更長時間。除非您另行決定，否則相似相片會被匯入
import-similar-library-hint = 只有事先比較過圖庫，才能找到相似相片。請使用圖庫中的「尋找相似相片…」
import-similar-disabled-camera = 不適用於相機，因為相機的預覽過小
import-leave-files = 保留在原處
import-camera-copy-disabled-hint = 相機或記憶卡上的相片必須複製，因為它們不會始終連接
import-copy-to-folder = 複製到資料夾
import-source-stays = 來源保持不變
import-move-to-folder = 移動到資料夾
import-move-hint = 檢查副本後，會從來源刪除每張相片
import-destination-folder = 存放相片的資料夾
import-by-date = 使用年、月、日子資料夾
import-back-to-library-hint = 返回圖庫（Esc）
import-folder-missing = 此資料夾不存在：{ $path }
import-project-folder = 放入專案在磁碟上的資料夾
import-project-folder-hint = 由於這些相片用於此專案，因此建議此選項。已在專案資料夾中的檔案會留在原處。如選擇其他選項，僅本次有效。
import-new-photos = 新相片
import-preset = 預設集
import-edits = 編輯
import-keywords = 關鍵字
import-keywords-example-hint = 客戶甲, 地點/義大利
import-keywords-separator-hint = 用逗號分隔。使用 / 可將關鍵字放入另一個關鍵字之下
import-metadata = 中繼資料
import-template-deleted = 已刪除的範本
import-custom-template-hint = 填寫相片中尚無內容的自訂欄位
import-same-as-previous = 與上一張相片相同
import-previous-edits-hint = 上一張相片的調整，不包括圖層、修復和裁切
import-no-develop-presets = 請在「編修」中儲存預設集，以便在此處選擇
import-only-watched-folder = 僅用於監看的資料夾
import-delete = 刪除
import-delete-preset-hint = 圖庫不會改變
import-save-ellipsis = 儲存…
import-save-preset-hint = 儲存下方的選項以便再次使用
import-preset-name-hint = 預設集名稱
import-action-save = 儲存
import-action-replace = 取代
import-save-presets-error = 無法儲存預設集：{ $technical-details }
import-edits-as-imported = 按匯入時的狀態
import-edits-from-library = 使用圖庫中相片的編輯
import-choice-name =
    { $choice ->
        [skip] 跳過
        [replace] 取代
        [keep-both] 兩者都保留
       *[undecided] 未決定
    }
import-choice-description =
    { $choice ->
        [skip] 僅保留圖庫中的相片
        [replace] 使用新檔案，保留圖庫中的編輯和星級
       *[keep-both] 將新檔案作為另一張相片匯入
    }
import-badge =
    { $kind ->
        [replaces] 將取代
        [keep-both] 兩者都保留
        [keep] 保留
        [in-library] 已在圖庫中
        [same-shot] 圖庫中有同一次拍攝
        [similar-in-library] 圖庫中有相似相片
        [similar-new] 相似的新相片
        [sharpest] 更清晰
        [stays] 保留
       *[similar] 相似
    }
import-review-title =
    { $side ->
        [new-file] 新檔案
        [in-library] 圖庫中
        [stays] 保留
       *[similar] 相似
    }
import-facts-label =
    { $field ->
        [name] 名稱
        [pixels] 像素
        [file-size] 檔案大小
        [taken] 拍攝時間
        [folder] 資料夾
       *[edits] 編輯
    }
import-edits-text =
    { $state ->
        [edited] 已編輯
       *[not-edited] 未編輯
    }{ $rating-kind ->
        [zero] { "" }
       *[nonzero] ，{ $rating }
    }{ $variant-kind ->
        [zero] { "" }
       *[nonzero] ，虛擬副本 { $variant }
    }
import-loading = 正在載入…
import-only-small-preview = 匯入之前只有小預覽
import-all-photos = 所有相片
import-back-to-all-photos-hint = 返回所有相片（Esc）
import-previous-photo-hint = 上一張相片（向左鍵）
import-next-photo-hint = 下一張相片（向右鍵）
import-review-similar-look = 看起來相似。可能是副本，也可能是同一主體的另一張相片
import-review-same-shot = 名稱和時間相同，但檔案不同
import-review-camera-same = 名稱、大小和時間相同
import-review-identical = 檔案完全相同
import-copy-number = 副本 { $number }
import-choice-shortcut-hint =
    { $choice ->
        [skip] 快速鍵 { $number }
        [replace] 之前的檔案不會被刪除。虛擬副本也會使用新檔案。快速鍵 { $number }
       *[keep-both] 圖庫中的相片不會改變。快速鍵 { $number }
    }
import-choice-disabled-hint = 圖庫將此檔案作為某張 RAW 相片的 JPEG，或者兩者中只有一個是 RAW 檔案。相同的編輯並不適用
import-use-choice-for-all =
    對所有 { $count } 張{ $kind ->
        [identical] 完全相同
       *[matching] 相符
    }的相片使用「{ $choice ->
        [skip] 跳過
        [replace] 取代
       *[keep-both] 兩者都保留
    }」
import-duplicate-counts =
    { $skip-kind ->
        [zero] { "" }
       *[nonzero] 跳過：{ $skip }
    }{ $replace-kind ->
        [zero] { "" }
       *[nonzero]
            { $skip-kind ->
                [zero] { "" }
               *[nonzero] { " · " }
            }取代：{ $replace }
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
            }兩者都保留：{ $keep-both }
    }
import-watch-folder-with-new-photos = 新相片所在的資料夾
import-watch-combine-hint = 同一次拍攝的 RAW 和 JPEG 檔案會組合為一張相片
import-watch-show-each-large = 放大顯示每張新相片
import-watch-description = 此資料夾中的新相片會立即匯入。請選擇相機軟體儲存相片的資料夾。
import-watch-folder-to-watch = 要監看的資料夾
import-watch-import-existing = 匯入資料夾中已有的相片
import-watch-missing-folder = 請先選擇要監看的資料夾
import-watch-title = 監看資料夾
import-watch-start = 開始監看
import-watching = 正在監看 { $folder }
import-watching-without-exports = 正在監看 { $folder }，不包括專案的匯出檔案
import-watch-session-ended = 拍攝已結束：已新增 { $count } 張相片
import-watch-stopped = 已停止監看資料夾：已新增 { $count } 張相片
import-watch-internal-error = 已停止監看資料夾：發生內部錯誤
import-watch-new-photos = 新相片：{ $count } 張
import-watch-stop = 停止監看
import-watch-show-new-photos = 顯示新相片
import-watch-show-new-photos-hint = 圖庫開啟時，放大顯示每張新相片
import-watch-not-imported = { $count } 張未匯入
import-watch-retry-hint = 會自動重試
import-watch-unavailable = 監看的資料夾無法使用
import-watch-session-count = { $name }：{ $count } 張新相片
import-watch-folder-count = 正在監看 { $name }：{ $count } 張新相片

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = 存放所有拍攝的資料夾
import-tether-subfolders =
    { $subfolders ->
        [none] 不使用子資料夾
        [by-hour] 每小時一個子資料夾
       *[by-shot-number] 每 100 次拍攝一個子資料夾
    }
import-tether-missing-library = 請先安裝 libgphoto2
import-tether-missing-session-name = 請先輸入拍攝名稱
import-tether-missing-folder = 請先選擇相片的儲存位置
import-tether-install-macos = 使用 Homebrew 安裝：brew install libgphoto2
import-tether-install-linux = 安裝套件 libgphoto2（Fedora）或 libgphoto2-6（Debian 和 Ubuntu）
import-tether-library-missing = 控制相機需要自由軟體程式庫 libgphoto2，但未找到該程式庫。
import-tether-error-library-missing = 未安裝 libgphoto2：{ $technical-details }
import-tether-error-in-use = 其他程式正在使用相機。請關閉顯示其相片的程式
import-tether-error-disconnected = 與相機的連線已中斷
import-tether-error-busy = 相機正忙
import-tether-error-not-supported = 相機不支援此功能
import-tether-check-again = 重新檢查
import-tether-watch-works = 「監看資料夾…」不需要該程式庫即可使用。
import-tether-description = 每次拍攝的相片都會儲存在單獨的資料夾中並匯入。
import-tether-session-label = 拍攝
import-tether-session-name-hint = 拍攝名稱
import-tether-save-folder-in = 將其資料夾儲存在
import-tether-session-exists = 此拍攝已存在，將繼續進行。
import-tether-session-title = 連線拍攝
import-tether-start-session = 開始拍攝
import-tether-next-photos-title = 接下來的相片
import-tether-next-photos-description = 此次拍攝中接下來的相片在匯入時套用的內容。
import-tether-use-for-next = 用於接下來的相片
import-tether-setting-name =
    { $kind ->
        [shutter-speed] 快門速度
        [aperture] 光圈
        [iso] ISO
        [exposure-compensation] 曝光補償
        [white-balance] 白平衡
        [focus-mode] 對焦模式
       *[storage] 相片儲存位置
    }
import-tether-setting-short-name =
    { $kind ->
        [iso] ISO
        [exposure-compensation] ±
        [white-balance] 白平衡
        [focus-mode] 對焦
       *[storage] 儲存到
    }
import-tether-setting-fixed-hint = { $name }，由相機選擇
import-tether-storage-choice =
    { $storage ->
        [internal-ram] 僅這台電腦
       *[memory-card] 同時儲存到記憶卡
    }
import-tether-capturing = 正在拍攝…
import-tether-capture = 拍攝
import-tether-take-photo = 拍攝一張相片
import-tether-firmware = 韌體 { $version }
import-tether-firmware-unknown = 韌體未知
import-tether-live-view = 即時檢視
import-tether-connecting = 正在連接…
import-tether-disconnect = 中斷連線
import-tether-session-ellipsis = 連線拍攝…
import-tether-button-hint = 控制透過 USB 連接的相機，並立即匯入其相片
import-tether-session-started = 已開始「{ $name }」
import-tether-camera-lost = { $model }：{ $technical-details }
import-tether-saving = 正在儲存最後的相片…
import-tether-connect-hint = 請使用 USB 線連接相機，並將其開啟。
import-tether-connect-camera = 連接 { $model }
import-tether-next-photos-hint = 選擇接下來的相片套用的編輯和關鍵字
import-tether-next-photos-ellipsis = 接下來的相片…
import-tether-end-session = 結束拍攝
import-tether-live-view-of = { $model } 的即時檢視
import-tether-close-live-view = 關閉即時檢視

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = 堆疊相似相片
import-stacks-toggle-hint = 將看起來相似的新相片顯示為一張。除非您另行決定，否則會全部匯入
import-groups-decided = { $groups } 組，已決定 { $decided } 組
import-groups-review = 檢視各組…
import-groups-review-hint = 並排比較相似的新相片，並選擇要匯入的相片

# Short labels on a small photo.
import-stack-identical = 相同檔案
import-stack-burst = 連拍 · { $seconds } 秒
import-stack-same-time = 時間相同
import-stack-similar = 相似

# The same for the title of an open stack.
import-stack-title-identical = { $count } 個完全相同的檔案
import-stack-title-burst = 連拍 · { $seconds } 秒內 { $count } 張相片
import-stack-title-same-time = { $count } 張時間相同的相似相片
import-stack-title-similar = { $count } 張相似相片

# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }
import-stack-library = 圖庫中有 { $count } 張相似
import-stack-open-hint = 點選以顯示全部
import-stack-close-hint = 點選以重新隱藏
import-stack-compare = 比較…
import-stack-compare-hint = 並排比較這些相片（空白鍵）
import-stack-keep-all = 全部保留
import-stack-keep-all-hint = 全部匯入，包括完全相同的檔案，並且不再一同列為相似相片
import-stack-collapse = 收合
import-stack-collapse-hint = 重新顯示為一個堆疊（Esc）

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = 目前最佳
import-group-number = 第 { $number } 組，共 { $total } 組
import-group-counts = { $kept } 張保留 · { $skipped } 張跳過 · { $undecided } 張未決定
import-group-previous-hint = 上一組（向上鍵）
import-group-next-hint = 下一組（向下鍵）
import-group-skip = 跳過
import-group-skip-text = 不匯入右側的相片
import-group-skip-hint = 檔案留在原處
import-group-keep = 保留
import-group-keep-text = 兩張都匯入，並且不再一同列為相似相片
import-group-keep-hint = 未決定的相片也會匯入，但圖庫會再次找到它們
import-group-better = 更好
import-group-better-text = 將其他相片與右側的相片比較
import-group-better-hint = 它會成為目前最佳的相片。稍後再決定之前那張
import-group-undecided = 未決定
import-group-skip-rest = 跳過其餘相片
import-group-skip-rest-hint = 只匯入此組中最佳的相片以及您保留的相片
import-group-keep-rest = 保留其餘相片
import-group-keep-rest-hint = 保留此組中您尚未決定的所有相片
import-group-undo = 復原
import-group-undo-hint = 撤回上一個決定（Ctrl+Z，在 Mac 上為 Cmd+Z）

# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action }（{ $key }）

# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · 更清晰
import-sharpest-hint = 明顯比此組的其他相片清晰。請自行檢查人臉，因為清晰的背景也會計算在內
import-group-identical-hint = 除非您保留更多，否則只會匯入其中一個檔案
import-groups-all-decided = 您已決定所有組

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = 外觀
develop-tab-light = 光線
develop-tab-color = 顏色
develop-tab-detail = 細節
develop-tab-mask = 遮罩
develop-tab-lens = 鏡頭
develop-tab-crop = 裁切
develop-tab-history = 歷史記錄
develop-tab-looks-help = 相機描述檔、外觀和預設集
develop-tab-light-help = 曝光、對比和曲線
develop-tab-color-help = 白平衡、飽和度、黑白、單個顏色和色彩分級
develop-tab-detail-help = 銳利化、減少雜訊、平滑皮膚、暗角和顆粒
develop-tab-mask-help = 所選圖層的不透明度、混合模式和區域
develop-tab-lens-help = 校正變形、彩色邊緣和暗角
develop-tab-crop-help = 裁切、拉直、校正透視、旋轉或翻轉相片
develop-tab-history-photo-help = 快照、編輯步驟和相片資訊

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = 資訊
develop-info-file = 檔案
develop-info-format = 格式
develop-info-size = 大小
develop-info-cropped = 裁切後
develop-info-hdr = HDR

# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = 亮部最高比白色高 { $stops } 級
develop-info-taken = 拍攝時間
develop-info-camera = 相機
develop-info-lens = 鏡頭
develop-info-focal-length = 焦距
develop-info-aperture = 光圈
develop-info-iso = ISO
develop-info-shutter = 快門
develop-info-location = 位置
develop-info-focus-area = 對焦區域
develop-info-focus-distance = 對焦距離

# Develop history panel chrome.
develop-history-snapshot-name-hint = 快照名稱
develop-history-new-snapshot = 新增快照
develop-history-rename-snapshot = 重新命名快照
develop-history-snapshots-section = 快照
develop-history-steps-section = 步驟

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = 未編輯
develop-history-first-edits = 首次編輯
develop-history-back = 返回到較早的步驟
develop-history-one-part = { $part }
develop-history-two-parts = { $first }，{ $second }
develop-history-count = { $count } 項變更
develop-history-author = { $author }：{ $step }
develop-history-part-camera-profile = 相機描述檔
develop-history-part-ai-noise-removal = AI 減少雜訊
develop-history-part-repair = 修復
develop-history-part-lens-correction = 鏡頭校正
develop-history-part-crop = 裁切

# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name =
    { $kind ->
        [noise-reduction] 減少雜訊
        [skin] 皮膚
        [white-balance] 白平衡
        [light] 光線
        [curves] 曲線
        [mixer] 混色器
        [black-white] 黑白
        [color] 顏色
        [grading] 色彩分級
        [sharpening] 銳利化
        [vignette] 暗角
       *[grain] 顆粒
    }

# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name =
    { $slider ->
        [exposure] 曝光度
        [brightness] 亮度
        [contrast] 對比
        [highlights] 亮部
        [shadows] 陰影
        [whites] 白色色階
       *[blacks] 黑色色階
    }

# { $name } is the raw look name.
develop-history-part-look = 外觀「{ $name }」
develop-history-part-no-look = 無外觀

# { $name } is the raw layer name.
develop-history-part-layer-added-one = 新增「{ $name }」
develop-history-part-layer-added-count = 新增 { $count } 個圖層
develop-history-part-layer-removed-one = 刪除「{ $name }」
develop-history-part-layer-removed-count = 刪除 { $count } 個圖層
develop-history-part-layers-changed = 圖層
develop-history-part-layer-one = 圖層「{ $name }」
develop-history-part-layer-order = 圖層順序

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = 圖層
develop-variant-original = 原始
develop-variant-copy = 副本 { $number }
develop-variant-new-copy = 新增虛擬副本
develop-variant-new-copy-hint = 以另一種方式編輯同一張相片。不會複製檔案
develop-status-variant-created = 已建立虛擬副本 { $number }
develop-error-variant-create = 無法建立虛擬副本：{ $technical-details }

# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown =
    { $kind ->
        [original] 目前顯示：原始
       *[copy] 目前顯示：副本 { $number }
    }
develop-error-variant-open = 無法開啟副本：{ $technical-details }
develop-error-histogram = 無法計算直方圖：{ $technical-details }
develop-no-photo-open = 未開啟相片
develop-background-title = 背景
develop-background-hint = 變更整張相片。如要變更其中一部分，請新增圖層。
develop-dust-repair-count = { $count } 處修復
develop-error-preview-update = 無法更新預覽：{ $technical-details }
develop-error-preview-before-update = 無法更新修改前的預覽：{ $technical-details }
develop-error-mask-edit = 無法編輯遮罩：{ $technical-details }
develop-status-no-mixer-color = 沒有可變更的顏色。請點選不太灰的地方
develop-error-mixer-color-pick = 無法選取混色器顏色：{ $technical-details }

# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen =
    { $color ->
        [red] 已在混色器中選擇紅色
        [orange] 已在混色器中選擇橙色
        [yellow] 已在混色器中選擇黃色
        [green] 已在混色器中選擇綠色
        [aqua] 已在混色器中選擇淺綠色
        [blue] 已在混色器中選擇藍色
        [purple] 已在混色器中選擇紫色
       *[magenta] 已在混色器中選擇洋紅
    }

# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = 這張相片在編輯它的電腦上看起來不同。這台電腦上沒有：{ $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = 選取灰色
develop-wb-pick-gray-hint = 點選相片中應為灰色的地方
develop-wb-kelvin = 克耳文
develop-wb-presets = 預設集：

# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name =
    { $preset ->
        [daylight] 日光
        [cloudy] 陰天
        [shade] 陰影
        [tungsten] 鎢絲燈
        [fluorescent] 螢光燈
        [flash] 閃光燈
       *[other] { $name }
    }
develop-wb-temperature = 色溫
develop-wb-tint = 色調

# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name =
    { $channel ->
        [rgb] RGB
        [red] 紅
        [green] 綠
       *[blue] 藍
    }

# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = 移除控制點
develop-curve-remove-point-hint = 點選曲線以新增或選擇控制點
develop-mixer-not-used-bw = 黑白模式下不使用
develop-sharpening-amount = 數量
develop-sharpening-radius = 半徑
develop-sharpening-threshold = 臨界值
develop-sharpening-hint = 半徑：細節的大小。臨界值：排除雜點和平滑區域。
develop-noise-luminance = 明亮度
develop-noise-keep-detail = 保留細節
develop-noise-color = 顏色
develop-skin-smoothness = 平滑度
develop-skin-even-color = 均勻膚色
develop-skin-keep-pores = 保留毛孔
develop-skin-size = 大小
develop-skin-hint = 適用於選擇了皮膚的圖層。均勻膚色：減弱發紅的區域。大小：相片中最大的不均勻處的大小，約為一顆痘痘的寬度。
develop-vignette-amount = 數量
develop-vignette-midpoint = 中點
develop-vignette-roundness = 圓度
develop-vignette-feather = 羽化
develop-vignette-hint = 中點：與中心的距離。圓度：左側為矩形，右側為圓形。羽化：邊緣的柔和程度。
develop-grain-amount = 數量
develop-grain-size = 大小
develop-grain-roughness = 粗糙度
develop-grain-hint = 請縮放到 100% 進行判斷。小圖片上不太明顯。
develop-color-vibrance = 自然飽和度
develop-color-saturation = 飽和度
develop-slider-reset-hint = 按兩下即可重設

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name =
    { $color ->
        [red] 紅色
        [orange] 橙色
        [yellow] 黃色
        [green] 綠色
        [aqua] 淺綠色
        [blue] 藍色
        [purple] 紫色
       *[magenta] 洋紅
    }
develop-pick-from-photo = 從相片中選取
develop-mixer-pick-hint = 點選相片中的顏色，即可在此處選擇
develop-mixer-hue = 色相

# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint =
    向左：更偏{ $before ->
        [red] 紅色
        [orange] 橙色
        [yellow] 黃色
        [green] 綠色
        [aqua] 淺綠色
        [blue] 藍色
        [purple] 紫色
       *[magenta] 洋紅
    }。向右：更偏{ $after ->
        [red] 紅色
        [orange] 橙色
        [yellow] 黃色
        [green] 綠色
        [aqua] 淺綠色
        [blue] 藍色
        [purple] 紫色
       *[magenta] 洋紅
    }。
develop-mixer-saturation = 飽和度
develop-mixer-luminance = 明亮度

# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name =
    { $tone ->
        [shadows] 陰影
        [midtones] 中間調
       *[highlights] 亮部
    }
develop-grading-wheel-hint = 在色輪中拖曳以新增顏色。按兩下可將其移除
develop-grading-hue = 色相
develop-grading-saturation = 飽和度
develop-grading-luminance = 明亮度
develop-grading-blending = 混合
develop-grading-balance = 平衡
develop-grading-hint = 混合：色調範圍重疊的程度。平衡：向左將更多色調計為陰影，向右計為亮部。
develop-bw-remove-color = 去除顏色
develop-bw-remove-color-hint = 色彩分級仍然有效，例如用於棕褐色調
develop-bw-filter = 濾鏡

# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name =
    { $filter ->
        [none] 無
        [yellow] 黃色
        [orange] 橙色
        [red] 紅色
        [green] 綠色
        [blue] 藍色
       *[other] { $name }
    }
develop-bw-filter-custom = 自訂
develop-bw-filter-hint = 如同在鏡頭前加裝彩色濾鏡

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = 點選相片中的顏色，即可將範圍移動到該顏色
develop-hue-wheel-hint = 將範圍拖曳到其他顏色，拖曳兩側可加寬範圍，拖曳弧線可選擇顏色的飽和程度。{ "\u000A" }中間為灰色。點選範圍外即可將其移動到該處
develop-hue-hue = 色相
develop-hue-width = 寬度
develop-hue-least-saturated = 最低飽和度
develop-hue-most-saturated = 最高飽和度
develop-hue-smoothness = 平滑度
develop-error-hue-pick = 無法選取顏色：{ $technical-details }
develop-status-hue-gray = 這裡是灰色。請點選有顏色的地方

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = 無法選取白平衡：{ $technical-details }
develop-status-grey-too-dark = 該處太暗，看不出顏色。請點選較亮的灰色
develop-status-grey-too-bright = 該處太亮，顏色已遺失。請點選較暗的灰色
develop-status-grey-out-of-range = 此顏色太強，無法變為灰色。白平衡已達到極限
develop-status-grey-set = 已設定白平衡
develop-grey-hint-too-dark = 太暗
develop-grey-hint-too-bright = 太亮
develop-grey-hint-gray = 已經是灰色
develop-grey-hint-colorful = 顏色太鮮豔
develop-grey-hint-click = 點選以變為灰色

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = 點選可在顏色和亮度之間切換

# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = 點選可在顏色和亮度之間切換{ "\u000A" }亮線右側：比白色更亮的亮部，最高 { $stops } 級

# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping =
    { $kind ->
        [shadows] 陰影
       *[highlights] 亮部
    } { $percent }
develop-histogram-clipping-shadows-hint = 陰影：相片中至少有一個顏色通道遺失細節的部分
develop-histogram-clipping-highlights-hint = 亮部：相片中至少有一個顏色通道遺失細節的部分
develop-histogram-clipping-highlights-hdr-hint = 亮部：相片中亮度超出此螢幕顯示能力的部分

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI 減少雜訊
develop-denoise-toggle-hint = 適用於弱光下拍攝的相片。由這台電腦上的神經網路去除雜點並保留細節。相片不會傳送到任何地方
develop-denoise-amount = 數量

# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = 正在減少雜訊… { $percent }%
develop-error-denoise = 無法減少雜訊：{ $technical-details }
develop-status-denoise-fallback = 已在不使用顯示卡的情況下完成降噪，速度較慢（{ $technical-details }）

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = 減淡和加深

# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change =
    { $change ->
        [dodge] 減淡
       *[burn] 加深
    }
develop-dodge-burn-dodge-hint = 使相片的局部變亮
develop-dodge-burn-burn-hint = 使相片的局部變暗
develop-dodge-burn-change-label = 變更

# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones =
    { $tones ->
        [all] 所有色調
        [shadows] 陰影
        [midtones] 中間調
       *[highlights] 亮部
    }
develop-dodge-burn-tones-hint = 根據未編輯相片中的亮度，決定哪些部分受影響
develop-dodge-burn-hint = 在同一處再次塗抹可加強效果。按住 Alt 可減弱效果。

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = 使用色卡新增描述檔…
develop-chart-new-profile-hint = 使用 24 色塊色卡（例如 Calibrite ColorChecker Passport Photo 2）的相片，為您的相機建立描述檔
develop-chart-not-found = 未找到色卡。請將四角移動到色塊處
develop-error-chart-search = 無法尋找色卡：{ $technical-details }
develop-chart-title = 使用色卡建立描述檔
develop-chart-searching = 正在尋找色卡…

# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = 這張相片的平均色差：不使用描述檔為 { $before }，使用描述檔為 { $after }
develop-chart-difference-hint = 在校正白平衡後，對 24 個色塊進行測量（CIEDE2000）。約為 1 時幾乎看不出差別

# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ 相機的白平衡與此光線不符。如果在相機中設定後重新拍攝，色差可降至 { $best }

# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem =
    { $kind ->
        [not-found] ⚠ 色卡不在此位置。請將四角移動到 24 個色塊的四角
        [too-bright] ⚠ 白色色塊過亮，無法測量。請減少曝光後拍攝
        [too-dark] ⚠ 色卡太暗。請增加曝光後拍攝
        [unusable] ⚠ 沒有適合這些顏色的描述檔。請在均勻且無反光的光線下拍攝
       *[other] ⚠ { $technical-details }
    }
develop-chart-move-corners = 請將四角移動到 24 個色塊的四角
develop-chart-name = 名稱
develop-chart-set-wb = 設定白平衡
develop-chart-set-wb-hint = 使這張相片中的灰色色塊呈現為灰色
develop-chart-set-exposure = 設定曝光
develop-chart-set-exposure-hint = 使灰色色塊具有其實際反射的亮度，中灰為 18%
develop-chart-make-profile = 建立描述檔
develop-chart-find-again = 重新尋找

# { $name } is the raw made-profile name.
develop-chart-profile-made = 已建立描述檔「{ $name }」。您可以將其複製到此光線下的其他相片

# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile =
    { $kind ->
        [not-found] 無法建立描述檔：色卡不在此位置。請將四角移動到 24 個色塊的四角
        [too-bright] 無法建立描述檔：白色色塊過亮，無法測量。請減少曝光後拍攝
        [too-dark] 無法建立描述檔：色卡太暗。請增加曝光後拍攝
        [unusable] 無法建立描述檔：沒有適合這些顏色的描述檔。請在均勻且無反光的光線下拍攝
       *[other] 無法建立描述檔：{ $technical-details }
    }

# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = 無法建立描述檔：{ $technical-details }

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
        [standard] 標準
        [neutral] 中性
        [flat] 平淡
        [linear] 線性
        [embedded] 來自相片
       *[file] { $name }
    }
develop-profile-hint =
    { $profile ->
        [standard] 適合此相機的顏色和對比
        [neutral] 對比較低，暗部和亮部細節更多
        [flat] 對比很低，可作為您自行編輯的起點
        [linear] 測量到的原始光線，看起來較暗
        [embedded] 相機或其他應用程式儲存的描述檔
       *[file] 匯入的描述檔
    }

# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint =
    { $camera-kind ->
        [known] 為 { $camera } 匯入的描述檔
       *[any] 適用於任何相機的匯入描述檔
    }

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = 複製編輯
develop-copy-edits-hint = 複製這張相片的調整、外觀和相機描述檔。不包括圖層、裁切、鏡頭校正和修復
develop-paste-edits = 貼上編輯
develop-paste-edits-hint = 將複製的調整用於這張相片
develop-paste-edits-disabled-hint = 請先複製另一張相片的編輯
develop-paste-edits-hint-selection = 將複製的編輯用於所有選定的相片
develop-paste-edits-disabled-hint-selection = 請先複製一張相片的編輯
develop-paste-repairs = 貼上修復
develop-use-preset-menu = 使用預設集
develop-reset-edits = 重設編輯…
develop-camera-profile-menu = 相機描述檔
develop-camera-profile-disabled-hint = 只有 RAW 相片才有相機描述檔

# { $count } is the numeric number of copied settings.
develop-status-copied-settings = 已複製 { $count } 項設定
develop-status-nothing-to-copy = 這張相片沒有可複製的調整
develop-error-copy-edits = 無法複製調整：{ $technical-details }
develop-status-nothing-to-paste = 沒有可貼上的內容。請先複製一張相片的編輯
develop-error-change-edits = 無法變更編輯：{ $technical-details }

# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = 正在檢查 { $count } 張相片的相機描述檔…
develop-error-check-profile = 無法檢查相機描述檔：{ $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted =
    已將 { $settings } 項設定貼上到 { $changed } 張相片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 張相片無法使用該相機描述檔
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 張相片失敗
    }
develop-status-profile-used =
    已將相機描述檔「{ $name }」用於 { $changed } 張相片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 張相片無法使用該相機描述檔
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 張相片失敗
    }
develop-status-preset-used =
    已將「{ $name }」用於 { $changed } 張相片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 張相片無法使用該相機描述檔
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 張相片失敗
    }
develop-status-reset =
    已重設 { $changed } 張相片{ $unfit-kind ->
        [zero] { "" }
       *[nonzero] 。{ $unfit } 張相片無法使用該相機描述檔
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 張相片失敗
    }

# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed =
    { $unfit-kind ->
        [zero] 沒有任何變更。相片已經是這樣的效果
       *[nonzero] 沒有任何變更。{ $unfit } 張相片無法使用該相機描述檔
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 張相片失敗
    }

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = 要重設 { $count } 張相片的編輯嗎？
develop-reset-text = 調整、圖層、裁切和修復會被移除。「編修」中每張相片的歷史記錄會保留之前的編輯。
develop-reset-accept = 重設編輯

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = 預設集
develop-save-as-preset = 另存為預設集…
develop-save-as-preset-hint = 儲存調整和外觀，供其他相片使用
develop-save-as-preset-disabled-hint = 這張相片沒有可儲存的調整
develop-rename-or-delete = 重新命名或刪除…
develop-no-presets = 沒有已儲存的預設集
develop-save-preset-title = 另存為預設集
develop-preset-name-hint = 名稱
develop-preset-replace-warning = 這會取代同名的預設集
develop-action-save = 儲存
develop-action-replace = 取代
develop-action-rename = 重新命名
develop-action-delete = 刪除
develop-action-close = 關閉
develop-action-import = 匯入…
develop-action-export = 匯出…
develop-action-export-all = 全部匯出…

# { $name } is the raw preset name.
develop-status-preset-saved = 已儲存預設集「{ $name }」

# { $name } is the raw new preset name.
develop-status-preset-renamed = 已將預設集重新命名為「{ $name }」
develop-status-preset-name-taken = 已有同名的預設集
develop-error-preset-rename = 無法重新命名預設集：{ $technical-details }

# { $name } is the raw deleted preset name.
develop-status-preset-deleted = 已刪除預設集「{ $name }」
develop-error-import-presets-save = 無法儲存匯入預設集：{ $technical-details }
develop-error-presets-save = 無法儲存預設集：{ $technical-details }

# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count } 項設定

# The shared manage list of preset_dialog.rs.
develop-manage-empty = 沒有儲存任何內容
develop-rename-disabled-hint = 請輸入尚未使用的名稱

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = 新增圖層範本
develop-templates-menu = 範本
develop-templates-menu-hint = 在多張相片中使用相同的圖層
develop-no-templates = 尚無範本
develop-save-as-template = 另存為範本…
develop-save-as-template-hint = 儲存圖層及其遮罩，以便在其他相片中使用
develop-save-as-template-disabled-hint = 這張相片沒有圖層
develop-manage-templates = 管理範本…

# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = 新增 { $count } 個圖層

# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count } 個圖層

# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint =
    { $doubt ->
        [painted] 此遮罩是為另一張相片繪製的。請檢查是否合適
        [found-subject] 已在這張相片中重新搜尋。請檢查區域是否正確
       *[missing-subject] 這張相片中未找到合適的內容，因此圖層已隱藏。請選擇其區域，然後顯示圖層
    }。{ "\u000A" }點選即可移除此標記。

# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added =
    已新增 { $added } 個圖層{ $missing-kind ->
        [zero] { "" }
       *[nonzero] 。{ $missing } 個沒有相符區域的圖層已隱藏
    }{ $check-kind ->
        [zero] { "" }
       *[nonzero] 。請檢查標有 ⚠ 的遮罩
    }
develop-layer-templates-title = 圖層範本

# { $name } is the raw template name.
develop-status-template-saved = 已儲存範本「{ $name }」

# { $name } is the raw new template name.
develop-status-template-renamed = 已將範本重新命名為「{ $name }」

# { $name } is the raw deleted template name.
develop-status-template-deleted = 已刪除範本「{ $name }」
develop-status-no-layers-to-save = 沒有可儲存的圖層
develop-error-template-save = 無法儲存範本：{ $technical-details }
develop-error-templates-save = 無法儲存範本：{ $technical-details }
develop-error-templates-import = 無法匯入圖層範本：{ $technical-details }

# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported =
    已從 { $path } 匯入 { $count } 個範本{ $renamed-kind ->
        [zero] { "" }
       *[nonzero] 。有衝突的範本已重新命名，最終名稱：{ $names }
    }{ $mask-check-kind ->
        [zero] { "" }
       *[nonzero] 。套用後請檢查標有 ⚠ 的遮罩
    }
develop-status-template-gone = 有一個範本已不存在

# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = 已將 { $count } 個範本匯出到 { $path }
develop-error-templates-export = 無法匯出圖層範本：{ $technical-details }

# { $name } is the raw template name.
develop-status-adding-template = 正在新增「{ $name }」…

# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = 正在將「{ $name }」新增到 { $count } 張相片…
develop-error-add-layers = 無法新增圖層：{ $technical-details }

# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added =
    已將圖層新增到 { $changed } 張相片{ $check-kind ->
        [zero] { "" }
       *[nonzero] 。請在「編修」中檢查 { $check } 張標有 ⚠ 的相片的遮罩
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] 。{ $failed } 張相片失敗
    }

# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = 圖層範本
develop-save-template-title = 將圖層另存為範本
develop-template-name-hint = 名稱，例如「人像」

# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = 僅所選圖層（{ $count }）

# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = 整個圖層堆疊（{ $count }）
develop-template-masks-note = 遮罩也會儲存。主體、人物和天空會在每張相片中重新搜尋。
develop-template-replace-warning = 這會取代同名的範本

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = 校正鏡頭
develop-lens-correct-hint = 關閉可進行比較。設定會保留。
develop-lens-profile-title = 描述檔
develop-lens-manual-title = 手動
develop-lens-reset = 重設
develop-lens-fringes-title = 明亮邊緣處的彩邊
develop-lens-zoom-hint = 請縮放到 100% 進行判斷。
develop-lens-applies-hint = 套用於整張相片，先於所有圖層。

# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = 變形
develop-lens-corners = 暗角
develop-lens-red-cyan = 紅色 / 青色
develop-lens-blue-yellow = 藍色 / 黃色
develop-lens-purple = 紫色
develop-lens-green = 綠色
develop-lens-use-profile = 使用鏡頭描述檔
develop-lens-use-profile-hint = 來自 Lensfun、匯入的 XML 描述檔或相片本身
develop-lens-choose = 選擇鏡頭…

# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = 匯入 Lensfun XML 或 XML.GZ 鏡頭描述檔
develop-lens-source-database = 資料庫
develop-lens-source-database-hint = 來自 Lensfun，或來自您匯入的描述檔
develop-lens-source-embedded = 來自相片

# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = 由相機儲存在相片中

# { $name } is the raw detected lens name.
develop-lens-found = 已找到：{ $name }
develop-lens-photo-contains-profile = 相片包含描述檔。

# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found =
    { $stored-kind ->
        [known] 無法確定：{ $lens }
       *[unknown] 相片不包含鏡頭的名稱。
    }
develop-lens-finished-photo-hint = 許多相機已校正過成品相片。請先檢查直線。
develop-lens-search-hint = 搜尋，例如：24-70 2.8

# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name =
    { $source ->
        [imported] { $name }（已匯入）
       *[lensfun] { $name }
    }

# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count =
    { $found-kind ->
        [none] 未找到鏡頭
        [some] 找到 { $count } 支
       *[capped] 顯示 { $shown } 支，共 { $count } 支
    }
develop-lens-focal-length-hint = 焦距
develop-lens-aperture-hint = 光圈。校正暗角時需要

# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint =
    { $profile-kind ->
        [embedded] 相片不包含此資訊，或其形式未知
       *[database] 此鏡頭沒有測量資料
    }
develop-lens-remove-fringes = 去除彩色邊緣
develop-error-lens-correction = 無法使用此鏡頭校正：{ $technical-details }
develop-status-lens-profile-unusable = 此鏡頭描述檔無法用於這張相片
develop-error-lens-profiles-import = 無法匯入鏡頭描述檔：{ $technical-details }

# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML 描述檔
develop-status-lens-profile-already-imported = 此鏡頭描述檔已匯入

# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported =
    已匯入 { $added } 個鏡頭描述檔條目{ $renamed-shape ->
        [none] { "" }
        [one] ；已重新命名「{ $old-1 }」→「{ $new-1 }」
        [two] ；已重新命名「{ $old-1 }」→「{ $new-1 }」，「{ $old-2 }」→「{ $new-2 }」
        [three] ；已重新命名「{ $old-1 }」→「{ $new-1 }」，「{ $old-2 }」→「{ $new-2 }」，「{ $old-3 }」→「{ $new-3 }」
       *[more] ；已重新命名「{ $old-1 }」→「{ $new-1 }」，「{ $old-2 }」→「{ $new-2 }」，「{ $old-3 }」→「{ $new-3 }」，以及另外 { $more } 個
    }

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = 相機描述檔
develop-look-profile-label-hint = 相機測得的光線如何轉換為顏色

# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ 未使用此描述檔：{ $technical-details }

# { $camera } is the raw camera name.
develop-look-default-for-camera = 用於 { $camera } 的新相片

# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group =
    { $group ->
        [color] 彩色
        [film] 底片
        [cinema] 電影
        [black-white] 黑白
       *[imported] 已匯入
    }
develop-look-empty-hint = 匯入色彩對照表（.cube）即可在此處使用。

# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = 色彩對照表（.cube）和相機描述檔（.dcp）

# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ 未使用「{ $name }」：{ $technical-details }
develop-look-amount = 數量

# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = 無

# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title =
    { $look-kind ->
        [none] 外觀
       *[some] 外觀：{ $name }
    }
develop-look-remove-from-list = 從清單移除

# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = 從清單移除「{ $name }」。使用它的相片保持不變，您也可以重新匯入
develop-error-look-previews = 無法顯示外觀：{ $technical-details }
develop-error-look-list-store = 無法儲存外觀清單：{ $technical-details }
develop-error-look-import = 無法匯入外觀：{ $technical-details }

# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported =
    { $kind ->
        [look] 已匯入外觀「{ $name }」
        [profile-camera] 已為 { $camera } 匯入描述檔「{ $name }」
       *[profile] 已匯入描述檔「{ $name }」
    }

# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = 外觀和相機描述檔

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
develop-layers-add-menu = + 圖層
develop-layers-add-question = 要變更哪個區域？
develop-layers-whole-photo = 整張相片
develop-layers-add-menu-hint = 為整張相片或其一部分新增包含所有調整的圖層
develop-layers-action-group = 群組
develop-layers-action-duplicate = 複製圖層
develop-layers-action-ungroup = 取消群組
develop-layers-save-as-template = 另存為範本…

# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = 將所選圖層設為群組
develop-layers-duplicate-hint = 複製所選圖層
develop-layers-delete-hint = 刪除所選圖層
develop-layers-select-first-hint = 請先選擇圖層
develop-layers-nodes-toggle = 節點
develop-layers-nodes-toggle-hint = 將圖層和遮罩顯示為相連的節點，以便在圖層之間移動遮罩

# Also the hover text of the background node in the node view.
develop-layers-background-hint = 調整整張相片

# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = 顯示或隱藏

# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint =
    { $collapsed-kind ->
        [collapsed] 展開此組中的圖層
       *[expanded] 收合此組中的圖層
    }
develop-layers-color-tag-hint = 變更顏色
develop-layers-move-down-hint = 下移
develop-layers-move-up-hint = 上移

# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = 按兩下可重新命名，按右鍵可檢視更多選項。{ "\u000A" }{ $modifiers }+點選和 Shift+點選可選擇多個圖層。
develop-layers-opacity = 不透明度
develop-layers-blend-mode = 混合模式

# { $count } is the numeric number of layers in the group.
develop-layers-group-count = 包含 { $count } 個圖層的組
develop-layers-add-for = 新增圖層，用於

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + 區域
develop-layers-add-area-hint = 向此圖層的遮罩新增區域
develop-layers-show-mask = 顯示遮罩
develop-layers-show-mask-hint = 將遮罩區域顯示為紅色。沒有任何變更的圖層始終會顯示
develop-layers-whole-photo-mask-note = 此圖層變更整張相片。
develop-layers-edit-mask-hint = 編輯此遮罩
develop-layers-remove-hint = 移除
develop-layers-feather = 羽化
develop-layers-edge-smoothness = 邊緣平滑度
develop-layers-edge-smoothness-hint = 忽略亮度和顏色範圍中的雜點和細小紋理
develop-layers-density = 密度
develop-layers-invert = 反轉
develop-layers-linear-gradient-note = 拖曳相片上的控制柄。從綠色開始為完整效果。
develop-layers-radial-gradient-note = 拖曳相片上的控制柄：綠色移動，紅色調整大小，藍色旋轉。
develop-layers-brush-paint = 繪製
develop-layers-brush-paint-hint = 新增到遮罩
develop-layers-brush-erase = 擦除
develop-layers-brush-erase-hint = 從遮罩移除（或在繪製時按住 Alt）
develop-layers-brush-clear = 清除
develop-layers-darkest = 最暗
develop-layers-brightest = 最亮

# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = 平滑度

# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = 從相片中選取
develop-layers-pick-luminance-hint = 點選相片即可選擇該處的亮度

# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = 根據顏色選擇。如有遺漏，請使用主體工具再畫一個框，或使用筆刷繪製。

# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = 如有遺漏或多餘，請新增筆刷。
develop-layers-brush-size = 大小
develop-layers-brush-hardness = 硬度
develop-layers-brush-strength = 強度
develop-layers-pen-pressure = 筆壓
develop-layers-brush-note = 在相片上拖曳以繪製。[ 和 ] 可變更大小。

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = 點選即可移除
develop-areas-pick-color-hint = 點選相片中的顏色。Shift+點選可新增其他顏色
develop-areas-tolerance = 容差

# { $note } is a stable select key of the canvas note.
develop-canvas-note =
    { $note ->
        [camera-jpeg] 相機產生的 JPEG
        [before] 修改前
        [guides] 沿應為垂直或水平的邊緣畫線
        [repair] 點選斑點或紅眼，或在上面塗抹
        [brush-dodge] 塗抹即可變亮。按住 Alt 可還原
        [brush-burn] 塗抹即可變暗。按住 Alt 可還原
        [brush] 繪製。按住 Alt 可擦除
        [linear] 從完整效果處拖曳到效果結束處
        [radial] 從中心拖曳到邊緣
        [luminance] 點選要選擇的亮度
        [range-color] 點選要選擇的顏色。Shift+點選可新增其他顏色
        [hue] 點選顏色，或在色輪中選擇
        [subject] 圍繞整個主體拖出一個框
        [mixer-color] 點選要變更的顏色
        [grey] 點選應為灰色的地方
       *[color-chart] 請將四角移動到 24 個色塊的四角
    }

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name =
    { $part ->
        [person] 整個人物
        [head] 頭部
        [hair] 頭髮
        [clothes] 衣服
        [face-skin] 面部皮膚
        [body-skin] 身體皮膚
        [eyes] 眼睛
        [irises] 虹膜
        [eyebrows] 眉毛
        [lips] 嘴唇
       *[teeth] 牙齒
    }

# { $part } is a stable select key of a person part.
develop-person-part-hint =
    { $part ->
        [person] 包括衣服和手持的物品
        [head] 頭髮、臉、帽子和眼鏡，不包括頸部
        [hair] 也包括較長的鬍鬚
        [clothes] 身上穿戴的所有物品
        [face-skin] 不包括眼睛、眉毛和嘴，例如用於平滑皮膚
        [body-skin] 頸部、手臂、手和腿
        [eyes] 雙眼眼瞼之間的所有部分
        [irises] 雙眼的有色部分，包括瞳孔
        [eyebrows] 兩側眉毛
        [lips] 不包括口腔內部
       *[teeth] 張開的嘴的內部
    }

# Also the "People" menu button of the layers panel.
develop-people-name = 人物
develop-people-retouch-label = 潤飾
develop-people-remove-blemishes = 去除瑕疵
develop-people-remove-blemishes-hint = 修復臉上的痘痘和小斑點。之後您可以變更每一處修復
develop-people-remove-red-eyes = 去除紅眼
develop-people-remove-red-eyes-hint = 將因閃光燈而變紅的瞳孔變暗

# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name =
    { $retouch ->
        [smooth-skin] 平滑皮膚
        [brighten-eyes] 提亮眼睛
       *[whiten-teeth] 美白牙齒
    }

# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint =
    { $retouch ->
        [smooth-skin] 新增一個使皮膚更均勻並保留毛孔的圖層。可以在「細節」分頁中變更
        [brighten-eyes] 新增一個使所有眼睛更明亮清晰的圖層
       *[whiten-teeth] 新增一個使牙齒更亮、更少泛黃的圖層
    }
develop-people-choose = 選擇人物…
develop-people-choose-hint = 重新尋找這張相片中的人物，以便只選擇其中幾個
develop-people-everyone = 所有人
develop-people-everyone-hint = 選擇所有人物的這些部位
develop-people-person-hint = 僅選擇此人。點選其他人可一併新增

# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = 人物 { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = 節點
develop-nodes-photo = 相片
develop-nodes-look = 外觀
develop-nodes-result = 結果
develop-nodes-mask = 遮罩
develop-nodes-drag-layer-hint = 拖曳到另一個圖層上即可變更順序
develop-nodes-drag-mask-hint = 拖曳到另一個圖層上即可在該處使用。如果該圖層已有遮罩，則會互換

# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }

# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count } 個圖層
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
        [multiply] 色彩增值
        [screen] 濾色
        [overlay] 覆蓋
        [soft-light] 柔光
        [hard-light] 實光
        [color] 顏色
        [luminosity] 明度
        [hue] 色相
        [saturation] 飽和度
        [difference] 差異化
        [lighter-color] 顏色變亮
       *[darker-color] 顏色變暗
    }

# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name =
    { $combine ->
        [add] 新增
        [subtract] 減去
       *[intersect] 相交
    }

# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name =
    { $shape ->
        [linear-gradient] 線性漸層
        [radial-gradient] 放射狀漸層
        [brightness-range] 亮度範圍
        [color-range] 顏色範圍
        [color-wheel] 色輪
        [brush] 筆刷
        [subject] 主體
        [people] { $parts }
        [sky] 天空
        [ai-subject] AI 主體
       *[ai-sky] AI 天空
    }

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = 已刪除 { $count } 個圖層

# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = 已複製 { $count } 個圖層

# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = 已將 { $count } 個圖層設為群組
develop-status-group-dissolved = 已取消群組

# { $name } is the raw name of the added layer.
develop-status-layer-added = 已新增圖層：{ $name }
develop-status-looking-for-subject = 正在尋找主體…
develop-status-subject-selected = 已選擇主體。可以使用更多的框或筆刷進行改進
develop-status-looking-for-sky = 正在尋找天空…
develop-status-sky-selected = 已選擇天空。可以使用筆刷進行改進

# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = 正在尋找人物…

# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found =
    { $found-kind ->
        [none] 未找到人臉
        [one] 找到 1 張人臉
       *[many] 找到 { $count } 張人臉
    }
develop-status-no-face-found = 未找到人臉。請檢查所選內容是否正確

# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = 已選擇：{ $name }。可以在右側選擇更多部位

# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved =
    { $moved-kind ->
        [exchanged] 已互換兩個圖層的遮罩
       *[moved] 已將遮罩移動到另一個圖層
    }

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = 無法刪除圖層：{ $technical-details }
develop-error-layers-duplicate = 無法複製圖層：{ $technical-details }
develop-error-layers-toggle = 無法顯示或隱藏圖層：{ $technical-details }
develop-error-layers-group = 無法群組圖層：{ $technical-details }
develop-error-layers-ungroup = 無法取消群組：{ $technical-details }

# Shared by the layers panel and the node view.
develop-error-layer-toggle = 無法顯示或隱藏圖層：{ $technical-details }

# Shared by the layers panel and the node view.
develop-error-layer-move = 無法移動圖層：{ $technical-details }
develop-error-layer-color-tag = 無法設定顏色標記：{ $technical-details }
develop-error-layer-thumbnail = 無法產生圖層縮圖：{ $technical-details }
develop-error-layer-rename = 無法重新命名圖層：{ $technical-details }
develop-error-layer-opacity = 無法設定不透明度：{ $technical-details }
develop-error-layer-blend-mode = 無法設定混合模式：{ $technical-details }
develop-error-layer-adjustments = 無法變更調整：{ $technical-details }
develop-error-mask-combine = 無法設定組合模式：{ $technical-details }
develop-error-mask-remove = 無法移除遮罩：{ $technical-details }
develop-error-mask-feather = 無法設定羽化：{ $technical-details }
develop-error-mask-edge-smoothness = 無法設定邊緣平滑度：{ $technical-details }
develop-error-mask-density = 無法設定密度：{ $technical-details }
develop-error-mask-invert = 無法反轉遮罩：{ $technical-details }

# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = 無法變更遮罩：{ $technical-details }
develop-error-mask-clear-strokes = 無法清除筆觸：{ $technical-details }
develop-error-mask-add = 無法新增遮罩：{ $technical-details }
develop-error-layer-add = 無法新增圖層：{ $technical-details }
develop-error-range-color-pick = 無法選取範圍顏色：{ $technical-details }

# Shared by the area tools and the people tool.
develop-error-nothing-selected = 未選擇任何內容：{ $technical-details }
develop-error-nothing-changed = 沒有任何變更：{ $technical-details }
develop-error-mask-move = 無法移動遮罩：{ $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = 比例
develop-crop-ratio-free = 自由
develop-crop-ratio-original = 原始
develop-crop-swap = 互換
develop-crop-swap-hint = 互換寬度和高度
develop-crop-straighten = 拉直
develop-crop-perspective-vertical = 垂直
develop-crop-perspective-horizontal = 水平

# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ 向左
develop-crop-turn-left-hint = 逆時針旋轉 90°
develop-crop-turn-right = ⟳ 向右
develop-crop-turn-right-hint = 順時針旋轉 90°
develop-crop-flip = 翻轉
develop-crop-flip-hint = 左右互換
develop-crop-reset = 重設
develop-crop-reset-hint = 顯示拍攝時的整張相片

# Shared by the crop and the repair tool.
develop-done = 完成
develop-crop-done-hint = 關閉裁切工具（Enter）
develop-crop-straighten-by-lines = 根據線條拉直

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
        [level] 根據相片中找到的線條，僅旋轉相片
        [vertical] 根據相片中找到的線條，使牆壁和其他垂直線平行
       *[full] 根據相片中找到的線條，使垂直線和水平線平行
    }
develop-crop-draw-lines = 繪製線條

# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = 沿應為垂直或水平的邊緣畫線。一條線會旋轉相片，兩條同方向的線還會校正透視
develop-crop-remove-lines = 移除線條
develop-crop-remove-lines-hint = 相片保持不變
develop-status-crop-line-too-strong = 此線條需要的校正過強
develop-status-looking-for-lines = 正在尋找線條…
develop-status-photo-straightened = 已拉直相片

# The repair tool.
develop-error-repairs-place = 無法放置修復：{ $technical-details }
develop-error-repair-move = 無法移動修復：{ $technical-details }
develop-error-repair-source-move = 無法移動取樣來源：{ $technical-details }
develop-error-nothing-repaired = 未修復任何內容：{ $technical-details }
develop-error-repair-delete = 無法刪除修復：{ $technical-details }
develop-status-repair-deleted = 已刪除修復
develop-error-repair-change = 無法變更修復：{ $technical-details }

# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = 修復 { $number }，共 { $count } 處
develop-repair-new = 新的修復

# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name =
    { $kind ->
        [heal] 修復
        [clone] 仿製
       *[red-eye] 紅眼
    }
develop-repair-kind-hint =
    { $kind ->
        [heal] 使用另一區域的結構，以及斑點周圍的顏色和亮度
        [clone] 原樣複製另一區域
       *[red-eye] 將紅色瞳孔變暗。圓圈內的其他內容保持不變
    }
develop-repair-size = 大小
develop-repair-softness = 柔和度
develop-repair-other-source = 其他來源
develop-repair-other-source-hint = 使用相片的另一區域。您也可以拖曳白色圓圈

# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = 刪除此修復
develop-repair-delete-all = 全部刪除
develop-error-repairs-delete = 無法刪除修復：{ $technical-details }

# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = 已刪除 { $count } 處修復
develop-repair-note = 修復會變更位於所有圖層和調整之下的相片。

# The repair search.
develop-repair-search-dust = 灰塵
develop-repair-search-sensitivity = 靈敏度
develop-repair-search-dust-hint = 修復平滑區域上的小黑點，例如天空中的黑點
develop-repair-search-find-dust = 尋找灰塵
develop-repair-search-skin = 皮膚

# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = 修復臉上的痘痘和小斑點。顏色變暗的痣會保留。點選圓圈即可變更或刪除修復
develop-repair-search-find-blemishes = 尋找瑕疵
develop-repair-search-eyes = 眼睛
develop-repair-search-red-eyes-hint = 將因閃光燈而變紅的瞳孔變暗。如要手動校正，請在上方選擇「紅眼」，然後點選瞳孔
develop-repair-search-find-red-eyes = 尋找紅眼
develop-repair-search-all = 所有修復
develop-repair-search-copy = 複製
develop-repair-search-copy-hint = 用於有相同灰塵的其他相片。如要貼上到多張相片，請在圖庫中選擇它們，然後以右鍵點選其中一張
develop-repair-search-paste = 貼上
develop-repair-search-paste-hint = 在這張相片中修復相機感測器上的相同位置
develop-status-looking-for-dust = 正在尋找灰塵…
develop-status-looking-for-blemishes = 正在尋找瑕疵…
develop-status-looking-for-red-eyes = 正在尋找紅眼…
develop-status-pasting-repairs = 正在貼上修復…
develop-status-no-repairs-to-copy = 沒有可複製的內容。紅眼在其他相片中位於不同的位置

# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = 已複製 { $count } 處修復
develop-error-repairs-find = 無法尋找修復：{ $technical-details }

# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = 未找到紅眼
develop-status-no-red-eyes-found-with-outside = 未找到紅眼。{ $outside } 處不在這張相片的範圍內
develop-status-nothing-new-to-repair = 沒有新的修復內容
develop-status-nothing-new-to-repair-with-outside = 沒有新的修復內容。{ $outside } 處不在這張相片的範圍內
develop-status-repairs-added = 已新增 { $count } 處修復
develop-status-repairs-added-with-outside = 已新增 { $count } 處修復。{ $outside } 處不在這張相片的範圍內

# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = 正在修復 { $count } 張相片…

# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = 無法貼上修復：{ $technical-details }

# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = 已修復 { $changed } 張相片
develop-status-repairs-pasted-with-outside = 已修復 { $changed } 張相片。{ $outside } 處修復不在相片範圍內
develop-status-repairs-pasted-with-failed = 已修復 { $changed } 張相片。{ $failed } 張相片失敗
develop-status-repairs-pasted-with-outside-and-failed = 已修復 { $changed } 張相片。{ $outside } 處修復不在相片範圍內。{ $failed } 張相片失敗

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom =
    { $kind ->
        [fit] 適合視窗 { $percent }%
       *[scale] { $percent }%
    }
develop-canvas-zoom-in-hint = 放大（滾輪）
develop-canvas-fit-hint = 適合視窗（按兩下相片）
develop-canvas-zoom-out-hint = 縮小（滾輪）

# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = 請在圖庫中選擇一張

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  正在開啟…

# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = 修改前
develop-focus-before-hint = 顯示沒有編輯的相片
develop-focus-compare-hint = 左側為未編輯，右側為已編輯

# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = 重新顯示面板

# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = 結束
develop-focus-exit-hint = { $hint } 或 Esc

# The focus points.
develop-focus-points-name = 對焦點
develop-focus-points-hint = 顯示相機的對焦位置
develop-focus-points-unavailable = 相機未在這張相片中儲存對焦點

# The camera JPEG.
develop-camera-jpeg-name = 相機 JPEG
develop-camera-jpeg-hint = 顯示相機產生的 JPEG，不包含您的編輯
develop-camera-jpeg-opening = 正在開啟 JPEG…
develop-error-camera-jpeg-cannot-show = 無法顯示 JPEG：{ $technical-details }
develop-error-camera-jpeg-show = 無法顯示 JPEG：{ $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = 拖曳即可檢視其他區域，或點選相片
develop-error-loupe-update = 無法更新 100% 檢視：{ $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = 圖庫未顯示任何相片

# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = 第 { $position } 張，共 { $count } 張

# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }，副本 { $variant }

# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size =
    { $cropped ->
        [cropped] { $width } × { $height }，已裁切
       *[neutral] { $width } × { $height }
    }

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name =
    { $tool ->
        [cursor] 游標
        [repair] 修復
        [gray] 灰色
        [brush] 筆刷
        [linear] 線性
        [radial] 放射狀
        [brightness] 亮度
        [color] 顏色
        [wheel] 色輪
        [subject] 主體
        [dodge] 減淡
        [sky] 天空
       *[filmstrip] 底片條
    }

# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = 選擇圖層並拖曳遮罩控制柄
develop-tool-repair-help = 去除灰塵、瑕疵和細線
develop-tool-grey-help = 點選應為中性灰的地方以設定白平衡
develop-tool-dodge-help = 減淡和加深：逐步將相片的局部塗亮或塗暗
develop-tool-compare-hint = 分割檢視：左側為未編輯，右側為已編輯。可拖曳分隔線
develop-tool-filmstrip-hint = 在下方顯示圖庫中的相片
develop-tool-export-hint = 將開啟的相片新增到匯出佇列
develop-tool-export-name = 匯出
develop-tool-mask-name = 遮罩
develop-tool-people-select-label = 選擇

# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help =
    繪製圖層要變更的區域（{ $shortcut }）。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-brush-help-no-shortcut =
    繪製圖層要變更的區域。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-linear-help =
    在相片上拖曳，建立從一側到另一側的漸層。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-radial-help =
    在相片上拖曳，建立圓形漸層。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-brightness-help =
    點選相片，選擇具有該亮度的所有內容。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-color-help =
    點選相片，選擇具有該顏色的所有內容。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-wheel-help =
    在色輪中選擇顏色範圍。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-subject-help =
    圍繞物件畫一個框即可將其選取。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-sky-help =
    選擇天空，不包括其倒影。
    會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-people-help =
    潤飾人物，或選擇其頭髮、皮膚、眼睛或其他部位。
    選擇的內容會新增到所選圖層的遮罩。如果選擇了背景，則會建立圖層（{ $command }+Z 可將其移除）。
develop-tool-mask-help =
    將所選圖層的遮罩顯示為紅色（{ $shortcut }）。
    沒有任何變更的圖層始終會顯示。
develop-tool-mask-help-no-shortcut =
    將所選圖層的遮罩顯示為紅色。
    沒有任何變更的圖層始終會顯示。

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = 請在圖庫中選擇相片，或在「編修」中開啟一張相片以進行列印。
print-photos-not-loaded = 無法載入所選相片。
print-photos-to-print = 要列印的相片：
print-photo-number = 相片 { $number }
print-save-as-pdf = 另存為 PDF…
print-print = 列印
print-presets-title = 預設集
print-my-presets = 我的預設集
print-save-as-preset = 另存為預設集…
print-save-as-preset-hint = 儲存目前設定以便再次使用

# { $name } is the raw preset name.
status-print-preset-deleted = 已刪除列印預設集「{ $name }」
error-print-presets-save = 無法儲存預設集：{ $technical-details }
status-print-preset-saved = 已儲存列印預設集「{ $name }」
print-preset-new-name = 「{ $name }」的新名稱
print-preset-name-label = 預設集名稱
print-preset-name-taken = 另一個預設集已使用此名稱
status-print-preset-renamed = 已將列印預設集重新命名為「{ $name }」
print-printer = 印表機
print-no-printers = 未找到印表機。請改為另存為 PDF。
print-choose-printer = 選擇印表機
print-printer-default = { $name }（預設）
print-copies = 份數：
print-layout = 版面
print-template = 範本
print-layout-template =
    { $template ->
        [single-image] 單張影像
        [contact-sheet] 縮圖目錄
       *[picture-package] 圖片包
    }
print-rotate-to-fit = 旋轉以適合
print-alignment = 對齊
print-alignment-value =
    { $alignment ->
       *[center] 置中
        [top-left] 左上
    }

# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "行數：" }
print-columns-prefix = { "列數：" }
print-spacing-prefix = { "間距：" }
print-cells = 儲存格：
print-cell-size = { $width }×{ $height } 公釐
print-add-cell = + 新增儲存格
print-page = 頁面
print-paper = 紙張
print-paper-custom = 自訂
print-orientation = 方向
print-orientation-value =
    { $orientation ->
       *[portrait] 縱向
        [landscape] 橫向
    }
print-margins = 邊界（公釐）：
print-margin-side =
    { $side ->
        [top] { "上 " }
        [right] { "右 " }
        [bottom] { "下 " }
       *[left] { "左 " }
    }
print-output = 輸出
print-dpi-prefix = { "DPI：" }
print-sharpening = 銳利化
print-sharpening-value =
    { $preset ->
        [none] 無
        [print-glossy] 光面列印
        [print-matte] 霧面列印
       *[screen] 螢幕
    }
print-sharpening-amount = 數量
print-nothing-to-preview = 沒有可預覽的內容。
print-page-of = 第 { $current } 頁，共 { $total } 頁
print-guides = 參考線
print-choose-printer-first = 請先選擇印表機。
print-printer-gone = 該印表機已不存在。請選擇其他印表機。
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = 使用目前設定更新
print-preset-rename-menu = 重新命名…
print-preset-changed-hint = 設定之後有變更。點選即可重新使用該預設集。
print-preset-apply-hint = 點選以套用此預設集

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG（複製原始檔案）
export-format-unknown = 未知
export-overwrite-policy =
    { $policy ->
       *[ask] 詢問
        [rename] 重新命名
        [skip] 跳過
        [overwrite] 覆寫
    }
export-status-wait-finished = 請等待目前的匯出完成，或將其停止
export-status-dropped = 之前的 { $count } 張相片尚無檔案，已不在佇列中
export-status-preset-missing = 專案的匯出預設集「{ $name }」已不存在

# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued =
    已將 { $filename }{ $copy-kind ->
        [zero] { "" }
       *[nonzero] （副本 { $copy }）
    }新增到匯出佇列：{ $count } 張相片{ $project-kind ->
        [same] { "" }
        [folder] 。第一張相片所屬的專案決定資料夾和浮水印
       *[different] 。第一張相片所屬的專案決定浮水印
    }
export-status-queued-already =
    { $filename }{ $copy-kind ->
        [zero] { "" }
       *[nonzero] （副本 { $copy }）
    }已在匯出佇列中
export-status-left-over = 上次匯出還剩餘 { $count } 張相片。如要匯出其他相片，請清除佇列
export-queue-header = 佇列中有 { $count } 張相片
export-queue-clear = 清除
export-queue-empty = 佇列中沒有相片。請在「編修」或「圖庫」中選擇「匯出」。
export-queue-remove-hint = 從佇列移除。相片會留在圖庫中
export-queue-photo-label-copy = { $filename }，副本 { $number }
export-action-publish = 發布…
export-action-export-and-publish = 匯出並發布…
export-action-publish-hint = 會先詢問畫廊和訪客權限
export-action-not-ready-hint = 請先將相片加入佇列並選擇儲存位置
export-action-export = 匯出
export-action-export-hint = 匯出佇列中的相片
export-camera-jpeg = RAW+JPEG 組合的相機 JPEG
export-camera-jpeg-publish-hint = 發布相機產生的 JPEG，不包含您的編輯
export-camera-jpeg-hint = 匯出相機產生的 JPEG，不包含您的編輯，但會套用下方的所有設定。其他相片照常匯出。
export-camera-jpeg-disabled-hint = 原始檔案的副本始終為 RAW 檔案
export-watermark = 浮水印
export-file = 檔案
export-format = 格式
export-quality = 品質
export-lossless = 無損
export-lossless-hint = 原樣保留每個像素。檔案會大得多
export-bit-depth = 位元深度
export-bit-depth-value =
    { $depth ->
        [bits-8] 8 位元
       *[bits-16] 16 位元
    }
export-hdr-color-space-hint = 色彩空間：Rec. 2020，10 位元
export-hdr-jpeg-hint = 檔案中也包含普通相片，因此在任何地方都能正確顯示。支援 HDR 的應用程式和螢幕會顯示更亮的亮部（Ultra HDR、ISO 21496-1）。
export-hdr-avif-hint = 檔案中只包含更亮的相片（HDR10）。不支援 HDR 的應用程式可能會顯示得過暗或過亮。JPEG 檔案在任何地方都能正確顯示。
export-hdr = HDR：比白色更亮的亮部
export-hdr-disabled-hint = 請先選擇色彩空間，而不是您自己的描述檔
export-color-space = 色彩空間
export-profile = 描述檔…
export-profile-hint = 使用 RGB 或 CMYK 的 ICC 檔案，例如您的沖印店提供的檔案。
export-intent = 演算方式
export-intent-hint = 如何處理無法列印的顏色。「感應式」會壓縮所有顏色以騰出空間，「相對色度」則只會截去這些顏色。沒有對照表的描述檔始終採用後者。
export-status-cmyk-profile = 此描述檔用於 CMYK。它適用於 JPEG 和 TIFF 檔案
error-export-profile = 無法使用此描述檔：{ $technical-details }
export-size = 大小
export-resize = 調整大小
export-enlarge-hint = 對於小於所選大小的相片，由這台電腦上的網路產生新的細節，寬度最多放大到四倍。有顯示卡時每張相片需要幾秒，沒有顯示卡時需要幾分鐘
export-enlarge-no-size = 請選擇大小以放大相片
export-sharpen-for = 銳利化用途
export-sharpen-preset =
    { $preset ->
        [off] 關閉
        [screen] 螢幕
        [print-glossy] 光面列印
       *[print-matte] 霧面列印
    }
export-amount = 數量
export-metadata = 中繼資料
export-metadata-copy-hint = 原始檔案的副本保留其所有中繼資料，包括自訂欄位和位置。匯出的中繼資料選項不會套用。
error-export-metadata-fields = 無法列出自訂中繼資料欄位：{ $technical-details }
export-metadata-include = 包含
export-metadata-choice =
    { $choice ->
       *[all] 全部
        [none] 無
        [custom] 自訂
    }
export-metadata-camera = 相機、曝光和日期
export-metadata-location = 位置（GPS）
export-metadata-description = 標題和說明
export-metadata-comments = 評論
export-metadata-copyright = 版權和作者
export-metadata-keywords = 關鍵字
export-metadata-rating = 星級和色標
export-metadata-edits = Lumenark 的編輯
export-metadata-edits-hint = 其他人可能會看到您如何編輯相片
export-metadata-custom-fields = 自訂中繼資料欄位
export-metadata-no-custom-fields = 尚無自訂欄位。您可以在「設定」的「中繼資料」頁面新增。
export-metadata-select-all = 全選
export-metadata-select-none = 取消全選
export-watermark-copy-hint = 原始檔案的副本沒有浮水印。
export-watermark-project-hint = 這些相片所屬的專案有自己的浮水印，將改用該浮水印。
export-save-to = 儲存到
export-destination =
    { $destination ->
        [folder] 一個資料夾
        [library-folders] 與圖庫相同的資料夾
       *[originals] 原始檔案旁邊
    }
export-destination-library-folders-hint = 每張相片會放入所選資料夾中與其虛擬資料夾對應的資料夾。位於多個虛擬資料夾中的相片只匯出一次。
export-destination-originals-hint = 每張相片會放入其原始檔案所在的資料夾。其中的檔案永遠不會被取代。
export-if-file-exists = 如果檔案已存在
export-folder = 資料夾
export-choose-folder = 選擇…
export-no-folder-chosen = 未選擇資料夾
export-only-for-project = 僅用於這些相片，因為其專案在磁碟上有自己的資料夾。

# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label =
    { $kind ->
        [full] 完整解析度
        [long-edge] 長邊 { $pixels } 像素
        [width] 寬度 { $pixels } 像素
        [height] 高度 { $pixels } 像素
       *[percent] 大小的 { $percent }%
    }
export-own-size-long-edge = 長邊…
export-own-size-width = 寬度…
export-own-size-height = 高度…
export-own-size-percent = 百分比…
export-resize-drag-hint-enlarged = 點選以輸入數字，或拖曳。較小的相片會使用 AI 放大
export-resize-drag-hint-not-enlarged = 點選以輸入數字，或拖曳。較小的相片不會放大

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = 等待中
export-state-not-exported = 未匯出
export-state-stopped-hint = 匯出已停止
export-state-exporting = 正在匯出…
export-state-exported = 已匯出
export-state-skipped-hint = 檔案已存在：{ $path }
export-state-skipped = 已跳過
export-state-failed = 失敗
export-status-exported-file = 已匯出：{ $path }
export-status-skipped-file = 未匯出，檔案已存在：{ $path }

# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary =
    { $start ->
        [stopped] 匯出已停止
       *[finished] 匯出已完成
    }：已匯出 { $written } 張{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] ，已跳過 { $skipped } 張
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] ，{ $failed } 張失敗
    }{ $remaining-kind ->
        [zero] { "" }
       *[nonzero] ，{ $remaining } 張未匯出
    }
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }，正在放大 { $percent }%
error-export-failed = 匯出失敗：{ $technical-details }
error-export-folder-missing = 匯出失敗：未找到資料夾 { $path }。請連接其磁碟機，或選擇另一個資料夾
export-status-exporting = 正在匯出 { $count } 張相片…
export-stopping = 正在停止…
export-stop = 停止匯出
export-show = 顯示
export-continue = 繼續匯出
export-continue-hint = 使用相同的設定和名稱匯出其餘相片
export-left-to-export = 還有 { $count } 張相片要匯出
error-export-queue-save = 無法保留匯出佇列：{ $technical-details }
export-stopping-after-current = 將在目前相片完成後停止…
export-cancel-hint = 在目前相片完成後或放大過程中停止。已匯出的檔案會保留
export-retry-failed = 重試失敗的 { $count } 張
export-retry-remaining = 匯出其餘 { $count } 張
export-retry-hint = 不包括已完成的相片。使用上方的設定

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG 組合的 JPEG
export-preset-summary-enlarges = 較小的相片會使用 AI 放大
export-preset-summary-watermark = 浮水印：{ $text }
export-preset-summary-destination =
    { $destination ->
        [folder] 儲存到：一個資料夾
        [library-folders] 儲存到：與圖庫相同的資料夾
       *[originals] 儲存到：原始檔案旁邊
    }
export-preset-summary-folder = 資料夾：{ $folder }

# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name =
    { $preset ->
        [original] 原始
        [instagram] Instagram
        [web] 網頁
        [web-webp] 網頁（WebP）
        [print] 列印
        [print-jpeg] 列印（JPEG）
        [email] 電子郵件
       *[dng-archive] DNG（封存）
    }
export-builtin-preset-description =
    { $preset ->
        [original] 完整解析度，最低壓縮
        [instagram] 1080 像素 JPEG，針對社群媒體最佳化
        [web] 2048 像素 JPEG，用於網頁畫廊
        [web-webp] 2048 像素 WebP，用於現代瀏覽器
        [print] 完整解析度的 16 位元 TIFF，Adobe RGB
        [print-jpeg] 完整解析度的 JPEG（品質 95），Adobe RGB
        [email] 1024 像素 JPEG，用於分享
       *[dng-archive] 將原始 RAW 檔案複製為 DNG
    }
export-presets-title = 預設集
export-my-presets = 我的預設集
export-no-presets = 尚無預設集。請在右側選擇設定並儲存。
export-save-as-preset = 另存為預設集…
export-save-as-preset-hint = 儲存右側的設定以便再次使用
status-export-preset-deleted = 已刪除匯出預設集「{ $name }」
error-export-presets-save = 無法儲存預設集：{ $technical-details }
status-export-preset-saved = 已儲存匯出預設集「{ $name }」
export-preset-new-name = 「{ $name }」的新名稱
export-preset-name-label = 預設集名稱
export-preset-destination-hover =
    { $destination ->
        [folder] 一個資料夾
        [library-folders] 與圖庫相同的資料夾
       *[originals] 原始檔案旁邊
    }：{ $folder }
export-preset-include-destination = 包含儲存位置
export-preset-name-taken = 另一個預設集已使用此名稱
status-export-preset-renamed = 已將匯出預設集重新命名為「{ $name }」
error-export-preset-rename = 無法重新命名預設集：{ $technical-details }
export-preset-update = 使用目前設定更新
export-preset-rename-menu = 重新命名…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = 設定之後有變更。點選即可重新使用該預設集。

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end =
    { $end ->
        [week] 7 天後
        [month] 30 天後
        [three-months] 90 天後
        [year] 一年後
       *[date] 指定日期
    }
gallery-visitors-may = 訪客可以
gallery-rights =
    { $rights ->
       *[view] 檢視
        [comment] 評論
        [comment-and-rate] 評論和評分
    }
gallery-rights-view-hint = 檢視相片。任何人都不能編輯。
gallery-rights-comment-hint = 檢視相片並撰寫評論。任何人都不能編輯。
gallery-rights-comment-and-rate-hint = 檢視相片、撰寫評論、評分和新增顏色標記。任何人都不能編輯。
gallery-bring-back = 帶回 Lumenark
gallery-bring-back-comments = 評論
gallery-bring-back-comments-disabled = 訪客不能評論
gallery-bring-back-ratings = 星級和顏色
gallery-bring-back-ratings-disabled = 訪客不能評分
gallery-link-ends = 連結到期

# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = 請輸入將來的日期，例如 2027-01-31
gallery-publish-heading = 發布 { $count } 張相片
gallery-watermark-value = 「{ $text }」
gallery-watermark-none = 無。訪客可以下載沒有浮水印的圖片
gallery-publish = 發布
gallery-publish-disabled-hint = 請先輸入名稱和連結到期時間
gallery-section = 畫廊
gallery-new-gallery = 新增畫廊
gallery-name = 名稱
gallery-name-hint = 訪客可以看到
gallery-send-with = 隨相片傳送
gallery-send-with-hint = 其他所有內容都留在這台電腦上。以後無法變更此設定。
gallery-metadata-title = 標題
gallery-metadata-caption = 說明
gallery-metadata-capture-time = 拍攝時間
gallery-metadata-camera = 相機和曝光
gallery-metadata-copyright = 作者和版權
gallery-metadata-copyright-hint = 儲存在圖片內。畫廊不會顯示
gallery-metadata-location = 位置
gallery-metadata-location-hint = 訪客可以看到相片的拍攝地點

# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms =
    訪客可以：{ $rights ->
        [view] 檢視
        [comment] 評論
       *[comment-and-rate] 評論和評分
    }。連結將於 { $end } 到期。
gallery-existing-location-shown = 此畫廊會顯示相片的位置。
gallery-existing-location-not-shown = 此畫廊不顯示相片的位置。
gallery-existing-photos-hint = 已在此畫廊中的相片會更新圖片，並保留評論。標題和其他中繼資料保持發布時的內容。
gallery-estimate-now = 傳送相片時您可以繼續工作。
gallery-estimate-minutes = 如果 Hub 採用通常的請求限制，大約需要 { $minutes } 分鐘。您可以繼續工作，也可以關閉 Lumenark。下次啟動時會繼續。
gallery-export-to = 匯出到
gallery-export-to-choice =
    { $choice ->
       *[files] 檔案
        [gallery] 畫廊
        [both] 兩者
    }
gallery-show-galleries = 顯示畫廊
gallery-pictures = 畫廊圖片
gallery-colors-hint = 顏色為 sRGB。原始檔案永遠不會傳送到畫廊。
gallery-status-watermark-location = 浮水印位於右側的「匯出」模組中
error-gallery-edits-save = 由於無法儲存編輯，相片未發布：{ $technical-details }
gallery-status-connect-hub = 請先連接 Lumenark Hub
error-gallery-publish = 相片未發布：{ $technical-details }
status-gallery-added = 已將 { $count } 張相片新增到畫廊「{ $name }」

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = 正在發布，剩餘 { $count } 張相片
gallery-state-not-finished = 未完成
gallery-state-ended = 連結已被終止
gallery-state-link-ended-on = 連結已於 { $end } 到期
gallery-state-link-works-until = 連結有效期至 { $end }

# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary =
    { $photos } 張相片 · 訪客可以：{ $rights ->
        [view] 檢視
        [comment] 評論
       *[comment-and-rate] 評論和評分
    }{ $feedback-kind ->
        [zero] { "" }
       *[nonzero] { " · " }{ $feedback } 條評論和評分
    }
gallery-copy-link = 複製連結
gallery-open = 開啟
gallery-stop-publishing = 停止發布
gallery-continue = 繼續
gallery-change-terms = 變更…
gallery-change-terms-hint = 訪客的權限以及連結的到期時間
gallery-change-terms-disabled-hint = 連結建立後即可變更
gallery-end-link = 終止連結…
gallery-give-up = 放棄…
gallery-hide-photos = 隱藏相片
gallery-photos = 相片
gallery-retry-failed = 重試失敗的 { $count } 張
gallery-retry-hint = 使用目前的編輯
gallery-take-out = 移出…
gallery-take-out-disabled-hint = 請先停止發布
gallery-status-ended = 畫廊已終止。訪客無法再開啟
error-gallery-store-change = 無法儲存畫廊的變更：{ $technical-details }
gallery-window-title = 畫廊
gallery-no-galleries = 尚無畫廊。
gallery-no-galleries-hint = 如要發布相片，請在「匯出」模組中選擇「畫廊」。
gallery-on-server = 位於 { $server }
gallery-other-computers = 來自其他電腦
gallery-other-computers-hint = 其名稱、連結和相片只有那些電腦才知道。
gallery-share-dates = 建立於 { $created }，到期於 { $ends }
gallery-question-end-title = 要終止「{ $name }」嗎？
gallery-question-end-body = 訪客將無法再開啟此畫廊。此操作無法復原，但您可以使用新連結重新發布相片。
gallery-question-end-accept = 終止
gallery-question-end-share-title = 要終止此連結嗎？
gallery-question-end-share-body = 訪客將無法再開啟此畫廊。此操作無法復原。
gallery-question-end-share-accept = 終止連結
gallery-question-take-out-title = 要將這張相片移出畫廊嗎？
gallery-question-take-out-body = 訪客將不會再看到它。相片會留在您的圖庫中。
gallery-question-take-out-accept = 移出
gallery-change-title = 變更畫廊

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = 「{ $name }」已發布
publishing-notice-not-finished = 「{ $name }」未完成
error-galleries-read = 無法讀取畫廊：{ $technical-details }
error-gallery-read = 無法讀取畫廊：{ $technical-details }
error-publishing-failed = 發布失敗：{ $technical-details }
error-publishing-stop = 無法停止發布：{ $technical-details }
error-publishing-pause-backup = 無法暫停備份中的畫廊：{ $technical-details }
publishing-stop-hint = 您可以稍後在選單的「畫廊」中繼續
publishing-progress = { $done } / { $total }
publishing-continues-in = { $seconds } 秒後繼續
publishing-publishing = 正在發布
publishing-hide-message = 隱藏此訊息

# Shared shell controls and Settings child pages in this increment.
action-reset = 重設
action-export = 匯出…
action-import = 匯入…

# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = 復原「{ $name }」中的變更
settings-name-label = 名稱

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = 主題
theme-save-as = 另存為…
theme-save-as-hint = 用一個名稱儲存目前外觀

# { $name } is the raw built-in or user theme name.
theme-reset-hint = 還原為「{ $name }」
theme-update = 更新

# { $name } is the raw built-in or user theme name.
theme-update-hint = 將目前外觀儲存到「{ $name }」
theme-rename = 重新命名…
theme-delete-hint = 目前外觀會保留
theme-export-hint = 將目前外觀儲存為檔案，供另一台電腦使用
theme-import-hint = 從檔案新增主題並使用
theme-name-hint = 名稱
theme-save-anyway = 仍然儲存
theme-name-disabled-hint = 請選擇其他主題未使用的名稱
theme-faint-warning = ⚠ 部分文字顏色太淡，不易閱讀。請檢視下方清單。

# { $name } is the raw built-in or user theme name.
status-theme-saved = 已儲存主題「{ $name }」

# { $name } is the raw new theme name.
status-theme-renamed = 已將主題重新命名為「{ $name }」

# { $name } is the raw deleted theme name.
status-theme-deleted = 已刪除主題「{ $name }」
error-themes-save = 無法儲存主題：{ $technical-details }

# { $path } is the raw export destination.
status-theme-exported = 已匯出到 { $path }
error-theme-export = 無法匯出主題：{ $technical-details }
error-theme-import = 無法匯入主題：{ $technical-details }

# { $name } is the raw imported theme name.
status-theme-imported = 已匯入主題「{ $name }」
theme-file-filter = 主題
theme-accent-color = 強調色
theme-choose-color-hint = 選擇任意顏色
theme-other-color = 其他
theme-around-photo = 相片周圍
theme-around-photo-hint = 僅限灰色，因為帶有色調會影響您對顏色的判斷
theme-spacing = 間距

# { $density } is a stable select key, not display text.
theme-density =
    { $density ->
        [comfortable] 寬鬆
       *[compact] 緊湊
    }
theme-text-size = 文字大小

# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size }%

# { $key } is the technical platform modifier token.
theme-text-size-shortcut = 或按 { $key } 加 +、− 或 0
theme-legibility = 易讀性

# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } 比 1
theme-contrast-good = 良好
theme-contrast-too-faint = ⚠ 太淡
theme-contrast-minimum = 對比應至少為 4.5 比 1。

# { $accent } is a stable service descriptor key, not display text.
theme-accent-name =
    { $accent ->
        [orange] 橙色
        [yellow] 黃色
        [green] 綠色
        [teal] 藍綠色
        [blue] 藍色
        [violet] 紫羅蘭色
       *[pink] 粉紅色
    }

# { $gray } is a stable app descriptor key, not display text.
theme-gray-name =
    { $gray ->
        [black] 黑色
        [near-black] 近黑色
        [dark-gray] 深灰色
        [middle-gray] 中灰色
        [light-gray] 淺灰色
       *[white] 白色
    }

# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name =
    { $contrast ->
        [text-on-panels] 面板上的文字
        [secondary-text-on-panels] 面板上的次要文字
        [accent-on-panels] 面板上的強調色
       *[text-on-accent] 強調色上的文字
    }

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = 用於沒有其他合適位置的資訊，例如客戶或作業編號。請在圖庫的相片旁填寫。這些欄位也包含在 XMP 附屬檔案以及帶有全部中繼資料的匯出中。
custom-fields-library-unavailable = 圖庫無法使用。
custom-field-new-name-hint = 新欄位的名稱
custom-field-delete-hint = 刪除此欄位
custom-field-delete-disabled-hint = 有相片或範本正在使用或曾經使用此欄位。您只能重新命名。
custom-field-not-used = 未使用

# { $source } is the raw field namespace.
custom-field-not-used-from-source = 未使用，來自 { $source }

# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count } 張相片，來自 { $source }

# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = 目錄中未找到自訂欄位：{ $id }

# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = 仍有值或範本在使用此自訂欄位：{ $id }

# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = 目錄中未找到自訂中繼資料範本：{ $id }

# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = 此處已使用自訂中繼資料名稱 { $name }

# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = 自訂中繼資料無效：{ $technical-details }

# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = 經常相同的文字，例如某個客戶的文字。可以在圖庫的相片旁或匯入相片時使用範本。範本永遠不會取代已有的值。
custom-templates-add-field-first = 請先新增自訂欄位。
custom-template-name-hint = 客戶甲
custom-template-value-hint = 未填寫
custom-template-save = 儲存範本
custom-template-save-disabled-hint = 請輸入名稱，並至少為一個欄位輸入文字
custom-template-edit = 編輯…
custom-template-edit-hint = 變更此範本。相片保留其值
custom-template-delete-hint = 刪除此範本。相片保留其值
custom-template-new = 新增範本…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = 新評論署名所用的顯示名稱。變更名稱不會改變現有評論。該名稱只屬於此使用者和這台電腦；設定檔和匯出的設定檔案不包含它。如果您連接 Lumenark Hub，其他人會在那裡看到此名稱。
collaboration-name-title = 新評論的名稱
collaboration-save-name = 儲存名稱
collaboration-reset-os-name = 還原為系統名稱
collaboration-reset-os-name-hint = 重新使用這台電腦的使用者帳戶名稱
status-collaboration-name-os = 名稱已還原為系統帳戶名稱
status-collaboration-name-saved = 已儲存協作名稱
collaboration-name-error-empty = 評論無效：評論作者不能為空

# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = 評論無效：評論作者不能超過 { $max } 個字元
collaboration-name-error-control = 評論無效：評論作者包含不支援的控制字元

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name =
    { $action ->
        [undo] 復原
        [redo] 重做
        [copy-adjustments] 複製調整
        [paste-adjustments] 貼上調整
        [new-layer] 新增圖層
        [group-layers] 群組圖層
        [ungroup-layers] 取消圖層群組
        [duplicate-layer] 複製圖層
        [toggle-layer] 顯示或隱藏圖層
        [brush-size-down] 減小筆刷
        [brush-size-up] 增大筆刷
        [previous-photo] 上一張相片
        [next-photo] 下一張相片
        [show-before] 顯示修改前
        [toggle-compare] 比較修改前後
        [toggle-filmstrip] 底片條
        [toggle-mask-overlay] 遮罩疊加顯示
        [toggle-focus-points] 對焦點
        [show-camera-jpeg] 相機 JPEG
        [toggle-focus-mode] 專注模式
        [toggle-second-window] 第二視窗
        [tool-cursor] 游標工具
        [tool-crop] 裁切工具
        [tool-brush] 筆刷工具
        [tool-dodge-burn] 減淡和加深
        [tool-repair] 修復工具
        [tool-grey] 選取中性灰
        [show-grid] 格線
        [show-loupe] 放大
        [compare-photos] 比較兩張相片
        [select-all] 選擇所有相片
        [open-photo] 開啟相片
        [rating-0] 星級：無星
        [rating-1] 星級：1 星
        [rating-2] 星級：2 星
        [rating-3] 星級：3 星
        [rating-4] 星級：4 星
        [rating-5] 星級：5 星
        [flag-pick] 旗標：留用
        [flag-reject] 旗標：排除
        [flag-none] 旗標：無
        [label-red] 色標：紅色
        [label-orange] 色標：橙色
        [label-yellow] 色標：黃色
        [label-green] 色標：綠色
        [label-blue] 色標：藍色
        [label-purple] 色標：紫色
        [label-magenta] 色標：洋紅
        [capture] 使用相機拍攝相片
        [delete] 刪除（圖層、修復或相片）
        [cancel] 取消或關閉
        [import] 匯入相片
        [export] 匯出相片
       *[settings] 設定
    }

# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name =
    { $category ->
        [general] 一般
        [library] 圖庫
        [rating-flags-labels] 星級、旗標和色標
        [edit] 編輯
        [tools] 工具
        [layers] 圖層
       *[view] 檢視
    }

# { $context } is a stable shortcut-context key.
shortcut-context =
    { $context ->
        [library] 在圖庫中
        [develop] 在「編修」中
       *[everywhere] { "" }
    }
shortcut-search = 搜尋
shortcut-reset-all = 全部重設
shortcut-export-hint = 將快速鍵儲存為檔案，供另一台電腦使用
shortcut-same-key-hint = 同一個按鍵在圖庫和「編修」中可以執行不同的操作。
shortcut-nothing-found = 未找到任何內容
shortcut-press-key = 請按下一個鍵…
shortcut-no-key = 無按鍵
shortcut-no-binding = 無
shortcut-choose-key-hint = 點選以選擇另一個按鍵

# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = 同時用於{ $names }

# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } 已用於{ $names }。

# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = 之後{ $names }將沒有按鍵

# { $action } is the freshly rendered action label.
shortcut-conflict-take = 用於「{ $action }」
shortcut-choose-another-key = 選擇另一個按鍵

# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = 「{ $name }」

# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = 「{ $first }」和「{ $second }」

# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = 「{ $first }」和{ $rest }
shortcut-file-filter = 鍵盤快速鍵

# { $path } is the raw export destination.
status-shortcuts-exported = 已匯出到 { $path }
error-shortcuts-export = 無法匯出快速鍵：{ $technical-details }
status-shortcuts-imported = 已匯入快速鍵
error-shortcuts-import = 無法匯入快速鍵：{ $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = 自動
settings-screen-colors-hint = 您的螢幕可以顯示的顏色
settings-screen-colors-profile-button = 描述檔…
settings-screen-colors-profile-hint = 使用經過校準的螢幕的描述檔（ICC 檔案）
settings-screen-colors-each-screen = 每個螢幕都有自己的選擇。如要設定另一個螢幕，請先將 Lumenark 視窗移到該螢幕上。
settings-screen-colors-note =
    { $kind ->
        [from-display-p3] macOS 會為您的每個螢幕轉換顏色，因此無需選擇。Lumenark 以 Display P3 提供顏色，其包含的顏色多於 sRGB。
        [from-srgb-macos] macOS 會為您的每個螢幕轉換顏色，因此無需選擇。
        [from-srgb] 此螢幕已開啟 HDR 或自動色彩管理，因此由 Windows 轉換顏色。兩者都關閉後，會重新使用您自己的選擇。
        [own-choice] 這是您自己的選擇，與系統設定無關。
        [probably-from-srgb] 您的桌面環境會為螢幕轉換顏色，並要求使用 sRGB。只有在確定您的桌面環境不會轉換時，才選擇其他選項。
        [no-profile] 系統中沒有為此螢幕設定色彩描述檔，因此使用 sRGB。
        [unusable] 無法使用系統中設定的色彩描述檔，因此使用 sRGB。
       *[system-profile] 使用系統中為此螢幕設定的色彩描述檔。
    }

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = 顯示比白色更亮的亮部
screens-hdr-problem =
    { $kind ->
        [no-brighter] 此螢幕無法顯示比白色更亮的內容。
        [off-windows] 此螢幕沒有 HDR，或 HDR 已在 Windows 設定的「系統」>「螢幕」中關閉。
        [needs-wayland] 在 Linux 上，此功能需要使用 Wayland 的桌面環境，例如 GNOME 48 或 KDE Plasma 6.3 及更高版本。
        [desktop-unsupported] 您的桌面環境不支援此功能。需要 GNOME 48 或 KDE Plasma 6.3 及更高版本。
        [driver-too-old] 此螢幕的 HDR 已關閉，或顯示卡驅動程式過舊。需要 Mesa 25.1 及更高版本，或較新的 NVIDIA 驅動程式。
       *[off-system] HDR 已在系統設定的「顯示器」中關閉，或螢幕沒有 HDR。
    }
screens-hdr-peak-label = 螢幕的最亮亮部
screens-hdr-peak-unknown = 未知
screens-hdr-peak-nits = { $peak } 尼特
screens-hdr-peak-hint = 您的桌面環境沒有提供此資訊。請檢視螢幕的技術資料，例如 DisplayHDR 600 為 600。
screens-hdr-headroom-note = 亮部最高可達白色亮度的 { $headroom } 倍。螢幕校樣、縮圖和用於普通螢幕的檔案沒有更亮的亮部。

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = 無法使用螢幕的色彩描述檔：{ $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = 由桌面環境決定
screens-second-screen-missing = { $screen }，未連接
screens-second-screen-label = { $name }（{ $connector }）
screens-second-screen-size = { $screen }，{ $width } × { $height }
screens-second-screen-hint = 視窗開啟時會佔滿此螢幕
status-second-screen-disconnected = 第二視窗所在的螢幕已中斷連線

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = 在另一個螢幕的視窗中顯示相片
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = 第二視窗 – Lumenark
error-second-window-update = 無法更新第二視窗：{ $technical-details }
screens-second-window-full-screen-hint = 無邊框
screens-second-window-full-screen = 全螢幕
screens-second-window-leave-full-screen = 結束全螢幕

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use =
    { $use ->
        [nothing] 無
        [size] 大小
        [strength] 強度
       *[both] 大小和強度
    }
pen-pressure-use-hint = 筆壓增大時改變的內容。已完成的筆觸保持不變。
pen-settings-brush-title = 筆刷
pen-settings-pressure-changes = 筆壓改變
pen-settings-feel = 手感
pen-settings-feel-soft = 柔軟
pen-settings-feel-firm = 堅硬
pen-settings-feel-hint = 需要用多大的力。按兩下可還原為中間值。
pen-settings-smallest-size = 最小大小
pen-settings-smallest-size-hint = 筆壓很輕時筆刷的大小
pen-settings-smallest-size-disabled = 筆壓不會改變大小
pen-settings-smallest-strength = 最小強度
pen-settings-smallest-strength-hint = 筆壓很輕時筆刷的強度
pen-settings-smallest-strength-disabled = 筆壓不會改變強度
pen-settings-smooth-strokes = 平滑筆觸
pen-settings-smooth-strokes-hint = 減輕手抖的影響。線條會稍晚跟隨手寫筆。
pen-settings-try-title = 試用手寫筆
pen-settings-second-window-title = 第二視窗
pen-settings-touch-title = 觸控
pen-settings-fingers-move = 用手指移動和縮放相片
pen-settings-fingers-move-hint = 否則手指用於繪製。使用手寫筆時會忽略手掌。
pen-settings-found-tablets-title = 找到的繪圖板
pen-settings-tablet-keys-title = 繪圖板的按鍵和轉盤

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help =
    { $platform ->
        [windows] 未找到繪圖板。在 Windows 上，手寫筆的使用方式與滑鼠相同；筆壓需要在繪圖板驅動程式中開啟「Windows Ink」。
        [macos] 未找到繪圖板。在 macOS 上，Lumenark 尚不能讀取手寫筆；其使用方式與滑鼠相同。
       *[other] 未找到繪圖板。在 Wayland 上，桌面環境必須支援繪圖板通訊協定。在 X11 上，手寫筆的使用方式與滑鼠相同。如果桌面環境的設定中沒有顯示繪圖板，驅動程式可能將手寫筆作為滑鼠提供。
    }
pen-device-capabilities =
    { $capabilities ->
        [none] 未報告任何功能
        [pressure] 筆壓
        [tilt] 傾斜
        [eraser] 橡皮擦
        [pressure-tilt] 筆壓、傾斜
        [pressure-eraser] 筆壓、橡皮擦
        [tilt-eraser] 傾斜、橡皮擦
       *[pressure-tilt-eraser] 筆壓、傾斜、橡皮擦
    }
pen-now-label = 手寫筆目前狀態：
pen-now-away = 離開
pen-now-tip = 筆尖
pen-now-eraser = 橡皮擦
pen-button-name =
    { $button ->
        [tip] 筆尖
        [lower] 下方按鈕
       *[upper] 上方按鈕
    }
pen-now-buttons-one = （{ $first }）
pen-now-buttons-two = （{ $first }、{ $second }）
pen-now-buttons-three = （{ $first }、{ $second }、{ $third }）

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = 請在此處繪製。不會變更任何相片。
pen-trial-clear = 清除
pen-trial-pressure = 筆壓 { $percent }%
pen-trial-no-pressure = 未偵測到筆壓
pen-no-pressure-help =
    { $platform ->
        [windows] 這是滑鼠，或沒有筆壓的手寫筆。如果是手寫筆，請在繪圖板驅動程式的設定中開啟「Windows Ink」。
        [macos] 在 macOS 上，Lumenark 尚不能讀取手寫筆的筆壓。
       *[other] 這是滑鼠，或沒有筆壓的手寫筆。Lumenark 可以在 Wayland 上讀取筆壓，但在 X11 上尚不能。如果桌面環境的設定中沒有顯示繪圖板，驅動程式可能將手寫筆作為滑鼠提供。
    }

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools =
    { $tools ->
        [with-pen] 在該處使用手寫筆時
        [always] 始終
       *[never] 從不
    }
pen-tablet-move-photo-hint = 移動相片
pen-tablet-brush-hint = 繪製圖層的遮罩
pen-tablet-erase-hint = 從遮罩擦除
pen-tablet-slider-size = 大小
pen-tablet-slider-strength = 強度
pen-tablet-mask-hint = 將所選圖層的遮罩顯示為紅色

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = 顯示同一張相片，用於繪圖螢幕或任何其他螢幕。桌面必須延伸主螢幕，而不是鏡像。
pen-second-window-screen = 螢幕
pen-second-window-tools = 工具
pen-second-window-tools-hint = 第二視窗中的筆刷、橡皮擦和修復
pen-second-window-side-label = 工具所在的一側
pen-second-window-side-left = 左
pen-second-window-side-right = 右
pen-second-window-open-with-app = 如果螢幕已連接，隨應用程式一起開啟
pen-second-window-open-with-app-disabled = 請先選擇螢幕
pen-second-window-show-pen = 在主視窗中也顯示手寫筆
pen-second-window-main-follows = 主視窗顯示相片的相同區域
pen-second-window-main-follows-hint = 在第二視窗中縮放和移動時，主視窗也會同步
pen-second-window-close = 關閉第二視窗
pen-second-window-open = 開啟第二視窗

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use =
    { $use ->
        [nothing] 無
        [brush-size] 筆刷大小
        [brush-strength] 筆刷強度
        [zoom] 縮放
        [photos] 下一張和上一張相片
       *[history] 重做和復原
    }
pen-no-keys-help =
    { $platform ->
        [linux] 桌面環境沒有報告按鍵或轉盤。在 Wayland 上，只有桌面環境能識別繪圖板，且其設定中沒有為它們指定其他用途時，才會報告。如果驅動程式為它們傳送鍵盤快速鍵，請在驅動程式中選擇，並在此處檢視或變更：
       *[other] 在此系統上，繪圖板的驅動程式會為其按鍵和轉盤傳送鍵盤快速鍵。請在驅動程式中選擇，並在此處檢視或變更：
    }
pen-tablet-keys-shortcuts-button = 快速鍵…
pen-tablet-keys-hint = 按下按鍵或轉動轉盤，即可在此處找到它。在此期間它們不會執行其他操作。
pen-tablet-fallback-name = 繪圖板
pen-dial-kind-name =
    { $kind ->
        [dial] 轉盤
        [ring] 觸控環
       *[strip] 觸控條
    }
pen-dial-kind-name-numbered =
    { $kind ->
        [dial] 轉盤 { $number }
        [ring] 觸控環 { $number }
       *[strip] 觸控條 { $number }
    }
pen-key-name = 按鍵 { $number }
pen-key-action-nothing = 無

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name =
    { $capability ->
        [denoise] 減少雜訊
        [sharpen] 銳利化
        [super-resolution] 超解析度
        [subject-masking] 主體遮罩
        [sky-masking] 天空濛版
        [background-masking] 背景遮罩
        [auto-tagging] 自動新增關鍵字
        [culling-assist] 選片輔助
        [content-aware-remove] 內容識別移除
        [natural-language-edit] 自然語言編輯
       *[other] { $capability }
    }
ai-feature-suggest-keywords = 建議關鍵字
ai-provider-choice =
    { $provider ->
        [ollama-local] 使用 Ollama
        [mistral-cloud] 使用 Mistral AI ☁
        [claude-cloud] 使用 Anthropic Claude ☁
        [openai-compatible] 使用其他伺服器（相容 OpenAI）☁
       *[other] { $provider }
    }
ai-provider-off = 關閉
ai-settings-empty-hint = 在圖庫中使用「建議關鍵字」即可新增建議的關鍵字。
ai-introduction-ollama = Ollama 是一款在您的電腦上執行 AI 模型的免費應用程式。請從 ollama.com 安裝，然後安裝一個能夠辨識相片的模型，例如 llava。
ai-introduction-mistral = 您需要法國公司 Mistral AI 的帳戶，以及來自 console.mistral.ai 的 API 金鑰。Mistral AI 可能會對每張相片收費。
ai-introduction-anthropic = 您需要美國公司 Anthropic 的帳戶，以及來自 platform.claude.com 的 API 金鑰。Anthropic 會對每張相片收費。模型 claude-haiku-5-5 的費用遠低於預設模型。
ai-introduction-openai-compatible = OpenAI 和許多其他供應商，以及在您自己的電腦上執行的程式，例如 LM Studio。大多數供應商需要 API 金鑰，並對每張相片收費。
ai-settings-address = 位址
ai-settings-model = 模型
ai-settings-endpoint-hint = 例如 https://api.openai.com/v1
ai-settings-model-hint = 能夠辨識相片的模型
ai-permission-local = 相片留在這台電腦上。
ai-permission-remote = ☁ 相片會傳送到 { $server }
ai-permission-explanation = 僅在您請求關鍵字，或您在下方允許的助理請求時才會傳送。傳送的是縮小的副本，不包含位置和其他中繼資料。保留多長時間由供應商決定。
ai-permission-allow = 允許將相片傳送到那裡
ai-permission-assistants = 助理也可以將相片傳送到那裡
ai-permission-assistants-hint = 適用於您在「助理」中連接的助理。由助理選擇相片，供應商可能會對每張相片收費
ai-api-key-label = API 金鑰
ai-api-key-temporary = ✔ 保留到您關閉 Lumenark 為止
ai-api-key-keychain = ✔ 已儲存在這台電腦的鑰匙圈中
ai-api-key-remove = 移除金鑰
ai-api-key-save = 儲存金鑰
ai-check-connection = 檢查連線
ai-check-no-photo-hint = 不會傳送相片

# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health =
    { $works-kind ->
        [healthy] { "✔ " }
       *[unavailable] { "" }
    }{ $health-kind ->
        [ready] 可以使用模型 { $model }
        [reachable-unknown] 可以連接 { $provider }，但它沒有說明是否提供 { $model }
        [model-missing] { $provider } 沒有模型 { $model }
        [model-cannot-see] 模型 { $model } 無法識別相片
        [ollama-status] Ollama 傳回狀態 { $status }
        [ollama-missing]
            Ollama 沒有模型 { $model }。請使用以下指令安裝：ollama pull { $model }{ "\u000A" }已安裝的模型：{ $installed-kind ->
                [none] 無
               *[present] { $installed }
            }
       *[raw] { $technical-details }
    }
ai-choose-provider-first = 請先在設定中選擇建議關鍵字的方式
ai-allow-photos-first = 請先在設定中允許將相片傳送給供應商
ai-no-catalog-open = 未開啟目錄

# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error =
    無法建議關鍵字：{ $problem-kind ->
        [none] { "" }
       *[present] { $problem }
    }
ai-key-remove-failed =
    無法從鑰匙圈刪除 API 金鑰：{ $kind ->
        [missing] API 金鑰不在這台電腦上。請在設定中重新輸入
        [locked] 這台電腦的鑰匙圈已鎖定或無法使用
        [not-working] 這台電腦的鑰匙圈無法工作
       *[raw] { $technical-details }
    }

# Stable app-owned configuration and keychain failures.
ai-config-enter-address = 請先輸入位址
ai-config-invalid-address = 這不是位址
ai-config-invalid-endpoint = { $endpoint } 不是位址
ai-config-enter-model = 請輸入能夠辨識相片的模型的名稱
ai-config-invalid-model = 這不是模型的名稱
ai-config-enter-api-key = 請先輸入您的 API 金鑰
ai-config-insecure-api-key-address = 位址必須以 https:// 開頭，否則其他人可能會讀取 API 金鑰
ai-config-invalid-api-key-characters = API 金鑰包含無效字元
ai-config-provider-not-set-up = 尚未設定供應商 { $provider }
ai-keychain-missing = API 金鑰不在這台電腦上。請在設定中重新輸入
ai-keychain-locked = 這台電腦的鑰匙圈已鎖定或無法使用
ai-keychain-not-working = 這台電腦的鑰匙圈無法工作
ai-keychain-raw = { $technical-details }
ai-error-no-photo = 沒有相片

# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error =
    { $kind ->
        [timeout] { $server } 未及時回應
        [unreachable] 無法連接 { $server }。請檢查位址和網際網路連線
        [too-much-data] { $server } 傳送的資料過多
        [no-usable-answer] { $provider } 沒有傳回可用的回答
        [declined] { $provider } 拒絕處理這張相片
        [key-required] { $provider } 需要 API 金鑰。請在設定中輸入
        [key-rejected] { $provider } 不接受此 API 金鑰。請在設定中檢查
        [no-credit]
            您在 { $provider } 的帳戶沒有餘額{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [not-allowed]
            { $provider } 不允許使用您的 API 金鑰執行此操作{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [model-or-address-wrong]
            { $provider } 沒有模型 { $model }，或位址有誤{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [too-many-requests]
            { $provider } 收到的請求過多，或您的餘額已用完{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [moved] { $provider } 的位址已變更。請在設定中輸入新位址
        [server-problem]
            { $provider } 目前出現問題（{ $status }）{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [rejected-photo]
            { $provider } 拒絕了這張相片（{ $status }）{ $detail-kind ->
                [none] { "" }
               *[present] ：{ $technical-details }
            }
        [ollama-health-unreachable] 無法透過 { $endpoint } 連接 Ollama。請從 ollama.com 安裝並啟動
        [ollama-health-invalid-response] Ollama 的回應無效：{ $technical-details }
        [ollama-generate-unreachable] 無法透過 { $endpoint } 連接 Ollama：{ $technical-details }。`ollama serve` 是否正在執行？
        [ollama-model-missing] Ollama 錯誤 { $status }：{ $technical-details }
        [ollama-provider-status] Ollama 錯誤 { $status }：{ $technical-details }
        [ollama-invalid-json] Ollama 返回的 JSON 無效：{ $technical-details }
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
    供應商「{ $provider }」不支援此功能：{ $capability ->
        [denoise] 減少雜訊
        [sharpen] 銳利化
        [super-resolution] 超解析度
        [subject-masking] 主體遮罩
        [sky-masking] 天空濛版
        [background-masking] 背景遮罩
        [auto-tagging] 自動新增關鍵字
        [culling-assist] 選片輔助
        [content-aware-remove] 內容識別移除
        [natural-language-edit] 自然語言編輯
       *[other] { $capability }
    }
ai-error-no-keywords = 回答中沒有關鍵字
ai-error-cancelled = 操作已取消
ai-error-no-provider =
    沒有為此功能指定供應商：{ $capability ->
        [denoise] 減少雜訊
        [sharpen] 銳利化
        [super-resolution] 超解析度
        [subject-masking] 主體遮罩
        [sky-masking] 天空濛版
        [background-masking] 背景遮罩
        [auto-tagging] 自動新增關鍵字
        [culling-assist] 選片輔助
        [content-aware-remove] 內容識別移除
        [natural-language-edit] 自然語言編輯
       *[other] { $capability }
    }

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = 請等待其他相片完成，或停止尋找關鍵字
ai-keyword-start = 正在使用 { $provider } 為 { $count } 張相片尋找關鍵字…
ai-tag-summary =
    { $tagged-kind ->
        [zero] 未新增關鍵字
       *[nonzero] 已為 { $tagged } 張相片新增關鍵字
    }{ $stopped-kind ->
        [stopped] ，並在全部 { $total } 張完成之前停止
       *[running] { "" }
    }{ $problem-kind ->
        [none] { "" }
       *[present] 。{ $failed } 張相片失敗：{ $problem }
    }
ai-keyword-progress-hint = 正在使用 { $provider } 尋找關鍵字
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = 相片會傳送到 { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = 助理所做的變更
assistant-log-description = 助理在此圖庫中所做的操作，最新的在最前面。相片的編輯可以在「編修」中復原。
assistant-log-read-error = 無法讀取變更：{ $technical-details }
assistant-log-empty = 助理尚未變更任何內容
assistant-log-only-last = 僅顯示最近的 { $count } 項。
assistant-log-title =
    { $tool ->
        [rating] 星級
        [color-label] 色標
        [flag] 旗標
        [keywords] 關鍵字
        [new-folder] 新增資料夾
        [custom-fields] 自訂欄位
        [preset] 預設集
        [new-layer] 新增圖層
        [layer] 圖層
        [import-started] 匯入已開始
        [import-stopped] 匯入已停止
        [import-ended] 匯入已結束
        [asked-for-keywords] 已請求關鍵字
        [ai-keywords] AI 關鍵字
        [ai-denoise] AI 減少雜訊
        [server-settings] 伺服器設定
       *[other] { $tool }
    }
assistant-log-title-value =
    { $tool ->
        [rating] 星級：{ $value }
        [color-label] 色標：{ $value }
        [flag] 旗標：{ $value }
        [keywords] 關鍵字：{ $value }
        [new-folder] 新增資料夾：{ $value }
        [preset] 預設集：{ $value }
        [new-layer] 新增圖層：{ $value }
        [layer] 圖層：{ $value }
        [import-started] 匯入已開始：{ $value }
        [import-ended] 匯入已結束：{ $value }
        [asked-for-keywords] 已請求關鍵字：{ $value }
        [ai-keywords] AI 關鍵字：{ $value }
        [ai-denoise] AI 減少雜訊：{ $value }
       *[other] { $tool }：{ $value }
    }
assistant-log-outcome =
    { $outcome ->
        [started] 尚未完成
        [partial] 僅部分成功
        [error] 失敗
        [rejected] 已拒絕，未做任何變更
        [unknown] 已中斷，可能已變更部分內容
       *[other] { $outcome }
    }
assistant-log-photos-more = { $count } 張或更多相片
assistant-log-show = 顯示
assistant-log-show-hint = 在圖庫中選擇這些相片
assistant-log-disabled-import = 請先完成匯入或比較
assistant-log-disabled-missing = 圖庫中已沒有這些相片
assistant-log-no-photos = 沒有相片
assistant-log-details = { $tool }{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = 由您或您認識的人執行的伺服器，用於畫廊和共享專案。沒有它，Lumenark 也可以完整使用。
hub-settings-toggle = 使用 Lumenark Hub
hub-status-waiting = 正在等待 Hub…
hub-field-server = 伺服器
hub-field-port = 連接埠
hub-address-https-hint = Lumenark 使用 HTTPS 連接。如果不知道連接埠，請留空。
hub-button-connect = 連接
hub-setup-found = ✔ 已找到 Hub { $version }。您要如何連接這台電腦？
hub-setup-kind-first = 這是新的 Hub
hub-setup-kind-add = 我有另一台電腦
hub-setup-kind-join = 我收到了邀請
hub-setup-kind-recover = 我失去了所有電腦
hub-setup-desc-first = 這台電腦將成為該 Hub 的第一台電腦。您會獲得一個復原碼，請將其儲存在安全的地方。
hub-setup-desc-add = 請在已連接的電腦上開啟此頁面，選擇「新增電腦」，然後在此處輸入代碼。之後，這台電腦將擁有您的所有權限。
hub-setup-desc-join = 請輸入他人為其專案提供給您的代碼。代碼只能使用一次，有效期為 15 分鐘。
hub-setup-desc-recover = 請輸入您的復原碼。您的所有其他電腦都會失去存取權限。代碼只能使用一次，之後您會獲得新的代碼。
hub-field-recovery-code = 復原碼
hub-field-code = 代碼
hub-field-computer-name = 這台電腦的名稱
hub-field-your-name = 您的姓名
hub-field-your-name-hint = 其他人可以看到
hub-button-set-up = 設定 Hub
hub-button-connect-computer = 連接這台電腦
hub-button-join-project = 加入專案
hub-button-recover = 重新取得存取權限
hub-connected-server = 伺服器：{ $server }
hub-button-change-server = 變更…
hub-status-connected = ✔ 已連接，版本 { $version }
hub-guest-description = 此 Hub 屬於其他人。您可以參與其專案，但不能共享自己的專案或發布畫廊。
hub-computers-guest = 您有存取權限的電腦：
hub-computers-owner = 有存取權限的電腦：
hub-computer-since = 自 { $date } 起
hub-computer-this = 這台電腦
hub-warning-lost-code = 由於包含復原碼的 Hub 回應已遺失，您沒有有效的復原碼。請建立新的代碼，以免失去存取權限。
hub-button-add-computer = 新增電腦
hub-button-add-computer-hint = 如果是其他人，請共享專案並在專案中邀請對方
hub-button-new-recovery-code = 新的復原碼…
hub-button-new-recovery-code-hint = 用於您找不到復原碼，或他人已看到復原碼的情況
hub-button-disconnect = 中斷這台電腦的連線
hub-button-disconnect-local = 中斷連線而不通知 Hub
hub-button-disconnect-local-hint = 從這台電腦刪除金鑰。Hub 仍會列出這台電腦，直到您在另一台電腦上將其移除
hub-pairing-code-label = 請在另一台電腦上輸入此代碼：
hub-pairing-code-expiry = 只能使用一次，{ $minutes } 分鐘內有效。
hub-pairing-code-warning = 僅用於您自己的電腦：任何擁有此代碼的人都會獲得您的所有權限。
hub-question-remove-title = 要移除「{ $name }」嗎？
hub-question-remove-text = 它會立即失去對 Hub 的存取權限。其中的相片和編輯會保留。
hub-question-disconnect-title = 要中斷這台電腦的連線嗎？

# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text =
    這台電腦會失去對 Hub 的存取權限。您的相片和編輯會留在這裡。{ $only-kind ->
        [only] 這是唯一有存取權限的電腦，因此您只能使用復原碼重新連接。
       *[other] { "" }
    }
hub-question-change-server-title = 要變更伺服器嗎？
hub-question-change-server-text = 另一個伺服器需要單獨設定，共享專案會停止同步。這台電腦會保留對目前伺服器的存取權限。如果不希望這樣，請先中斷連線。
hub-question-new-recovery-code-title = 要建立新的復原碼嗎？
hub-question-new-recovery-code-text = 您現有的復原碼會立即失效。所有電腦都會保留其存取權限。
hub-button-disconnect-confirm = 中斷連線
hub-button-create-confirm = 建立
hub-recovery-code-title = 請儲存您的復原碼
hub-recovery-code-description = 如果您失去了所有電腦，此代碼是重新存取您的 Hub 的唯一途徑。之前的代碼已失效。此代碼不會再次顯示，Lumenark 也不會儲存它。
hub-recovery-code-saved-toggle = 我已將代碼儲存在安全的地方
hub-button-done = 完成
hub-status-disconnected = 這台電腦已與 Hub 中斷連線
hub-status-disconnected-removal = 已中斷連線。請在另一台電腦上也將這台電腦從清單中移除
hub-status-connected-success = 這台電腦已連接到 Hub

# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }。操作可能已經成功，請重試
hub-problem-name-not-saved = Hub 未收到您的名稱。請重新儲存。{ $problem }
hub-problem-key-refused-access-lost = Hub 不再接受這台電腦的金鑰。請重新連接。您的相片和編輯仍在這裡

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address =
    { $kind ->
        [empty] 請輸入伺服器的位址
        [invalid] 「{ $server }」不是伺服器的位址
        [has-credentials] 位址不能包含使用者名稱或密碼
        [has-extra] 請只輸入伺服器，例如 { $host }，不要輸入其後的內容
        [needs-https] Lumenark 僅使用 HTTPS 連接，否則網路中的其他人可能會讀取金鑰。Hub 需要憑證
        [invalid-port] 連接埠必須在 1 到 65535 之間
       *[other] { $kind }
    }

# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection =
    { $kind ->
        [disconnected] { $server } 已中斷連線
        [certificate] 這台電腦不信任 { $server } 的憑證。請在作業系統中安裝該憑證，或檢查位址
        [timeout] { $server } 未及時回應
        [unreachable] 無法連接 { $server }。請檢查位址和網路連線
       *[raw] { $technical-details }
    }
hub-error-not-a-hub = { $server } 上沒有 Lumenark Hub。請檢查位址和連接埠
hub-error-hub-is-newer = 此 Hub 對於這個版本的 Lumenark 來說太新。請更新 Lumenark（Hub { $version }）
hub-error-hub-is-older = 此 Hub 對於這個版本的 Lumenark 來說太舊。請更新 Hub（Hub { $version }）
hub-error-key-refused = Hub 不再接受這台電腦的金鑰。請重新連接
hub-error-already-set-up = 此 Hub 已設定。請使用已連接電腦上的代碼新增這台電腦
hub-error-invalid-code = 代碼有誤、已被使用或已過期。請索取新的代碼
hub-error-not-allowed = 您沒有執行此操作的權限。請聯絡 Hub 的所有者
hub-error-needs-https = Hub 不接受未使用 HTTPS 的連接
hub-error-busy = Hub 收到的請求過多。請在 { $seconds } 秒後重試
hub-error-not-found = Hub 中已沒有該內容
hub-error-access-ended = 您已無權存取此專案
hub-error-not-ready = 檔案尚未到達 Hub
hub-error-too-large = Hub 不接受這種大小的檔案
hub-error-refused = Hub 無法執行此操作：{ $technical-details }
hub-error-hub = Hub 出現問題：{ $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = 外掛可新增效果，您可以將其作為圖層使用。外掛無法讀取您的檔案或使用網路。
plugin-install = 安裝…
plugin-install-hint = 選擇 .wasm 檔案
plugin-none-installed = 未安裝外掛。

# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }：{ $technical-details }

# name is the raw manifest name supplied by the plugin.
plugin-status-installed = 已安裝外掛「{ $name }」
plugin-status-updated = 已更新外掛「{ $name }」
plugin-effect-menu = 效果
plugin-effect-menu-empty = 效果來自外掛

# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = 此效果無法工作：{ $technical-details }。相片在沒有此效果的情況下顯示。如要匯出相片，請隱藏此圖層。

# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name }（{ $id }）
plugin-error-change-effect = 無法變更效果：{ $technical-details }
plugin-enabled-hint = 是否可以使用此外掛
plugin-remove-confirmation = 之後，使用此效果的相片在顯示時不會有該效果。只有隱藏該圖層才能匯出這些相片。
plugin-remove-confirm = 移除外掛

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
plugin-file-filter = 外掛

# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }

# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }

# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = 無法使用此外掛：這不是 Lumenark 的外掛
plugin-error-manifest = 無法使用此外掛：外掛的描述有誤：{ $technical-details }
plugin-error-too-new = 無法使用此外掛：外掛需要更新版本的 Lumenark
plugin-error-access = 無法使用此外掛：外掛要求存取 Lumenark 不允許的內容：{ $technical-details }
plugin-error-incomplete = 無法使用此外掛：外掛不完整：{ $technical-details }
plugin-error-damaged = 無法使用此外掛：外掛已損壞：{ $technical-details }
plugin-error-too-slow = 無法使用此外掛：外掛耗時過長
plugin-error-stopped = 無法使用此外掛：外掛因錯誤而停止：{ $technical-details }
