# lumenark: tag = ja
# lumenark: autonym = 日本語
# lumenark: script = Jpan
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark（開発版）

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark を終了します：{ $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = 準備完了
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = 低速な CPU レンダラーを使用中（{ $technical-details }）
status-without-effect = 効果「{ $name }」を使用できません：{ $technical-details }
error-folder-open = フォルダーを開けませんでした：{ $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = バージョン { $version }
settings-label = 設定
shortcut-hint = { $action }（{ $shortcut }）
menu-settings = 設定…
menu-plugins = プラグイン…
menu-galleries = ギャラリー…
menu-shared-projects = 共有プロジェクト…
menu-import-history = インポート履歴…
menu-assistant-changes = アシスタントによる変更…
menu-catalog-backup = カタログのバックアップ…
menu-about = Lumenark について…
menu-exit = 終了
menu-tooltip = メニュー
module-library = ライブラリ
module-develop = 現像
module-export = 書き出し
module-print = プリント
module-export-hint-library = 先に書き出す写真を選択してください
module-export-hint-photo = 先に写真を開いてください
about-title = Lumenark について
about-credits = クレジット
about-license = ライセンス：
about-home-page = ホームページ
device-lost-saved = グラフィックカードが応答を停止したため、Lumenark を終了します。編集内容は保存されました。Lumenark を再起動してください。
device-lost-unsaved = グラフィックカードが応答を停止したため、Lumenark を終了します。最新の編集を保存できませんでした。Lumenark を再起動してください。
exit-save-error = 最新の編集を保存できませんでした：{ $technical-details }
status-photo-count = { $count } 枚の写真
status-video-opened = 動画をデフォルトのプレイヤーで開いています
error-video-play = 動画を再生できませんでした：{ $technical-details }
error-thumbnail-create = サムネイルを作成できませんでした：{ $technical-details }
error-catalog-read = カタログを読み込めませんでした：{ $technical-details }
status-other-edits = { $author } さんもこの写真を編集しました。それらの編集は履歴にあります
status-other-edits-assistant = アシスタントもこの写真を編集しました。それらの編集は履歴にあります
status-edits-saved-again = 編集の保存を再開しました
error-edits-save-retry = 編集を保存できませんでした。再試行します：{ $technical-details }
status-shared-photo-read-only = 共有プロジェクトのこの写真は編集できません。編集するには仮想コピーを作成してください
error-edits-read = 編集を読み込めませんでした：{ $technical-details }
error-soft-proof = ソフトプルーフがオフです：{ $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = ライブラリを確認中…
recovery-repairing = ライブラリを修復中です。数分かかる場合があります…
recovery-replacing = ライブラリを開いています…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] 詳細: このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] 詳細: バックアップが見つかりません：{ $path }
    [damaged-copy] 詳細: コピーが元のファイルと異なります
    [catalog-unsupported-version] 詳細: カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] 詳細: カタログが見つかりません：{ $path }
    [catalog-in-use] 詳細: カタログは使用中です
    [catalog-damaged] 詳細: カタログが破損しています：{ $technical-details }
   *[raw] 詳細: { $technical-details }
}
recovery-damaged-title = ライブラリが破損しています
recovery-damaged-text = ライブラリと編集を含むファイルの一部を読み込めません。写真には影響ありません。Lumenark が修復を試みることができ、破損したファイルは保持されます。
recovery-damaged-open = 修復せずに続行することもできますが、写真が欠落したり、破損が悪化したり、今行う変更が失われる可能性があります。
recovery-wait = 修復するには、インポート、エクスポート、その他のタスクが終了するまで待ってください。
recovery-repair = 修復を試みる
recovery-show-backups = バックアップを表示…
recovery-not-now = 今はしない
recovery-close = Lumenark を終了
recovery-try-again = 再試行
recovery-incomplete-title = ライブラリは部分的にしか修復できません
recovery-saved-photos = { $count } 枚の写真を救済できます。
recovery-lost-photos = ライブラリから少なくとも { $count } 枚の写真が失われました。ファイルには影響なく、再度インポートできます。
recovery-lost-edits = { $count } 枚の写真が以前の編集に戻るか、編集がなくなります。
recovery-lost-others = 少なくとも { $count } 件の他のエントリが失われました。履歴のステップ、フォルダー、キーワードなどです。
recovery-left-projects = 共有プロジェクトは切断されるため、他の人のために何も削除されません。再度参加できます。
recovery-lost-files = 失われた写真のファイル
recovery-copy-files = リストをコピー
recovery-backup = 最新の正常なバックアップは { $time } のもので、{ $count } 枚の写真があります。
recovery-no-backup = バックアップフォルダーに正常なバックアップがありません。
recovery-kept = どちらを選択しても、破損したファイルは保持されます。
recovery-use-repaired = 修復されたライブラリを使用
recovery-restore = このバックアップを復元
recovery-failed-title = ライブラリを修復できません
recovery-empty = 空のライブラリで開始…
recovery-empty-title = 空のライブラリで開始しますか？
recovery-empty-text = 写真は元の場所に残り、再度インポートできます。新しいライブラリには編集、評価、フォルダー、キーワードがありません。破損したファイルは保持されます。
recovery-empty-accept = 空で開始
recovery-status-repaired = ライブラリは修復され、損失は見つかりませんでした。{ $count } 枚の写真があります。破損したファイルは { $path } として保持されます
recovery-status-replaced = ライブラリの準備ができました。破損したファイルは { $path } として保持されます

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = 設定
settings-page-general = 一般
settings-page-appearance = 外観
settings-page-import = インポート
settings-page-metadata = メタデータ
settings-page-collaboration = コラボレーション
settings-page-color = 画面とプリント
settings-page-pen = ペンとタブレット
settings-page-export = 書き出し
settings-page-codecs = コーデック

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] 内蔵
    [installed] インストール済み
    [fallback] 互換性フォールバック
    [not-offered] 提供なし
   *[missing] 不足
}
codec-operation = { $operation ->
    [opening] 開く
   *[exporting] 書き出す
}
codec-provider-built-in = 内蔵
codec-provider-original-file-copy = 元ファイルのコピー
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = 同梱の { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC 写真には HEVC デコーダー付きの libheif が必要です。Fedora では RPM Fusion から libheif-freeworld を、Ubuntu と Debian では libheif1 と libheif-plugin-libde265 をインストールしてください。その後、アプリを再起動してください
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] 常に利用可能
    [installed] インストール済み
    [jxl-installed] インストール済み。アニメーション、CMYK、スポットカラーはサポートされていません
    [avif-installed] インストール済み。10-bit HDR 書き出しは同梱のエンコーダーを使用します
    [avif-fallback] 互換性フォールバック：システムの AV1 エンコーダーが見つかりません。10-bit HDR 書き出しは常に同梱のエンコーダーを使用します
    [dng-copy] DNG 書き出しは元ファイルをコピーします
    [not-offered] この操作は提供されていません
    [jxl-export-not-offered] JPEG XL 書き出しは提供されていません
    [heic-export-not-offered] HEIC 書き出しは提供されていません
    [raw-export-not-offered] RAW 書き出しは提供されていません。JPEG、PNG、TIFF、WebP、または AVIF に書き出してください
    [video-opening-not-offered] 動画は写真の隣に保存され、他のプログラムで再生されます
   *[video-export-not-offered] 動画の書き出しは提供されていません
}
codec-format-video = 動画
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG、PNG、TIFF、RAW 写真は内蔵されています。HEIC、AVIF、WebP、JPEG XL はこのコンピューターにインストールされたコーデックライブラリを使用するため、開けるものはインストールされているものによって異なります。Apple ProRAW は Lumenark 内に独自の JPEG XL デコーダーを持っており、libjxl は不要です。コーデックをインストールした後、「再スキャン」を押してください。
codec-settings-rescan = 再スキャン
codec-settings-rescan-hint = コーデックライブラリを再読み込みします（インストール後など）
codec-settings-rescan-status = コーデックライブラリを再スキャンしました
codec-settings-format-header = フォーマット
codec-settings-operation-header = 操作
codec-settings-status-header = ステータス
codec-settings-provider-header = プロバイダーとガイダンス
settings-page-backup = バックアップ
settings-page-ai = AI
settings-page-plugins = プラグイン
settings-page-shortcuts = ショートカット
settings-metadata-creator = 制作者と著作権
settings-metadata-custom-fields = カスタムフィールド
settings-metadata-custom-templates = カスタムフィールドのテンプレート
settings-metadata-sidecars = XMP サイドカー
settings-color-screen = 画面の色
settings-color-hdr = ハイダイナミックレンジ
settings-color-soft-proof = ソフトプルーフ
settings-export-defaults-hint = これらは書き出しと同じ選択肢です。プリセットなしで書き出すすべての写真に使用されます。
language-title = 言語
language-system-default = システムのデフォルト
catalog-label-source = { $autonym } · ソース
catalog-label-ai-draft = { $autonym } · AI ドラフト
catalog-label-ai-assisted-reviewed = { $autonym } · AI 支援 · 審査済み
catalog-label-unreviewed = { $autonym } · 未審査
catalog-label-reviewed = { $autonym } · 審査済み
language-catalog-not-loaded = カタログ「{ $requested }」を読み込めませんでした。
language-explicit-fallback = 「{ $requested }」は利用できません。{ $active-name }（{ $active-tag }）を使用します。
language-explicit-matched = 「{ $requested }」は { $active-name }（{ $active-tag }）に一致しました。
language-system-fallback = システム言語に一致するインストール済みカタログがありません。{ $active-name }（{ $active-tag }）を使用します。
# The button opens the folder where users put language files.
language-open-folder = 言語フォルダーを開く
language-open-folder-hint = 言語ファイル（.ftl）をこのフォルダーに入れて言語を追加または修正し、言語を再度選択してください
language-progress = { $total } 件中 { $translated } 件のテキストが翻訳されています。その他は英語が使用されます。
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = 「{ $file }」を使用できません：{ $technical-details }
language-file-says-english = 「{ $file }」はまだ英語のままです。先頭の「# lumenark:」で始まる行を変更してください
language-file-right-to-left = 「{ $file }」を使用できません：Lumenark はまだ右から左のテキストを表示できません
language-file-outdated = 「{ $file }」にはこのバージョンの Lumenark に合わないテキストが { $count } 件あります。それらには英語が使用されます。
language-system-effective = 有効な言語：{ $active-name }（{ $active-tag }）。
settings-profiles-title = 設定プロファイル
settings-profiles-description = 異なる設定の組（自宅用とスタジオ用など）。
settings-start-with = 起動時に開く
settings-show-filmstrip = 写真の下にフィルムストリップを表示
settings-read-ahead = 次と前の写真を事前に読み込む
settings-read-ahead-hint = より速く開きますが、最大 1 GB のメモリが必要です
settings-histogram = ヒストグラム
histogram-brightness = 明るさ
settings-show-photo-map = 位置情報のある写真の地図を表示
settings-map-privacy = 地図は OpenStreetMap から提供され、表示した地域を把握できます。地図なしでは、Lumenark は接続せず、座標と場所も表示します。
settings-restore-panel-layout = パネルレイアウトを復元
settings-restore-panel-layout-hint = 写真の横のパネルを最初の位置に戻します
status-panels-restored = パネルが最初の位置に戻りました
settings-interface-title = インターフェース
settings-reset-interface = インターフェースをリセット…
settings-reset-interface-hint = Lumenark を初めて起動したときの状態に戻します
settings-reset-confirmation = テーマ、テキストサイズ、パネルとそのサイズ、フィルムストリップ、ヒストグラム、サムネイルのサイズ、Lumenark の起動時の状態、言語をシステムのデフォルトにリセットします。保存していないテーマの変更は失われます。
settings-reset-preserved = 写真、編集、保存済みテーマ、設定プロファイル、ショートカット、その他すべての設定は保持されます。
settings-reset-confirm = リセット
dialog-cancel = キャンセル
status-interface-reset = インターフェースが最初の状態に戻りました
settings-import-description = 写真をインポートする際の提案内容。毎回変更できます。
settings-import-photos = 写真をインポート
settings-new-raw = 新しい RAW 写真
settings-sharpen-new-raw = シャープネスとノイズリダクションで開始
settings-sharpen-new-raw-hint = カメラも JPEG 写真で同じことを行います。ノイズリダクションは ISO 値によって異なります。すでにライブラリにある写真は変更されません。
settings-correct-lens-new-raw = レンズ補正で開始
settings-correct-lens-new-raw-hint = レンズデータベース、またはカメラが写真に保存した情報を使用します。すでにライブラリにある写真は変更されません。
settings-watched-folder = 監視フォルダー
settings-files = ファイル
settings-tethered-sessions = テザリングセッション

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = プロファイルとして保存…
profile-none = なし
profile-selected-changed = { $name }（変更あり）
profile-no-profiles = まだプロファイルがありません
profile-save-as = 名前を付けて保存…
profile-save-as-hint = すべての設定とパネルのレイアウトを名前を付けて保存
profile-import = インポート…
profile-import-hint = ファイルからプロファイルを追加して使用
profile-undo-switch = 切り替えを元に戻す
profile-undo-switch-hint = 以前の設定に戻す
profile-always-start = 常にこのプロファイルで起動
profile-always-start-hint = 設定の変更は、プロファイルを更新した場合のみ保持されます
profile-name-hint = 名前
profile-rename = 名前を変更
profile-rename-menu = 名前を変更…
profile-replace = 置き換え
profile-save = 保存
status-profile-previous-restored = 以前の設定に戻りました
status-profile-renamed = プロファイルを「{ $name }」に名前変更しました
status-profile-deleted = プロファイル「{ $name }」を削除しました
status-profile-start-with = Lumenark はプロファイル「{ $name }」で起動します
status-profile-start-last = Lumenark は最後の設定で起動します
error-profile-use = プロファイルを使用できませんでした：{ $technical-details }
profile-rejected-settings = このバージョンの Lumenark では使用できません：{ $names }
error-profile-save = プロファイルを保存できませんでした：{ $technical-details }
status-profile-applied = 「{ $name }」の設定を使用中
status-profile-saved = プロファイル「{ $name }」を保存しました
error-profiles-save = プロファイルを保存できませんでした：{ $technical-details }
status-profile-exported = { $path } に書き出しました
error-profile-export = プロファイルを書き出せませんでした：{ $technical-details }
error-profile-import = プロファイルをインポートできませんでした：{ $technical-details }
status-profile-imported = プロファイル「{ $name }」をインポートしました
profile-import-missing-header = このコンピューターにないため、独自の設定が保持されます：
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] 画面のカラープロファイル：{ $path }
    [soft-proof-profile] ソフトプルーフ用のプロファイル：{ $path }
    [export-color-profile] 書き出し用のカラープロファイル：{ $path }
    [export-folder] 書き出し先フォルダー：{ $path }
    [import-folder] インポート元フォルダー：{ $path }
    [watched-folder] 監視フォルダー：{ $path }
    [watched-destination] 監視フォルダーの写真の保存先フォルダー：{ $path }
    [tether-folder] テザリング用フォルダー：{ $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = 更新
profile-update-hint = 現在の設定を「{ $name }」に保存
profile-update-disabled-hint = 設定はプロファイルと同じです
profile-more = その他
profile-export-menu = 書き出し…
profile-export-hint = 別のコンピューター用にファイルとして保存します。制作者と著作権のテキスト、フォルダー名が含まれますが、バックアップの設定は含まれません
profile-delete = 削除
profile-delete-hint = 現在の設定はそのまま残ります
profile-file-filter = 設定プロファイル

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = ブラックポイント補正
settings-black-point-compensation-hint = どのプリントも画面ほど暗くないため、シャドウを少し明るくします。これがないと、非常に暗いシャドウのディテールが失われます。新しいプロファイル（バージョン 4）の知覚的テーブルは常にこれを行います。
settings-soft-proof-enabled = 印刷したときの見え方を表示
settings-soft-proof-no-profile = プロファイル：なし
settings-soft-proof-profile = プロファイル：{ $file-name }
settings-soft-proof-profile-hint = プリンターと用紙の ICC プロファイル（RGB または CMYK）
file-filter-color-profiles = カラープロファイル
settings-soft-proof-intent = インテント
rendering-intent = { $intent ->
   *[perceptual] 知覚的
    [relative-colorimetric] 相対的な色度
}
settings-gamut-warning = ガマト警告
settings-gamut-warning-hint = プリンターで再現できない色を強調表示します。
settings-watermark-enabled = 書き出し時にウォーターマーク
settings-watermark-enabled-hint = すべての書き出しに適用されます。プロジェクトのウォーターマークがこれを上書きします。
settings-watermark-text = テキスト
settings-watermark-position = 位置
settings-watermark-size = サイズ
settings-watermark-size-value = 幅の { $scale }
settings-watermark-opacity = 不透明度
settings-watermark-color = 色
watermark-position = { $position ->
   *[top-center] 上中央
    [top-left] 左上
    [top-right] 右上
    [center-left] 中左
    [center] 中央
    [center-right] 中右
    [bottom-left] 左下
    [bottom-center] 下中央
    [bottom-right] 右下
}
watermark-color = { $color ->
   *[white] 白
    [black] 黒
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = アシスタントがライブラリを変更しました
status-assistant-changed = アシスタントが { $count } 枚の写真を変更しました
status-assistant-edited-photo = { $author } さんがこの写真を編集しました。元に戻すことができます
status-assistant-edited-photo-default = アシスタントがこの写真を編集しました。元に戻すことができます
error-assistant-read-edits = 他所で行われた編集を読み込めませんでした：{ $technical-details }
error-edited-elsewhere = 写真が同時に別の場所で編集されました
settings-assistants-title = アシスタント
settings-assistants-description = Claude などの MCP アシスタントは、写真のインポート、ライブラリの検索、写真の評価と編集ができます。Lumenark が開いている間も動作します。
settings-assistants-allow-changes = 変更を許可
settings-assistants-allow-changes-hint = アシスタントが写真を削除したり、元ファイルを変更したりすることはできません
settings-assistants-install-instructions = アシスタントの MCP 設定にこれを追加し、再起動してください：
action-copy = コピー
status-assistant-settings-copied = アシスタントの設定をコピーしました
settings-assistants-privacy = アシスタントは、表示したものをプロバイダーに送信できます。写真のプレビューも含まれます。
settings-assistants-show-changes-hint = このライブラリでアシスタントが行ったこと
settings-assistants-show-changes = 変更を表示…
status-compare-on = 比較表示オン — 仕切りをドラッグ
status-compare-off = 比較表示オフ

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = 写真
error-open-photo = 写真を開けませんでした：{ $technical-details }
status-opening-photo = { $path } を開いています…
status-needs-original = これには元ファイルが必要です。別のコンピューターにあり、まだここにありません
error-open-image = 画像を開けませんでした：{ $technical-details }
status-photo-loaded = 読み込み済み：{ $filename }（{ $width }x{ $height }）
status-photo-loaded-foreign-edits = 読み込み済み：{ $filename }（{ $width }x{ $height }）。外部の編集が見つかりました：{ $fields }。互換性のあるサポートされたグローバルフィールドはインポートされます
opening-report-title = { $report-kind ->
   *[develop] { $filename } の現像互換性
    [combined] { $filename } のインポートレポート
    [comments] { $filename } のコメントインポートの問題
}
status-project-preset-applied = プロジェクトプリセット「{ $preset-name }」を適用しました
error-open-compare-photo = 比較写真を開けませんでした：{ $technical-details }
dialog-edits-save-confirm = 最新の編集を保存できませんでした：{ $technical-details }{ "\u000A\u000A" }続行して失いますか？
error-file-missing = ファイルが見つからないか、ドライブが接続されていません：{ $path }
error-photo-missing = 写真が見つからないか、ドライブが接続されていません
error-file-changed = インポート後、別のプログラムによってファイルが変更されました：{ $path }
error-project-folder-not-found = プロジェクト「{ $project }」のディスク上のフォルダーが見つかりません：{ $path }。ドライブを接続するか、プロジェクト設定で別のフォルダーを選択してください
error-image-not-in-catalog = 写真はカタログにありません：{ $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = バックアップが見つかりません：{ $path }
error-restore-from-itself = このファイルはカタログそのものです。バックアップを選択してください
error-damaged-copy = コピーが元のファイルと異なります
error-would-overwrite-original = 元画像の上書きを拒否しました：{ $path }
error-destination-exists = 書き出し先ファイルはすでに存在します：{ $path }
error-destination-required = カメラまたはメモリーカード上の写真はフォルダーにコピーする必要があります
error-folder-missing = このフォルダーは存在しません：{ $path }
error-source-missing = ソースフォルダーが見つからないか、ドライブが接続されていません：{ $path }
error-destination-missing = 書き出し先フォルダーが見つからないか、ドライブが接続されていません：{ $path }
error-copy-changed = ライブラリにはこの写真がありますが、ファイルが見つからないか変更されました：{ $path }
error-camera-locked = カメラに写真が表示されません。ロックを解除し、求められたらファイルへのアクセスを許可してください
error-camera-in-use = 別のプログラムがカメラを使用しています。写真を表示しているプログラムを閉じてから、再度接続してください
error-camera-not-allowed = システムがカメラへのアクセスを許可していません
error-camera-disconnected = カメラへの接続が失われました
error-camera-missing = このカメラは接続されていません：{ $camera }。接続して電源を入れてから続行してください
error-photo-not-on-camera = 写真はもはやカメラにありません
error-job-missing = このインポートはもはや存在しません
error-job-running = このインポートはすでに実行中です
error-job-not-startable = このインポートは完了しています
error-job-version = このインポートは別のバージョンのアプリで保存されました（フォーマット { $version }）

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = プロジェクトはまだ共有されています
error-no-camera-jpeg = この写真にはカメラの JPEG がありません
error-destination-on-camera = 書き出し先フォルダーはカメラまたはメモリーカード上にあります
error-camera-not-watchable = 監視できるのはフォルダーのみで、カメラは監視できません
error-relative-destination = 書き出し先フォルダーには完全なパスが必要です
error-nested-rule = スマートフォルダーは別のスマートフォルダーをベースにできません
error-no-repair-source = 十分な大きさの写真の他の部分がありません。より小さいサイズを使用してください
error-repair-not-found = 修復はもはや存在しません
error-unknown-denoise-network = この写真のノイズはより新しいバージョンのアプリで除去されました
error-cancelled = キャンセルされました
error-no-subject = そこに被写体が際立っていません。ボックスをより近くに描くか、ブラシを使用してください
error-no-people = 写真の中で見つかりませんでした。人物は十分な大きさで見えている必要があります
error-no-faces = 写真に顔が見つかりませんでした。十分な大きさで見えている必要があります
error-no-sky = この写真に空が見つかりませんでした。ブラシまたはグラデーションを使用してください
error-lens-profile-library-full = レンズプロファイルライブラリがファイルまたはデコードサイズの制限に達しました
error-no-lines = 十分な明確な線がありません。壁やエッジに沿って線を描いてください
error-nothing-to-group = グループ化するレイヤーがありません
error-reimport-changed = 再インポートプレビューの後、サイドカーまたはカタログの状態が変更されました：{ $path }。再度プレビューしてください
error-file-of-other-photo = このファイルはライブラリの別の写真に属しています：{ $path }
error-different-file = 内容が異なるため、同じ写真ではありません：{ $path }
error-different-kind = RAW ファイルと別のフォーマットは互いに置き換えられません：{ $path }
error-preset-missing = 現像プリセット「{ $preset }」はもはや存在しません
error-camera-ambiguous = このモデルのカメラが複数接続されています：{ $camera }。正しいものだけを接続してください
error-not-a-brush = マスクコンポーネント { $index } はブラシではありません
error-mask-index-out-of-bounds = マスクコンポーネントのインデックス { $index } が範囲外です
error-layer-not-found = レイヤーが見つかりません：{ $layer }
error-not-a-group = レイヤー { $layer } はグループではありません
error-merged-not-added = 統合された写真は保存されましたが、ライブラリに追加できませんでした：{ $technical-details }（{ $path }）
error-camera-reported = カメラがエラーを報告しました：{ $technical-details }
error-job-store = インポートの進行状況を保存できませんでした：{ $technical-details }
error-job-damaged = このインポートのファイルが破損しています：{ $technical-details }
error-network = AI ネットワークが失敗しました：{ $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = テンプレートファイルを使用できません：{ $problem-kind ->
    [no-templates-to-export] 書き出すテンプレートがありません
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] ファイルは JSON オブジェクトではありません
    [no-valid-format] ファイルに有効なフォーマットがありません
    [wrong-file-kind] 別の種類のファイルです
    [no-valid-version] ファイルに有効なバージョンがありません
    [unsupported-version] サポートされていないレイヤーテンプレートファイルのバージョン { $problem-version }。期待されるバージョン：{ $problem-expected }
    [no-template-array] ファイルにテンプレート配列がありません
    [no-templates] ファイルにテンプレートが含まれていません
    [template-not-object] テンプレート { $problem-index } は JSON オブジェクトではありません
    [template-unknown-fields] テンプレート { $problem-index } に不明または欠落したフィールドがあります
    [name-empty-or-whitespace] テンプレート { $problem-index } { $problem-name-debug }：名前が空か、前後に空白があります
    [source-size-invalid] テンプレート { $problem-index } { $problem-name-debug }：ソースサイズは有限で正の値である必要があります
    [mask-image] テンプレート { $problem-index } { $problem-name-debug }：{ $mask-kind ->
        [no-image] 被写体マスクに画像がありません
        [not-an-object] 被写体マスク画像はオブジェクトではありません
        [no-valid-width] 被写体マスクに有効な幅がありません
        [no-valid-height] 被写体マスクに有効な高さがありません
        [invalid-dimensions] 無効な被写体マスクの寸法 { $mask-width }×{ $mask-height }
        [no-valid-runs] 被写体マスクに有効なランがありません
        [incomplete-run] 被写体マスクに不完全なランがあります
        [invalid-value] 被写体マスクに無効な値があります
        [invalid-run-length] 被写体マスクに無効なラン長があります
        [too-large] 被写体マスクが大きすぎます
        [runs-dont-match-dimensions] 被写体マスクのランが寸法と一致しません
        [expanded-masks-too-large] 展開されたマスクが大きすぎます
        [expanded-masks-exceed-limit] 展開された被写体マスクが 64 MiB を超えています
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] テンプレート { $problem-index } { $problem-name-debug }：{ $technical-details }
    [settings-outside-layers] テンプレート { $problem-index } { $problem-name-debug }：編集グラフにレイヤースタック外の設定が含まれています
    [no-layers] テンプレート { $problem-index } { $problem-name-debug }：テンプレートにレイヤーが含まれていません
    [layer-count-mismatch] テンプレート { $problem-index } { $problem-name-debug }：レイヤー数が編集グラフと一致しません
    [edit-graph-validation] テンプレート { $problem-index } { $problem-name-debug }：{ $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = 「{ $name }」を使用できません：{ $technical-details }
error-lens-profile-file = 「{ $name }」をレンズプロファイルとして使用できません：{ $technical-details }
error-invalid-parameter = 無効なパラメーター：{ $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path } の画像をデコードできませんでした：{ $technical-details }
error-image-heif = { $path } を開けませんでした：{ $technical-details }
error-image-codec = { $path } で { $format } を{ $operation }できませんでした：{ $technical-details }
error-image-unsupported-format = サポートされていない画像フォーマット：{ $format }
error-image-lens-correction = レンズ補正がサポートされている数値範囲外です
error-image-io = IO エラー：{ $technical-details }
error-image-invalid-dimensions = 無効な画像寸法：{ $width }x{ $height }
error-image-raw = RAW ファイル { $path } を読み込めませんでした：{ $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2〜{ $count } 枚の写真から選択してください
error-merge-not-raw = RAW 写真のみ統合できます。{ $name } は RAW ではありません
error-merge-other-camera = { $name } は別のカメラのものです
error-merge-other-size = { $name } はサイズが異なります
error-merge-unknown-exposure = { $name } は露出方法を示していません
error-merge-other-scene = { $name } は他の写真と異なるものを示しています
error-merge-same-exposure = 写真の露出が同じです
error-merge-other-focal-length = { $name } は別の焦点距離で撮影されました
error-merge-no-overlap = { $name } は他の写真と十分に重なっていません
error-merge-moved = 写真が合いません。撮影間にカメラが別の場所に移動した可能性があります
error-merge-write = 統合された写真を保存できませんでした：{ $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = データベースエラー：{ $technical-details }
error-catalog-not-found = カタログが見つかりません：{ $path }
error-catalog-unsupported-version = カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
error-catalog-name-exists = 名前 { $name } はすでにここで使用されています
error-catalog-entry-not-found = フォルダーまたはキーワードがカタログに見つかりません
error-catalog-inside-itself = 自分自身の中には移動できません
error-catalog-smart-folder = スマートフォルダーはルールに一致する写真のみを含みます
error-catalog-project-nesting = プロジェクトはトップレベルに留まる必要があり、フォルダーに移動できません
error-catalog-rule = スマートフォルダーのルールを読み書きできません：{ $technical-details }
error-catalog-invalid-keyword = キーワードには / を含まない名前が必要です
error-catalog-damaged = カタログが破損しています：{ $technical-details }
error-catalog-invalid-comment = 無効なコメント：{ $technical-details }
error-catalog-edits-serialization = 編集を読み書きできません：シリアライズエラー：{ $technical-details }
error-catalog-edits-unsupported-edit-version = 編集を読み書きできません：編集はフォーマットバージョン { $found } を使用していますが、このアプリは { $supported } までサポートしています
error-catalog-edits-unsupported-capture-time-version = 編集を読み書きできません：撮影時刻の詳細はバージョン { $found } を使用していますが、このアプリは { $supported } をサポートしています
error-catalog-edits-invalid-capture-time-details = 編集を読み書きできません：無効な撮影時刻の詳細：{ $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = テンプレートを使用できません：シリアライズエラー：{ $technical-details }
error-template-unsupported-edit-version = テンプレートを使用できません：編集はフォーマットバージョン { $found } を使用していますが、このアプリは { $supported } までサポートしています

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = 写真の検索に失敗しました：{ $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = AI で拡大
print-enlarge-hint = プリントに必要なピクセル数より少ない写真は、このコンピューター上のネットワークから新しいディテールを取得します（最大 4 倍の幅）。グラフィックカードがある場合は各写真に数秒、ない場合は数分かかります。プレビューには表示されません
print-enlarge-count = { $count } 枚の写真を拡大します
print-enlarge-none = すべての写真にこのプリントに十分なピクセルがあります
print-progress-photo = 写真 { $current } / { $total }
print-progress-photo-part = 写真 { $current } / { $total }、{ $percent }%
print-progress-pages = ページを準備中
print-cancel = キャンセル
print-cancel-hint = プリントまたはファイルの書き込みをせずに停止
# A button in the status bar. It stops preparing the current print.
print-stop = プリントを停止
print-stopping = 停止中…
status-print-saved = { $path } に保存しました
status-print-sent = { $printer } に送信しました
status-print-stopped = プリントが停止されました
error-print = プリントに失敗しました：{ $technical-details }
error-printer-list = プリンターの一覧を取得できませんでした：{ $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = プリントの準備中です
closing-print-waiting = プリント後に Lumenark を終了します
closing-print-hint = 今停止すると、何もプリントまたは保存されません。

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = カタログのバックアップ
backup-content = バックアップには、ライブラリ、すべての編集、プリセット、設定が含まれます。また、インポートしたルック、カメラとレンズのプロファイル、プラグイン、選択したカラープロファイルも含まれますが、写真自体は含まれません。
backup-file-filter-catalogs = カタログ
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] 毎回
    [daily] 1 日 1 回
    [weekly] 1 週間 1 回
   *[never] なし
}
backup-interval-hint = 前回のバックアップ以降に変更があった場合のみ
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] 終了時
    [manual] 手動
    [before-restore] 復元の前
   *[before-update] 更新の前
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] ルック
    [camera-profile] カメラプロファイル
   *[plugin] プラグイン
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = 終了時に確認
backup-ask-me = 確認する
backup-and-keep = かつ保持
backup-keep-hint = 古いものは削除されます（ここで作成したものを除く）
backup-folder-button = フォルダー…
backup-folder-hint = このドライブが故障した場合に備えて、別のドライブを選択してください
backup-default-folder = デフォルト
backup-back-up-now = 今すぐバックアップ
backup-no-backups = このフォルダーにバックアップがありません。
backup-restore-button = 復元…
backup-restore-from-file = ファイルから復元…
backup-restore-from-file-hint = 別のコンピューターに移行した後など
backup-restore-page-button = バックアップを復元…
backup-progress = カタログをバックアップ中…
backup-restoring-progress = カタログを復元中…
backup-update-progress = 更新前にライブラリをバックアップ中…
backup-status-backed-up = { $path } にバックアップしました
backup-status-updated = ライブラリはこのバージョン用に更新されました。バックアップは { $path } にあります
backup-close-hub-recovery = Lumenark を終了する前に、Hub のリカバリーコードを保存してください
backup-catalog-restore-hint = 続行するにはバックアップを復元してください。破損したカタログは保持されます。
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] バックアップが見つかりません：{ $path }
    [damaged-copy] コピーが元のファイルと異なります
    [catalog-unsupported-version] カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] カタログが見つかりません：{ $path }
    [catalog-in-use] カタログは使用中です
    [catalog-damaged] カタログが破損しています：{ $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] バックアップが見つかりません：{ $path }
    [damaged-copy] コピーが元のファイルと異なります
    [catalog-unsupported-version] カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] カタログが見つかりません：{ $path }
    [catalog-in-use] カタログは使用中です
    [catalog-damaged] カタログが破損しています：{ $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] カタログをバックアップできませんでした：このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] カタログをバックアップできませんでした：バックアップが見つかりません：{ $path }
    [damaged-copy] カタログをバックアップできませんでした：コピーが元のファイルと異なります
    [catalog-unsupported-version] カタログをバックアップできませんでした：カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] カタログをバックアップできませんでした：カタログが見つかりません：{ $path }
    [catalog-in-use] カタログをバックアップできませんでした：カタログは使用中です
    [catalog-damaged] カタログをバックアップできませんでした：カタログが破損しています：{ $technical-details }
   *[raw] カタログをバックアップできませんでした：{ $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] バックアップフォルダーを読み込めませんでした：このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] バックアップフォルダーを読み込めませんでした：バックアップが見つかりません：{ $path }
    [damaged-copy] バックアップフォルダーを読み込めませんでした：コピーが元のファイルと異なります
    [catalog-unsupported-version] バックアップフォルダーを読み込めませんでした：カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] バックアップフォルダーを読み込めませんでした：カタログが見つかりません：{ $path }
    [catalog-in-use] バックアップフォルダーを読み込めませんでした：カタログは使用中です
    [catalog-damaged] バックアップフォルダーを読み込めませんでした：カタログが破損しています：{ $technical-details }
   *[raw] バックアップフォルダーを読み込めませんでした：{ $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] カタログを復元できませんでした：このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] カタログを復元できませんでした：バックアップが見つかりません：{ $path }
    [damaged-copy] カタログを復元できませんでした：コピーが元のファイルと異なります
    [catalog-unsupported-version] カタログを復元できませんでした：カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] カタログを復元できませんでした：カタログが見つかりません：{ $path }
    [catalog-in-use] カタログを復元できませんでした：カタログは使用中です
    [catalog-damaged] カタログを復元できませんでした：カタログが破損しています：{ $technical-details }
   *[raw] カタログを復元できませんでした：{ $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] カタログを使用できません。編集は保存されません：このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] カタログを使用できません。編集は保存されません：バックアップが見つかりません：{ $path }
    [damaged-copy] カタログを使用できません。編集は保存されません：コピーが元のファイルと異なります
    [catalog-unsupported-version] カタログを使用できません。編集は保存されません：カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] カタログを使用できません。編集は保存されません：カタログが見つかりません：{ $path }
    [catalog-in-use] カタログを使用できません。編集は保存されません：カタログは使用中です
    [catalog-damaged] カタログを使用できません。編集は保存されません：カタログが破損しています：{ $technical-details }
   *[raw] カタログを使用できません。編集は保存されません：{ $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] カタログを開けません：このファイルはカタログそのものです。バックアップを選択してください
    [backup-missing] カタログを開けません：バックアップが見つかりません：{ $path }
    [damaged-copy] カタログを開けません：コピーが元のファイルと異なります
    [catalog-unsupported-version] カタログを開けません：カタログのスキーマバージョン { $found } はサポートされているバージョン { $supported } より新しいです
    [catalog-not-found] カタログを開けません：カタログが見つかりません：{ $path }
    [catalog-in-use] カタログを開けません：カタログは使用中です
    [catalog-damaged] カタログを開けません：カタログが破損しています：{ $technical-details }
   *[raw] カタログを開けません：{ $technical-details }
}
closing-backup-question = 終了する前にカタログをバックアップしますか？
closing-backup-accept = バックアップして終了
closing-backup-without = バックアップせずに終了
closing-backup-failed-title = カタログをバックアップできませんでした
closing-backup-close-anyway = とにかく終了
closing-export-title = 写真をまだ書き出し中です
closing-export-waiting-current = 現在の写真の後に Lumenark を終了します
closing-export-waiting = 書き出し後に Lumenark を終了します
closing-export-hint = 今停止すると、次回残りを続行できます。
closing-work-finish = 完了してから終了
closing-work-stop = 停止して終了
closing-work-cancel-hint = 終了しない
updating-failed-title = ライブラリをバックアップできませんでした
updating-warning = このバージョンの Lumenark はライブラリを更新する必要があります。その後、古いバージョンでは開けなくなり、バックアップがないと戻れません。
updating-continue = バックアップなしで更新
updating-close = Lumenark を終了
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } を復元しますか？
backup-restore-list-question = { $time } のバックアップを復元しますか？
backup-restore-question-text = ライブラリとすべての編集がその時点の状態に戻ります。その後の変更は、今作成されるバックアップを復元しない限り失われます。写真ファイルは変更されません。インポート履歴は、完了していないインポートも含めてクリアされます。
backup-restore-accept = 復元
backup-restore-with-settings = 設定とプリセットも復元
backup-restore-with-settings-hint = 不足しているカラープロファイル（ICC）も追加します。バックアップの設定はそのまま残ります
backup-restore-missing-add-ons = 不足しているルック、カメラプロファイル、プラグインは常に追加されます。
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = カタログを復元しました。{ $count } 枚の写真{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] 。破損したものは { $damaged } として保持されます
}{ $settings-kind ->
    [missing] 。バックアップに設定とプリセットがありません
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] 。{ $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] 。{ $added } 件のルック、プロファイル、またはプラグインを追加
}
backup-settings-restore-failed = 設定とプリセットを復元できませんでした：{ $technical-details }
backup-add-ons-title = 一部の写真は見え方が異なる場合があります
backup-add-ons-missing-label = 写真はこれらを使用していますが、このコンピューターにありません：
backup-add-ons-missing-help = 「現像」の「ルック」でルックとカメラプロファイルをインポートし、設定でプラグインをインストールしてください。写真は編集を保持し、その後は以前と同じ見え方になります。
backup-add-ons-failed-label = これらはバックアップ内で破損しているか、保存できませんでした：
backup-add-ons-other-versions-label = これらのプラグインは別のバージョンにインストールされており、保持されています：
backup-add-on-failure-look-list = ルックのリスト
backup-add-on-failure-plugin-disabled-list = オフになっているプラグインのリスト
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }、{ $second }
backup-add-on-list-many = { $first }、{ $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = 技術的な詳細：{ $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }：{ $kind ->
    [invalid-value] 無効な値
    [out-of-range] サポートされている範囲外
    [duplicate-property] 重複したプロパティ
    [unsupported-process-version] サポートされていないプロセスバージョン
    [missing-process-version] プロセスバージョンがありません
    [conflicting-settings] 競合する設定
    [native-graph-present] ネイティブの Lumenark 編集グラフが優先されます
    [catalog-conflict] カタログの編集には明示的な確認が必要です
   *[unsupported-field] サポートされていない現像フィールド
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count } 本の動画
status-photo-and-video-count = { $photos } 枚の写真と { $videos } 本の動画

# Generic action labels shared by several Library dialogs.
action-save = 保存
action-add = 追加
action-delete = 削除
action-edit = 編集
action-remove = 削除
action-replace = 置き換え
action-rename = 名前を変更
action-change = 変更
action-stop = 停止
action-merge = 統合
library-stopping = 停止中…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = ライブラリを読み込めませんでした：{ $technical-details }
library-error-change = ライブラリを変更できませんでした：{ $technical-details }
library-status-opening-video = ビデオプレイヤーで { $filename } を開いています…
library-status-removed-from-folder = フォルダーから削除しました：{ $count } 枚の写真
library-status-keyword-removed = キーワードを削除しました：{ $count } 枚の写真
library-not-available = ライブラリを使用できません。個別の写真は開くことができます。
library-open-photo = 写真を開く…
library-no-match = フィルターに一致する写真がありません。
library-no-photos-here = ここに写真がありません。フォルダーにドラッグして追加してください。
library-empty = ライブラリが空です
library-import-photos = 写真をインポート…
library-copy-badge = コピー { $variant }
library-new-feedback-badge = 💬 新着 { $count } 件
library-missing = 不足
library-open = 開く
library-export = 書き出し…
library-export-hint = 選択した写真を書き出す
library-edits-menu = 編集
library-edits-menu-hint = 編集をコピー＆ペースト、プリセットを使用、またはリセット
library-folders-menu = フォルダー
library-change-capture-time = 撮影時刻を変更…
library-change-capture-time-hint = カメラの時計が間違っていた場合
library-remove-from-library = ライブラリから削除…
library-delete-from-disk = ⚠ ディスクから削除…
library-delete-from-disk-hint = 元ファイル、XMP サイドカー、RAW+JPEG のペアを OS のゴミ箱に移動します。これはカタログのみの削除ではありません
library-open-hint-video = この動画をシステムのデフォルトプレイヤーで再生
library-open-hint-awaited = この写真のプレビューを表示
library-open-hint-edit = この写真を編集
library-no-preview = プレビューなし
library-missing-codec-heic = { $os ->
    [linux] HEIC 写真には HEVC デコーダー付きの libheif が必要です。Fedora では RPM Fusion から libheif-freeworld を、Ubuntu と Debian では libheif1 と libheif-plugin-libde265 をインストールしてください。その後、アプリを再起動してください
    [windows] HEIC 写真には Microsoft Store の「HEIF 画像拡張機能」と「HEVC ビデオ拡張機能」が必要です。その後、アプリを再起動してください
    [macos] HEIC 写真にはシステムの HEVC デコーダーが必要です。その後、アプリを再起動してください
   *[other] このシステムでは HEIC 写真を開けません
}
library-missing-codec-avif = { $os ->
    [linux] AVIF 写真には AV1 デコーダー付きの libheif が必要です。libheif とその AV1 デコーダープラグインをインストールしてください（パッケージ名はディストリビューションによって異なります）。その後、アプリを再起動してください
    [windows] AVIF 写真には AV1 デコーダー付きの libheif がインストールされている必要があります。その後、アプリを再起動してください
    [macos] AVIF 写真には AV1 デコーダー付きの libheif がインストールされている必要があります。その後、アプリを再起動してください
   *[other] AVIF 写真には AV1 デコーダー付きの libheif がインストールされている必要があります。その後、アプリを再起動してください
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL 写真には libjxl が必要です。Fedora では libjxl を、Ubuntu と Debian では libjxl0.7 または libjxl0.11 をインストールしてください。その後、アプリを再起動してください
    [windows] JPEG XL 写真には libjxl が必要です。オペレーティングシステム用の JPEG XL ライブラリをインストールしてください（macOS では Homebrew など）。その後、アプリを再起動してください
    [macos] JPEG XL 写真には libjxl が必要です。Homebrew などで JPEG XL ライブラリをインストールしてください。その後、アプリを再起動してください
   *[other] JPEG XL 写真には libjxl が必要です。オペレーティングシステム用の JPEG XL ライブラリをインストールしてください（macOS では Homebrew など）。その後、アプリを再起動してください
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP 写真には libwebp が必要です。Fedora では libwebp を、Ubuntu と Debian では libwebp7 をインストールしてください。その後、アプリを再起動してください
    [windows] WebP 写真には libwebp が必要です。オペレーティングシステム用の WebP ライブラリをインストールしてください（macOS では Homebrew など）。その後、アプリを再起動してください
    [macos] WebP 写真には libwebp が必要です。Homebrew などで WebP ライブラリをインストールしてください。その後、アプリを再起動してください
   *[other] WebP 写真には libwebp が必要です。オペレーティングシステム用の WebP ライブラリをインストールしてください（macOS では Homebrew など）。その後、アプリを再起動してください
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP 書き出しには libwebp と libwebpmux が必要です。Fedora では libwebp を、Ubuntu と Debian では libwebp7 と libwebpmux3 をインストールしてください。その後、アプリを再起動してください
    [windows] WebP 書き出しには libwebp と libwebpmux が必要です。オペレーティングシステム用の両方の WebP ライブラリをインストールしてください（macOS では Homebrew など）。その後、アプリを再起動してください
    [macos] WebP 書き出しには libwebp と libwebpmux が必要です。Homebrew などで両方の WebP ライブラリをインストールしてください。その後、アプリを再起動してください
   *[other] WebP 書き出しには libwebp と libwebpmux が必要です。オペレーティングシステム用の両方の WebP ライブラリをインストールしてください（macOS では Homebrew など）。その後、アプリを再起動してください
}
library-not-for-videos = これは写真でのみ動作します。動画をダブルクリックして再生してください
library-back-to-grid = グリッドに戻る（Esc）
library-no-reference-photo = 参照写真なし
library-loading = 読み込み中…
library-reference = 参照
library-candidate = 候補
library-previous-candidate = 前の候補（左矢印キー）
library-next-candidate = 次の候補（右矢印キー）
library-right-filename = 右：{ $filename }
library-no-photo-selected = 写真が選択されていません
library-back-to-grid-button = グリッドに戻る
library-previous-photo = 前の写真（左矢印キー）
library-next-photo = 次の写真（右矢印キー）
library-position-of = { $position } / { $total }
library-grid = グリッド
library-error-compare-preview = 比較プレビューを更新できませんでした：{ $technical-details }
library-error-preview-update = プレビューを更新できませんでした：{ $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = フォルダーを監視…
library-watch-folder-hint = フォルダーに新しい写真が現れるとすぐにインポートします（接続したカメラで撮影中など）
library-find-similar = 類似写真を探す…
library-find-similar-hint = 現在表示されている写真の見え方を比較します（小さいコピーを見つけるなど）。各写真を 1 回読み込むため時間がかかる場合がありますが、決定するまで何も変更されません
library-all-photos = すべての写真
library-unsorted = フォルダーなし
library-projects = プロジェクト
library-folders = フォルダー
library-keywords = キーワード
library-projects-empty = プロジェクトを作成して作品をグループ化します。
library-folders-empty = フォルダーを作成し、写真をドラッグしてください。
library-keywords-empty = キーワードを追加する写真を選択してください。
library-project-settings-title = プロジェクト設定
library-default-develop-preset = デフォルトの現像プリセット
library-default-develop-preset-hint = このプロジェクト内で編集のない写真を開いたときに適用されます
library-export-preset = 書き出しプリセット
library-export-preset-hint = このプロジェクトの写真を書き出すときに適用されます
library-project-disk-folder = ディスク上のフォルダー
library-project-disk-folder-hint = このプロジェクトのファイル用（新しい写真や書き出しなど）。既存のファイルは元の場所に残ります
library-project-disk-folder-none = なし。フォルダーを選択するかパスを入力してください
library-project-disk-folder-note = ファイルのみが含まれます。編集、評価、キーワードはライブラリに残るため、フォルダーのコピーには含まれません。
library-project-originals-name = 新しい写真のサブフォルダー
library-project-exports-name = 書き出しのサブフォルダー
library-project-folder-used = このフォルダーはプロジェクト「{ $project }」に属しているか、そのフォルダー内にあるか、それを含んでいます。別のものを選択してください。
library-project-folder-names = サブフォルダーには / や : などの文字を含まない 2 つの異なる名前が必要です
library-project-folder-missing = このフォルダーとその周辺のフォルダーが存在しないか、ドライブが接続されていません。
library-project-folder-relative = フォルダーの完全なパスを入力してください。
library-project-folder-on-camera = このフォルダーはカメラまたはメモリーカード上にあります。このコンピューターまたは別のドライブ上のものを選択してください。
library-project-folder-failed = フォルダーを作成できませんでした：{ $technical-details }
library-project-folder-lost = このプロジェクトのフォルダーがありません。ドライブが接続されていない可能性があります。移動または名前変更された場合は、新しい場所を選択して保存してください：同じ内容の写真がそこで再度見つかります。
library-project-all-inside = このプロジェクトのすべての写真はその中に保存されています
library-project-elsewhere = { $total } 枚中 { $count } 枚の写真が別の場所に保存されています
library-show-them = 表示する
library-only-elsewhere = プロジェクトのディスク上のフォルダー外の写真のみを表示
library-show-all-again = すべて表示
library-status-already-in = すでに { $name } にあります
library-status-added-to = { $count } 枚の写真を { $name } に追加しました
library-delete-smart-folder-title = スマートフォルダー { $name } を削除しますか？
library-delete-smart-folder-text = { $shared ->
    [yes] すべての写真はライブラリに残ります。ここでは同期されなくなりますが、Hub と他のコンピューターには残ります。Lumenark を終了するまで元に戻せます。
   *[no] すべての写真はライブラリに残ります。Lumenark を終了するまで元に戻せます。
}
library-delete-folder-title = フォルダー { $name } を削除しますか？
library-delete-folder-text = { $shared ->
    [yes] サブフォルダーも削除されます。すべての写真はライブラリに残ります。ここでは同期されなくなりますが、Hub と他のコンピューターには残ります。Lumenark を終了するまで元に戻せます。
   *[no] サブフォルダーも削除されます。すべての写真はライブラリに残ります。Lumenark を終了するまで元に戻せます。
}
library-delete-keyword-title = キーワード { $name } を削除しますか？
library-delete-keyword-text = 内側のキーワードも含めて、すべての写真から削除されます。写真はライブラリに残ります。Lumenark を終了するまで元に戻せます。
library-folders-hint = フォルダーは Lumenark 内にのみ存在します。写真は複数に属することができ、ファイルが移動されることはありません
library-keywords-hint = キーワードを持つ写真は、その周辺のキーワードでも見つかります
library-header-menu-hint = 下で選択されているものを変更
library-header-menu-disabled-hint = 先に下で何かを選択してください
library-new-folder-hint = 新しいフォルダー
library-new-keyword-hint = 新しいキーワード
library-shared-project-locked = この共有プロジェクトは変更できません
library-shared-project-menu = 共有プロジェクト…
library-invite-members = 招待とメンバー…
library-members = メンバー…
library-sync-now = 今すぐ同期
library-stop-sharing = 共有を停止…
library-leave = 退出…
library-share = 共有…
library-edit-rule = ルールを編集
library-project-settings-menu = プロジェクト設定…
library-import-into-folder = フォルダーにインポート…
library-new-subfolder = 新しいサブフォルダー
library-new-keyword-inside = 内側に新しいキーワード
library-move-to = 移動先
library-top-level = トップレベル
library-merge-into = 統合先
library-merge-into-hint = すべての写真でこのキーワードを別のものに置き換える
library-delete-menu = 削除…
library-none-choice = — なし —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = 検索
library-at-least = 以上
library-flag-picks = ピック
library-flag-none = フラグなし
library-flag-rejects = リジェクト
library-flag-pick = ピック
library-flag-reject = リジェクト
library-date-from = から
library-date-to = まで
library-any-time = すべての期間
library-last-days = 最近 { $days } 日間
library-any-camera = すべてのカメラ
library-any-lens = すべてのレンズ
library-selected-cameras = { $count } 台のカメラ
library-selected-lenses = { $count } 本のレンズ
library-clear-filter = フィルターをクリア
library-shown-selected = { $total } 枚中 { $shown } 枚を表示、{ $selected } 枚を選択中
library-select-all = すべて選択
library-select-none = 選択を解除
library-save-as-smart-folder = スマートフォルダーとして保存
library-save-as-smart-folder-hint = 現在表示されている写真と、条件に一致する新しい写真を常に含むフォルダーです
library-rule-of = { $name } のルール：
library-rule-hint = 左側でフォルダーまたはキーワードを選び、上でフィルターを設定してください。
library-save-rule = ルールを保存
library-save-rule-disabled-hint = スマートフォルダーは別のスマートフォルダーを基にすることはできません
library-match-all = すべて
library-match-all-hint = すべての条件を満たす必要があります（AND）
library-match-any = いずれか
library-match-any-hint = いずれかの条件を満たせばよいです（OR）
library-photo-size-hint = 写真のサイズ
library-second-window-hint = 選択した写真を別の画面に大きく表示します
library-second-window = サブウィンドウ
library-focus-mode-hint = パネルなしで写真だけを表示します
library-focus-mode = フォーカスモード
library-select-photo-first = 先に写真を選択してください
library-compare = 比較
library-compare-hint = 2 枚の写真を並べて比較します
library-loupe = ルーペ
library-loupe-hint = 選択した写真を大きく表示します
library-grid-hint = 小さい写真を表示します
library-date-hint = 年-月-日
library-color-label = { $color ->
    [red] 赤
    [orange] オレンジ
    [yellow] 黄
    [green] 緑
    [blue] 青
    [purple] 紫
   *[magenta] マゼンタ
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = 写真を選択して、評価したりフォルダーに追加したりできます。
library-double-click-hint = 写真をダブルクリックして編集、動画をダブルクリックして再生できます。
library-edits-menu-button = 編集 ⏷
library-folders-menu-button = フォルダー ⏷
library-shared-no-edit = 共有プロジェクトのこれらの写真のうち、一部は編集できません。
library-suggest-keywords = キーワードを提案
library-suggest-keywords-hint = AI が選択した写真のキーワードを見つけます
library-file-missing = ファイルが見つかりません
library-file = ファイル
library-jpeg = JPEG
library-taken = 撮影日時
library-size = サイズ
# An example of a keyword below another one.
library-keyword-example-hint = 場所/イタリア
library-keyword-remove-hint = { $path }{ "\u000A" }クリックして削除
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name }（{ $count }）✖
library-new-folder-button = + 新しいフォルダー
library-remove-from-folder = このフォルダーから削除
library-remove-from-folder-hint = 写真はライブラリと他のフォルダーに残ります

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = { $count } 枚の写真の撮影時刻を変更
library-capture-time-originals-stay = 元のファイルはそのまま残ります。
library-capture-time-local-unchanged = ローカルの日時の値は変更されません。
library-unknown = 不明
library-new-utc-offset = 新しい UTC オフセット：{ $offset }
library-capture-time-restore-original = オフセットとゾーンを含めて、元のファイルの値を復元します。
library-capture-time-offset-error = +02:00 や -05:30 のようなオフセットを入力するか、空のままにしてください
library-capture-time-exact-error = 2025-12-31 18:30:00 のような日時を入力してください
library-reset-to-original = 元の値に戻す
library-move-by-amount = 指定した量だけずらす
library-move-by-amount-hint = 例えば、タイムゾーンを間違えた旅行の後など
library-later = 後へ
library-earlier = 前へ
library-days = 日
library-hours = 時間
library-minutes = 分
library-seconds = 秒
library-exact-time-of-photo = 写真の正確な時刻を入力
library-exact-time-hint = 例えば、写真に写っている時計の時刻や、別のカメラの時刻
library-others-move-same = 他の写真も同じ量だけ移動します。
library-year-month-day-hours-minutes = 年-月-日 時:分
library-change-utc-offset = UTC オフセットを変更
library-change-utc-offset-hint = 例えば +02:00 や -05:30 です。名前付きのゾーンは変換されません。
library-offset-empty-hint = オフセットが不明な場合は空のままにしてください。ローカル時刻は変更されません。
library-same-offset-all = 同じオフセットが、選択したすべての写真に適用されます。
library-previous-photo-hint = 前の写真
library-next-photo-hint = 次の写真
library-photo = 写真
library-now = 現在の値
library-new = 新しい値
library-stays-as-it-is = そのまま
library-and-more = ほか { $count } 件
library-no-time-to-change = 変更する時刻がないため、そのまま残ります：{ $count } 枚の写真
library-status-capture-time-changed = 撮影時刻を変更しました：{ $count } 枚の写真
library-status-capture-time-offset-changed = 撮影時刻のオフセットを変更しました：{ $count } 枚の写真
library-status-capture-time-reset = 撮影時刻をリセットしました：{ $count } 枚の写真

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
        [estimated] ファイルの更新日時から推定
        [edited] 編集済み
       *[legacy] 旧形式
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ファイルの更新日時から推定
        [edited] 編集済み
       *[legacy] 旧形式
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ファイルの更新日時から推定
        [edited] 編集済み
       *[legacy] 旧形式
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ファイルの更新日時から推定
        [edited] 編集済み
       *[legacy] 旧形式
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = コメント
library-comments-multiple = コメントは 1 枚の写真ずつ編集します。コメントを読んだり書いたりするには、1 枚の写真を選択してください。
library-comments-video = このバージョンでは、動画にコメントはありません。
library-no-comments-yet = コメントはまだありません。
library-comment-signed-hint = 新しいコメントには「{ $author }」という署名が付きます。名前はコラボレーションの設定で変更できます。
library-write-comment = コメントを書く
library-delete-comment-question = このコメントを削除しますか？
library-status-comment-added = コメントを追加しました
library-status-comment-saved = コメントを保存しました
library-status-comment-deleted = コメントを削除しました

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] タイトル
    [caption] キャプション
    [creator] 作成者
   *[copyright] 著作権
}
library-description-field-in-text = { $field ->
    [title] タイトル
    [caption] キャプション
    [creator] 作成者
   *[copyright] 著作権
}
library-gps-location-in-text = GPS 位置情報
library-custom-field = カスタムフィールド
library-custom-field-in-text = 「{ $name }」
library-remove-field-hint = { $field } を削除
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] タイトル
        [caption] キャプション
        [creator] 作成者
        [location] GPS
       *[copyright] 著作権
    }
    [custom] { $name }
   *[custom-missing] カスタムフィールド
} を変更しました：{ $count } 枚の写真
library-remove-field-question = { $count } 枚の写真の { $field } を削除しますか？
library-replace-field-question = { $count } 枚の写真の { $field } を置き換えますか？
library-description-question-text = うち一部にはすでに入力されています。
library-fill-creator-copyright = 作成者と著作権を入力
library-fill-creator-copyright-hint = 不足している箇所に、設定のテキストを使用します
library-status-creator-copyright-changed = 作成者と著作権を変更しました：{ $count } 枚の写真
library-custom-fields-button = カスタムフィールド…
library-custom-fields-hint = 顧客や案件番号など、他の情報のためのフィールドを追加します
library-fill-in-menu = 入力 ⏷
library-fill-in-hint = まだ値がないカスタムフィールドにテンプレートを使用します
library-status-template-nothing = { $name }：入力するものはありませんでした
library-status-template-changed = { $name }：{ $count } 枚の写真を変更しました
library-error-gps-location = GPS 位置情報ではありません：48.505, 2.26 のような度数で入力してください
library-different-values = 値が異なります
library-location-hint = 例：48.505, 2.26
library-error-find-photos-without-metadata = メタデータのない写真を見つけられませんでした：{ $technical-details }
library-error-read-photos-metadata = 写真のメタデータを読み込めませんでした：{ $technical-details }
library-template-added-hint = 作成者または著作権がないインポート済みの写真に追加されます。
library-your-name-hint = あなたの名前
library-copyright-hint = © { "{year}" } あなたの名前
library-year-hint = { "{year}" } は写真が撮影された年です。

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR に統合…
library-merge-to-hdr-hint = 同じシーンを異なる露出で撮影した RAW 写真から 1 枚の写真を作成します。明るい部分と暗い部分にディテールがあり、RAW 写真と同じように編集できます
library-merge-to-panorama = パノラマに統合…
library-merge-to-panorama-hint = 重なり合う RAW 写真から 1 枚のワイドな写真を作成します。RAW 写真と同じように編集できます
library-status-merge-wait = 他の写真の統合が完了するまで待ってください
library-status-merge-select-two = 異なる写真を 2 枚以上選択してください
library-merge-title = { $count } 枚の写真を{ $kind ->
    [hdr] HDR
   *[panorama] パノラマ
} に統合
library-merge-saved-as = 写真の隣に DNG ファイルとして保存されます。元の写真はそのまま残ります。
library-merge-problem-raw-only = 統合できるのは RAW 写真だけです
library-merge-problem-too-many = 選択できるのは最大 { $max } 枚です
library-merge-problem-cameras = 写真が異なるカメラで撮影されています
library-status-merging = 写真を統合しています…
library-status-merging-stopped = 統合を停止しました
library-error-merge = 写真を統合できませんでした：{ $technical-details }
library-merge-progress = 写真を統合中
library-hdr-description = 新しい写真は中間の露出で撮影した写真のように見えますが、明るい部分と暗い部分のディテールを保持しています。「現像」で「露出」を下げ、「シャドウ」を上げると表示されます。
library-hdr-align = 写真を位置合わせ
library-hdr-align-hint = 三脚を使わずに撮影した写真向けです
library-hdr-remove-movement = 動きを除去
library-hdr-remove-movement-hint = 人や葉など、何かが動いた箇所では 1 枚の写真だけを使用します
library-panorama-description = 写真は重なり合っている必要があり、理想は 3 分の 1 程度です。また、同じ場所から撮影されている必要があります。順序は問いません。
library-projection = 投影法
library-projection-name = { $projection ->
    [automatic] 自動
    [perspective] 遠近法
    [cylinder] 円筒
   *[sphere] 球面
}
library-projection-hint = { $projection ->
    [automatic] 写真に写っている範囲に応じて投影法を選びます
    [perspective] すべての直線が直線のままになります。狭い画角向けです
    [cylinder] 垂直な線が直線のままになります。広い画角向けです
   *[sphere] 広く高い画角向けです。全周まで対応します
}
library-panorama-crop = 空白の端をクロップ
library-panorama-crop-hint = パノラマの端は直線ではありません。これがないと、周囲の部分が黒くなります
library-status-merged = { $name } に統合しました{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned } 枚の写真は位置合わせできませんでした
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = 行方不明のファイルを検索…
library-find-missing-file-hint = ファイルの現在の場所を選びます。同じように移動された他の行方不明の写真も見つかります
library-search-folder-button = フォルダー内を行方不明のファイルについて検索…
library-search-folder-hint = フォルダーとそのサブフォルダー内で、名前と内容によってライブラリのすべての行方不明ファイルを探します
library-missing-files = 行方不明のファイル：{ $count }
library-missing-files-hint = ファイルが移動、名前変更、削除されたか、ディスクが接続されていません
library-show-only-these = これらだけを表示
library-status-wait-search-import = 現在の検索またはインポートが完了するまで待ってください
library-status-looking-for-missing = 行方不明のファイルを探しています…
library-error-check-files = ファイルを確認できませんでした：{ $technical-details }
library-error-no-file-found = ファイルを再度見つけることができませんでした：{ $technical-details }
library-stop-search = 検索を停止
library-progress-of = { $done } / { $total }
library-status-search-result = { $state ->
    [stopped] 検索を停止しました
   *[finished] 検索が完了しました
}：{ $found } 枚の写真が再度見つかりました{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } 件の RAW 写真の JPEG
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }行方不明のまま：{ $missing } 件
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }読み込めなかった写真：{ $failed } 枚
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } を検索
library-search-folder-dialog-title = フォルダー内を行方不明のファイルについて検索

# Library RAW+JPEG pairs.
library-combine-pairs = RAW と JPEG を結合
library-combine-pairs-hint = 同じ名前の選択した RAW と JPEG または HEIC の写真は、同じフォルダーにあるか、同じ時刻に撮影された場合に 1 枚の写真にまとまります。ファイルは元の場所に残ります
library-separate-pairs = RAW と JPEG を分離
library-separate-pairs-hint = JPEG は同じメタデータを持ち、編集がない独立した写真になります
library-error-find-pairs = RAW と JPEG のペアを見つけられませんでした：{ $technical-details }
library-status-pairs-not-combined-copies = 結合されませんでした。JPEG に仮想コピーがあるためです。先に削除してください
library-status-pairs-none-selected = 同じ名前の RAW と JPEG の写真が選択されていません
library-status-pairs-combined = RAW と JPEG を結合しました：{ $count } 枚の写真
library-error-combine-pairs = RAW と JPEG を結合できませんでした：{ $technical-details }
library-pair-question-title = { $count } 枚の写真の RAW と JPEG を結合しますか？
library-pair-question-text = RAW 写真と JPEG 写真で評価、ラベル、フラグ、テキストのいずれかが異なるか、JPEG に編集があります。どちらを残しますか？両方のキーワードとフォルダーは保持されます。
action-combine = 結合
library-pair-raw-choice = RAW 写真のもの
library-pair-raw-hint = JPEG 写真の編集は削除されます。この操作は元に戻せません。
library-pair-jpeg-choice = JPEG 写真のもの
library-pair-jpeg-hint = 編集がある場合、それが RAW 写真の編集を置き換えますが、元の編集は履歴に残ります。RAW 写真では見え方が異なる場合があります。
library-error-separate-pairs = RAW と JPEG を分離できませんでした：{ $technical-details }
library-status-pairs-separated = RAW と JPEG を分離しました：{ $count } 枚の写真{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }失敗：{ $failed } 件
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = 類似した写真を探しています…
library-error-find-similar = 類似した写真を見つけられませんでした：{ $technical-details }
library-similar-photos-button = 類似した写真：{ $count } グループ…
library-show-kept-button = 以前に保持した { $count } 枚の写真を表示…
library-show-kept-hint = 保持したい類似した写真について、もう一度判断します
library-similar-stop-hint = すでに比較した写真は、次回は読み込まれません
library-similar-progress-hint = 類似した写真を探しています
library-status-similar-found = { $state ->
    [stopped] 類似写真の検索を停止しました。次回はその続きから再開します
    [no-new] { $count } 枚の写真の中に新しい類似写真はありません
    [none] { $count } 枚の写真の中に類似写真はありません
   *[found] { $count } 枚の写真の中に { $groups } グループの類似写真があります
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }以前に保持：{ $kept } 件
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }比較できなかった写真：{ $left-out } 枚
}
library-similar-choice-name = { $choice ->
    [skip] 削除
    [replace] 置き換え
   *[keep-both] 両方を保持
}
library-similar-choice-description = { $choice ->
    [skip] 左の写真だけを残します
    [replace] 右の写真のファイルと、左の写真の編集を使用します
   *[keep-both] 両方とも残り、二度と一緒に検出されません
}
library-similar-choice-key-hint = { $choice ->
    [skip] 右の写真は、適用するとライブラリから削除されます。
    [replace] 左の写真はファイル以外をすべて保持します。右の項目は独自の編集とともに削除されます。以前のファイルはディスクに残ります。
   *[keep-both] どちらかが別のファイルを持つまで、そのままです。
} キー { $number } も使えます
library-similar-choice-disabled-hint = RAW ファイルと別の形式は互いに置き換えられず、RAW と JPEG ファイルで構成される写真も同様です
library-similar-kept-before = 以前に保持
library-similar-undecided = 未決定
library-similar-stays = 残る
library-similar-similar = 類似
library-similar-better-hint = 左の写真の代わりにこれが残り、左の写真については後で判断します
library-similar-remove-rest = 残りを削除
library-similar-remove-rest-hint = このグループのうち、判断していない写真をすべて削除します。選択を適用するまでは何も起こりません
library-similar-measuring = シャープネスを比較しています…
library-similar-undecided-count = 未決定：{ $count } 件
library-similar-apply = 選択を適用
library-similar-apply-confirm = 選択を適用…
library-similar-apply-disabled-hint = まだ選択がありません。未決定の写真は残ります
library-similar-decisions-summary = 削除：{ $removed } · 置き換え：{ $replaced } · 保持：{ $kept }
library-status-similar-applied = 類似した写真：{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] 置き換え：{ $replaced } 件
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }削除：{ $removed } 件
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }保持：{ $kept } 件
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } 枚の写真は別のファイルを使用し、編集を保持します。
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed } 枚の写真は、仮想コピー、編集、評価、キーワードとともに削除されます。
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept } 枚の写真は保持され、二度と類似写真として検出されません。
}
library-similar-close-question = { $count } 件の選択を適用せずに閉じますか？
library-similar-close-text = すべての写真はそのまま残ります。
action-close = 閉じる
library-similar-apply-question = { $count } 件の選択を適用しますか？
action-apply = 適用
library-similar-undo-hint = Lumenark を閉じるまでは、この操作を元に戻せます。
library-similar-undo-hover-hint = Lumenark を閉じるまでは、この操作を元に戻せます
library-similar-show-kept-button = 以前に保持した { $count } 件を表示…
library-similar-show-kept-hint = 保持したい類似写真を含めて、もう一度検索します
library-similar-keep-files = 削除したファイルをディスクに残す
library-similar-trash-files = 削除したファイルをゴミ箱に移動する
library-similar-trash-warning = ⚠ オリジナル、XMP サイドカー、RAW 写真の JPEG ファイルがフォルダーから移動します。この操作は元に戻せません。その後、ライブラリの以前の変更も元に戻せなくなります
library-status-similar-wait-loaded = 両方の写真が読み込まれるまで待ってから、もう一度試してください
library-error-similar-save-edits = 編集の保存に失敗したため、何も変更されませんでした：{ $technical-details }
library-similar-all-photos = すべての写真
library-similar-all-photos-hint = すべての写真に戻ります（Esc）
library-similar-group-of = グループ { $group } / { $groups }、{ $count } 枚の写真
library-similar-identical = ファイルは同一です
library-similar-look-alike = 見た目が似ています。コピーか、同じ被写体の別の写真である可能性があります
library-similar-not-compared = 未比較：{ $count } 枚の写真
library-similar-missing-files = 行方不明のファイル：{ $count }
library-similar-not-read = 未読み込み
library-similar-apply-first = 先に選択を適用してください
library-similar-video = 動画

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = 元に戻す
library-redo = やり直す
library-undo-hint = { $travel ->
    [undo] 元に戻す
   *[redo] やり直す
}：{ $step ->
    [add-to-folder] フォルダーへの追加
    [remove-from-folder] フォルダーから外す
    [create-folder] フォルダーの作成
    [create-smart-folder] スマートフォルダーの作成
    [create-project] プロジェクトの作成
    [project-settings] プロジェクト設定
    [change-smart-folder] スマートフォルダーの変更
    [move-folder] フォルダーの移動
    [rename-folder] フォルダーの名前変更
    [delete-folder] フォルダーの削除
    [add-keyword] キーワードの追加
    [create-keyword] キーワードの作成
    [remove-keyword] キーワードを外す
    [rename-keyword] キーワードの名前変更
    [move-keyword] キーワードの移動
    [merge-keywords] キーワードの統合
    [delete-keyword] キーワードの削除
    [custom-field] カスタムフィールド
    [metadata-template] メタデータテンプレート
    [remove-from-library] ライブラリから削除
    [resolve-similar] 類似写真の判断
    [rating] 評価
    [label] ラベル
    [flag] フラグ
    [title] タイトル
    [caption] キャプション
    [creator] 作成者
    [copyright] 著作権
    [location] 位置情報
    [creator-and-copyright] 作成者と著作権
    [capture-time] 撮影時刻
    [capture-time-offset] 撮影時刻のオフセット
    [import] インポート
   *[reset-capture-time] 撮影時刻のリセット
}
library-nothing-to-undo = { $travel ->
    [undo] 元に戻す操作がありません
   *[redo] やり直す操作がありません
}
library-status-nothing-to-travel = { $travel ->
    [undo] ライブラリに元に戻す操作がありません
   *[redo] ライブラリにやり直す操作がありません
}
library-status-travel = { $verb ->
    [undo] 元に戻しました
   *[redo] やり直しました
}：{ $step ->
    [add-to-folder] フォルダーへの追加
    [remove-from-folder] フォルダーから外す
    [create-folder] フォルダーの作成
    [create-smart-folder] スマートフォルダーの作成
    [create-project] プロジェクトの作成
    [project-settings] プロジェクト設定
    [change-smart-folder] スマートフォルダーの変更
    [move-folder] フォルダーの移動
    [rename-folder] フォルダーの名前変更
    [delete-folder] フォルダーの削除
    [add-keyword] キーワードの追加
    [create-keyword] キーワードの作成
    [remove-keyword] キーワードを外す
    [rename-keyword] キーワードの名前変更
    [move-keyword] キーワードの移動
    [merge-keywords] キーワードの統合
    [delete-keyword] キーワードの削除
    [custom-field] カスタムフィールド
    [metadata-template] メタデータテンプレート
    [remove-from-library] ライブラリから削除
    [resolve-similar] 類似写真の判断
    [rating] 評価
    [label] ラベル
    [flag] フラグ
    [title] タイトル
    [caption] キャプション
    [creator] 作成者
    [copyright] 著作権
    [location] 位置情報
    [creator-and-copyright] 作成者と著作権
    [capture-time] 撮影時刻
    [capture-time-offset] 撮影時刻のオフセット
    [import] インポート
   *[reset-capture-time] 撮影時刻のリセット
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }変更するものは残っていません
   *[count] { ", " }{ $count } 枚の写真
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = { $count } 枚の写真のインポートを元に戻しますか？
library-undo-import-text = インポート以降に加えたすべての変更を含めて、ライブラリから削除されます。ファイルはディスクに残り、ライブラリが以前から持っていた写真はそのままです。ライブラリの他の内容を変更するか Lumenark を閉じるまでは、「やり直す」ですべてを元に戻せます。{ $note-kind ->
    [zero] { "" }
    [told] { " " }共有プロジェクトの他のメンバーに通知され、そのファイルも残ります。
   *[told-and-deleted] { " " }共有プロジェクトの他のメンバーに通知され、受け取ったファイルはゴミ箱に移動します。
}
library-undo-import-confirm = インポートを元に戻す
library-undo-import-decline = 写真を保持する
library-remove-question = { $count } 枚の写真をライブラリから削除しますか？
library-remove-text = 編集、評価、キーワードは削除されます。Lumenark を閉じるまでは、この操作を元に戻せます。ファイルはディスクに残ります。ここだけで写真を非表示にするには、代わりにフォルダーから外してください。{ $note-kind ->
    [zero] { "" }
    [told] { " " }共有プロジェクトの他のメンバーに通知され、そのファイルも残ります。
   *[told-and-deleted] { " " }共有プロジェクトの他のメンバーに通知され、受け取ったファイルはゴミ箱に移動します。
}
library-remove-confirm = ライブラリから削除
library-status-removed-from-library = ライブラリから { $count } 枚の写真を削除しました
library-error-save-edits = 編集を保存できませんでした：{ $technical-details }
library-trash-question = { $count } 枚の写真をゴミ箱に移動しますか？
library-trash-text = 元の写真、既存の XMP サイドカー（両方の命名規則）、および RAW+JPEG のペアとそのサイドカーは、完全に消去されるのではなく、OS のゴミ箱に移動されます。写真のすべてのファイルが正常に移動すると、そのカタログエントリ、編集、評価、キーワードが削除されます。選択されていない仮想コピーを持つ共有オリジナルはスキップされます。インポート、監視フォルダー、書き出し、サイドカーの書き込み、写真の読み込みのいずれかが実行中の場合、Lumenark は待機してから再試行するよう求めます。Lumenark はこの操作を元に戻せず、ライブラリの元に戻す／やり直しの履歴を消去します。ファイルの移動に失敗した場合、それ以前のファイルはすでにゴミ箱に移動されている可能性があります。レポートに一覧表示されます。OS のゴミ箱から復元して再インポートしてください{ $note-kind ->
    [zero] { "" }
    [told] { " " }共有プロジェクトの他のメンバーに通知され、そのファイルも残ります。
   *[told-and-deleted] { " " }共有プロジェクトの他のメンバーに通知され、受け取ったファイルはゴミ箱に移動します。
}
action-move-to-trash = ゴミ箱に移動
library-trash-warning = ⚠ ファイルは現在のフォルダーから移動します。これはカタログのみの削除とは別の操作です
library-error-trash-save-edits = 編集の保存に失敗したため、ファイルは移動されませんでした：{ $technical-details }
library-error-files-not-moved-busy = ファイルは移動されませんでした：インポート、監視フォルダー、書き出し、サイドカーの書き込み、写真の読み込みが完了するのを待ってから、もう一度試してください
library-status-trash = { $removed-kind ->
    [zero] ライブラリから削除された写真はありません
   *[nonzero] { $removed } 枚の写真をゴミ箱に移動しました
}{ $failed-kind ->
    [zero] { " (" }{ $files } 件のファイル{ ")" }
   *[nonzero] { "; " }失敗：{ $failed } 枚の写真
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] ファイルは移動されましたが、ライブラリの更新に失敗しました：{ $technical-details }
        [recheck-photo-failed] 処理前に写真を再確認できませんでした：{ $technical-details }
        [changed-before-processing] 処理前にカタログまたはファイルが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
        [catalog-changed-during-move] ファイルの移動中にカタログが変更されました。エントリは保持されました。それ以上のファイルは移動されませんでした
        [recheck-catalog-failed] ファイルの移動中にカタログを再確認できませんでした：{ $technical-details }。エントリは保持されました。それ以上のファイルは移動されませんでした
        [move-failed] { $problem-path } をゴミ箱に移動できませんでした：{ $technical-details }
        [catalog-changed-retry] ファイルの移動中にカタログが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
        [catalog-remove-failed] ファイルはゴミ箱に移動されましたが、カタログエントリの削除に失敗しました：{ $technical-details }
        [same-file-as-companion] オリジナルとそのペアは同じファイルです
        [compare-companion-failed] オリジナルとそのペアを比較できませんでした：{ $technical-details }
        [inspect-sidecars-failed] { $problem-path } のサイドカーを検査できませんでした：{ $technical-details }
        [sidecar-cataloged-as-photo] サイドカー { $problem-path } は写真 { $problem-other } としてもカタログに登録されています
        [check-sidecar-cataloged-failed] サイドカー { $problem-path } がカタログに登録されているか確認できませんでした：{ $technical-details }
        [check-sidecar-ownership-failed] { $problem-path } のサイドカーの所有元を確認できませんでした：{ $technical-details }
        [sidecar-shared] サイドカー { $problem-path } は { $problem-other } でも使用されています。それを共有するすべての写真を選択してください
        [file-shared] { $problem-path } は { $problem-other }（カタログ ID { $problem-catalog-id }）でも使用されています。ゴミ箱に移動する前に、すべての仮想コピーと参照を選択してください
        [not-regular-file] { $problem-path } は通常のファイルではありません
        [file-missing] { $problem-path } が見つかりません
        [file-inaccessible] { $problem-path } にアクセスできません：{ $technical-details }
        [check-shared-failed] { $problem-path } が共有されているか確認できませんでした：{ $technical-details }
        [duplicate-path-in-plan] { $problem-path } は削除計画に複数のパスがあります。影響を受ける単位のファイルは移動されませんでした
        [same-file-check-failed] { $problem-path } と { $problem-other } が同じファイルかどうか確認できませんでした：{ $technical-details }。影響を受ける単位のファイルは移動されませんでした
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ ゴミ箱への移動に注意が必要です
library-trash-report-text = 失敗した写真はライブラリに残ります。移動済みのファイルは OS のゴミ箱にあり、Lumenark では元に戻せません
library-trash-failure = { $path }{ "\u000A" }技術的な詳細：{ $problem-kind ->
    [refresh-failed] ファイルは移動されましたが、ライブラリの更新に失敗しました：{ $technical-details }
    [recheck-photo-failed] 処理前に写真を再確認できませんでした：{ $technical-details }
    [changed-before-processing] 処理前にカタログまたはファイルが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-changed-during-move] ファイルの移動中にカタログが変更されました。エントリは保持されました。それ以上のファイルは移動されませんでした
    [recheck-catalog-failed] ファイルの移動中にカタログを再確認できませんでした：{ $technical-details }。エントリは保持されました。それ以上のファイルは移動されませんでした
    [move-failed] { $problem-path } をゴミ箱に移動できませんでした：{ $technical-details }
    [catalog-changed-retry] ファイルの移動中にカタログが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-remove-failed] ファイルはゴミ箱に移動されましたが、カタログエントリの削除に失敗しました：{ $technical-details }
    [same-file-as-companion] オリジナルとそのペアは同じファイルです
    [compare-companion-failed] オリジナルとそのペアを比較できませんでした：{ $technical-details }
    [inspect-sidecars-failed] { $problem-path } のサイドカーを検査できませんでした：{ $technical-details }
    [sidecar-cataloged-as-photo] サイドカー { $problem-path } は写真 { $problem-other } としてもカタログに登録されています
    [check-sidecar-cataloged-failed] サイドカー { $problem-path } がカタログに登録されているか確認できませんでした：{ $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } のサイドカーの所有元を確認できませんでした：{ $technical-details }
    [sidecar-shared] サイドカー { $problem-path } は { $problem-other } でも使用されています。それを共有するすべての写真を選択してください
    [file-shared] { $problem-path } は { $problem-other }（カタログ ID { $problem-catalog-id }）でも使用されています。ゴミ箱に移動する前に、すべての仮想コピーと参照を選択してください
    [not-regular-file] { $problem-path } は通常のファイルではありません
    [file-missing] { $problem-path } が見つかりません
    [file-inaccessible] { $problem-path } にアクセスできません：{ $technical-details }
    [check-shared-failed] { $problem-path } が共有されているか確認できませんでした：{ $technical-details }
    [duplicate-path-in-plan] { $problem-path } は削除計画に複数のパスがあります。影響を受ける単位のファイルは移動されませんでした
    [same-file-check-failed] { $problem-path } と { $problem-other } が同じファイルかどうか確認できませんでした：{ $technical-details }。影響を受ける単位のファイルは移動されませんでした
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }ゴミ箱に移動済み：{ $moved }
}
library-trash-see-report = レポートを見る
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = 技術的な詳細：{ $problem-kind ->
    [refresh-failed] ファイルは移動されましたが、ライブラリの更新に失敗しました：{ $technical-details }
    [recheck-photo-failed] 処理前に写真を再確認できませんでした：{ $technical-details }
    [changed-before-processing] 処理前にカタログまたはファイルが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-changed-during-move] ファイルの移動中にカタログが変更されました。エントリは保持されました。それ以上のファイルは移動されませんでした
    [recheck-catalog-failed] ファイルの移動中にカタログを再確認できませんでした：{ $technical-details }。エントリは保持されました。それ以上のファイルは移動されませんでした
    [move-failed] { $problem-path } をゴミ箱に移動できませんでした：{ $technical-details }
    [catalog-changed-retry] ファイルの移動中にカタログが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-remove-failed] ファイルはゴミ箱に移動されましたが、カタログエントリの削除に失敗しました：{ $technical-details }
    [same-file-as-companion] オリジナルとそのペアは同じファイルです
    [compare-companion-failed] オリジナルとそのペアを比較できませんでした：{ $technical-details }
    [inspect-sidecars-failed] { $problem-path } のサイドカーを検査できませんでした：{ $technical-details }
    [sidecar-cataloged-as-photo] サイドカー { $problem-path } は写真 { $problem-other } としてもカタログに登録されています
    [check-sidecar-cataloged-failed] サイドカー { $problem-path } がカタログに登録されているか確認できませんでした：{ $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } のサイドカーの所有元を確認できませんでした：{ $technical-details }
    [sidecar-shared] サイドカー { $problem-path } は { $problem-other } でも使用されています。それを共有するすべての写真を選択してください
    [file-shared] { $problem-path } は { $problem-other }（カタログ ID { $problem-catalog-id }）でも使用されています。ゴミ箱に移動する前に、すべての仮想コピーと参照を選択してください
    [not-regular-file] { $problem-path } は通常のファイルではありません
    [file-missing] { $problem-path } が見つかりません
    [file-inaccessible] { $problem-path } にアクセスできません：{ $technical-details }
    [check-shared-failed] { $problem-path } が共有されているか確認できませんでした：{ $technical-details }
    [duplicate-path-in-plan] { $problem-path } は削除計画に複数のパスがあります。影響を受ける単位のファイルは移動されませんでした
    [same-file-check-failed] { $problem-path } と { $problem-other } が同じファイルかどうか確認できませんでした：{ $technical-details }。影響を受ける単位のファイルは移動されませんでした
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = 編集とメタデータをサイドカーに保存
library-save-sidecars-hint = 各写真の隣に XMP ファイルを作成または更新します。他のアプリケーションはそこから評価、キーワード、タイトルなどを読み取ることができます。編集も含まれますが、Lumenark だけがそれを理解できます
library-reimport-sidecars = サイドカーからメタデータを再インポート…
library-error-find-sidecar-changes = サイドカーの変更が見つかりませんでした：{ $technical-details }
library-error-write-sidecars = サイドカーを書き込めませんでした：{ $technical-details }
library-status-sidecars-not-written = { $count } 件のサイドカーが書き込まれませんでした。設定を確認してください{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = 他のメタデータを含む { $count } 件のサイドカーは上書きされませんでした。設定を確認してください
library-error-sidecars-save-edits = 編集の保存に失敗したため、サイドカーは保存されませんでした：{ $technical-details }
library-status-saving-sidecars = サイドカーを保存しています…
library-error-save-sidecars = サイドカーを保存できませんでした：{ $technical-details }
library-status-sidecars-saved = サイドカー：{ $saved } 件を保存{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } 件は保存するものがありません
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } 件は仮想コピーにサイドカーがないため保存されません
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } 件は他のメタデータがあり上書きされません
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } 件が失敗
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = { $count } 枚の写真のサイドカーを上書きしますか？
library-overwrite-text = これらのファイルには、ライブラリにない評価、キーワード、タイトル、編集が含まれています。ファイルを上書きすると、これらの標準値が失われる可能性があります。保持するには、キャンセルして先にメタデータを再インポートしてください。他のアプリケーションの編集はファイルに残ります。不明または新しいコメントは引き続き上書きをブロックします。スレッドをマージできるように、それらを明示的に再インポートしてください。
action-overwrite = 上書き
library-error-overwrite-sidecars = サイドカーを上書きできませんでした：{ $technical-details }
library-overwrite-sidecars-question = サイドカーを上書きしますか？
library-overwrite-sidecars-text = これらのファイルにのみ存在する評価、キーワード、タイトル、その他の標準値は失われる可能性があります。他のアプリケーションの編集はファイルに残ります。不明または新しいコメントは引き続き上書きをブロックし、スレッドをマージするために明示的な再インポートが必要です。
library-reimport-question = サイドカーからメタデータを再インポートしますか？
library-reimport-text = 評価やキーワードなどのライブラリ内の標準メタデータは、XMP サイドカー内の内容に置き換えられます。これは元に戻せません。編集は Lumenark が書き込んだ場合にのみ置き換えられ、履歴に残ります。コメントは置き換えではなく、安定した ID とリビジョンでマージされます。読み取れないコメントのエンベロープは報告され、部分的にはインポートされません。
action-reimport = 再インポート
library-reimport-preview-question = { $count } 枚の写真を再インポートしますか？
library-reimport-preview-text = この再インポートにより、標準およびカスタムのメタデータが置き換えられます。コメントは安定した ID とリビジョンでマージされるため、どちらか一方にのみ存在するエントリは残ります。読み取れないエンベロープは、そのエントリを部分的にインポートせずに報告されます。他社の現像マッピングとすべての互換性の問題を確認してください。確認された他社のマッピングは、対応するグローバルコントロールのみを変更します。無関係な現像編集と他社の XMP は保持されます。
library-error-preview-reimport = 再インポートのプレビューを表示できませんでした：{ $technical-details }
library-error-reimport = メタデータを再インポートできませんでした：{ $technical-details }
library-status-reimport = メタデータ：{ $replaced } 件を再インポート{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } 件はサイドカーがありません
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } 件は編集がなく、削除されたコピーに属しています
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } 件の他社の現像マッピング
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } 件はコメントがインポートされませんでした
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } 件が失敗
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = ネイティブの Lumenark グラフは他社の設定より優先されます。
library-sidecar-custom-metadata = カスタムメタデータ
library-sidecar-custom-metadata-issue = { $field }：{ $kind ->
    [invalid-envelope] カスタムメタデータのエンベロープが無効です
    [unsupported-version] サポートされていないカスタムメタデータのバージョンです
    [invalid-definition] カスタムフィールドの定義が無効です
    [unsupported-definition] サポートされていないカスタムフィールドの定義です
    [definition-conflict] カスタムフィールドの定義が競合しています
    [duplicate-field] カスタムフィールドが重複しています
   *[invalid-value] カスタムフィールドの値が無効です
}
library-sidecar-comments-not-imported = コメントがインポートされませんでした：{ $reason }
library-sidecar-assumed-process = Process 2012 と想定
library-sidecar-unknown-process = 不明
library-sidecar-mapping-summary = { $source } — マッピング v{ $mapping-version }、プロセス { $process }。パラメーターマッピングはピクセルの同一性を保証するものではありません。
library-sidecar-not-read = 未読み込み
library-sidecar-settings-text = 写真の隣に XMP サイドカーを書き込む
library-sidecar-settings-hint = 他のアプリケーションはそこから評価、キーワード、タイトルなどを読み取ることができます。編集も含まれますが、Lumenark だけがそれを理解できます。ライブラリにすでにある写真のファイルも作成されます。
library-sidecar-naming = 新しいファイルの名前
library-sidecar-naming-with-extension = photo.cr3.xmp（darktable、digiKam）
library-sidecar-naming-without-extension = photo.xmp（Lightroom、Capture One）
library-sidecar-writing = サイドカーを書き込んでいます…
library-sidecar-missing-photos = { $count } 枚の写真が見つかりません。サイドカーを書き込むには、それらのドライブを接続してください。
library-sidecar-not-written = 未書き込み
library-sidecar-unread-title = ライブラリにないメタデータを含んでいます
library-sidecar-unread-hint = 保持するには、ライブラリで写真を選択し、メタデータを再インポートしてください。
action-try-again = もう一度試す
library-sidecar-overwrite = 上書き…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = ギャラリーからの新しいフィードバック：{ $count } 枚の写真
library-error-feedback-ask = ギャラリーのフィードバックを問い合わせできませんでした：{ $technical-details }
library-error-feedback-store = 変更を保存できませんでした：{ $technical-details }
library-status-feedback-hidden = 訪問者にはもう表示されません
library-status-feedback-shown = 訪問者に再び表示されます
library-error-feedback-change-visible = 訪問者に表示する内容を変更できませんでした：{ $technical-details }
library-error-feedback-change-visible-not-found = 訪問者に表示する内容を変更できませんでした：Hub はこれを実行できませんでした：Hub はそれを認識していません
library-status-feedback-one-new = ギャラリーに新しいコメントまたは評価が 1 件あります
library-status-feedback-new = ギャラリーに新しいコメントまたは評価が { $count } 件あります
library-error-feedback-store-gallery = ギャラリーのフィードバックを保存できませんでした：{ $technical-details }
library-error-feedback-read = ギャラリーのフィードバックを読み込めませんでした：{ $technical-details }
library-error-feedback-store-seen = 表示済みの内容を保存できませんでした：{ $technical-details }
library-status-feedback-busy = Lumenark が Hub に問い合わせています。しばらくしてからもう一度試してください
library-status-feedback-connect-hub = まず「設定」の「コラボレーション」ページで Hub に接続してください
library-feedback-from-galleries = ギャラリーから
library-feedback-average = ★ { $average }（{ $count } 人の訪問者による評価）
action-use = 使用
library-feedback-use-hint = 自分でもこの写真に同じものを付けます
library-feedback-used-hint = この写真には自分も同じものを付けています
library-feedback-visitor = 訪問者
library-feedback-author-hint = 「{ $author }」（ギャラリー「{ $gallery }」の訪問者）、{ $time }
library-feedback-new-badge = 新着
library-feedback-gallery = ギャラリー「{ $gallery }」
library-feedback-hidden = 非表示
action-show-again = 再度表示
library-feedback-show-again-hint = ギャラリーのすべての訪問者に再び表示されます
action-hide = 非表示
library-feedback-hide-hint = ギャラリーの訪問者にはもう表示されません

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = 「{ $name }」にアクセスできなくなりました。このコンピューターには、削除するまで残ります
library-status-received-changes = 「{ $name }」で { $count } 枚の写真の変更を受信しました
library-status-removed-for-everyone = 誰かが全員のために { $count } 枚の写真を削除しました。ファイルはゴミ箱にあります
library-error-read-shared-projects = 共有プロジェクトを読み込めませんでした：{ $technical-details }
library-error-shared-not-synced = 共有プロジェクトが同期されていません：{ $technical-details }
library-shared-removed-by = { $by } がこの写真を共有プロジェクトから削除しました
library-shared-removed-note = このコンピューターにはまだあります。それに対して行う操作は他の人に送信されません。
library-shared-removed-hint = 共有されていた編集、評価、説明はリセットされました
library-shared-bring-back = 編集を戻す
library-shared-remove-here = ここからも削除…
library-shared-newer-edits = 誰かが新しいバージョンの Lumenark でこの写真を編集しました。表示するには Lumenark を更新してください。それまでの間、あなたの編集はこのコンピューターに残ります。
library-error-bring-edits-back = 編集を戻せませんでした：{ $technical-details }
library-status-edits-back = 編集が戻りました。履歴で元に戻すことができます
library-shared-limits-view = この共有プロジェクトの写真は表示のみできます。編集するには、他の人に表示されない仮想コピーを作成するか、プロジェクトの所有者に権限を依頼してください。
library-shared-limits-comment = この共有プロジェクトの写真にはコメントを付け、評価することができます。編集するには、他の人に表示されない仮想コピーを作成するか、プロジェクトの所有者に権限を依頼してください。
library-note-for-others-delete =  共有プロジェクトの他のメンバーに通知され、受け取ったファイルはゴミ箱に移動されます。
library-note-for-others-keep =  共有プロジェクトの他のメンバーに通知され、彼らのファイルもそのまま残ります。
library-error-retry-sync = もう一度試せませんでした：{ $technical-details }
library-sign-synced = 共有、同期済み
library-sign-busy = 共有、同期中
library-sign-off = 共有、オフライン
library-sign-attention = 共有、注意が必要
library-sign-ended = このプロジェクトにアクセスできなくなりました。このコンピューターには、削除するまで残ります
library-sign-conflict-one = あなたと他の誰かが同じ値を変更しました。クリックして決定してください
library-sign-conflicts = あなたと他の人が同じ { $count } 個の値を変更しました。クリックして決定してください
library-sign-refused = Hub は { $count } 件の変更を受け入れませんでした
library-sign-too-new = 誰かが新しいバージョンの Lumenark で写真を編集しました。表示するには更新してください
library-sign-hub-off = Lumenark Hub がオフになっているか、このプロジェクトは別の Hub にあります{ $waiting-kind ->
    [zero] { "" }
    [one] { ". 1 枚の写真またはフォルダーが送信を待っています" }
   *[many] { ". " }{ $waiting } 枚の写真またはフォルダーが送信を待っています
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". 1 枚の写真またはフォルダーが送信を待っています" }
   *[many] { ". " }{ $waiting } 枚の写真またはフォルダーが送信を待っています
}
library-sign-trash-problem = 誰かが全員のために写真を削除しましたが、{ $problem-kind ->
    [refresh-failed] ファイルは移動されましたが、ライブラリの更新に失敗しました：{ $technical-details }
    [recheck-photo-failed] 処理する前に写真を再確認できませんでした：{ $technical-details }
    [changed-before-processing] 処理する前にカタログまたはファイルが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-changed-during-move] ファイルの移動中にカタログが変更されました。エントリは保持されました。それ以上のファイルは移動されませんでした
    [recheck-catalog-failed] ファイルの移動中にカタログを再確認できませんでした：{ $technical-details }。エントリは保持されました。それ以上のファイルは移動されませんでした
    [move-failed] { $problem-path } をゴミ箱に移動できませんでした：{ $technical-details }
    [catalog-changed-retry] ファイルの移動中にカタログが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-remove-failed] ファイルはゴミ箱に移動されましたが、カタログのエントリの削除に失敗しました：{ $technical-details }
    [same-file-as-companion] オリジナルとそのコンパニオンは同じファイルです
    [compare-companion-failed] オリジナルとそのコンパニオンを比較できませんでした：{ $technical-details }
    [inspect-sidecars-failed] { $problem-path } のサイドカーを検査できませんでした：{ $technical-details }
    [sidecar-cataloged-as-photo] サイドカー { $problem-path } は写真 { $problem-other } としてもカタログに登録されています
    [check-sidecar-cataloged-failed] サイドカー { $problem-path } がカタログに登録されているかどうか確認できませんでした：{ $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } のサイドカーの所有権を確認できませんでした：{ $technical-details }
    [sidecar-shared] サイドカー { $problem-path } は { $problem-other } でも使用されています。それを共有するすべての写真を選択してください
    [file-shared] { $problem-path } は { $problem-other }（カタログ ID { $problem-catalog-id }）でも使用されています。ゴミ箱に移動する前に、すべての仮想コピーと参照を選択してください
    [not-regular-file] { $problem-path } は通常のファイルではありません
    [file-missing] { $problem-path } が見つかりません
    [file-inaccessible] { $problem-path } にアクセスできません：{ $technical-details }
    [check-shared-failed] { $problem-path } が共有されているかどうか確認できませんでした：{ $technical-details }
    [duplicate-path-in-plan] { $problem-path } は削除計画に複数のパスがあります。影響を受ける単位のファイルは移動されませんでした
    [same-file-check-failed] { $problem-path } と { $problem-other } が同じファイルかどうか確認できませんでした：{ $technical-details }。影響を受ける単位のファイルは移動されませんでした
   *[raw] { $technical-details }
}
library-sign-waiting-files = 共有。別のコンピューターから { $count } 枚の写真のファイルを待っています
library-sign-synced-time = 共有。すべて同期済みです{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", 最終同期： " }{ $time }
}
library-sign-syncing = 共有。同期中です{ $waiting-kind ->
    [zero] { "" }
    [one] { ". 1 枚の写真またはフォルダーが送信を待っています" }
   *[many] { ". " }{ $waiting } 枚の写真またはフォルダーが送信を待っています
}

# Library awaited-photo previews.
library-awaited-video-short = このコンピューターにありません
library-awaited-video-long = この動画は別のコンピューターにあります。このプロジェクトでは写真のプレビューのみが共有されます
library-awaited-no-file-short = ファイルはまだここにありません
library-awaited-no-file-long = ファイルは別のコンピューターにあります。そちらで Lumenark が開いていると届きます
library-awaited-outdated-short = 新しいプレビューを待っています
library-awaited-outdated-long = プレビュー作成後に誰かがこの写真を編集しました。オリジナルのあるコンピューターで Lumenark が開いていると新しいものが届きます
library-awaited-preview-short = プレビュー
library-awaited-preview-original-long = オリジナルは送られてきています。届いたら写真を編集できます
library-awaited-preview-only-long = このプロジェクトではプレビューのみが共有されます。写真の評価と説明はできますが、編集はできません

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] あなたのもの
    [edit] 編集できます
    [comment-and-rate] コメントと評価ができます
   *[view] 表示できます
}
library-connect-hub = まず「設定」の「コラボレーション」ページで Hub に接続してください
library-connect-hub-page = まず「設定」の「コラボレーション」ページで Hub に接続してください。
library-shared-projects-title = 共有プロジェクト
library-shared-on-this-computer = このコンピューター上
library-shared-none-can-share = なし。プロジェクトを共有するには、そのメニューで「共有…」を選択してください。
library-shared-none-cannot-share = なし。プロジェクトに参加するには、招待のコードを入力してください。
library-waiting-for-hub = Hub を待っています…
library-shared-too-large = { $count } 枚の写真は送信できません。Hub はこのサイズのファイルを受け付けないためです
library-shared-show-photos = 写真を表示
library-shared-decide = 決定…
library-shared-delete-received = 受け取ったファイルを削除…
library-shared-keep-normal = 通常のプロジェクトとして保持…
library-shared-keep-only-here = ここにのみ保持
library-shared-keep-only-here-hint = Hub が受け入れなかった変更は送信しません。他の人には表示されません
library-shared-only-in-hub = Hub にのみ存在
library-shared-none-other = なし。別のコンピューターで共有または参加したプロジェクトがここに表示されます。
library-shared-add-to-computer = このコンピューターに追加
library-shared-join-with-code = コードで参加
library-shared-code-hint = 招待のコード
library-shared-join = 参加
library-share-question = 「{ $name }」を共有しますか？
library-share-question-text = { $count } 枚の写真が、編集、評価、キーワード、説明、位置情報、コメントとともに { $server } に送信されます。後からの変更も同様に送信されます。この Hub を運用している人はそれらを見ることができます。
library-share-send-originals = オリジナルファイルを送信
library-share-originals-hint = 他の人は写真を編集でき、すべての編集をすぐに見ることができます。
library-share-previews-hint = 他の人には小さい画像のみが届き、それに評価と説明を付けることができます。
library-share-files-hint = このコンピューターで Lumenark が開いている間、ファイルが送信されます。
action-share = 共有
library-stop-sharing-question = 共有を停止しますか？
library-stop-sharing-text = このコンピューターでは、すべての写真と編集を含む通常のプロジェクトになります。まだ送信されていない変更はここだけに残ります。{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }{ $without } 枚の写真のオリジナルはこのコンピューターにありません。今後は届かなくなり、その後はプレビューもありません。
}
library-stop-sharing-accept = 共有を停止
library-stop-for-everybody = 全員に対して
library-stop-for-everybody-hint = 他の人は持っているものを保持しますが、それ以上の変更は届きません。
library-leave-question = プロジェクトから退出しますか？
library-leave-text = どのコンピューターにも変更が届かなくなります。所有者は再度あなたを招待できます。まだ送信されていないあなたの変更はここだけに残ります。
action-leave = 退出
library-leave-delete-received = 受け取ったものを削除
library-leave-delete-hint = 他の人のファイルはゴミ箱に移動し、彼らの写真とそれに対するあなたの編集はライブラリから削除されます。これは Lumenark で元に戻せません。あなたが追加した写真は残ります。
library-leave-keep-hint = このコンピューターでは、すべての写真と編集を含む通常のプロジェクトになります。
library-delete-received-question = 受け取ったファイルを削除しますか？
library-delete-received-text = 他の人からの { $count } 枚の写真のファイルはゴミ箱に移動します。写真とそれに対するあなたの編集はライブラリから削除されます。これは Lumenark で元に戻せません。あなたが追加した写真は残ります。
library-keep-normal-question = 通常のプロジェクトとして保持しますか？
library-keep-normal-text = すべての写真と編集が残ります。共有プロジェクトとの接続はなくなります。
action-keep = 保持
library-status-project-shared = 「{ $name }」は共有されています
library-error-share-project = プロジェクトを共有できませんでした：{ $technical-details }
library-status-project-not-shared = このコンピューターではプロジェクトは共有されていません
library-error-stop-sharing = 共有を停止できませんでした：{ $technical-details }
library-status-project-already-here = このプロジェクトはすでにこのコンピューターにあります
library-status-receiving-project = 「{ $name }」を受信しています
library-error-add-project = プロジェクトを追加できませんでした：{ $technical-details }
library-error-leave-project = プロジェクトから退出できませんでした：{ $technical-details }
library-status-moving-received-files = 受け取ったファイルをゴミ箱に移動しています…
library-error-delete-received-files = 受け取ったファイルを削除できませんでした：{ $technical-details }
library-error-received-not-deleted = { $count } 枚の写真は削除できず、ライブラリに残ります：{ $problem-kind ->
    [refresh-failed] ファイルは移動されましたが、ライブラリの更新に失敗しました：{ $technical-details }
    [recheck-photo-failed] 処理する前に写真を再確認できませんでした：{ $technical-details }
    [changed-before-processing] 処理する前にカタログまたはファイルが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-changed-during-move] ファイルの移動中にカタログが変更されました。エントリは保持されました。それ以上のファイルは移動されませんでした
    [recheck-catalog-failed] ファイルの移動中にカタログを再確認できませんでした：{ $technical-details }。エントリは保持されました。それ以上のファイルは移動されませんでした
    [move-failed] { $problem-path } をゴミ箱に移動できませんでした：{ $technical-details }
    [catalog-changed-retry] ファイルの移動中にカタログが変更されました。エントリは保持されました。ゴミ箱への移動を再試行してください
    [catalog-remove-failed] ファイルはゴミ箱に移動されましたが、カタログのエントリの削除に失敗しました：{ $technical-details }
    [same-file-as-companion] オリジナルとそのコンパニオンは同じファイルです
    [compare-companion-failed] オリジナルとそのコンパニオンを比較できませんでした：{ $technical-details }
    [inspect-sidecars-failed] { $problem-path } のサイドカーを検査できませんでした：{ $technical-details }
    [sidecar-cataloged-as-photo] サイドカー { $problem-path } は写真 { $problem-other } としてもカタログに登録されています
    [check-sidecar-cataloged-failed] サイドカー { $problem-path } がカタログに登録されているかどうか確認できませんでした：{ $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } のサイドカーの所有権を確認できませんでした：{ $technical-details }
    [sidecar-shared] サイドカー { $problem-path } は { $problem-other } でも使用されています。それを共有するすべての写真を選択してください
    [file-shared] { $problem-path } は { $problem-other }（カタログ ID { $problem-catalog-id }）でも使用されています。ゴミ箱に移動する前に、すべての仮想コピーと参照を選択してください
    [not-regular-file] { $problem-path } は通常のファイルではありません
    [file-missing] { $problem-path } が見つかりません
    [file-inaccessible] { $problem-path } にアクセスできません：{ $technical-details }
    [check-shared-failed] { $problem-path } が共有されているかどうか確認できませんでした：{ $technical-details }
    [duplicate-path-in-plan] { $problem-path } は削除計画に複数のパスがあります。影響を受ける単位のファイルは移動されませんでした
    [same-file-check-failed] { $problem-path } と { $problem-other } が同じファイルかどうか確認できませんでした：{ $technical-details }。影響を受ける単位のファイルは移動されませんでした
   *[raw] { $technical-details }
}
library-status-removed-others = このコンピューターから他の人の { $count } 枚の写真を削除しました
library-status-changes-stay-here = これらの変更はこのコンピューターのみに残ります
library-error-keep-changes = 変更を保持できませんでした：{ $technical-details }
library-error-store-project-settings = プロジェクトの設定を保存できませんでした：{ $technical-details }
library-member-rights = { $rights ->
    [view] 表示
    [comment-and-rate] コメントと評価
    [edit] 編集
   *[owner] 所有者
}
library-member-rights-hint = { $rights ->
    [view] すべての編集を含む写真を表示でき、ファイルを受け取ります。
    [comment-and-rate] コメントの記入、星の評価、カラーラベルの設定もできます。
   *[edit] すべてを変更でき、写真の追加と削除もできます。
}
library-members-owner-only = プロジェクトの所有者のみがメンバーを招待および削除できます。
library-members-delete-files = 全員のファイルを削除
library-members-delete-files-hint = 誰かがプロジェクトから写真を削除すると、他の人が受け取ったファイルはゴミ箱に移動します。自分で追加したファイルは常に残り、まだ送信されていない変更のある写真も残ります。これを有効にしないと、受け取ったファイルは削除されません。
library-members-header = メンバー
action-refresh = 更新
library-members-nobody = 他にアクセスできる人はいません。
library-members-since = { $date } から
library-members-remove = 削除…
library-members-invite = メンバーを招待
library-members-no-permissions = このバージョンの Hub には権限がないため、招待した全員がすべてを変更できます。Hub を更新して、何を許可するかを選択してください。
library-members-they-can = 許可される操作
library-members-create-code = コードを作成
library-members-invitation-text = 1 人用、権限「{ $rights }」付きです。あと { $minutes } 分間有効です。
library-members-invitation-hint = Hub のアドレスも必要です。「設定」の「コラボレーション」ページで両方を入力するか、すでにこの Hub を使用している場合は「共有プロジェクト」でコードのみを入力します。
library-members-title = 「{ $name }」のメンバー
library-members-remove-question = { $name } をプロジェクトから削除しますか？
library-members-remove-text = どのコンピューターにも変更が届かなくなります。すでに受け取ったファイルと編集はその人のもとに残り、誰もそれらを取り戻すことはできません。
library-conflict-field = { $field ->
    [edits] 編集
    [rating] 評価
    [color] カラーラベル
    [flag] フラグ
    [title] タイトル
    [caption] キャプション
    [creator] 作成者
    [copyright] 著作権
    [location] 位置情報
    [capture-time] 撮影時刻
    [custom] カスタムフィールド
    [name] 名前
   *[value] 値
}
library-conflict-value-none = なし
library-conflict-value-rating = 5 段階中 { $value }
library-conflict-value-rejected = 却下
library-conflict-value-picked = ピック
library-conflict-value-removed = 削除済み
library-conflicts-title = あなたと他の人によって変更されたもの
library-conflicts-text = あなたと他の誰かがこれらの値を同時に変更しました。決定するまで、あなたの写真はあなたの値を保持し、他の人は彼らの値を保持します。
library-conflicts-keep-mine = すべて自分のものを保持…
library-conflicts-use-theirs = すべて他の人のものを使用…
library-conflicts-field-of = { $name } の { $field }
library-conflicts-you = あなた
library-conflicts-keep-mine-button = 自分のものを保持
library-conflicts-use-theirs-button = 他の人のものを使用
library-conflicts-use-all-question = 他の人の { $count } 個の値を使用しますか？
library-conflicts-keep-all-question = あなたの { $count } 個の値を保持しますか？
library-conflicts-use-all-text = あなたのものは置き換えられます。あなたの編集は写真の履歴に残りますが、評価、ラベル、説明は元に戻せません。
library-conflicts-keep-all-text = すべてのコンピューターで他の人のものを置き換えます。編集は写真の履歴に残ります。
library-conflicts-use-for-all = すべてに使用
library-error-read-conflicts = 決定する必要のある項目を読み込めませんでした：{ $technical-details }
library-error-store-decision = 決定を保存できませんでした：{ $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] インポートは開始されていません
    [running] インポート中です
    [interrupted] インポートが中断されました
    [failed] インポートに失敗しました
    [cancelled] インポートを停止しました
   *[completed] インポートが完了しました
}：{ $added } 枚を追加{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } 件の JPEG を RAW と結合
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } 枚はすでにライブラリにあります
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } 枚を再検出
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } 枚を置き換え
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } 枚は XMP サイドカー付き
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } 件は他のフォーマットのためスキップ
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } 件が失敗
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } 枚はソースから削除されていません
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } 枚は他社の現像マッピング付き
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }残り { $left } 枚
}

import-report-title = インポートレポート

import-report-not-imported = インポートされていません

import-report-not-removed = インポート済みですが、カメラまたはカードにまだあります

import-report-failed-sidecars = XMP サイドカーなしでインポートされました

import-report-comment-issues = コメントなしでインポートされました（標準メタデータは保持されました）

import-report-foreign-edits-title = 他のアプリケーションの編集が見つかりました

import-report-foreign-edits-description = サポートされているグローバルフィールドは、可能な場合にインポートされます。他社の XMP はファイルに残ります。

import-report-foreign-edit-count = { $name }：{ $count } 枚の写真

import-report-develop-title = 他社の現像の互換性

import-report-develop-summary = { $image } — { $source }（マッピング v{ $mapping-version }、プロセス { $process-kind ->
    [version] { $process }
    [assumed-2012] Process 2012 と想定
   *[unknown] 不明
}）

import-report-develop-counts = { $mapped } 件をマッピング、{ $changed } 件を変更、{ $applied ->
    [applied] 適用済み
   *[not-applied] 未適用
}

status-importing-photos = 写真をインポートしています…

status-import-stopping = 停止しています…

import-action-stop = インポートを停止
import-stop-question = このインポートを停止しますか？
import-stop-text = { $total } 件中 { $done } 件が完了しています。すでにインポートされた写真はライブラリに残り、後で残りを続行できます。決定するまでインポートは続行されます。
import-stop-decline = インポートを続行

import-progress = { $total } 件中 { $done } 件

import-job-problem = { $state ->
    [pending] インポートは開始されていません
    [running] インポート中です
    [interrupted] インポートが中断されました
    [failed] インポートに失敗しました
    [cancelled] インポートを停止しました
   *[completed] インポートが完了しました
}：{ $technical-details }

error-import-not-finished = インポートが完了していません：{ $technical-details }

error-import-history-read = 最後のインポートを読み込めませんでした：{ $technical-details }

error-import-history = インポート履歴を更新できませんでした：{ $technical-details }

import-interrupted = インポートが中断されました

import-left-to-import = インポート待ちの写真が { $count } 枚あります

import-action-show = 表示

import-action-continue = 続行

import-action-continue-import = インポートを続行

import-continue-hint = 同じ選択で残りをインポートします

import-interrupted-count = { $count } 件のインポートが中断されました

import-history-title = インポート履歴

import-history-preserved = このリストからインポートを削除しても、写真はライブラリに残ります。

import-history-empty = まだインポートはありません

import-history-running = 現在インポート中です。ステータスバーに進行状況が表示されます

import-history-unreadable = これは読み込めません

import-action-retry-failed = 失敗したファイルを再試行

import-retry-hint = 失敗したファイルをもう一度インポートします（ディスクに空き容量を確保した後など）

import-action-show-report = レポートを表示

import-report-hint = 問題のあるファイルを一覧表示します

import-action-remove = 削除

import-remove-hint = このインポートを記録から削除します。写真はライブラリに残ります

import-wait-finished = 現在のインポートが終了するまで待ってください

import-none = なし

import-button = { $files-kind ->
    [photos] { $photos } 枚の写真をインポート
    [videos] { $videos } 本の動画をインポート
   *[both] { $photos } 枚の写真と { $videos } 本の動画をインポート
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $skipped } 件をスキップ
}

import-folder-in-library = ライブラリ内のフォルダー

import-create-folder-inside = その中に新しいフォルダーを作成

import-create-folder = 新しいフォルダーを作成

import-folder-name-hint = フォルダーの名前

import-missing-select-photos = 先にインポートする写真を選択してください

import-missing-destination = 先に写真のフォルダーを選択してください

import-missing-folder-name = 先に新しいフォルダーの名前を入力してください

import-from = インポート元

import-folder-with-photos = 写真を含むフォルダー

import-memory-card = メモリーカード：{ $name }

import-camera = カメラ：{ $name }

import-looking-for-devices = カメラとメモリーカードを探しています…

import-no-devices = カメラまたはメモリーカードが接続されていません。

import-search-again = 再検索

import-include-subfolders = サブフォルダーを含める

import-create-source-folders = ソースのフォルダーを作成

import-only-new-photos = 新しい写真のみ

import-only-show-new-photos = 新しい写真のみ表示

import-all-formats = すべてのフォーマット

import-select-all = すべて選択

import-select-none = 選択を解除

import-photo-size-hint = 写真のサイズ

import-compare-library = ライブラリと { $count } 枚の写真を比較…

import-compare-library-hint = ライブラリにはすでにこれらの写真がある可能性があります。スキップするか、ライブラリ内の写真を置き換えるか、両方を保持するかを選択してください

import-filter-shown = { $all } 件中 { $shown } 件を表示、{ $selected } 件を選択中

import-comparing-library = ライブラリと比較中：{ $all } 件中 { $checked } 件

import-looking-similar = 類似した写真を探しています：残り { $count } 件

import-library-not-compared = ライブラリの { $count } 枚の写真はまだ比較されていません

import-unsupported-count = 他のフォーマット：{ $count }

import-exports-left-out = 書き出しを含むフォルダー（非表示）：{ $count }

import-exports-left-out-hint = プロジェクトの書き出しはインポートする写真ではありません。そのようなフォルダー自体を選択してインポートしてください。

import-unreadable-folders = 読み込めなかったフォルダー：{ $count }

import-not-read = 未読み込み

import-looking-for-photos = 写真を探しています…

import-choose-source = カメラまたは写真を含むフォルダーを選択してください。

import-no-photos = ここには写真がありません。

import-no-filter-match = フィルターに一致する写真がありません。

import-compare-with-library = ライブラリと比較

import-compare-with-similar-new = 類似した新しい写真と比較

import-compare-with-similar-new-ellipsis = 類似した新しい写真と比較…

import-compare-with-library-ellipsis = ライブラリと比較…

import-choose = 選択…

import-combine-raw-jpeg = RAW と JPEG を結合

import-combine-raw-jpeg-hint = 同じフォルダー内で同じ名前の RAW ファイルと JPEG または HEIC ファイルは 1 枚の写真になります。Lumenark は RAW ファイルを編集し、もう一方のファイルも一緒に保持します

import-include-videos = 動画を含める

import-include-videos-hint = 動画にも写真と同様に評価、キーワード、フォルダーが付きます。システムの既定のプレーヤーで開きます

import-look-for-similar = 類似した写真を探す

import-look-for-similar-hint = 新しい写真の見た目をライブラリの写真と比較します（小さいコピーを見つけるなど）。各写真を完全に読み込むため、時間がかかります。決定しない限り、類似した写真もインポートされます

import-similar-library-hint = 類似した写真は、事前にライブラリと比較した場合にのみ見つかります。そのためにはライブラリで「類似した写真を探す…」を使用してください

import-similar-disabled-camera = カメラには使用できません。プレビューが小さすぎるためです

import-leave-files = その場に残す

import-camera-copy-disabled-hint = カメラまたはメモリーカード上の写真はコピーする必要があります。常に接続されているわけではないためです

import-copy-to-folder = フォルダーにコピー

import-source-stays = ソースはそのまま残ります

import-move-to-folder = フォルダーに移動

import-move-hint = コピーを確認した後、各写真はソースから削除されます

import-destination-folder = 写真のフォルダー

import-by-date = 年、月、日のサブフォルダーを使用

import-back-to-library-hint = ライブラリに戻る（Esc）

import-folder-missing = このフォルダーは存在しません：{ $path }

import-project-folder = プロジェクトのディスク上のフォルダー内

import-project-folder-hint = 写真がこのプロジェクト用であるため提案されています。そのフォルダーにすでにあるファイルはその場に残ります。別の選択は今回のみ有効です。

import-new-photos = 新しい写真

import-preset = プリセット

import-edits = 編集

import-keywords = キーワード

import-keywords-example-hint = 顧客 X、場所/イタリア

import-keywords-separator-hint = カンマで区切ります。/ を使うとキーワードを別のキーワードの中に配置できます

import-metadata = メタデータ

import-template-deleted = 削除されたテンプレート

import-custom-template-hint = 写真に値がないカスタムフィールドを埋めます

import-same-as-previous = 前の写真と同じ

import-previous-edits-hint = その調整（レイヤー、修復、クロップを除く）

import-no-develop-presets = ここで選択できるように、「現像」でプリセットを保存してください

import-only-watched-folder = 監視フォルダーのみ対象

import-delete = 削除

import-delete-preset-hint = ライブラリは変更されません

import-save-ellipsis = 保存…

import-save-preset-hint = 以下の選択を保存して、再利用します

import-preset-name-hint = プリセット名

import-action-save = 保存

import-action-replace = 置き換え

import-save-presets-error = プリセットを保存できませんでした：{ $technical-details }

import-edits-as-imported = インポート時のまま

import-edits-from-library = ライブラリ内の写真のもの

import-choice-name = { $choice ->
    [skip] スキップ
    [replace] 置き換え
    [keep-both] 両方を保持
   *[undecided] 未決定
}

import-choice-description = { $choice ->
    [skip] ライブラリ内の写真のみを保持
    [replace] 新しいファイルを使用（ライブラリの編集と評価付き）
   *[keep-both] 新しいファイルを別の写真としてインポート
}

import-badge = { $kind ->
    [replaces] 置き換える
    [keep-both] 両方を保持
    [keep] 保持
    [in-library] ライブラリ内
    [same-shot] ライブラリ内と同じショット
    [similar-in-library] ライブラリ内に類似
    [similar-new] 類似した新しい写真
    [sharpest] よりシャープ
    [stays] 残る
   *[similar] 類似
}

import-review-title = { $side ->
    [new-file] 新しいファイル
    [in-library] ライブラリ内
    [stays] 残る
   *[similar] 類似
}

import-facts-label = { $field ->
    [name] 名前
    [pixels] ピクセル
    [file-size] ファイルサイズ
    [taken] 撮影日時
    [folder] フォルダー
   *[edits] 編集
}

import-edits-text = { $state ->
    [edited] 編集済み
   *[not-edited] 未編集
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }仮想コピー { $variant }
}

import-loading = 読み込み中…

import-only-small-preview = インポートされるまで、小さいプレビューのみ

import-all-photos = すべての写真

import-back-to-all-photos-hint = すべての写真に戻る（Esc）

import-previous-photo-hint = 前の写真（左矢印キー）

import-next-photo-hint = 次の写真（右矢印キー）

import-review-similar-look = 見た目が似ています。コピーか、同じ被写体の別の写真である可能性があります

import-review-same-shot = 名前と時刻は同じですが、別のファイルです

import-review-camera-same = 名前、サイズ、時刻が同じです

import-review-identical = ファイルは同一です

import-copy-number = コピー { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] キー { $number }
    [replace] 前のファイルは削除されません。仮想コピーも新しいファイルを使用します。キー { $number }
   *[keep-both] ライブラリ内の写真は変更されません。キー { $number }
}

import-choice-disabled-hint = ライブラリではこのファイルを RAW 写真の JPEG として保持しているか、両方のうち一方のみが RAW ファイルです。同じ編集は適合しません

import-use-choice-for-all = 「{ $choice ->
    [skip] スキップ
    [replace] 置き換え
   *[keep-both] 両方を保持
}」をすべての { $count } 枚の{ $kind ->
    [identical] 同一な
   *[matching] 一致する
}写真に使用

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] スキップ：{ $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}置き換え：{ $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}両方を保持：{ $keep-both }
}

import-watch-folder-with-new-photos = 新しい写真のあるフォルダー

import-watch-combine-hint = 1 回の撮影の RAW ファイルと JPEG ファイルは 1 枚の写真になります

import-watch-show-each-large = 各新しい写真を大きく表示

import-watch-description = このフォルダー内の新しい写真はすぐにインポートされます。カメラのソフトウェアが写真を保存するフォルダーを選択してください。

import-watch-folder-to-watch = 監視するフォルダー

import-watch-import-existing = すでにある写真をインポート

import-watch-missing-folder = 先に監視するフォルダーを選択してください

import-watch-title = フォルダーを監視

import-watch-start = 監視を開始

import-watching = { $folder } を監視中

import-watching-without-exports = { $folder } を監視中（プロジェクトの書き出しを除く）

import-watch-session-ended = セッションが終了しました：{ $count } 枚の写真を追加

import-watch-stopped = フォルダーの監視を停止しました：{ $count } 枚の写真を追加

import-watch-internal-error = フォルダーの監視を停止しました：内部エラーが発生しました

import-watch-new-photos = 新しい写真：{ $count } 枚

import-watch-stop = 監視を停止

import-watch-show-new-photos = 新しい写真を表示

import-watch-show-new-photos-hint = ライブラリを開いている間、各新しい写真を大きく表示します

import-watch-not-imported = { $count } 件はインポートされていません

import-watch-retry-hint = 自動的に再試行しました

import-watch-unavailable = 監視フォルダーは利用できません

import-watch-session-count = { $name }：新規 { $count } 件

import-watch-folder-count = { $name } を監視中：新規 { $count } 件

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = すべてのセッションのフォルダー
import-tether-subfolders = { $subfolders ->
    [none] サブフォルダーなし
    [by-hour] 1 時間ごとにサブフォルダー
   *[by-shot-number] 100 ショットごとにサブフォルダー
}
import-tether-missing-library = 先に libgphoto2 をインストールしてください
import-tether-missing-session-name = 先にセッションの名前を入力してください
import-tether-missing-folder = 先に写真の保存先を選択してください
import-tether-install-macos = Homebrew でインストールしてください：brew install libgphoto2
import-tether-install-linux = パッケージ libgphoto2（Fedora）または libgphoto2-6（Debian および Ubuntu）をインストールしてください
import-tether-library-missing = カメラの制御には無料のライブラリ libgphoto2 が必要ですが、見つかりませんでした。
import-tether-error-library-missing = libgphoto2 がインストールされていません：{ $technical-details }
import-tether-error-in-use = 別のプログラムがカメラを使用しています。その写真を表示しているプログラムを閉じてください
import-tether-error-disconnected = カメラへの接続が切断されました
import-tether-error-busy = カメラはビジーです
import-tether-error-not-supported = カメラはこれをサポートしていません
import-tether-check-again = 再確認
import-tether-watch-works = それがなくても「フォルダーを監視…」は動作します。
import-tether-description = セッションの写真は専用のフォルダーに保存され、インポートされます。
import-tether-session-label = セッション
import-tether-session-name-hint = セッションの名前
import-tether-save-folder-in = そのフォルダーの保存先
import-tether-session-exists = このセッションはすでに存在するため、続行されます。
import-tether-session-title = テザリングセッション
import-tether-start-session = セッションを開始
import-tether-next-photos-title = 次の写真
import-tether-next-photos-description = このセッションの次の写真がインポートされるときに適用される内容です。
import-tether-use-for-next = 次の写真に使用
import-tether-setting-name = { $kind ->
    [shutter-speed] シャッタースピード
    [aperture] 絞り
    [iso] ISO
    [exposure-compensation] 露出補正
    [white-balance] ホワイトバランス
    [focus-mode] フォーカスモード
   *[storage] 写真の保存先
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] フォーカス
   *[storage] 保存先
}
import-tether-setting-fixed-hint = { $name }（カメラが選択）
import-tether-storage-choice = { $storage ->
    [internal-ram] このコンピューターのみ
   *[memory-card] メモリーカードにも
}
import-tether-capturing = キャプチャ中…
import-tether-capture = キャプチャ
import-tether-take-photo = 写真を撮影
import-tether-firmware = ファームウェア { $version }
import-tether-firmware-unknown = ファームウェア不明
import-tether-live-view = ライブビュー
import-tether-connecting = 接続中…
import-tether-disconnect = 切断
import-tether-session-ellipsis = テザリングセッション…
import-tether-button-hint = USB で接続されたカメラを制御し、その写真をすぐにインポートします
import-tether-session-started = 「{ $name }」を開始しました
import-tether-camera-lost = { $model }：{ $technical-details }
import-tether-saving = 最後の写真を保存しています…
import-tether-connect-hint = USB ケーブルでカメラを接続し、電源を入れてください。
import-tether-connect-camera = { $model } を接続
import-tether-next-photos-hint = 次の写真に適用する編集とキーワードを選択してください
import-tether-next-photos-ellipsis = 次の写真…
import-tether-end-session = セッションを終了
import-tether-live-view-of = { $model } のライブビュー
import-tether-close-live-view = ライブビューを閉じる

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = 類似した写真をスタック
import-stacks-toggle-hint = 見た目が似ている新しい写真を 1 つにまとめて表示します。決定しない限り、すべてインポートされます
import-groups-decided = { $groups } グループ、決定済み { $decided } 件
import-groups-review = グループを確認…
import-groups-review-hint = 類似した新しい写真を並べて比較し、インポートするものを選択してください
# Short labels on a small photo.
import-stack-identical = 同一ファイル
import-stack-burst = 連写 · { $seconds } 秒
import-stack-same-time = 同じ時刻
import-stack-similar = 類似
# The same for the title of an open stack.
import-stack-title-identical = 同一ファイル { $count } 件
import-stack-title-burst = 連写 · { $seconds } 秒間に { $count } 枚の写真
import-stack-title-same-time = 同じ時刻の類似写真 { $count } 枚
import-stack-title-similar = 類似写真 { $count } 枚
# How many photos of a stack are imported.
import-stack-imported = { $count } 件中 { $imported } 件
import-stack-library = ライブラリ内に類似 { $count } 件
import-stack-open-hint = クリックですべて表示
import-stack-close-hint = クリックで再び非表示
import-stack-compare = 比較…
import-stack-compare-hint = これらの写真を並べて比較（スペースバー）
import-stack-keep-all = すべて保持
import-stack-keep-all-hint = 同一ファイルも含めてすべてインポートし、今後はまとめて検出しません
import-stack-collapse = 折りたたむ
import-stack-collapse-hint = 再び 1 つのスタックとして表示（Esc）

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = 現時点で最良
import-group-number = グループ { $number } / { $total }
import-group-counts = 保持 { $kept } · スキップ { $skipped } · 未決定 { $undecided }
import-group-previous-hint = 前のグループ（上矢印キー）
import-group-next-hint = 次のグループ（下矢印キー）
import-group-skip = スキップ
import-group-skip-text = 右側の写真をインポートしない
import-group-skip-hint = ファイルはその場に残ります
import-group-keep = 保持
import-group-keep-text = 両方をインポートし、今後はまとめて検出しません
import-group-keep-hint = 決定していない写真もインポートされますが、ライブラリが再び検出します
import-group-better = より良い
import-group-better-text = 他のものを右側の写真と比較
import-group-better-hint = 現時点で最良の写真になります。前のものは後で決定します
import-group-undecided = 未決定
import-group-skip-rest = 残りをスキップ
import-group-skip-rest-hint = このグループの最良の写真と、保持したもののみをインポート
import-group-keep-rest = 残りを保持
import-group-keep-rest-hint = このグループで決定していないすべての写真を保持
import-group-undo = 元に戻す
import-group-undo-hint = 最後の決定を取り消す（Ctrl+Z、Mac では Cmd+Z）
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action }（{ $key }）
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · よりシャープ
import-sharpest-hint = このグループの他の写真より明らかにシャープです。背景がシャープな場合もカウントされるため、顔は自分で確認してください
import-group-identical-hint = さらに保持しない限り、これらのファイルのうち 1 つのみがインポートされます
import-groups-all-decided = すべてのグループについて決定しました
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = ルック
develop-tab-light = ライト
develop-tab-color = カラー
develop-tab-detail = 詳細
develop-tab-mask = マスク
develop-tab-lens = レンズ
develop-tab-crop = クロップ
develop-tab-history = 履歴
develop-tab-looks-help = カメラプロファイル、ルック、プリセット
develop-tab-light-help = 露出、コントラスト、トーンカーブ
develop-tab-color-help = ホワイトバランス、彩度、白黒、個別の色、カラーグレーディング
develop-tab-detail-help = シャープネス、ノイズリダクション、なめらかな肌、ビネット、グレイン
develop-tab-mask-help = 不透明度、ブレンドモード、選択したレイヤーの範囲
develop-tab-lens-help = 歪み、色フリンジ、四隅の暗さの補正
develop-tab-crop-help = クロップ、傾きの補正、遠近の補正、回転、反転
develop-tab-history-photo-help = スナップショット、編集ステップ、写真の情報

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = 情報
develop-info-file = ファイル
develop-info-format = 形式
develop-info-size = サイズ
develop-info-cropped = クロップ済み
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = 白より最大 { $stops } 段明るいハイライト
develop-info-taken = 撮影日時
develop-info-camera = カメラ
develop-info-lens = レンズ
develop-info-focal-length = 焦点距離
develop-info-aperture = 絞り
develop-info-iso = ISO
develop-info-shutter = シャッター速度
develop-info-location = 位置情報
develop-info-focus-area = フォーカスエリア
develop-info-focus-distance = フォーカス距離

# Develop history panel chrome.
develop-history-snapshot-name-hint = スナップショット名
develop-history-new-snapshot = 新しいスナップショット
develop-history-rename-snapshot = スナップショットの名前を変更
develop-history-snapshots-section = スナップショット
develop-history-steps-section = ステップ

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = 未編集
develop-history-first-edits = 最初の編集
develop-history-back = 前のステップに戻る
develop-history-one-part = { $part }
develop-history-two-parts = { $first }、{ $second }
develop-history-count = { $count } 件の変更
develop-history-author = { $author }：{ $step }
develop-history-part-camera-profile = カメラプロファイル
develop-history-part-ai-noise-removal = AI ノイズ除去
develop-history-part-repair = 修復
develop-history-part-lens-correction = レンズ補正
develop-history-part-crop = クロップ
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] ノイズリダクション
    [skin] 肌
    [white-balance] ホワイトバランス
    [light] ライト
    [curves] トーンカーブ
    [mixer] カラーミキサー
    [black-white] 白黒
    [color] カラー
    [grading] カラーグレーディング
    [sharpening] シャープネス
    [vignette] ビネット
   *[grain] グレイン
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] 露出
    [brightness] 明るさ
    [contrast] コントラスト
    [highlights] ハイライト
    [shadows] シャドウ
    [whites] 白レベル
   *[blacks] 黒レベル
}
# { $name } is the raw look name.
develop-history-part-look = ルック「{ $name }」
develop-history-part-no-look = ルックなし
# { $name } is the raw layer name.
develop-history-part-layer-added-one = 「{ $name }」を追加
develop-history-part-layer-added-count = { $count } 枚のレイヤーを追加
develop-history-part-layer-removed-one = 「{ $name }」を削除
develop-history-part-layer-removed-count = { $count } 枚のレイヤーを削除
develop-history-part-layers-changed = レイヤー
develop-history-part-layer-one = レイヤー「{ $name }」
develop-history-part-layer-order = レイヤーの順序

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = レイヤー
develop-variant-original = オリジナル
develop-variant-copy = コピー { $number }
develop-variant-new-copy = 新しい仮想コピー
develop-variant-new-copy-hint = 同じ写真を別の方法で編集します。ファイルはコピーされません
develop-status-variant-created = 仮想コピー { $number } を作成しました
develop-error-variant-create = 仮想コピーを作成できませんでした：{ $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] 表示中：オリジナル
   *[copy] 表示中：コピー { $number }
}
develop-error-variant-open = コピーを開けませんでした：{ $technical-details }
develop-error-histogram = ヒストグラムを計算できませんでした：{ $technical-details }
develop-no-photo-open = 開いている写真がありません
develop-background-title = 背景
develop-background-hint = 写真全体を変更します。一部を変更するにはレイヤーを追加してください
develop-dust-repair-count = { $count } 箇所の修復
develop-error-preview-update = プレビューを更新できませんでした：{ $technical-details }
develop-error-preview-before-update = 変更前のプレビューを更新できませんでした：{ $technical-details }
develop-error-mask-edit = マスクを編集できませんでした：{ $technical-details }
develop-status-no-mixer-color = 変更できる色がありません。グレーすぎないものをクリックしてください
develop-error-mixer-color-pick = カラーミキサーの色を取得できませんでした：{ $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] カラーミキサーで赤を選択しました
    [orange] カラーミキサーでオレンジを選択しました
    [yellow] カラーミキサーで黄を選択しました
    [green] カラーミキサーで緑を選択しました
    [aqua] カラーミキサーでアクアを選択しました
    [blue] カラーミキサーで青を選択しました
    [purple] カラーミキサーで紫を選択しました
   *[magenta] カラーミキサーでマゼンタを選択しました
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = この写真は編集した環境と見え方が異なります。このコンピューターにないもの：{ $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = グレーを取得
develop-wb-pick-gray-hint = 写真の中でグレーのはずのものをクリックしてください
develop-wb-kelvin = ケルビン
develop-wb-presets = プリセット：
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] 太陽光
    [cloudy] 曇り
    [shade] 日陰
    [tungsten] 電球
    [fluorescent] 蛍光灯
    [flash] フラッシュ
   *[other] { $name }
}
develop-wb-temperature = 色温度
develop-wb-tint = 色かぶり
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] 赤
    [green] 緑
   *[blue] 青
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = ポイントを削除
develop-curve-remove-point-hint = 曲線をクリックするとポイントを追加または選択できます
develop-mixer-not-used-bw = 白黒では使用しません
develop-sharpening-amount = 量
develop-sharpening-radius = 半径
develop-sharpening-threshold = しきい値
develop-sharpening-hint = 半径：ディテールの大きさです。しきい値：ノイズと滑らかな部分を対象外にします
develop-noise-luminance = 輝度
develop-noise-keep-detail = ディテールを保持
develop-noise-color = カラー
develop-skin-smoothness = 滑らかさ
develop-skin-even-color = 肌色の均一化
develop-skin-keep-pores = 毛穴を残す
develop-skin-size = サイズ
develop-skin-hint = 肌を選択したレイヤー向けです。肌色の均一化：赤みのある部分を弱めます。サイズ：写真で最も大きなムラの大きさで、ニキビの幅程度です
develop-vignette-amount = 量
develop-vignette-midpoint = 中点
develop-vignette-roundness = 円形状
develop-vignette-feather = フェザー
develop-vignette-hint = 中点：中心からの距離です。円形状：左が長方形、右が円です。フェザー：エッジの柔らかさです
develop-grain-amount = 量
develop-grain-size = サイズ
develop-grain-roughness = 粗さ
develop-grain-hint = 判断するには 100% に拡大してください。小さい画像では効果が弱く見えます
develop-color-vibrance = 鮮やかさ
develop-color-saturation = 彩度
develop-slider-reset-hint = ダブルクリックでリセット

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] 赤
    [orange] オレンジ
    [yellow] 黄
    [green] 緑
    [aqua] アクア
    [blue] 青
    [purple] 紫
   *[magenta] マゼンタ
}
develop-pick-from-photo = 写真から取得
develop-mixer-pick-hint = 写真内の色をクリックすると、ここで選択されます
develop-mixer-hue = 色相
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = 左：{ $before ->
    [red] 赤
    [orange] オレンジ
    [yellow] 黄
    [green] 緑
    [aqua] アクア
    [blue] 青
    [purple] 紫
   *[magenta] マゼンタ
}が増えます。右：{ $after ->
    [red] 赤
    [orange] オレンジ
    [yellow] 黄
    [green] 緑
    [aqua] アクア
    [blue] 青
    [purple] 紫
   *[magenta] マゼンタ
}が増えます
develop-mixer-saturation = 彩度
develop-mixer-luminance = 輝度
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] シャドウ
    [midtones] 中間調
   *[highlights] ハイライト
}
develop-grading-wheel-hint = ホイール内をドラッグして色を追加します。ダブルクリックで削除します
develop-grading-hue = 色相
develop-grading-saturation = 彩度
develop-grading-luminance = 輝度
develop-grading-blending = ブレンド
develop-grading-balance = バランス
develop-grading-hint = ブレンド：色調の重なり具合です。バランス：左ではより多くの色調をシャドウとして扱い、右ではハイライトとして扱います
develop-bw-remove-color = 色を削除
develop-bw-remove-color-hint = カラーグレーディングは引き続き使用できます（セピアなど）
develop-bw-filter = フィルター
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] なし
    [yellow] 黄
    [orange] オレンジ
    [red] 赤
    [green] 緑
    [blue] 青
   *[other] { $name }
}
develop-bw-filter-custom = カスタム
develop-bw-filter-hint = レンズの前にある色付きフィルターのような効果です

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = 写真内の色をクリックすると、範囲がその色に移動します
develop-hue-wheel-hint = 範囲をドラッグして別の色へ移動し、両側をドラッグして幅を広げ、曲線をドラッグして色の鮮やかさを選びます。{ "\u000A" }中央はグレーです。外側をクリックすると、範囲がそこに移動します
develop-hue-hue = 色相
develop-hue-width = 幅
develop-hue-least-saturated = 最も彩度が低い
develop-hue-most-saturated = 最も彩度が高い
develop-hue-smoothness = 滑らかさ
develop-error-hue-pick = 色を取得できませんでした：{ $technical-details }
develop-status-hue-gray = ここはグレーです。色のあるものをクリックしてください

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = ホワイトバランスを取得できませんでした：{ $technical-details }
develop-status-grey-too-dark = 暗すぎて色が見えません。より明るいグレーをクリックしてください
develop-status-grey-too-bright = 明るすぎて色が失われています。より暗いグレーをクリックしてください
develop-status-grey-out-of-range = この色は強すぎてグレーにできません。ホワイトバランスは限界です
develop-status-grey-set = ホワイトバランスを設定しました
develop-grey-hint-too-dark = 暗すぎます
develop-grey-hint-too-bright = 明るすぎます
develop-grey-hint-gray = すでにグレーです
develop-grey-hint-colorful = 色が鮮やかすぎます
develop-grey-hint-click = クリックしてグレーにします

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = クリックして色と明るさを切り替えます
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = クリックして色と明るさを切り替えます{ "\u000A" }明るい線の右側：白より明るいハイライト（最大 { $stops } 段）
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] シャドウ
   *[highlights] ハイライト
} { $percent }
develop-histogram-clipping-shadows-hint = シャドウ：いずれかのカラーチャンネルでディテールが失われている写真の部分です
develop-histogram-clipping-highlights-hint = ハイライト：いずれかのカラーチャンネルでディテールが失われている写真の部分です
develop-histogram-clipping-highlights-hdr-hint = ハイライト：このディスプレイで表示できる明るさを超えている写真の部分です

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI ノイズ除去
develop-denoise-toggle-hint = 光の少ない場所で撮影した写真向けです。このコンピューター上のニューラルネットワークがノイズを除去し、ディテールを保持します。写真はどこにも送信されません
develop-denoise-amount = 量
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = ノイズを除去中… { $percent }%
develop-error-denoise = ノイズを除去できませんでした：{ $technical-details }
develop-status-denoise-fallback = グラフィックカードを使用しないため低速ですが、ノイズを除去しました（{ $technical-details }）

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = 覆い焼きと焼き込み
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] 覆い焼き
   *[burn] 焼き込み
}
develop-dodge-burn-dodge-hint = 写真の一部を明るくします
develop-dodge-burn-burn-hint = 写真の一部を暗くします
develop-dodge-burn-change-label = 変更
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] すべての色調
    [shadows] シャドウ
    [midtones] 中間調
   *[highlights] ハイライト
}
develop-dodge-burn-tones-hint = 編集前の写真での明るさに応じて、どの部分が反応するかを指定します
develop-dodge-burn-hint = 同じ場所を重ねて塗ると効果が強まります。Alt キーで一部を弱められます

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = カラーチャートから新しいプロファイルを作成…
develop-chart-new-profile-hint = 24 色のパッチを持つカラーチャート（Calibrite ColorChecker Passport Photo 2 など）の写真から、カメラ用のプロファイルを作成します
develop-chart-not-found = カラーチャートが見つかりませんでした。四隅をパッチに合わせてください
develop-error-chart-search = カラーチャートを検索できませんでした：{ $technical-details }
develop-chart-title = カラーチャートからのプロファイル
develop-chart-searching = チャートを検索中…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = この写真の平均色差：プロファイルなしで { $before }、ありで { $after }
develop-chart-difference-hint = ホワイトバランスを補正した 24 個のパッチで測定します（CIEDE2000）。約 1 ではほとんどわかりません
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ カメラのホワイトバランスがこの光に合っていません。カメラで設定して撮り直すと、色差は { $best } になります
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ この場所にチャートがありません。四隅を 24 色のパッチの四隅に合わせてください
    [too-bright] ⚠ 白のパッチが明るすぎて測定できません。露出を下げて撮影してください
    [too-dark] ⚠ チャートが暗すぎます。露出を上げて撮影してください
    [unusable] ⚠ これらの色に合うプロファイルがありません。反射のない均一な光で撮影してください
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = 四隅を 24 色のパッチの四隅に合わせてください
develop-chart-name = 名前
develop-chart-set-wb = ホワイトバランスを設定
develop-chart-set-wb-hint = この写真でグレーのパッチをグレーにします
develop-chart-set-exposure = 露出を設定
develop-chart-set-exposure-hint = グレーのパッチに反射する光の明るさを与えます（中間グレーは 18%）
develop-chart-make-profile = プロファイルを作成
develop-chart-find-again = 再検索
# { $name } is the raw made-profile name.
develop-chart-profile-made = プロファイル「{ $name }」を作成しました。この光の他の写真にコピーできます
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] プロファイルを作成できませんでした：この場所にチャートがありません。四隅を 24 色のパッチの四隅に合わせてください
    [too-bright] プロファイルを作成できませんでした：白のパッチが明るすぎて測定できません。露出を下げて撮影してください
    [too-dark] プロファイルを作成できませんでした：チャートが暗すぎます。露出を上げて撮影してください
    [unusable] プロファイルを作成できませんでした：これらの色に合うプロファイルがありません。反射のない均一な光で撮影してください
   *[other] プロファイルを作成できませんでした：{ $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = プロファイルを作成できませんでした：{ $technical-details }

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
    [standard] 標準
    [neutral] ニュートラル
    [flat] フラット
    [linear] リニア
    [embedded] 写真から
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] カメラに合った色とコントラストです
    [neutral] コントラストを抑え、暗部と明部のディテールを増やします
    [flat] コントラストが少なく、独自の編集の出発点になります
    [linear] 測定された光のままです。暗く見えます
    [embedded] カメラまたは別のアプリケーションが保存したプロファイルです
   *[file] インポートしたプロファイルです
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera } 用のインポートしたプロファイルです
   *[any] 任意のカメラ用のインポートしたプロファイルです
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = 編集をコピー
develop-copy-edits-hint = この写真の調整、ルック、カメラプロファイルをコピーします。レイヤー、クロップ、レンズ補正、修復は対象外です
develop-paste-edits = 編集を貼り付け
develop-paste-edits-hint = コピーした調整をこの写真に使用します
develop-paste-edits-disabled-hint = 先に別の写真の編集をコピーしてください
develop-paste-edits-hint-selection = コピーした編集を選択したすべての写真に使用します
develop-paste-edits-disabled-hint-selection = 先に写真の編集をコピーしてください
develop-paste-repairs = 修復を貼り付け
develop-use-preset-menu = プリセットを使用
develop-reset-edits = 編集をリセット…
develop-camera-profile-menu = カメラプロファイル
develop-camera-profile-disabled-hint = カメラプロファイルを持てるのは RAW 写真のみです
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count } 件の設定をコピーしました
develop-status-nothing-to-copy = この写真にはコピーする調整がありません
develop-error-copy-edits = 調整をコピーできませんでした：{ $technical-details }
develop-status-nothing-to-paste = 貼り付けるものがありません。先に写真の編集をコピーしてください
develop-error-change-edits = 編集を変更できませんでした：{ $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = { $count } 枚の写真のカメラプロファイルを確認中…
develop-error-check-profile = カメラプロファイルを確認できませんでした：{ $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings } 件の設定を { $changed } 枚の写真に貼り付けました{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] 。{ $unfit } 枚の写真はカメラプロファイルを使用できません
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 。{ $failed } 枚の写真は失敗しました
}
develop-status-profile-used = カメラプロファイル「{ $name }」を { $changed } 枚の写真に使用しました{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] 。{ $unfit } 枚の写真はカメラプロファイルを使用できません
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 。{ $failed } 枚の写真は失敗しました
}
develop-status-preset-used = 「{ $name }」を { $changed } 枚の写真に使用しました{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] 。{ $unfit } 枚の写真はカメラプロファイルを使用できません
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 。{ $failed } 枚の写真は失敗しました
}
develop-status-reset = { $changed } 枚の写真をリセットしました{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] 。{ $unfit } 枚の写真はカメラプロファイルを使用できません
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 。{ $failed } 枚の写真は失敗しました
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] 変更はありませんでした。写真はすでにその見た目です
   *[nonzero] 変更はありませんでした。{ $unfit } 枚の写真はカメラプロファイルを使用できません
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 。{ $failed } 枚の写真は失敗しました
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = { $count } 枚の写真の編集をリセットしますか？
develop-reset-text = 調整、レイヤー、クロップ、修復が削除されます。現像の各写真の履歴には以前の編集が残ります
develop-reset-accept = 編集をリセット

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = プリセット
develop-save-as-preset = プリセットとして保存…
develop-save-as-preset-hint = 調整とルックを保存し、他の写真で使用します
develop-save-as-preset-disabled-hint = この写真には保存する調整がありません
develop-rename-or-delete = 名前を変更または削除…
develop-no-presets = 保存されたプリセットがありません
develop-save-preset-title = プリセットとして保存
develop-preset-name-hint = 名前
develop-preset-replace-warning = 同名のプリセットを置き換えます
develop-action-save = 保存
develop-action-replace = 置き換え
develop-action-rename = 名前を変更
develop-action-delete = 削除
develop-action-close = 閉じる
develop-action-import = インポート…
develop-action-export = 書き出し…
develop-action-export-all = すべて書き出し…
# { $name } is the raw preset name.
develop-status-preset-saved = プリセット「{ $name }」を保存しました
# { $name } is the raw new preset name.
develop-status-preset-renamed = プリセットの名前を「{ $name }」に変更しました
develop-status-preset-name-taken = この名前のプリセットはすでにあります
develop-error-preset-rename = プリセットの名前を変更できませんでした：{ $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = プリセット「{ $name }」を削除しました
develop-error-import-presets-save = インポートプリセットを保存できませんでした：{ $technical-details }
develop-error-presets-save = プリセットを保存できませんでした：{ $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count } 件の設定

# The shared manage list of preset_dialog.rs.
develop-manage-empty = 保存されているものはありません
develop-rename-disabled-hint = まだ使用されていない名前を入力してください

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = レイヤーテンプレートを追加
develop-templates-menu = テンプレート
develop-templates-menu-hint = 同じレイヤーを複数の写真で使用します
develop-no-templates = テンプレートがまだありません
develop-save-as-template = テンプレートとして保存…
develop-save-as-template-hint = レイヤーをマスクごと保存し、他の写真で使用します
develop-save-as-template-disabled-hint = この写真にはレイヤーがありません
develop-manage-templates = テンプレートを管理…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = { $count } 枚のレイヤーを追加
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count } 枚のレイヤー
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] このマスクは別の写真用に描かれたものです。合っているか確認してください
    [found-subject] この写真で再度検索されました。範囲が正しいか確認してください
   *[missing-subject] この写真に適したものが見つからなかったため、レイヤーは非表示です。範囲を選択してからレイヤーを表示してください
}。{ "\u000A" }クリックしてこのマークを削除します
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added } 枚のレイヤーを追加しました{ $missing-kind ->
    [zero] { "" }
   *[nonzero] 。一致する範囲のない { $missing } 枚のレイヤーは非表示です
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] 。⚠ の付いたマスクを確認してください
}
develop-layer-templates-title = レイヤーテンプレート
# { $name } is the raw template name.
develop-status-template-saved = テンプレート「{ $name }」を保存しました
# { $name } is the raw new template name.
develop-status-template-renamed = テンプレートの名前を「{ $name }」に変更しました
# { $name } is the raw deleted template name.
develop-status-template-deleted = テンプレート「{ $name }」を削除しました
develop-status-no-layers-to-save = 保存するレイヤーがありません
develop-error-template-save = テンプレートを保存できませんでした：{ $technical-details }
develop-error-templates-save = テンプレートを保存できませんでした：{ $technical-details }
develop-error-templates-import = レイヤーテンプレートをインポートできませんでした：{ $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $path } から { $count } 件のテンプレートをインポートしました{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] 。競合したテンプレートは名前を変更しました。最終的な名前：{ $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] 。適用後に ⚠ の付いたマスクを確認してください
}
develop-status-template-gone = テンプレートの一つが保存されなくなりました
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count } 件のテンプレートを { $path } に書き出しました
develop-error-templates-export = レイヤーテンプレートを書き出せませんでした：{ $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = 「{ $name }」を追加中…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = 「{ $name }」を { $count } 枚の写真に追加中…
develop-error-add-layers = レイヤーを追加できませんでした：{ $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = { $changed } 枚の写真にレイヤーを追加しました{ $check-kind ->
    [zero] { "" }
   *[nonzero] 。現像で { $check } 枚の写真のマスクを確認してください（⚠ 付き）
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 。{ $failed } 枚の写真は失敗しました
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = レイヤーテンプレート
develop-save-template-title = レイヤーをテンプレートとして保存
develop-template-name-hint = 名前（例：ポートレート）
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = 選択したもののみ（{ $count }）
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = すべてのレイヤー（{ $count }）
develop-template-masks-note = マスクも一緒に保存されます。被写体、人物、空は各写真で再度検索されます
develop-template-replace-warning = 同名のテンプレートを置き換えます

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = レンズを補正
develop-lens-correct-hint = オフにして比較できます。設定は保持されます
develop-lens-profile-title = プロファイル
develop-lens-manual-title = 手動
develop-lens-reset = リセット
develop-lens-fringes-title = 明るいエッジのフリンジ
develop-lens-zoom-hint = 判断するには 100% に拡大してください
develop-lens-applies-hint = すべてのレイヤーより前に、写真全体へ適用されます
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = 歪み
develop-lens-corners = 四隅
develop-lens-red-cyan = 赤 / シアン
develop-lens-blue-yellow = 青 / 黄
develop-lens-purple = 紫
develop-lens-green = 緑
develop-lens-use-profile = レンズプロファイルを使用
develop-lens-use-profile-hint = Lensfun、インポートした XML プロファイル、または写真自体から取得します
develop-lens-choose = レンズを選択…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML または XML.GZ のレンズプロファイルをインポートします
develop-lens-source-database = データベース
develop-lens-source-database-hint = Lensfun またはインポートしたプロファイルから取得します
develop-lens-source-embedded = 写真から
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = カメラが写真に保存したものです
# { $name } is the raw detected lens name.
develop-lens-found = 見つかりました：{ $name }
develop-lens-photo-contains-profile = 写真にプロファイルが含まれています
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] 確実には見つかりません：{ $lens }
   *[unknown] 写真にレンズの名前が含まれていません
}
develop-lens-finished-photo-hint = 多くのカメラは仕上がった写真をすでに補正しています。まず直線を確認してください
develop-lens-search-hint = 検索例：24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name }（インポート済み）
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] レンズが見つかりません
    [some] { $count } 件見つかりました
   *[capped] { $count } 件中 { $shown } 件を表示
}
develop-lens-focal-length-hint = 焦点距離
develop-lens-aperture-hint = 絞り。四隅の暗さの補正に必要です
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] 写真にこの情報が含まれていないか、既知の形式ではありません
   *[database] このレンズでは測定されていません
}
develop-lens-remove-fringes = 色フリンジを除去
develop-error-lens-correction = このレンズ補正は使用できません：{ $technical-details }
develop-status-lens-profile-unusable = このレンズプロファイルはこの写真では使用できません
develop-error-lens-profiles-import = レンズプロファイルをインポートできませんでした：{ $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML プロファイル
develop-status-lens-profile-already-imported = このレンズプロファイルファイルはすでにインポートされています
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added } 件のレンズプロファイルエントリをインポートしました{ $renamed-shape ->
    [none] { "" }
    [one] 。名前を変更：「{ $old-1 }」→「{ $new-1 }」
    [two] 。名前を変更：「{ $old-1 }」→「{ $new-1 }」、「{ $old-2 }」→「{ $new-2 }」
    [three] 。名前を変更：「{ $old-1 }」→「{ $new-1 }」、「{ $old-2 }」→「{ $new-2 }」、「{ $old-3 }」→「{ $new-3 }」
   *[more] 。名前を変更：「{ $old-1 }」→「{ $new-1 }」、「{ $old-2 }」→「{ $new-2 }」、「{ $old-3 }」→「{ $new-3 }」、他 { $more } 件
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = カメラプロファイル
develop-look-profile-label-hint = カメラが測定した光が色に変わる仕組みを指定します
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ プロファイルは使用されていません：{ $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera } の新しい写真に使用
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] カラー
    [film] フィルム
    [cinema] シネマ
    [black-white] 白黒
   *[imported] インポート済み
}
develop-look-empty-hint = カラーテーブル（.cube）をインポートすると、ここで使用できます
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = カラーテーブル（.cube）とカメラプロファイル（.dcp）
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ 「{ $name }」は使用されていません：{ $technical-details }
develop-look-amount = 量
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = なし
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] ルック
   *[some] ルック：{ $name }
}
develop-look-remove-from-list = リストから削除
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = 「{ $name }」をリストから削除します。使用している写真はそのままで、再度インポートできます
develop-error-look-previews = ルックを表示できませんでした：{ $technical-details }
develop-error-look-list-store = ルックのリストを保存できませんでした：{ $technical-details }
develop-error-look-import = ルックをインポートできませんでした：{ $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] ルック「{ $name }」をインポートしました
    [profile-camera] { $camera } 用のプロファイル「{ $name }」をインポートしました
   *[profile] プロファイル「{ $name }」をインポートしました
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = ルックとカメラプロファイル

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
develop-layers-add-menu = + レイヤー
develop-layers-add-question = どの範囲を変更しますか？
develop-layers-whole-photo = 写真全体
develop-layers-add-menu-hint = すべての調整を含むレイヤーを、写真全体またはその一部に対して追加します
develop-layers-action-group = グループ化
develop-layers-action-duplicate = 複製
develop-layers-action-ungroup = グループ解除
develop-layers-save-as-template = テンプレートとして保存…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = 選択したレイヤーをグループ化します
develop-layers-duplicate-hint = 選択したレイヤーを複製します
develop-layers-delete-hint = 選択したレイヤーを削除します
develop-layers-select-first-hint = 先にレイヤーを選択してください
develop-layers-nodes-toggle = ノード
develop-layers-nodes-toggle-hint = レイヤーとマスクを接続されたノードとして表示し、レイヤー間でマスクを移動できるようにします
# Also the hover text of the background node in the node view.
develop-layers-background-hint = 写真全体を調整します
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = 表示または非表示
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] このグループ内のレイヤーを表示します
   *[expanded] このグループ内のレイヤーを非表示にします
}
develop-layers-color-tag-hint = 色を変更します
develop-layers-move-down-hint = 下に移動します
develop-layers-move-up-hint = 上に移動します
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = ダブルクリックで名前を変更、右クリックでその他の操作を表示。{ "\u000A" }{ $modifiers }+クリックと Shift+クリックで複数のレイヤーを選択できます。
develop-layers-opacity = 不透明度
develop-layers-blend-mode = ブレンドモード
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = { $count } 枚のレイヤーのグループ
develop-layers-add-for = レイヤーを追加する範囲

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + 範囲
develop-layers-add-area-hint = このレイヤーのマスクに範囲を追加します
develop-layers-show-mask = マスクを表示
develop-layers-show-mask-hint = マスクされた範囲を赤色で表示します。変更のないレイヤーは常に表示されます
develop-layers-whole-photo-mask-note = このレイヤーは写真全体を変更します。
develop-layers-edit-mask-hint = このマスクを編集します
develop-layers-remove-hint = 削除します
develop-layers-feather = フェザー
develop-layers-edge-smoothness = エッジの滑らかさ
develop-layers-edge-smoothness-hint = 明るさと色の範囲にあるノイズと細かいテクスチャを無視します
develop-layers-density = 濃度
develop-layers-invert = 反転
develop-layers-linear-gradient-note = 写真上のハンドルをドラッグします。緑の位置から効果が最大になります。
develop-layers-radial-gradient-note = 写真上のハンドルをドラッグします：緑は移動、赤はサイズ変更、青は回転です。
develop-layers-brush-paint = 描画
develop-layers-brush-paint-hint = マスクに追加します
develop-layers-brush-erase = 消去
develop-layers-brush-erase-hint = マスクから削除します（または描画中に Alt を押したままにします）
develop-layers-brush-clear = クリア
develop-layers-darkest = 最も暗い
develop-layers-brightest = 最も明るい
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = 滑らかさ
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = 写真から選択
develop-layers-pick-luminance-hint = 写真をクリックして、その位置の明るさを選択します
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = 色で選択されています。足りない部分がある場合は、被写体ツールで別のボックスを描くか、ブラシで塗ってください。
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = 足りないまたは多すぎる部分がある場合は、ブラシを追加してください。
develop-layers-brush-size = サイズ
develop-layers-brush-hardness = 硬さ
develop-layers-brush-strength = 強さ
develop-layers-pen-pressure = 筆圧
develop-layers-brush-note = 写真上をドラッグして塗ります。[ と ] でサイズを変更できます。

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = クリックして削除します
develop-areas-pick-color-hint = 写真内の色をクリックします。Shift+クリックで別の色を追加できます
develop-areas-tolerance = 許容値
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] カメラの JPEG
    [before] 編集前
    [guides] 垂直または水平にする辺に沿って線を描画します
    [repair] スポットまたは赤目をクリックするか、その上を塗ります
    [brush-dodge] 塗ると明るくなります。Alt で元に戻せます
    [brush-burn] 塗ると暗くなります。Alt で元に戻せます
    [brush] 塗ります。Alt で消去します
    [linear] 効果が最大の位置から終わる位置までドラッグします
    [radial] 中心から端までドラッグします
    [luminance] 選択する明るさをクリックします
    [range-color] 選択する色をクリックします。Shift+クリックで別の色を追加できます
    [hue] 色をクリックするか、カラーホイールで選択します
    [subject] 被写体全体を囲むようにボックスをドラッグします
    [mixer-color] 変更する色をクリックします
    [grey] グレーになるはずの対象をクリックします
   *[color-chart] 24 色のカラーパッチの角に四隅を合わせます
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] 人物全体
    [head] 頭部
    [hair] 髪
    [clothes] 服
    [face-skin] 顔の肌
    [body-skin] 身体の肌
    [eyes] 目
    [irises] 虹彩
    [eyebrows] 眉
    [lips] 唇
   *[teeth] 歯
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] 服と持っているものも含みます
    [head] 髪、顔、帽子、メガネを含み、首は含みません
    [hair] 長い場合はひげも含みます
    [clothes] 着用しているものすべて
    [face-skin] 目、眉、口は含みません（肌を滑らかにする場合など）
    [body-skin] 首、腕、手、脚
    [eyes] 両目のまぶたの間のすべて
    [irises] 両目の色のついた部分（瞳孔を含む）
    [eyebrows] 両方の眉
    [lips] 口の内側は含みません
   *[teeth] 開いた口の内側
}
# Also the "People" menu button of the layers panel.
develop-people-name = 人物
develop-people-retouch-label = レタッチ
develop-people-remove-blemishes = 肌の欠点を除去
develop-people-remove-blemishes-hint = 顔のニキビや小さなシミを修復します。その後、それぞれの修復を変更できます
develop-people-remove-red-eyes = 赤目を除去
develop-people-remove-red-eyes-hint = フラッシュで赤くなった瞳孔を暗くします
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] 肌を滑らかに
    [brighten-eyes] 目を明るく
   *[whiten-teeth] 歯を白く
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] 肌をより均一にし、毛穴を保つレイヤーを追加します。「ディテール」タブで変更できます
    [brighten-eyes] すべての目をより明るく鮮明にするレイヤーを追加します
   *[whiten-teeth] 歯をより明るく、黄ばみを抑えるレイヤーを追加します
}
develop-people-choose = 人物を選択…
develop-people-choose-hint = この写真の人物をもう一度検出し、一部の人物のみを選択できるようにします
develop-people-everyone = 全員
develop-people-everyone-hint = 全員のこれらの部分を選択します
develop-people-person-hint = この人物のみを選択します。他の人物をクリックすると追加できます
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = 人物 { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = ノード
develop-nodes-photo = 写真
develop-nodes-look = ルック
develop-nodes-result = 結果
develop-nodes-mask = マスク
develop-nodes-drag-layer-hint = 別のレイヤーの上にドラッグして、順序を変更します
develop-nodes-drag-mask-hint = 別のレイヤーの上にドラッグして、そこで使用します。そのレイヤーにマスクがある場合、マスク同士が交換されます
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count } 枚のレイヤー
develop-nodes-mask-empty = 空
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] 通常
    [multiply] 乗算
    [screen] スクリーン
    [overlay] オーバーレイ
    [soft-light] ソフトライト
    [hard-light] ハードライト
    [color] カラー
    [luminosity] 輝度
    [hue] 色相
    [saturation] 彩度
    [difference] 差の絶対値
    [lighter-color] 比較（明）
   *[darker-color] 比較（暗）
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] 追加
    [subtract] 減算
   *[intersect] 交差
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] 線形グラデーション
    [radial-gradient] 円形グラデーション
    [brightness-range] 明るさの範囲
    [color-range] 色の範囲
    [color-wheel] カラーホイール
    [brush] ブラシ
    [subject] 被写体
    [people] { $parts }
    [sky] 空
    [ai-subject] AI 被写体
   *[ai-sky] AI 空
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count } 枚のレイヤーを削除しました
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count } 枚のレイヤーを複製しました
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count } 枚のレイヤーをグループ化しました
develop-status-group-dissolved = グループを解除しました
# { $name } is the raw name of the added layer.
develop-status-layer-added = レイヤーを追加しました：{ $name }
develop-status-looking-for-subject = 被写体を検出中…
develop-status-subject-selected = 被写体を選択しました。ボックスを追加するか、ブラシで改善できます
develop-status-looking-for-sky = 空を検出中…
develop-status-sky-selected = 空を選択しました。ブラシで改善できます
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = 人物を検出中…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] 顔が見つかりませんでした
    [one] 顔が 1 件見つかりました
   *[many] 顔が { $count } 件見つかりました
}
develop-status-no-face-found = 顔が見つかりませんでした。対象が正しく選択されているか確認してください
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = 選択中：{ $name }。右側で他の部分も選択できます
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] 両方のレイヤーのマスクを交換しました
   *[moved] マスクをもう一方のレイヤーに移動しました
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = レイヤーの削除に失敗しました：{ $technical-details }
develop-error-layers-duplicate = レイヤーの複製に失敗しました：{ $technical-details }
develop-error-layers-toggle = レイヤーの表示切り替えに失敗しました：{ $technical-details }
develop-error-layers-group = レイヤーのグループ化に失敗しました：{ $technical-details }
develop-error-layers-ungroup = グループの解除に失敗しました：{ $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = レイヤーの表示切り替えに失敗しました：{ $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = レイヤーの移動に失敗しました：{ $technical-details }
develop-error-layer-color-tag = カラータグの設定に失敗しました：{ $technical-details }
develop-error-layer-thumbnail = レイヤーのサムネイルの描画に失敗しました：{ $technical-details }
develop-error-layer-rename = レイヤーの名前変更に失敗しました：{ $technical-details }
develop-error-layer-opacity = 不透明度の設定に失敗しました：{ $technical-details }
develop-error-layer-blend-mode = ブレンドモードの設定に失敗しました：{ $technical-details }
develop-error-layer-adjustments = 調整の変更に失敗しました：{ $technical-details }
develop-error-mask-combine = 結合モードの設定に失敗しました：{ $technical-details }
develop-error-mask-remove = マスクの削除に失敗しました：{ $technical-details }
develop-error-mask-feather = フェザーの設定に失敗しました：{ $technical-details }
develop-error-mask-edge-smoothness = エッジの滑らかさの設定に失敗しました：{ $technical-details }
develop-error-mask-density = 濃度の設定に失敗しました：{ $technical-details }
develop-error-mask-invert = マスクの反転に失敗しました：{ $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = マスクの変更に失敗しました：{ $technical-details }
develop-error-mask-clear-strokes = ストロークのクリアに失敗しました：{ $technical-details }
develop-error-mask-add = マスクの追加に失敗しました：{ $technical-details }
develop-error-layer-add = レイヤーの追加に失敗しました：{ $technical-details }
develop-error-range-color-pick = 範囲の色の選択に失敗しました：{ $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = 選択されているものがありません：{ $technical-details }
develop-error-nothing-changed = 変更されたものがありません：{ $technical-details }
develop-error-mask-move = マスクの移動に失敗しました：{ $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = 比率
develop-crop-ratio-free = 自由
develop-crop-ratio-original = 元の比率
develop-crop-swap = 入れ替え
develop-crop-swap-hint = 幅と高さを入れ替えます
develop-crop-straighten = 傾き補正
develop-crop-perspective-vertical = 垂直
develop-crop-perspective-horizontal = 水平
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ 左
develop-crop-turn-left-hint = 90° 反時計回りに回転します
develop-crop-turn-right = ⟳ 右
develop-crop-turn-right-hint = 90° 時計回りに回転します
develop-crop-flip = 左右反転
develop-crop-flip-hint = 左右を入れ替えます
develop-crop-reset = リセット
develop-crop-reset-hint = 撮影時の写真全体を表示します
# Shared by the crop and the repair tool.
develop-done = 完了
develop-crop-done-hint = クロップツールを閉じます（Enter）
develop-crop-straighten-by-lines = 線で傾き補正
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] レベル
    [vertical] 垂直
   *[full] フル
}
develop-crop-upright-hint = { $upright ->
    [level] 写真内で検出された線に基づいて、写真を回転するのみです
    [vertical] 写真内で検出された線に基づいて、壁などの垂直線を平行にします
   *[full] 写真内で検出された線に基づいて、垂直線と水平線を平行にします
}
develop-crop-draw-lines = 線を描画
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = 垂直または水平にする辺に沿って線を描画します。1 本の線で写真が回転し、同じ向きの 2 本の線で透視も補正されます
develop-crop-remove-lines = 線を削除
develop-crop-remove-lines-hint = 写真はそのままになります
develop-status-crop-line-too-strong = この線には強すぎる補正が必要になります
develop-status-looking-for-lines = 線を検出中…
develop-status-photo-straightened = 写真の傾きを補正しました

# The repair tool.
develop-error-repairs-place = 修復の配置に失敗しました：{ $technical-details }
develop-error-repair-move = 修復の移動に失敗しました：{ $technical-details }
develop-error-repair-source-move = ソースの移動に失敗しました：{ $technical-details }
develop-error-nothing-repaired = 修復されたものがありません：{ $technical-details }
develop-error-repair-delete = 修復の削除に失敗しました：{ $technical-details }
develop-status-repair-deleted = 修復を削除しました
develop-error-repair-change = 修復の変更に失敗しました：{ $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = 修復 { $number } / { $count }
develop-repair-new = 新規修復
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] 修復
    [clone] コピー
   *[red-eye] 赤目
}
develop-repair-kind-hint = { $kind ->
    [heal] スポット周辺の色と明るさを使い、別の部分の構造を利用します
    [clone] 別の部分をそのままコピーします
   *[red-eye] 赤い瞳孔を暗くします。円内のそれ以外はそのまま残ります
}
develop-repair-size = サイズ
develop-repair-softness = 柔らかさ
develop-repair-other-source = 別のソース
develop-repair-other-source-hint = 写真の別の部分を使用します。白い円をドラッグすることもできます
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = この修復を削除します
develop-repair-delete-all = すべて削除
develop-error-repairs-delete = 修復の削除に失敗しました：{ $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } 箇所の修復を削除しました
develop-repair-note = 修復は、すべてのレイヤーと調整の下にある写真を変更します。

# The repair search.
develop-repair-search-dust = ほこり
develop-repair-search-sensitivity = 感度
develop-repair-search-dust-hint = 空など、滑らかな範囲にある小さな暗いスポットを修復します
develop-repair-search-find-dust = ほこりを検索
develop-repair-search-skin = 肌
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = 顔のニキビや小さなシミを修復します。濃いほくろは残ります。円をクリックして修復を変更または削除できます
develop-repair-search-find-blemishes = 肌の欠点を検索
develop-repair-search-eyes = 目
develop-repair-search-red-eyes-hint = フラッシュで赤くなった瞳孔を暗くします。手動で補正するには、上で「赤目」を選択してクリックします
develop-repair-search-find-red-eyes = 赤目を検索
develop-repair-search-all = すべての修復
develop-repair-search-copy = コピー
develop-repair-search-copy-hint = 同じほこりがある他の写真に使用します。複数の写真に貼り付けるには、ライブラリでそれらを選択し、そのうちの 1 つを右クリックします
develop-repair-search-paste = 貼り付け
develop-repair-search-paste-hint = この写真で、カメラのセンサーの同じ位置を修復します
develop-status-looking-for-dust = ほこりを検索中…
develop-status-looking-for-blemishes = 肌の欠点を検索中…
develop-status-looking-for-red-eyes = 赤目を検索中…
develop-status-pasting-repairs = 修復を貼り付け中…
develop-status-no-repairs-to-copy = コピーするものがありません。赤目は他の写真では別の位置にあります
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count } 箇所の修復をコピーしました
develop-error-repairs-find = 修復の検索に失敗しました：{ $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = 赤目が見つかりませんでした
develop-status-no-red-eyes-found-with-outside = 赤目が見つかりませんでした。{ $outside } 箇所はこの写真に収まりませんでした
develop-status-nothing-new-to-repair = 新しく修復するものがありません
develop-status-nothing-new-to-repair-with-outside = 新しく修復するものがありません。{ $outside } 箇所はこの写真に収まりませんでした
develop-status-repairs-added = { $count } 箇所の修復を追加しました
develop-status-repairs-added-with-outside = { $count } 箇所の修復を追加しました。{ $outside } 箇所はこの写真に収まりませんでした
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count } 枚の写真を修復中…
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = 修復の貼り付けに失敗しました：{ $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed } 枚の写真を修復しました
develop-status-repairs-pasted-with-outside = { $changed } 枚の写真を修復しました。{ $outside } 箇所の修復は写真に収まりませんでした
develop-status-repairs-pasted-with-failed = { $changed } 枚の写真を修復しました。{ $failed } 枚の写真は失敗しました
develop-status-repairs-pasted-with-outside-and-failed = { $changed } 枚の写真を修復しました。{ $outside } 箇所の修復は写真に収まりませんでした。{ $failed } 枚の写真は失敗しました

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] フィット { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = ズームイン（スクロールホイール）
develop-canvas-fit-hint = ウィンドウにフィット（写真をダブルクリック）
develop-canvas-zoom-out-hint = ズームアウト（スクロールホイール）
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = ライブラリで 1 枚選択してください

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  開いています…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = 編集前
develop-focus-before-hint = 編集を適用していない写真を表示します
develop-focus-compare-hint = 左が編集前、右が編集後です
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = パネルを再表示
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = 終了
develop-focus-exit-hint = { $hint } または Esc

# The focus points.
develop-focus-points-name = フォーカスポイント
develop-focus-points-hint = カメラがピントを合わせた位置を表示します
develop-focus-points-unavailable = この写真にはカメラのフォーカスポイントが保存されていません

# The camera JPEG.
develop-camera-jpeg-name = カメラの JPEG
develop-camera-jpeg-hint = カメラが生成した JPEG を、編集を適用せずに表示します
develop-camera-jpeg-opening = JPEG を開いています…
develop-error-camera-jpeg-cannot-show = JPEG を表示できません：{ $technical-details }
develop-error-camera-jpeg-show = JPEG の表示に失敗しました：{ $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = ドラッグして別の部分を表示するか、写真をクリックします
develop-error-loupe-update = 100% 表示の更新に失敗しました：{ $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = ライブラリに表示する写真がありません
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } / { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }、コピー { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }、クロップ済み
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] カーソル
    [repair] 修復
    [gray] グレー
    [brush] ブラシ
    [linear] 線形
    [radial] 円形
    [brightness] 明るさ
    [color] 色
    [wheel] ホイール
    [subject] 被写体
    [dodge] 覆い焼き
    [sky] 空
   *[filmstrip] フィルムストリップ
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = レイヤーを選択し、マスクのハンドルをドラッグします
develop-tool-repair-help = ほこり、肌の欠点、細い線を除去します
develop-tool-grey-help = ニュートラルなグレーになる対象をクリックして、ホワイトバランスを設定します
develop-tool-dodge-help = 覆い焼きと焼き込み：写真の一部を少しずつ明るくまたは暗く塗ります
develop-tool-compare-hint = 分割表示：左が編集前、右が編集後です。仕切りをドラッグできます
develop-tool-filmstrip-hint = 下にライブラリの写真を表示します
develop-tool-export-hint = 開いている写真を書き出しキューに追加します
develop-tool-export-name = 書き出し
develop-tool-mask-name = マスク
develop-tool-people-select-label = 選択
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = レイヤーが変更する範囲を描画します（{ $shortcut }）。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-brush-help-no-shortcut = レイヤーが変更する範囲を描画します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-linear-help = 写真上をドラッグして、一方の端からもう一方の端へのグラデーションを作成します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-radial-help = 写真上をドラッグして、円形のグラデーションを作成します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-brightness-help = 写真をクリックして、同じ明るさの部分をすべて選択します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-color-help = 写真をクリックして、同じ色の部分をすべて選択します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-wheel-help = カラーホイールで色の範囲を選択します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-subject-help = 対象を囲むようにボックスを描画して選択します。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-sky-help = 空を選択します（反射は含みません）。
    選択したレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-people-help = 人物をレタッチするか、髪、肌、目などの部分を選択します。
    選択内容は、選択中のレイヤーのマスクに追加されます。背景が選択されている場合、レイヤーが作成されます（{ $command }+Z で削除されます）。
develop-tool-mask-help = 選択したレイヤーのマスクを赤色で表示します（{ $shortcut }）。
    変更のないレイヤーは常に表示されます。
develop-tool-mask-help-no-shortcut = 選択したレイヤーのマスクを赤色で表示します。
    変更のないレイヤーは常に表示されます。

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = プリントするには、ライブラリで写真を選択するか、現像で写真を 1 枚開いてください。
print-photos-not-loaded = 選択した写真を読み込めませんでした。
print-photos-to-print = プリントする写真：
print-photo-number = 写真 { $number }
print-save-as-pdf = PDF として保存…
print-print = プリント
print-presets-title = プリセット
print-my-presets = マイプリセット
print-save-as-preset = プリセットとして保存…
print-save-as-preset-hint = 現在の設定を保存して、再度使用できるようにします
# { $name } is the raw preset name.
status-print-preset-deleted = プリントプリセット「{ $name }」を削除しました
error-print-presets-save = プリセットの保存に失敗しました：{ $technical-details }
status-print-preset-saved = プリントプリセット「{ $name }」を保存しました
print-preset-new-name = 「{ $name }」の新しい名前
print-preset-name-label = プリセットの名前
print-preset-name-taken = この名前は別のプリセットで使用されています
status-print-preset-renamed = プリントプリセットの名前を「{ $name }」に変更しました
print-printer = プリンター
print-no-printers = プリンターが見つかりません。代わりに PDF として保存してください。
print-choose-printer = プリンターを選択
print-printer-default = { $name }（デフォルト）
print-copies = 部数：
print-layout = レイアウト
print-template = テンプレート
print-layout-template = { $template ->
    [single-image] 1 枚の画像
    [contact-sheet] コンタクトシート
   *[picture-package] ピクチャパッケージ
}
print-rotate-to-fit = 回転してフィット
print-alignment = 配置
print-alignment-value = { $alignment ->
   *[center] 中央
    [top-left] 左上
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "行： " }
print-columns-prefix = { "列： " }
print-spacing-prefix = { "間隔： " }
print-cells = セル：
print-cell-size = { $width }×{ $height } mm
print-add-cell = + セルを追加
print-page = ページ
print-paper = 用紙
print-paper-custom = カスタム
print-orientation = 向き
print-orientation-value = { $orientation ->
   *[portrait] 縦
    [landscape] 横
}
print-margins = 余白（mm）：
print-margin-side = { $side ->
    [top] { "上 " }
    [right] { "右 " }
    [bottom] { "下 " }
   *[left] { "左 " }
}
print-output = 出力
print-dpi-prefix = { "DPI: " }
print-sharpening = シャープネス
print-sharpening-value = { $preset ->
    [none] なし
    [print-glossy] 光沢プリント
    [print-matte] マットプリント
   *[screen] 画面
}
print-sharpening-amount = 量
print-nothing-to-preview = プレビューするものがありません。
print-page-of = ページ { $current } / { $total }
print-guides = ガイド
print-choose-printer-first = 先にプリンターを選択してください。
print-printer-gone = プリンターが使用できなくなりました。別のプリンターを選択してください。
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = 現在の設定で更新
print-preset-rename-menu = 名前を変更…
print-preset-changed-hint = その後の設定が変更されています。クリックしてプリセットを再度使用します。
print-preset-apply-hint = クリックしてこのプリセットを適用します

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG（オリジナルをコピー）
export-format-unknown = 不明
export-overwrite-policy = { $policy ->
   *[ask] 毎回確認
    [rename] 名前を変更
    [skip] スキップ
    [overwrite] 上書き
}
export-status-wait-finished = 現在の書き出しが完了するまで待つか、停止してください
export-status-dropped = 以前の { $count } 枚の写真は、ファイルがまだないため、キューから外れました
export-status-preset-missing = プロジェクトの書き出しプリセット「{ $name }」は存在しなくなりました
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] （コピー { $copy }）
} を書き出しキューに追加しました：{ $count } 枚の写真{ $project-kind ->
    [same] { "" }
    [folder] 。最初の写真のプロジェクトがフォルダーとウォーターマークを決定します
   *[different] 。最初の写真のプロジェクトがウォーターマークを決定します
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] （コピー { $copy }）
} はすでに書き出しキューにあります
export-status-left-over = 前回の書き出しから { $count } 枚の写真が残っています。他の写真を書き出すには、キューをクリアしてください
export-queue-header = キューに { $count } 枚の写真があります
export-queue-clear = クリア
export-queue-empty = キューに写真がありません。「現像」または「ライブラリ」で「書き出し」を選択してください
export-queue-remove-hint = キューから削除します。写真はライブラリに残ります
export-queue-photo-label-copy = { $filename }（コピー { $number }）
export-action-publish = 公開…
export-action-export-and-publish = 書き出して公開…
export-action-publish-hint = 最初にギャラリーと訪問者に許可する操作を確認します
export-action-not-ready-hint = 先に写真をキューに追加し、保存先を選択してください
export-action-export = 書き出し
export-action-export-hint = キューにある写真を書き出します
export-camera-jpeg = RAW+JPEG ペアのカメラ JPEG
export-camera-jpeg-publish-hint = カメラが生成した JPEG を、編集を加えずに公開します
export-camera-jpeg-hint = カメラが生成した JPEG を編集なしで書き出しますが、下の設定はすべて適用されます。他の写真は通常どおり書き出されます
export-camera-jpeg-disabled-hint = オリジナルのコピーは常に RAW ファイルになります
export-watermark = ウォーターマーク
export-file = ファイル
export-format = フォーマット
export-quality = 品質
export-lossless = ロスレス
export-lossless-hint = すべてのピクセルをそのまま保持します。ファイルサイズは大きくなります
export-bit-depth = ビット深度
export-bit-depth-value = { $depth ->
    [bits-8] 8 ビット
   *[bits-16] 16 ビット
}
export-hdr-color-space-hint = 色空間：Rec. 2020、10 ビット
export-hdr-jpeg-hint = ファイルには通常の写真も含まれるため、どこでも正しく表示されます。HDR 対応のアプリと画面では、より明るいハイライトが表示されます（Ultra HDR、ISO 21496-1）
export-hdr-avif-hint = ファイルには明るい写真のみが含まれます（HDR10）。HDR 非対応のアプリでは暗すぎたり明るすぎたりして表示されることがあります。JPEG ファイルはどこでも正しく表示されます
export-hdr = HDR：白より明るいハイライト
export-hdr-disabled-hint = 先に、独自のプロファイルではなく色空間を選択してください
export-color-space = 色空間
export-profile = プロファイル…
export-profile-hint = RGB または CMYK 用の ICC ファイルを使用します（例：印刷ラボが提供するもの）
export-intent = インテント
export-intent-hint = 印刷できない色をどのように扱うかを指定します。知覚的はすべての色を圧縮して領域を確保し、相対色度的は該当する色だけを切り捨てます。テーブルを持たないプロファイルでは常に後者が使用されます
export-status-cmyk-profile = このプロファイルは CMYK 用です。JPEG および TIFF ファイルで使用できます
error-export-profile = プロファイルを使用できません：{ $technical-details }
export-size = サイズ
export-resize = リサイズ
export-enlarge-hint = 選択したサイズより小さい写真には、このコンピューター上のネットワークが最大 4 倍の幅まで新しいディテールを生成します。グラフィックカードがある場合は 1 枚あたり数秒、ない場合は数分かかります
export-enlarge-no-size = 写真を拡大するサイズを選択してください
export-sharpen-for = シャープネスの用途
export-sharpen-preset = { $preset ->
    [off] オフ
    [screen] 画面
    [print-glossy] 印刷（光沢）
   *[print-matte] 印刷（マット）
}
export-amount = 量
export-metadata = メタデータ
export-metadata-copy-hint = オリジナルのコピーは、カスタムフィールドや位置情報を含むすべてのメタデータを保持します。書き出し時のメタデータの選択は適用されません
error-export-metadata-fields = カスタムメタデータフィールドの一覧を取得できませんでした：{ $technical-details }
export-metadata-include = 含める
export-metadata-choice = { $choice ->
   *[all] すべて
    [none] なし
    [custom] カスタム
}
export-metadata-camera = カメラ、露出、日付
export-metadata-location = 位置情報（GPS）
export-metadata-description = タイトルとキャプション
export-metadata-comments = コメント
export-metadata-copyright = 著作権と作成者
export-metadata-keywords = キーワード
export-metadata-rating = 評価とカラーラベル
export-metadata-edits = Lumenark の編集内容
export-metadata-edits-hint = 他の人に写真の編集方法が表示される可能性があります
export-metadata-custom-fields = カスタムメタデータフィールド
export-metadata-no-custom-fields = カスタムフィールドはまだありません。「設定」の「メタデータ」ページで追加できます
export-metadata-select-all = すべて選択
export-metadata-select-none = 選択を解除
export-watermark-copy-hint = オリジナルのコピーにはウォーターマークが入りません
export-watermark-project-hint = これらの写真のプロジェクトには独自のウォーターマークがあるため、そちらが使用されます
export-save-to = 保存先
export-destination = { $destination ->
    [folder] 1 つのフォルダー
    [library-folders] ライブラリと同じフォルダー構成
   *[originals] オリジナルの隣
}
export-destination-library-folders-hint = 各写真は、選択したフォルダーの中に、仮想フォルダーに対応するフォルダーとして保存されます。複数の仮想フォルダーに属する写真は 1 回だけ書き出されます
export-destination-originals-hint = 各写真は、オリジナルがあるフォルダーに保存されます。そこのファイルが置き換えられることはありません
export-if-file-exists = ファイルが存在する場合
export-folder = フォルダー
export-choose-folder = 選択…
export-no-folder-chosen = フォルダーが選択されていません
export-only-for-project = これらの写真のプロジェクトはディスク上に独自のフォルダーを持っているため、この写真にのみ適用されます
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] フル解像度
    [long-edge] 長辺 { $pixels } px
    [width] 幅 { $pixels } px
    [height] 高さ { $pixels } px
   *[percent] サイズの { $percent }%
}
export-own-size-long-edge = 長辺…
export-own-size-width = 幅…
export-own-size-height = 高さ…
export-own-size-percent = 割合…
export-resize-drag-hint-enlarged = クリックして数値を入力するか、ドラッグします。小さい写真は AI で拡大されます
export-resize-drag-hint-not-enlarged = クリックして数値を入力するか、ドラッグします。小さい写真は拡大されません

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = 待機中
export-state-not-exported = 未書き出し
export-state-stopped-hint = 書き出しは停止されました
export-state-exporting = 書き出し中…
export-state-exported = 書き出し済み
export-state-skipped-hint = ファイルが存在します：{ $path }
export-state-skipped = スキップ済み
export-state-failed = 失敗
export-status-exported-file = 書き出し済み：{ $path }
export-status-skipped-file = 未書き出し（ファイルが存在します）：{ $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] 書き出しを停止しました
   *[finished] 書き出しが完了しました
}：{ $written } 枚を書き出し{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] 、{ $skipped } 枚をスキップ
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] 、{ $failed } 枚が失敗
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] 、{ $remaining } 枚は未書き出し
}
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }、拡大中 { $percent }%
error-export-failed = 書き出しに失敗しました：{ $technical-details }
error-export-folder-missing = 書き出しに失敗しました：フォルダー { $path } が見つかりません。ドライブを接続するか、別のフォルダーを選択してください
export-status-exporting = { $count } 枚の写真を書き出し中…
export-stopping = 停止中…
export-stop = 書き出しを停止
export-show = 表示
export-continue = 書き出しを再開
export-continue-hint = 残りを同じ設定と名前で書き出します
export-left-to-export = 書き出し待ち：{ $count } 枚
error-export-queue-save = 書き出しキューを保存できませんでした：{ $technical-details }
export-stopping-after-current = 現在の写真の処理が終わり次第停止します…
export-cancel-hint = 現在の写真の後、または拡大中に停止します。すでに書き出されたファイルは残ります
export-retry-failed = 失敗した { $count } 枚を再試行
export-retry-remaining = 残りの { $count } 枚を書き出し
export-retry-hint = 完了した写真は除きます。上の設定を使用します

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG ペアの JPEG
export-preset-summary-enlarges = 小さい写真は AI で拡大されます
export-preset-summary-watermark = ウォーターマーク：{ $text }
export-preset-summary-destination = { $destination ->
    [folder] 保存先：1 つのフォルダー
    [library-folders] 保存先：ライブラリと同じフォルダー構成
   *[originals] 保存先：オリジナルの隣
}
export-preset-summary-folder = フォルダー：{ $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] オリジナル
    [instagram] Instagram
    [web] Web
    [web-webp] Web（WebP）
    [print] 印刷
    [print-jpeg] 印刷（JPEG）
    [email] メール
   *[dng-archive] DNG（アーカイブ）
}
export-builtin-preset-description = { $preset ->
    [original] フル解像度、圧縮は最小限
    [instagram] 1080px JPEG、ソーシャルメディア向けに最適化
    [web] Web ギャラリー用の 2048px JPEG
    [web-webp] 最新のブラウザー用の 2048px WebP
    [print] Adobe RGB のフル解像度 16 ビット TIFF
    [print-jpeg] Adobe RGB のフル解像度 JPEG（品質 95）
    [email] 共有用の 1024px JPEG
   *[dng-archive] オリジナルの RAW ファイルを DNG としてコピー
}
export-presets-title = プリセット
export-my-presets = マイプリセット
export-no-presets = まだありません。右側で設定を選んで保存してください
export-save-as-preset = プリセットとして保存…
export-save-as-preset-hint = 右側の設定を保存して、後で再利用できます
status-export-preset-deleted = 書き出しプリセット「{ $name }」を削除しました
error-export-presets-save = プリセットを保存できませんでした：{ $technical-details }
status-export-preset-saved = 書き出しプリセット「{ $name }」を保存しました
export-preset-new-name = 「{ $name }」の新しい名前
export-preset-name-label = プリセットの名前
export-preset-destination-hover = { $destination ->
    [folder] 1 つのフォルダー
    [library-folders] ライブラリと同じフォルダー構成
   *[originals] オリジナルの隣
}：{ $folder }
export-preset-include-destination = 保存先を含める
export-preset-name-taken = この名前は別のプリセットが使用しています
status-export-preset-renamed = 書き出しプリセットの名前を「{ $name }」に変更しました
error-export-preset-rename = プリセットの名前を変更できませんでした：{ $technical-details }
export-preset-update = 現在の設定で更新
export-preset-rename-menu = 名前を変更…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = 保存後に設定が変更されました。クリックしてプリセットを再度使用します

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 日後
    [month] 30 日後
    [three-months] 90 日後
    [year] 1 年後
   *[date] 日付を指定
}
gallery-visitors-may = 訪問者は以下が可能
gallery-rights = { $rights ->
   *[view] 閲覧
    [comment] コメント
    [comment-and-rate] コメントと評価
}
gallery-rights-view-hint = 写真を閲覧できます。誰も編集できません
gallery-rights-comment-hint = 写真の閲覧とコメントの記入ができます。誰も編集できません
gallery-rights-comment-and-rate-hint = 写真の閲覧、コメントの記入、星とカラーマークの付けができます。誰も編集できません
gallery-bring-back = Lumenark に取り込む
gallery-bring-back-comments = コメント
gallery-bring-back-comments-disabled = 訪問者はコメントできません
gallery-bring-back-ratings = 星とカラー
gallery-bring-back-ratings-disabled = 訪問者は評価できません
gallery-link-ends = リンクの終了
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = 未来の日付を入力してください（例：2027-01-31）
gallery-publish-heading = { $count } 枚の写真を公開
gallery-watermark-value = 「{ $text }」
gallery-watermark-none = なし。訪問者はウォーターマークなしで画像をダウンロードできます
gallery-publish = 公開
gallery-publish-disabled-hint = 先に名前とリンクの終了日を入力してください
gallery-section = ギャラリー
gallery-new-gallery = 新しいギャラリー
gallery-name = 名前
gallery-name-hint = 訪問者に表示されます
gallery-send-with = 写真と一緒に送信
gallery-send-with-hint = それ以外はすべてこのコンピューターに残ります。これは後から変更できません
gallery-metadata-title = タイトル
gallery-metadata-caption = キャプション
gallery-metadata-capture-time = 撮影時刻
gallery-metadata-camera = カメラと露出
gallery-metadata-copyright = 作成者と著作権
gallery-metadata-copyright-hint = 画像の内部に保存されます。ギャラリーには表示されません
gallery-metadata-location = 位置情報
gallery-metadata-location-hint = 訪問者は写真の撮影場所を確認できます
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = 訪問者は以下が可能です：{ $rights ->
    [view] 閲覧
    [comment] コメント
   *[comment-and-rate] コメントと評価
}。リンクの終了日は { $end } です
gallery-existing-location-shown = このギャラリーでは写真の位置情報が表示されます
gallery-existing-location-not-shown = このギャラリーでは写真の位置情報は表示されません
gallery-existing-photos-hint = すでにこのギャラリーにある写真は画像が新しいものに置き換わり、コメントは保持されます。タイトルなどのメタデータは公開時のままです
gallery-estimate-now = 写真の送信中も作業を続けられます
gallery-estimate-minutes = Hub に通常のリクエスト制限がある場合、約 { $minutes } 分かかります。作業を続けることも、Lumenark を閉じることもできます。次回の起動時に続きから再開されます
gallery-export-to = 書き出し先
gallery-export-to-choice = { $choice ->
   *[files] ファイル
    [gallery] ギャラリー
    [both] 両方
}
gallery-show-galleries = ギャラリーを表示
gallery-pictures = ギャラリーの画像
gallery-colors-hint = 色は sRGB です。オリジナルがギャラリーに送信されることはありません
gallery-status-watermark-location = ウォーターマークは右側の書き出しモジュールにあります
error-gallery-edits-save = 編集を保存できないため、写真は公開されませんでした：{ $technical-details }
gallery-status-connect-hub = 先に Lumenark Hub に接続してください
error-gallery-publish = 写真は公開されませんでした：{ $technical-details }
status-gallery-added = { $count } 枚の写真をギャラリー「{ $name }」に追加しました

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = 公開中、残り { $count } 枚
gallery-state-not-finished = 未完了
gallery-state-ended = リンクは終了しました
gallery-state-link-ended-on = リンクは { $end } に終了しました
gallery-state-link-works-until = リンクは { $end } まで有効です
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos } 枚の写真 · 訪問者は以下が可能：{ $rights ->
    [view] 閲覧
    [comment] コメント
   *[comment-and-rate] コメントと評価
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback } 件のコメントと評価
}
gallery-copy-link = リンクをコピー
gallery-open = 開く
gallery-stop-publishing = 公開を停止
gallery-continue = 続行
gallery-change-terms = 変更…
gallery-change-terms-hint = 訪問者に許可する操作とリンクの終了日
gallery-change-terms-disabled-hint = リンクの作成後に変更できます
gallery-end-link = リンクを終了…
gallery-give-up = 中止…
gallery-hide-photos = 写真を非表示
gallery-photos = 写真
gallery-retry-failed = 失敗した { $count } 枚を再試行
gallery-retry-hint = 現在の編集を使用します
gallery-take-out = 取り出す…
gallery-take-out-disabled-hint = 先に公開を停止してください
gallery-status-ended = ギャラリーは終了しました。訪問者は開けなくなりました
error-gallery-store-change = ギャラリーの変更を保存できませんでした：{ $technical-details }
gallery-window-title = ギャラリー
gallery-no-galleries = ギャラリーはまだありません
gallery-no-galleries-hint = 写真を公開するには、書き出しモジュールで「ギャラリー」を選択してください
gallery-on-server = { $server } 上
gallery-other-computers = 他のコンピューターから
gallery-other-computers-hint = それらの名前、リンク、写真は、そのコンピューターでのみ認識されます
gallery-share-dates = 作成日：{ $created }、終了日：{ $ends }
gallery-question-end-title = 「{ $name }」を終了しますか？
gallery-question-end-body = 訪問者はギャラリーを開けなくなります。この操作は取り消せませんが、新しいリンクで写真を再度公開できます
gallery-question-end-accept = 終了
gallery-question-end-share-title = このリンクを終了しますか？
gallery-question-end-share-body = 訪問者はギャラリーを開けなくなります。この操作は取り消せません
gallery-question-end-share-accept = リンクを終了
gallery-question-take-out-title = この写真をギャラリーから取り出しますか？
gallery-question-take-out-body = 訪問者には表示されなくなります。写真はライブラリに残ります
gallery-question-take-out-accept = 取り出す
gallery-change-title = ギャラリーを変更

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = 「{ $name }」を公開しました
publishing-notice-not-finished = 「{ $name }」は未完了です
error-galleries-read = ギャラリーを読み込めませんでした：{ $technical-details }
error-gallery-read = ギャラリーを読み込めませんでした：{ $technical-details }
error-publishing-failed = 公開に失敗しました：{ $technical-details }
error-publishing-stop = 公開を停止できませんでした：{ $technical-details }
error-publishing-pause-backup = バックアップのギャラリーを一時停止できませんでした：{ $technical-details }
publishing-stop-hint = 後でメニューの「ギャラリー」から再開できます
publishing-progress = { $done } / { $total }
publishing-continues-in = { $seconds } 秒後に再開
publishing-publishing = 公開中
publishing-hide-message = このメッセージを非表示

# Shared shell controls and Settings child pages in this increment.
action-reset = リセット
action-export = 書き出し…
action-import = インポート…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name } の変更を元に戻します
settings-name-label = 名前

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = テーマ
theme-save-as = 名前を付けて保存…
theme-save-as-hint = 現在のルックに名前を付けて保存します
# { $name } is the raw built-in or user theme name.
theme-reset-hint = 「{ $name }」に戻します
theme-update = 更新
# { $name } is the raw built-in or user theme name.
theme-update-hint = 現在のルックを「{ $name }」に保存します
theme-rename = 名前を変更…
theme-delete-hint = 現在のルックはそのまま残ります
theme-export-hint = 現在のルックをファイルに保存し、別のコンピューターで使用します
theme-import-hint = ファイルからテーマを追加して使用します
theme-name-hint = 名前
theme-save-anyway = それでも保存
theme-name-disabled-hint = 他のテーマが使用していない名前を選択してください
theme-faint-warning = ⚠ 読みにくいほど薄いテキストがあります。下の一覧をご覧ください。
# { $name } is the raw built-in or user theme name.
status-theme-saved = テーマ「{ $name }」を保存しました
# { $name } is the raw new theme name.
status-theme-renamed = テーマの名前を「{ $name }」に変更しました
# { $name } is the raw deleted theme name.
status-theme-deleted = テーマ「{ $name }」を削除しました
error-themes-save = テーマの保存に失敗しました：{ $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path } に書き出しました
error-theme-export = テーマの書き出しに失敗しました：{ $technical-details }
error-theme-import = テーマのインポートに失敗しました：{ $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = テーマ「{ $name }」をインポートしました
theme-file-filter = テーマ
theme-accent-color = アクセントカラー
theme-choose-color-hint = 任意の色を選択してください
theme-other-color = その他
theme-around-photo = 写真の周囲
theme-around-photo-hint = グレイのみです。色味が付くと色の見え方が変わるためです
theme-spacing = 間隔
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] ゆったり
   *[compact] コンパクト
}
theme-text-size = テキストのサイズ
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size }%
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = または、{ $key } を押したまま +、−、0 のいずれかを押します
theme-legibility = 可読性
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } 対 1
theme-contrast-good = 良好
theme-contrast-too-faint = ⚠ 薄すぎます
theme-contrast-minimum = コントラストは少なくとも 4.5 対 1 である必要があります。
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] オレンジ
    [yellow] イエロー
    [green] グリーン
    [teal] ティール
    [blue] ブルー
    [violet] バイオレット
   *[pink] ピンク
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] ブラック
    [near-black] ニアブラック
    [dark-gray] ダークグレイ
    [middle-gray] ミドルグレイ
    [light-gray] ライトグレイ
   *[white] ホワイト
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] パネル上のテキスト
    [secondary-text-on-panels] パネル上の補助テキスト
    [accent-on-panels] パネル上のアクセントカラー
   *[text-on-accent] アクセントカラー上のテキスト
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = 顧客や案件番号など、他に置き場のない情報のためのフィールドです。ライブラリで写真の横に入力します。XMP サイドカーや、すべてのメタデータを含む書き出しにも含まれます。
custom-fields-library-unavailable = ライブラリは使用できません。
custom-field-new-name-hint = 新しいフィールドの名前
custom-field-delete-hint = このフィールドを削除
custom-field-delete-disabled-hint = このフィールドは写真またはテンプレートで使用中か、以前使用されていました。名前の変更のみ可能です。
custom-field-not-used = 未使用
# { $source } is the raw field namespace.
custom-field-not-used-from-source = 未使用（{ $source } から）
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count } 枚の写真（{ $source } から）
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = カタログにカスタムフィールドが見つかりません：{ $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = カスタムフィールドは値またはテンプレートでまだ使用されています：{ $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = カタログにカスタムメタデータテンプレートが見つかりません：{ $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = カスタムメタデータ名 { $name } はここで既に使用されています
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = カスタムメタデータが無効です：{ $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = 同じ内容になりがちなテキスト（特定の顧客向けなど）です。ライブラリで写真の横や、写真のインポート時にテンプレートを使用します。値が置き換えられることはありません。
custom-templates-add-field-first = 先にカスタムフィールドを追加してください。
custom-template-name-hint = 顧客 X
custom-template-value-hint = 未入力
custom-template-save = テンプレートを保存
custom-template-save-disabled-hint = 名前と、少なくとも 1 つのフィールドのテキストを入力してください
custom-template-edit = 編集…
custom-template-edit-hint = このテンプレートを変更します。写真の値は保持されます
custom-template-delete-hint = このテンプレートを削除します。写真の値は保持されます
custom-template-new = 新しいテンプレート…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = 新しいコメントに署名する表示名です。変更しても既存のコメントは変わりません。この名前はこのユーザーとコンピューターのみにローカルで、設定プロファイルや書き出したプロファイルファイルには含まれません。Lumenark Hub に接続すると、他の人にもこの名前が表示されます。
collaboration-name-title = 新しいコメントの名前
collaboration-save-name = 名前を保存
collaboration-reset-os-name = OS の名前にリセット
collaboration-reset-os-name-hint = このコンピューターのユーザーアカウント名を再び使用します
status-collaboration-name-os = 名前を OS のアカウント名に戻しました
status-collaboration-name-saved = 共同作業用の名前を保存しました
collaboration-name-error-empty = コメントが無効です：コメントの作成者は空にできません
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = コメントが無効です：コメントの作成者は { $max } 文字を超えられません
collaboration-name-error-control = コメントが無効です：コメントの作成者にサポートされていない制御文字が含まれています

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] 元に戻す
    [redo] やり直す
    [copy-adjustments] 調整をコピー
    [paste-adjustments] 調整をペースト
    [new-layer] 新しいレイヤー
    [group-layers] レイヤーをグループ化
    [ungroup-layers] レイヤーのグループを解除
    [duplicate-layer] レイヤーを複製
    [toggle-layer] レイヤーを表示または非表示
    [brush-size-down] ブラシサイズを小さく
    [brush-size-up] ブラシサイズを大きく
    [previous-photo] 前の写真
    [next-photo] 次の写真
    [show-before] 変更前を表示
    [toggle-compare] 変更前後を比較
    [toggle-filmstrip] フィルムストリップ
    [toggle-mask-overlay] マスクオーバーレイ
    [toggle-focus-points] フォーカスポイント
    [show-camera-jpeg] カメラの JPEG
    [toggle-focus-mode] 集中モード
    [toggle-second-window] 2 つ目のウィンドウ
    [tool-cursor] カーソルツール
    [tool-crop] クロップツール
    [tool-brush] ブラシツール
    [tool-dodge-burn] ドッジとバーン
    [tool-repair] 修復ツール
    [tool-grey] ニュートラルグレイを選択
    [show-grid] グリッド
    [show-loupe] ルーペ
    [compare-photos] 2 枚の写真を比較
    [select-all] すべての写真を選択
    [open-photo] 写真を開く
    [rating-0] 評価：星なし
    [rating-1] 評価：星 1 つ
    [rating-2] 評価：星 2 つ
    [rating-3] 評価：星 3 つ
    [rating-4] 評価：星 4 つ
    [rating-5] 評価：星 5 つ
    [flag-pick] フラグ：ピックアップ
    [flag-reject] フラグ：除外
    [flag-none] フラグ：なし
    [label-red] ラベル：赤
    [label-orange] ラベル：オレンジ
    [label-yellow] ラベル：黄
    [label-green] ラベル：緑
    [label-blue] ラベル：青
    [label-purple] ラベル：紫
    [label-magenta] ラベル：マゼンタ
    [capture] カメラで写真を撮影
    [delete] 削除（レイヤー、修復、または写真）
    [cancel] キャンセルまたは閉じる
    [import] 写真をインポート
    [export] 写真を書き出し
   *[settings] 設定
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] 一般
    [library] ライブラリ
    [rating-flags-labels] 評価、フラグ、ラベル
    [edit] 編集
    [tools] ツール
    [layers] レイヤー
   *[view] 表示
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] ライブラリで
    [develop] 現像で
   *[everywhere] { "" }
}
shortcut-search = 検索
shortcut-reset-all = すべてリセット
shortcut-export-hint = ショートカットをファイルに保存し、別のコンピューターで使用します
shortcut-same-key-hint = 同じキーでも、ライブラリと現像では異なる動作をします。
shortcut-nothing-found = 見つかりません
shortcut-press-key = キーを押してください…
shortcut-no-key = キーなし
shortcut-no-binding = なし
shortcut-choose-key-hint = クリックして別のキーを選択してください
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = { $names } にも使用されています
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } は既に { $names } に使用されています。
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = その場合、{ $names } にはキーが割り当てられません
# { $action } is the freshly rendered action label.
shortcut-conflict-take = 「{ $action }」に使用
shortcut-choose-another-key = 別のキーを選択
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = 「{ $name }」
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = 「{ $first }」と「{ $second }」
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = 「{ $first }」と{ $rest }
shortcut-file-filter = キーボードショートカット
# { $path } is the raw export destination.
status-shortcuts-exported = { $path } に書き出しました
error-shortcuts-export = ショートカットの書き出しに失敗しました：{ $technical-details }
status-shortcuts-imported = ショートカットをインポートしました
error-shortcuts-import = ショートカットのインポートに失敗しました：{ $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = 自動
settings-screen-colors-hint = 画面に表示できる色
settings-screen-colors-profile-button = プロファイル…
settings-screen-colors-profile-hint = キャリブレーション済みの画面のプロファイルを使用します（ICC ファイル）
settings-screen-colors-each-screen = 各画面で個別に選択できます。別の画面を設定するには、先に Lumenark のウィンドウをその画面に移動してください。
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS が各画面の色を変換するため、選択は不要です。色は Display P3 で取得され、sRGB より多くの色を含みます。
    [from-srgb-macos] macOS が各画面の色を変換するため、選択は不要です。
    [from-srgb] この画面では HDR または自動カラー管理がオンのため、Windows が色を変換します。両方がオフになると、独自の選択が再び使用されます。
    [own-choice] これは独自の選択で、システムの設定に関係なく適用されます。
    [probably-from-srgb] デスクトップが画面の色を変換し、sRGB を想定しています。そうでないことが確実な場合のみ、別のものを選択してください。
    [no-profile] システムでこの画面にカラープロファイルが設定されていないため、sRGB が使用されます。
    [unusable] システムに設定されているカラープロファイルを使用できないため、sRGB が使用されます。
   *[system-profile] システムでこの画面に設定されているカラープロファイルが使用されます。
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = 白より明るいハイライトを表示
screens-hdr-problem = { $kind ->
    [no-brighter] この画面は白より明るいものを表示できません。
    [off-windows] この画面は HDR 非対応か、Windows の設定の「システム」>「ディスプレイ」でオフになっています。
    [needs-wayland] Linux では Wayland 対応のデスクトップが必要です（GNOME 48 または KDE Plasma 6.3 以降など）。
    [desktop-unsupported] お使いのデスクトップはこれに対応していません。GNOME 48 または KDE Plasma 6.3 以降が必要です。
    [driver-too-old] この画面で HDR がオフか、グラフィックカードのドライバーが古すぎます。Mesa 25.1 以降または NVIDIA の新しいドライバーが必要です。
   *[off-system] システムの設定の「ディスプレイ」で HDR がオフか、画面が HDR 非対応です。
}
screens-hdr-peak-label = 画面で最も明るいハイライト
screens-hdr-peak-unknown = 不明
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = デスクトップからはこの値を取得できません。画面の技術データに記載されています（DisplayHDR 600 の場合は 600 など）。
screens-hdr-headroom-note = ハイライトは白の最大 { $headroom } 倍の明るさになります。ソフトプルーフ、サムネイル、通常の画面向けのファイルには、これより明るいハイライトはありません。

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = 画面のカラープロファイルを使用できません：{ $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = デスクトップが配置する場所
screens-second-screen-missing = { $screen }（未接続）
screens-second-screen-label = { $name }（{ $connector }）
screens-second-screen-size = { $screen }、{ $width } × { $height }
screens-second-screen-hint = 開くとウィンドウがこの画面いっぱいに表示されます
status-second-screen-disconnected = 2 つ目のウィンドウの画面が切断されました

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = 別の画面のウィンドウに写真を表示
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = 2 つ目のウィンドウ – Lumenark
error-second-window-update = 2 つ目のウィンドウの更新に失敗しました：{ $technical-details }
screens-second-window-full-screen-hint = フレームなし
screens-second-window-full-screen = 全画面表示
screens-second-window-leave-full-screen = 全画面表示を終了

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] なし
    [size] サイズ
    [strength] 強さ
   *[both] サイズと強さ
}
pen-pressure-use-hint = ペンを強く押したときに変わるものです。描画済みのストロークはそのままです。
pen-settings-brush-title = ブラシ
pen-settings-pressure-changes = 筆圧で変わるもの
pen-settings-feel = タッチ
pen-settings-feel-soft = 柔らかめ
pen-settings-feel-firm = 固め
pen-settings-feel-hint = 押し込む強さの目安です。ダブルクリックで中央に戻ります。
pen-settings-smallest-size = 最小サイズ
pen-settings-smallest-size-hint = ごく軽い筆圧でのブラシのサイズ
pen-settings-smallest-size-disabled = 筆圧ではサイズが変わりません
pen-settings-smallest-strength = 最小の強さ
pen-settings-smallest-strength-hint = ごく軽い筆圧でのブラシの強さ
pen-settings-smallest-strength-disabled = 筆圧では強さが変わりません
pen-settings-smooth-strokes = ストロークの補正
pen-settings-smooth-strokes-hint = 手ブレをなめらかにします。線はペンより遅れて追従します。
pen-settings-try-title = ペンを試す
pen-settings-second-window-title = 2 つ目のウィンドウ
pen-settings-touch-title = タッチ
pen-settings-fingers-move = 指で写真を移動・ズーム
pen-settings-fingers-move-hint = オフの場合、指で描画します。ペン使用中は手のひらは無視されます。
pen-settings-found-tablets-title = 検出されたタブレット
pen-settings-tablet-keys-title = タブレットのキーとダイヤル

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] タブレットが見つかりません。Windows ではペンはマウスのように動作します。筆圧にはタブレットドライバーの「Windows Ink」が必要です。
    [macos] タブレットが見つかりません。macOS では、Lumenark はまだペンを読み取れず、マウスのように動作します。
   *[other] タブレットが見つかりません。Wayland ではデスクトップがタブレットプロトコルに対応している必要があります。X11 ではペンはマウスのように動作します。デスクトップの設定にタブレットが表示されない場合、ドライバーがペンをマウスとして認識させている可能性があります。
}
pen-device-capabilities = { $capabilities ->
    [none] 報告された機能なし
    [pressure] 筆圧
    [tilt] 傾き
    [eraser] 消しゴム
    [pressure-tilt] 筆圧、傾き
    [pressure-eraser] 筆圧、消しゴム
    [tilt-eraser] 傾き、消しゴム
   *[pressure-tilt-eraser] 筆圧、傾き、消しゴム
}
pen-now-label = 現在のペン：
pen-now-away = 離れている
pen-now-tip = ペン先
pen-now-eraser = 消しゴム
pen-button-name = { $button ->
    [tip] ペン先
    [lower] 下のボタン
   *[upper] 上のボタン
}
pen-now-buttons-one = （{ $first }）
pen-now-buttons-two = （{ $first }、{ $second }）
pen-now-buttons-three = （{ $first }、{ $second }、{ $third }）

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = ここに描画してください。写真は変更されません。
pen-trial-clear = クリア
pen-trial-pressure = 筆圧 { $percent }%
pen-trial-no-pressure = 筆圧が検出されません
pen-no-pressure-help = { $platform ->
    [windows] マウスか、筆圧に対応しないペンでした。ペンの場合は、タブレットドライバーの設定で「Windows Ink」をオンにしてください。
    [macos] macOS では、Lumenark はまだペンの筆圧を読み取れません。
   *[other] マウスか、筆圧に対応しないペンでした。Lumenark は Wayland で筆圧を読み取ります（X11 ではまだ読み取れません）。デスクトップの設定にタブレットが表示されない場合、ドライバーがペンをマウスとして認識させている可能性があります。
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] そこでペンを使用したとき
    [always] 常に
   *[never] 使用しない
}
pen-tablet-move-photo-hint = 写真を移動
pen-tablet-brush-hint = レイヤーのマスクを描画
pen-tablet-erase-hint = マスクから消去
pen-tablet-slider-size = サイズ
pen-tablet-slider-strength = 強さ
pen-tablet-mask-hint = 選択したレイヤーのマスクを赤で表示

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = 同じ写真を表示します。画面付きタブレットやその他の画面で使用します。デスクトップはメイン画面をミラーリングではなく拡張する必要があります。
pen-second-window-screen = 画面
pen-second-window-tools = ツール
pen-second-window-tools-hint = 2 つ目のウィンドウでのブラシ、消しゴム、修復
pen-second-window-side-label = ツールの位置
pen-second-window-side-left = 左
pen-second-window-side-right = 右
pen-second-window-open-with-app = 画面が接続されている場合、アプリと一緒に開く
pen-second-window-open-with-app-disabled = 先に画面を選択してください
pen-second-window-show-pen = メインウィンドウにもペンを表示
pen-second-window-main-follows = メインウィンドウに写真の同じ部分を表示
pen-second-window-main-follows-hint = 2 つ目のウィンドウでのズームと移動がメインウィンドウにも反映されます
pen-second-window-close = 2 つ目のウィンドウを閉じる
pen-second-window-open = 2 つ目のウィンドウを開く

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] なし
    [brush-size] ブラシサイズ
    [brush-strength] ブラシの強さ
    [zoom] ズーム
    [photos] 次の写真と前の写真
   *[history] やり直すと元に戻す
}
pen-no-keys-help = { $platform ->
    [linux] デスクトップからキーまたはダイヤルが報告されません。Wayland では、認識しているタブレットで、設定に他の用途が割り当てられていない場合にそうなります。ドライバーがキーボードショートカットを送信する場合は、ドライバー側でそれを選択し、ここで確認または変更してください：
   *[other] このシステムでは、タブレットのドライバーがキーとダイヤルにキーボードショートカットを送信します。ドライバー側でそれを選択し、ここで確認または変更してください：
}
pen-tablet-keys-shortcuts-button = ショートカット…
pen-tablet-keys-hint = キーを押すかダイヤルを回すと、ここに検出されます。その間、他の動作はしません。
pen-tablet-fallback-name = タブレット
pen-dial-kind-name = { $kind ->
    [dial] ダイヤル
    [ring] リング
   *[strip] ストリップ
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] ダイヤル { $number }
    [ring] リング { $number }
   *[strip] ストリップ { $number }
}
pen-key-name = キー { $number }
pen-key-action-nothing = なし

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] ノイズ除去
    [sharpen] シャープネス
    [super-resolution] 超解像
    [subject-masking] 被写体マスク
    [sky-masking] 空マスク
    [background-masking] 背景マスク
    [auto-tagging] 自動タグ付け
    [culling-assist] 選別アシスト
    [content-aware-remove] コンテンツに応じた削除
    [natural-language-edit] 自然言語編集
   *[other] { $capability }
}
ai-feature-suggest-keywords = キーワードを提案
ai-provider-choice = { $provider ->
    [ollama-local] Ollama を使用
    [mistral-cloud] Mistral AI を使用 ☁
    [claude-cloud] Anthropic Claude を使用 ☁
    [openai-compatible] 別のサーバーを使用（OpenAI 互換）☁
   *[other] { $provider }
}
ai-provider-off = オフ
ai-settings-empty-hint = 提案されたキーワードは、ライブラリの「キーワードを提案」で追加されます。
ai-introduction-ollama = Ollama は、コンピューター上で AI モデルを実行する無料のアプリです。ollama.com からインストールし、llava などの写真を認識できるモデルをインストールしてください。
ai-introduction-mistral = フランスの企業 Mistral AI のアカウントと、console.mistral.ai の API キーが必要です。Mistral AI は写真ごとに課金する場合があります。
ai-introduction-anthropic = 米国の企業 Anthropic のアカウントと、platform.claude.com の API キーが必要です。Anthropic は写真ごとに課金します。モデル claude-haiku-5-5 はデフォルトより大幅に安価です。
ai-introduction-openai-compatible = OpenAI やその他の多くのプロバイダー、また LM Studio のような自分のコンピューターで動作するプログラムです。ほとんどのプロバイダーは API キーが必要で、写真ごとに課金します。
ai-settings-address = アドレス
ai-settings-model = モデル
ai-settings-endpoint-hint = 例：https://api.openai.com/v1
ai-settings-model-hint = 写真を認識できるモデル
ai-permission-local = 写真はこのコンピューターに残ります。
ai-permission-remote = ☁ 写真は { $server } に送信されます
ai-permission-explanation = キーワードをリクエストしたとき、または以下で許可したアシスタントが使用するときのみ送信されます。位置情報やその他のメタデータを含まない縮小コピーです。保持期間はプロバイダーが決めます。
ai-permission-allow = そこへの写真の送信を許可
ai-permission-assistants = アシスタントもそこに写真を送信する場合があります
ai-permission-assistants-hint = 「アシスタント」で接続したアシスタントが対象です。写真はアシスタントが選択し、プロバイダーは写真ごとに課金する場合があります
ai-api-key-label = API キー
ai-api-key-temporary = ✔ Lumenark を閉じるまで保持されます
ai-api-key-keychain = ✔ このコンピューターのキーチェーンに保存されています
ai-api-key-remove = キーを削除
ai-api-key-save = キーを保存
ai-check-connection = 接続を確認
ai-check-no-photo-hint = 写真は送信しません
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] モデル { $model } を使用する準備ができました
    [reachable-unknown] { $provider } に接続できますが、{ $model } があるかどうかは不明です
    [model-missing] { $provider } にはモデル { $model } がありません
    [model-cannot-see] モデル { $model } は写真を認識できません
    [ollama-status] Ollama がステータス { $status } を返しました
    [ollama-missing] Ollama にはモデル { $model } がありません。次のコマンドでインストールしてください：ollama pull { $model }{"\u000A"}インストール済みのモデル：{ $installed-kind ->
        [none] なし
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = 先に設定でキーワードの提案方法を選択してください
ai-allow-photos-first = 先に設定でプロバイダーへの写真の送信を許可してください
ai-no-catalog-open = 開いているカタログがありません
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = キーワードを提案できません：{ $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API キーをキーチェーンから削除できませんでした：{ $kind ->
    [missing] API キーはこのコンピューターにありません。設定で再入力してください
    [locked] このコンピューターのキーチェーンはロックされているか使用できません
    [not-working] このコンピューターのキーチェーンは動作しません
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = 先にアドレスを入力してください
ai-config-invalid-address = これはアドレスではありません
ai-config-invalid-endpoint = { $endpoint } はアドレスではありません
ai-config-enter-model = 写真を認識できるモデルの名前を入力してください
ai-config-invalid-model = これはモデルの名前ではありません
ai-config-enter-api-key = 先に API キーを入力してください
ai-config-insecure-api-key-address = アドレスは https:// で始める必要があります。そうしないと、他の人に API キーを読まれる可能性があります
ai-config-invalid-api-key-characters = API キーに無効な文字が含まれています
ai-config-provider-not-set-up = プロバイダー { $provider } は設定されていません
ai-keychain-missing = API キーはこのコンピューターにありません。設定で再入力してください
ai-keychain-locked = このコンピューターのキーチェーンはロックされているか使用できません
ai-keychain-not-working = このコンピューターのキーチェーンは動作しません
ai-keychain-raw = { $technical-details }
ai-error-no-photo = 写真がありません
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } から時間内に応答がありません
    [unreachable] { $server } に接続できません。アドレスとインターネット接続を確認してください
    [too-much-data] { $server } から送信されたデータが多すぎます
    [no-usable-answer] { $provider } から使用可能な応答がありません
    [declined] { $provider } はこの写真を拒否しました
    [key-required] { $provider } には API キーが必要です。設定で入力してください
    [key-rejected] { $provider } は API キーを受け付けません。設定で確認してください
    [no-credit] { $provider } のアカウントにクレジットがありません{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } はこの API キーでのこの操作を許可していません{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } にモデル { $model } がないか、アドレスが間違っています{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } へのリクエストが多すぎるか、クレジットを使い切りました{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } のアドレスが変わりました。設定で新しいアドレスを入力してください
    [server-problem] { $provider } で現在問題が発生しています（{ $status }）{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } は写真を拒否しました（{ $status }）{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint } の Ollama に接続できません。ollama.com からインストールして起動してください
    [ollama-health-invalid-response] Ollama からの応答が無効です：{ $technical-details }
    [ollama-generate-unreachable] { $endpoint } の Ollama に接続できませんでした：{ $technical-details }。`ollama serve` は実行中ですか？
    [ollama-model-missing] Ollama エラー { $status }：{ $technical-details }
    [ollama-provider-status] Ollama エラー { $status }：{ $technical-details }
    [ollama-invalid-json] Ollama からの JSON が無効です：{ $technical-details }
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
ai-error-unsupported-capability = プロバイダー「{ $provider }」は次の機能をサポートしていません：{ $capability ->
    [denoise] ノイズ除去
    [sharpen] シャープネス
    [super-resolution] 超解像
    [subject-masking] 被写体マスク
    [sky-masking] 空マスク
    [background-masking] 背景マスク
    [auto-tagging] 自動タグ付け
    [culling-assist] 選別アシスト
    [content-aware-remove] コンテンツに応じた削除
    [natural-language-edit] 自然言語編集
   *[other] { $capability }
}
ai-error-no-keywords = 応答にキーワードがありません
ai-error-cancelled = 操作はキャンセルされました
ai-error-no-provider = 次の機能に割り当てられたプロバイダーがありません：{ $capability ->
    [denoise] ノイズ除去
    [sharpen] シャープネス
    [super-resolution] 超解像
    [subject-masking] 被写体マスク
    [sky-masking] 空マスク
    [background-masking] 背景マスク
    [auto-tagging] 自動タグ付け
    [culling-assist] 選別アシスト
    [content-aware-remove] コンテンツに応じた削除
    [natural-language-edit] 自然言語編集
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = 他の写真の処理を待つか、キーワードの検索を停止してください
ai-keyword-start = { $provider } で { $count } 枚の写真のキーワードを検索しています…
ai-tag-summary = { $tagged-kind ->
    [zero] キーワードは追加されませんでした
   *[nonzero] { $tagged } 枚の写真にキーワードを追加しました
}{ $stopped-kind ->
    [stopped] 、{ $total } 枚すべてが完了する前に停止しました
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] 。{ $failed } 枚の写真で失敗しました：{ $problem }
}
ai-keyword-progress-hint = { $provider } でキーワードを検索しています
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = 写真は { $server } に送信されます

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = アシスタントによる変更
assistant-log-description = このライブラリでアシスタントが行った操作を、新しい順に表示します。写真の編集は現像で元に戻せます。
assistant-log-read-error = 変更の読み込みに失敗しました：{ $technical-details }
assistant-log-empty = アシスタントによる変更はまだありません
assistant-log-only-last = 最新の { $count } 件のみ表示しています。
assistant-log-title = { $tool ->
    [rating] 評価
    [color-label] カラーラベル
    [flag] フラグ
    [keywords] キーワード
    [new-folder] 新しいフォルダー
    [custom-fields] カスタムフィールド
    [preset] プリセット
    [new-layer] 新しいレイヤー
    [layer] レイヤー
    [import-started] インポート開始
    [import-stopped] インポート停止
    [import-ended] インポート終了
    [asked-for-keywords] キーワードをリクエスト
    [ai-keywords] AI キーワード
    [ai-denoise] AI ノイズ除去
    [server-settings] サーバーの設定
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] 評価：{ $value }
    [color-label] カラーラベル：{ $value }
    [flag] フラグ：{ $value }
    [keywords] キーワード：{ $value }
    [new-folder] 新しいフォルダー：{ $value }
    [preset] プリセット：{ $value }
    [new-layer] 新しいレイヤー：{ $value }
    [layer] レイヤー：{ $value }
    [import-started] インポート開始：{ $value }
    [import-ended] インポート終了：{ $value }
    [asked-for-keywords] キーワードをリクエスト：{ $value }
    [ai-keywords] AI キーワード：{ $value }
    [ai-denoise] AI ノイズ除去：{ $value }
   *[other] { $tool }：{ $value }
}
assistant-log-outcome = { $outcome ->
    [started] まだ完了していません
    [partial] 一部のみ成功しました
    [error] 失敗しました
    [rejected] 拒否されました。何も変更されていません
    [unknown] 中断されました。変更された可能性があります
   *[other] { $outcome }
}
assistant-log-photos-more = { $count } 枚以上の写真
assistant-log-show = 表示
assistant-log-show-hint = ライブラリでこれらの写真を選択
assistant-log-disabled-import = 先にインポートまたは比較を完了してください
assistant-log-disabled-missing = これらの写真はライブラリになくなりました
assistant-log-no-photos = 写真がありません
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = あなたまたは知り合いが運用するサーバーで、ギャラリーや共有プロジェクトに使用します。なくても Lumenark はすべての機能を使用できます。
hub-settings-toggle = Lumenark Hub を使用
hub-status-waiting = Hub を待っています…
hub-field-server = サーバー
hub-field-port = ポート
hub-address-https-hint = Lumenark は HTTPS で接続します。ポートが不明な場合は空のままにしてください。
hub-button-connect = 接続
hub-setup-found = ✔ Hub { $version } が見つかりました。このコンピューターをどのように接続しますか？
hub-setup-kind-first = Hub は新しい
hub-setup-kind-add = 別のコンピューターがある
hub-setup-kind-join = 招待された
hub-setup-kind-recover = コンピューターを失った
hub-setup-desc-first = このコンピューターが Hub の最初のコンピューターになります。安全な場所に保管する必要のある復元コードが発行されます。
hub-setup-desc-add = 既に接続されているコンピューターでこのページを開き、「コンピューターを追加」を選択して、ここにコードを入力してください。このコンピューターにすべての権限が付与されます。
hub-setup-desc-join = 相手のプロジェクト用に教えてもらったコードを入力してください。コードは 1 回限り、15 分間有効です。
hub-setup-desc-recover = 復元コードを入力してください。他のすべてのコンピューターのアクセス権が失われます。コードは 1 回のみ有効で、新しいコードが発行されます。
hub-field-recovery-code = 復元コード
hub-field-code = コード
hub-field-computer-name = このコンピューターの名前
hub-field-your-name = あなたの名前
hub-field-your-name-hint = 他の人に表示されます
hub-button-set-up = Hub をセットアップ
hub-button-connect-computer = このコンピューターを接続
hub-button-join-project = プロジェクトに参加
hub-button-recover = アクセスを復元
hub-connected-server = サーバー：{ $server }
hub-button-change-server = 変更…
hub-status-connected = ✔ 接続済み、バージョン { $version }
hub-guest-description = この Hub は他の人のものです。相手のプロジェクトには参加できますが、自分のプロジェクトの共有やギャラリーの公開はできません。
hub-computers-guest = あなたのコンピューター（アクセス権あり）：
hub-computers-owner = アクセス権のあるコンピューター：
hub-computer-since = { $date } から
hub-computer-this = このコンピューター
hub-warning-lost-code = Hub からの応答が失われたため、有効な復元コードがありません。アクセス権を失わないよう、新しいコードを作成してください。
hub-button-add-computer = コンピューターを追加
hub-button-add-computer-hint = 他の人の場合は、プロジェクトを共有してそこで招待してください
hub-button-new-recovery-code = 新しい復元コード…
hub-button-new-recovery-code-hint = 復元コードが見つからない場合や、他の人に見られた場合
hub-button-disconnect = このコンピューターを切断
hub-button-disconnect-local = Hub に通知せずに切断
hub-button-disconnect-local-hint = このコンピューターからキーを削除します。別のコンピューターで削除するまで、Hub の一覧には残ります
hub-pairing-code-label = 別のコンピューターでこのコードを入力してください：
hub-pairing-code-expiry = 1 回限り、あと { $minutes } 分間有効です。
hub-pairing-code-warning = 自分のコンピューターのみに使用してください。このコードを持っている人はすべての権限を取得します。
hub-question-remove-title = 「{ $name }」を削除しますか？
hub-question-remove-text = すぐに Hub へのアクセス権を失います。写真と編集内容はそのコンピューターに残ります。
hub-question-disconnect-title = このコンピューターを切断しますか？
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = このコンピューターは Hub へのアクセス権を失います。写真と編集内容はここに残ります。{ $only-kind ->
    [only] { " " }アクセス権のあるコンピューターがこれのみのため、復元コードでしか元に戻せません。
   *[other] { "" }
}
hub-question-change-server-title = サーバーを変更しますか？
hub-question-change-server-text = 別のサーバーには独自のセットアップが必要で、共有プロジェクトの同期が停止します。このコンピューターは現在のサーバーへのアクセス権を保持します。それが不要な場合は、先に切断してください。
hub-question-new-recovery-code-title = 新しい復元コードを作成しますか？
hub-question-new-recovery-code-text = 現在のコードはすぐに無効になります。すべてのコンピューターはアクセス権を保持します。
hub-button-disconnect-confirm = 切断
hub-button-create-confirm = 作成
hub-recovery-code-title = 復元コードを保存してください
hub-recovery-code-description = すべてのコンピューターを失った場合、このコードが Hub に戻る唯一の手段です。以前のコードは使用できなくなります。このコードは二度と表示されず、Lumenark にも保存されません。
hub-recovery-code-saved-toggle = コードを安全な場所に保存しました
hub-button-done = 完了
hub-status-disconnected = このコンピューターは Hub から切断されています
hub-status-disconnected-removal = 切断されました。別のコンピューターでも一覧からこのコンピューターを削除してください
hub-status-connected-success = このコンピューターは Hub に接続されています
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }。とにかく成功した可能性があるため、再試行してください
hub-problem-name-not-saved = Hub に名前が届きませんでした。もう一度保存してください。{ $problem }
hub-problem-key-refused-access-lost = Hub はこのコンピューターのキーを受け付けなくなりました。再接続してください。写真と編集内容はまだここにあります

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] サーバーのアドレスを入力してください
    [invalid] 「{ $server }」はサーバーのアドレスではありません
    [has-credentials] アドレスにユーザー名またはパスワードを含めないでください
    [has-extra] サーバーのみを入力してください（例：{ $host }）。それ以降は入力しないでください
    [needs-https] Lumenark は HTTPS のみで接続します。そうしないとネットワーク上の他の人にキーを読まれる可能性があるためです。Hub には証明書が必要です
    [invalid-port] ポートは 1 ～ 65535 の範囲で指定してください
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } が接続を終了しました
    [certificate] このコンピューターは { $server } の証明書を信頼していません。オペレーティングシステムに証明書をインストールするか、アドレスを確認してください
    [timeout] { $server } から時間内に応答がありません
    [unreachable] { $server } に接続できません。アドレスと接続を確認してください
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server } に Lumenark Hub がありません。アドレスとポートを確認してください
hub-error-hub-is-newer = この Hub はこのバージョンの Lumenark には新しすぎます。Lumenark を更新してください（Hub { $version }）
hub-error-hub-is-older = この Hub はこのバージョンの Lumenark には古すぎます。Hub を更新してください（Hub { $version }）
hub-error-key-refused = Hub はこのコンピューターのキーを受け付けなくなりました。再接続してください
hub-error-already-set-up = この Hub は既にセットアップされています。接続済みのコンピューターから取得したコードでこのコンピューターを追加してください
hub-error-invalid-code = コードが間違っているか、使用済みか、期限切れです。新しいコードを依頼してください
hub-error-not-allowed = この操作を行う権限がありません。Hub の所有者に問い合わせてください
hub-error-needs-https = Hub は HTTPS 以外の接続を受け付けません
hub-error-busy = Hub へのリクエストが多すぎます。{ $seconds } 秒後に再試行してください
hub-error-not-found = Hub にこれはもうありません
hub-error-access-ended = このプロジェクトへのアクセス権がなくなりました
hub-error-not-ready = ファイルはまだ Hub にありません
hub-error-too-large = Hub はこのサイズのファイルを受け付けません
hub-error-refused = Hub でこれを実行できませんでした：{ $technical-details }
hub-error-hub = Hub で問題が発生しました：{ $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = プラグインはレイヤーとして使用するエフェクトを追加します。ファイルの読み取りやネットワークの使用はできません。
plugin-install = インストール…
plugin-install-hint = .wasm ファイルを選択してください
plugin-none-installed = インストールされているプラグインはありません。
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }：{ $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = プラグイン「{ $name }」をインストールしました
plugin-status-updated = プラグイン「{ $name }」を更新しました
plugin-effect-menu = エフェクト
plugin-effect-menu-empty = エフェクトはプラグインから提供されます
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = このエフェクトは動作しません：{ $technical-details }。写真はエフェクトなしで表示されます。写真を書き出すには、このレイヤーを非表示にしてください。
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name }（{ $id }）
plugin-error-change-effect = エフェクトの変更に失敗しました：{ $technical-details }
plugin-enabled-hint = プラグインを使用できるかどうか
plugin-remove-confirmation = このエフェクトを使用した写真は、エフェクトなしで表示されるようになります。レイヤーを非表示にした場合のみ書き出せます。
plugin-remove-confirm = プラグインを削除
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
plugin-file-filter = プラグイン
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = プラグインを使用できません：Lumenark 用のプラグインではありません
plugin-error-manifest = プラグインを使用できません：プラグインの説明が正しくありません：{ $technical-details }
plugin-error-too-new = プラグインを使用できません：より新しいバージョンの Lumenark が必要です
plugin-error-access = プラグインを使用できません：Lumenark が許可していないものへのアクセスを要求しています：{ $technical-details }
plugin-error-incomplete = プラグインを使用できません：プラグインが不完全です：{ $technical-details }
plugin-error-damaged = プラグインを使用できません：プラグインが破損しています：{ $technical-details }
plugin-error-too-slow = プラグインを使用できません：プラグインの処理に時間がかかりすぎました
plugin-error-stopped = プラグインを使用できません：プラグインがエラーで停止しました：{ $technical-details }
