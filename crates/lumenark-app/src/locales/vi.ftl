# lumenark: tag = vi
# lumenark: autonym = Tiếng Việt
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (bản phát triển)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark đã phải đóng: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Sẵn sàng
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Đang dùng bộ kết xuất CPU chậm hơn ({ $technical-details })
status-without-effect = Không thể dùng hiệu ứng “{ $name }”: { $technical-details }
error-folder-open = Không thể mở thư mục: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Phiên bản { $version }
settings-label = Cài đặt
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Cài đặt…
menu-plugins = Plugin…
menu-galleries = Album…
menu-shared-projects = Dự án chia sẻ…
menu-import-history = Lịch sử nhập…
menu-assistant-changes = Thay đổi bởi trợ lý…
menu-catalog-backup = Sao lưu danh mục…
menu-about = Giới thiệu…
menu-exit = Thoát
menu-tooltip = Menu
module-library = Thư viện
module-develop = Phát triển
module-export = Xuất
module-print = In
module-export-hint-library = Chọn ảnh để xuất trước
module-export-hint-photo = Mở một ảnh trước
about-title = Giới thiệu Lumenark
about-credits = Ghi công
about-license = Giấy phép:
about-home-page = Trang chủ
device-lost-saved = Card đồ họa đã ngừng phản hồi và Lumenark phải đóng. Các chỉnh sửa của bạn đã được lưu. Vui lòng khởi động lại Lumenark.
device-lost-unsaved = Card đồ họa đã ngừng phản hồi và Lumenark phải đóng. Các chỉnh sửa gần nhất của bạn đã không thể được lưu. Vui lòng khởi động lại Lumenark.
exit-save-error = Không thể lưu các chỉnh sửa gần nhất: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
status-video-opened = Video đã được mở trong trình phát mặc định
error-video-play = Không thể phát video: { $technical-details }
error-thumbnail-create = Không thể tạo ảnh thu nhỏ: { $technical-details }
error-catalog-read = Không thể đọc danh mục: { $technical-details }
status-other-edits = { $author } cũng đã chỉnh sửa ảnh này. Các chỉnh sửa đó nằm trong lịch sử
status-other-edits-assistant = Một trợ lý cũng đã chỉnh sửa ảnh này. Các chỉnh sửa đó nằm trong lịch sử
status-edits-saved-again = Các chỉnh sửa đã được lưu lại
error-edits-save-retry = Không thể lưu chỉnh sửa, đang thử lại: { $technical-details }
status-shared-photo-read-only = Bạn không được chỉnh sửa ảnh này của dự án chia sẻ. Hãy tạo một bản sao ảo để chỉnh sửa
error-edits-read = Không thể đọc các chỉnh sửa: { $technical-details }
error-soft-proof = Xem thử in đang tắt: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Đang kiểm tra thư viện…
recovery-repairing = Đang sửa thư viện. Việc này có thể mất vài phút…
recovery-replacing = Đang mở thư viện…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Details: Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Details: Bản sao khác với tệp gốc
    [catalog-unsupported-version] Details: Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Details: Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Details: Danh mục đang được sử dụng
    [catalog-damaged] Details: Danh mục bị hỏng: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Thư viện của bạn bị hỏng
recovery-damaged-text = Một phần tệp chứa thư viện và các chỉnh sửa của bạn không thể đọc được. Ảnh của bạn không bị ảnh hưởng. Lumenark có thể thử sửa và giữ lại tệp bị hỏng.
recovery-damaged-open = Bạn có thể tiếp tục mà không sửa, nhưng ảnh có thể bị thiếu, hư hỏng có thể nặng hơn và những gì bạn thay đổi bây giờ có thể bị mất.
recovery-wait = Để sửa, hãy đợi đến khi các tác vụ nhập, xuất và các tác vụ khác kết thúc.
recovery-repair = Thử sửa
recovery-show-backups = Hiện bản sao lưu…
recovery-not-now = Để sau
recovery-close = Đóng Lumenark
recovery-try-again = Thử lại
recovery-incomplete-title = Thư viện chỉ có thể được sửa một phần
recovery-saved-photos = { $count ->
    [one] { $count } ảnh có thể được cứu.
   *[other] { $count } ảnh có thể được cứu.
}
recovery-lost-photos = { $count ->
    [one] Ít nhất { $count } ảnh bị mất khỏi thư viện. Tệp không bị ảnh hưởng và bạn có thể nhập lại.
   *[other] Ít nhất { $count } ảnh bị mất khỏi thư viện. Tệp không bị ảnh hưởng và bạn có thể nhập lại.
}
recovery-lost-edits = { $count ->
    [one] { $count } ảnh quay về các chỉnh sửa trước đó, hoặc không có chỉnh sửa nào.
   *[other] { $count } ảnh quay về các chỉnh sửa trước đó, hoặc không có chỉnh sửa nào.
}
recovery-lost-others = { $count ->
    [one] Ít nhất { $count } mục khác bị mất, chẳng hạn một bước trong lịch sử, một thư mục hoặc một từ khóa.
   *[other] Ít nhất { $count } mục khác bị mất, chẳng hạn một bước trong lịch sử, một thư mục hoặc một từ khóa.
}
recovery-left-projects = Các dự án chia sẻ đã bị ngắt kết nối để không có gì bị xóa cho những người khác. Bạn có thể tham gia lại.
recovery-lost-files = Tệp của các ảnh bị mất
recovery-copy-files = Sao chép danh sách
recovery-backup = Bản sao lưu tốt gần nhất từ { $time }, gồm { $count ->
    [one] { $count } ảnh.
   *[other] { $count } ảnh.
}
recovery-no-backup = Không có bản sao lưu tốt nào trong thư mục sao lưu.
recovery-kept = Tệp bị hỏng được giữ lại, dù bạn chọn gì.
recovery-use-repaired = Dùng thư viện đã sửa
recovery-restore = Khôi phục bản sao lưu này
recovery-failed-title = Không thể sửa thư viện
recovery-empty = Bắt đầu với thư viện trống…
recovery-empty-title = Bắt đầu với thư viện trống?
recovery-empty-text = Ảnh vẫn ở nguyên vị trí và bạn có thể nhập lại. Thư viện mới không có các chỉnh sửa, xếp hạng, thư mục và từ khóa của bạn. Tệp bị hỏng được giữ lại.
recovery-empty-accept = Bắt đầu trống
recovery-status-repaired = Thư viện đã được sửa và không phát hiện mất mát. Thư viện có { $count ->
    [one] { $count } ảnh.
   *[other] { $count } ảnh.
} Tệp bị hỏng được giữ lại dưới tên { $path }
recovery-status-replaced = Thư viện đã sẵn sàng. Tệp bị hỏng được giữ lại dưới tên { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Cài đặt
settings-page-general = Chung
settings-page-appearance = Diện mạo
settings-page-import = Nhập
settings-page-metadata = Siêu dữ liệu
settings-page-collaboration = Cộng tác
settings-page-color = Màn hình và in
settings-page-pen = Bút và máy tính bảng
settings-page-export = Xuất
settings-page-codecs = Codec

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Tích hợp sẵn
    [installed] Đã cài đặt
    [fallback] Dự phòng tương thích
    [not-offered] Không cung cấp
   *[missing] Thiếu
}
codec-operation = { $operation ->
    [opening] Đang mở
   *[exporting] Đang xuất
}
codec-provider-built-in = Tích hợp sẵn
codec-provider-original-file-copy = Bản sao tệp gốc
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Kèm theo { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Ảnh HEIC cần libheif với bộ giải mã HEVC. Trên Fedora, cài libheif-freeworld từ RPM Fusion; trên Ubuntu và Debian, cài libheif1 và libheif-plugin-libde265. Sau đó khởi động lại ứng dụng
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Luôn có sẵn
    [installed] Đã cài đặt
    [jxl-installed] Đã cài đặt. Hoạt ảnh, CMYK và màu spot không được hỗ trợ
    [avif-installed] Đã cài đặt. Xuất HDR 10-bit dùng bộ mã hóa kèm theo
    [avif-fallback] Dự phòng tương thích: không tìm thấy bộ mã hóa AV1 của hệ thống. Xuất HDR 10-bit luôn dùng bộ mã hóa kèm theo
    [dng-copy] Xuất DNG sao chép tệp gốc
    [not-offered] Thao tác này không được cung cấp
    [jxl-export-not-offered] Không cung cấp xuất JPEG XL
    [heic-export-not-offered] Không cung cấp xuất HEIC
    [raw-export-not-offered] Không cung cấp xuất RAW; hãy xuất sang JPEG, PNG, TIFF, WebP hoặc AVIF
    [video-opening-not-offered] Video được giữ cạnh ảnh; các chương trình khác phát chúng
   *[video-export-not-offered] Không cung cấp xuất video
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Ảnh JPEG, PNG, TIFF và RAW được tích hợp sẵn. HEIC, AVIF, WebP và JPEG XL dùng các thư viện codec đã cài trên máy này, nên những gì mở được phụ thuộc vào những gì đã cài. Apple ProRAW có bộ giải mã JPEG XL riêng bên trong Lumenark và không cần libjxl. Sau khi cài một codec, nhấn Quét lại.
codec-settings-rescan = Quét lại
codec-settings-rescan-hint = Tải lại các thư viện codec, ví dụ sau khi cài một codec
codec-settings-rescan-status = Đã quét lại các thư viện codec
codec-settings-format-header = Định dạng
codec-settings-operation-header = Thao tác
codec-settings-status-header = Trạng thái
codec-settings-provider-header = Nhà cung cấp và hướng dẫn
settings-page-backup = Sao lưu
settings-page-ai = AI
settings-page-plugins = Plugin
settings-page-shortcuts = Phím tắt
settings-metadata-creator = Tác giả và bản quyền
settings-metadata-custom-fields = Trường tùy chỉnh
settings-metadata-custom-templates = Mẫu cho các trường tùy chỉnh
settings-metadata-sidecars = Sidecar XMP
settings-color-screen = Màu của màn hình
settings-color-hdr = Dải động cao
settings-color-soft-proof = Xem thử in
settings-export-defaults-hint = Đây là các lựa chọn giống như trong Xuất. Chúng được dùng cho mọi ảnh được xuất mà không có thiết lập sẵn.
language-title = Ngôn ngữ
language-system-default = Mặc định hệ thống
catalog-label-source = { $autonym } · Nguồn
catalog-label-ai-draft = { $autonym } · Bản nháp AI
catalog-label-ai-assisted-reviewed = { $autonym } · Hỗ trợ AI · đã duyệt
catalog-label-unreviewed = { $autonym } · Chưa duyệt
catalog-label-reviewed = { $autonym } · Đã duyệt
language-catalog-not-loaded = Không thể tải danh mục “{ $requested }”.
language-explicit-fallback = “{ $requested }” không có sẵn; đang dùng { $active-name } ({ $active-tag }).
language-explicit-matched = “{ $requested }” được khớp bởi { $active-name } ({ $active-tag }).
language-system-fallback = Không có ngôn ngữ hệ thống nào khớp với danh mục đã cài; đang dùng { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Mở thư mục ngôn ngữ
language-open-folder-hint = Đặt các tệp ngôn ngữ (.ftl) vào thư mục này để thêm hoặc sửa một ngôn ngữ, rồi chọn lại ngôn ngữ
language-progress = Đã dịch { $translated } trên { $total } văn bản. Các văn bản còn lại dùng tiếng Anh.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = Không thể dùng “{ $file }”: { $technical-details }
language-file-says-english = “{ $file }” vẫn ghi rằng nó là tiếng Anh. Hãy đổi các dòng ở đầu tệp bắt đầu bằng “# lumenark:”
language-file-right-to-left = Không thể dùng “{ $file }”: Lumenark chưa thể hiển thị văn bản từ phải sang trái
language-file-outdated = { $count ->
    [one] “{ $file }” có 1 văn bản không phù hợp với phiên bản Lumenark này. Tiếng Anh được dùng cho văn bản đó.
   *[other] “{ $file }” có { $count } văn bản không phù hợp với phiên bản Lumenark này. Tiếng Anh được dùng cho văn bản đó.
}
language-system-effective = Ngôn ngữ hiệu lực: { $active-name } ({ $active-tag }).
settings-profiles-title = Hồ sơ cài đặt
settings-profiles-description = Các bộ cài đặt khác nhau, ví dụ cho ở nhà và cho studio.
settings-start-with = Bắt đầu với
settings-show-filmstrip = Hiện dải phim bên dưới ảnh
settings-read-ahead = Đọc trước ảnh tiếp theo và ảnh trước
settings-read-ahead-hint = Chúng mở nhanh hơn nhưng cần đến 1 GB bộ nhớ
settings-histogram = Histogram
histogram-brightness = Ánh sáng
settings-show-photo-map = Hiện bản đồ cho ảnh có vị trí
settings-map-privacy = Bản đồ đến từ OpenStreetMap, dịch vụ có thể biết bạn đang xem khu vực nào. Nếu không có bản đồ, Lumenark không liên hệ với dịch vụ này và vẫn hiển thị tọa độ cùng địa điểm.
settings-restore-panel-layout = Khôi phục bố cục bảng
settings-restore-panel-layout-hint = Đưa các bảng bên cạnh ảnh về vị trí ban đầu
status-panels-restored = Các bảng đã về vị trí ban đầu
settings-interface-title = Giao diện
settings-reset-interface = Đặt lại giao diện…
settings-reset-interface-hint = Quay về giao diện Lumenark khi bạn khởi động lần đầu
settings-reset-confirmation = Thao tác này đặt lại chủ đề, cỡ chữ, các bảng và kích thước của chúng, dải phim, histogram, cỡ ảnh thu nhỏ, những gì Lumenark mở đầu và ngôn ngữ về Mặc định hệ thống. Các thay đổi chủ đề chưa lưu sẽ bị mất.
settings-reset-preserved = Ảnh, các chỉnh sửa, chủ đề đã lưu, hồ sơ cài đặt, phím tắt và mọi cài đặt khác được giữ nguyên.
settings-reset-confirm = Đặt lại
dialog-cancel = Hủy
status-interface-reset = Giao diện trở về như ban đầu
settings-import-description = Những gì được đề xuất khi bạn nhập ảnh. Bạn có thể đổi mỗi lần.
settings-import-photos = Nhập ảnh
settings-new-raw = Ảnh RAW mới
settings-sharpen-new-raw = Bắt đầu với làm nét và giảm nhiễu
settings-sharpen-new-raw-hint = Máy ảnh cũng làm vậy với ảnh JPEG của chúng. Mức giảm nhiễu phụ thuộc vào giá trị ISO. Ảnh đã có trong thư viện không thay đổi.
settings-correct-lens-new-raw = Bắt đầu với ống kính đã hiệu chỉnh
settings-correct-lens-new-raw-hint = Dùng cơ sở dữ liệu ống kính hoặc những gì máy ảnh đã lưu trong ảnh. Ảnh đã có trong thư viện không thay đổi.
settings-watched-folder = Thư mục được theo dõi
settings-files = Tệp
settings-tethered-sessions = Phiên chụp kết nối

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Lưu thành hồ sơ…
profile-none = Không có
profile-selected-changed = { $name } (đã đổi)
profile-no-profiles = Chưa có hồ sơ nào
profile-save-as = Lưu thành…
profile-save-as-hint = Lưu mọi cài đặt và bố cục các bảng dưới một tên
profile-import = Nhập…
profile-import-hint = Thêm một hồ sơ từ tệp và sử dụng nó
profile-undo-switch = Hoàn tác chuyển đổi
profile-undo-switch-hint = Lấy lại các cài đặt bạn đã có trước đó
profile-always-start = Luôn bắt đầu với hồ sơ này
profile-always-start-hint = Khi đó các thay đổi cài đặt chỉ được giữ nếu bạn cập nhật hồ sơ
profile-name-hint = Tên
profile-rename = Đổi tên
profile-rename-menu = Đổi tên…
profile-replace = Thay thế
profile-save = Lưu
status-profile-previous-restored = Các cài đặt trước đã được khôi phục
status-profile-renamed = Đã đổi tên hồ sơ thành “{ $name }”
status-profile-deleted = Đã xóa hồ sơ “{ $name }”
status-profile-start-with = Lumenark bắt đầu với hồ sơ “{ $name }”
status-profile-start-last = Lumenark bắt đầu với các cài đặt gần nhất
error-profile-use = Không thể dùng hồ sơ: { $technical-details }
profile-rejected-settings = Phiên bản Lumenark này không thể dùng: { $names }
error-profile-save = Không thể lưu hồ sơ: { $technical-details }
status-profile-applied = Đang dùng các cài đặt của “{ $name }”
status-profile-saved = Đã lưu hồ sơ “{ $name }”
error-profiles-save = Không thể lưu các hồ sơ: { $technical-details }
status-profile-exported = Đã xuất đến { $path }
error-profile-export = Không thể xuất hồ sơ: { $technical-details }
error-profile-import = Không thể nhập hồ sơ: { $technical-details }
status-profile-imported = Đã nhập hồ sơ “{ $name }”
profile-import-missing-header = Không có trên máy này, nên cài đặt của bạn được giữ nguyên:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Hồ sơ màu của màn hình: { $path }
    [soft-proof-profile] Hồ sơ cho xem thử in: { $path }
    [export-color-profile] Hồ sơ màu cho xuất: { $path }
    [export-folder] Thư mục cho xuất: { $path }
    [import-folder] Thư mục cho nhập: { $path }
    [watched-folder] Thư mục được theo dõi: { $path }
    [watched-destination] Thư mục cho ảnh của thư mục được theo dõi: { $path }
    [tether-folder] Thư mục cho chụp kết nối: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Cập nhật
profile-update-hint = Lưu các cài đặt hiện tại vào “{ $name }”
profile-update-disabled-hint = Các cài đặt giống như trong hồ sơ
profile-more = Thêm
profile-export-menu = Xuất…
profile-export-hint = Lưu thành tệp cho máy tính khác. Tệp chứa các văn bản tác giả và bản quyền của bạn cùng tên các thư mục, nhưng không chứa cài đặt sao lưu
profile-delete = Xóa
profile-delete-hint = Các cài đặt hiện tại được giữ nguyên
profile-file-filter = Hồ sơ cài đặt

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Bù điểm đen
settings-black-point-compensation-hint = Làm vùng tối sáng hơn một chút vì không bản in nào tối như màn hình. Nếu không có, chi tiết trong vùng tối rất đen sẽ bị mất. Các bảng theo tri giác của hồ sơ mới hơn (phiên bản 4) luôn làm vậy.
settings-soft-proof-enabled = Hiện ảnh như khi in ra
settings-soft-proof-no-profile = Hồ sơ: Không có hồ sơ
settings-soft-proof-profile = Hồ sơ: { $file-name }
settings-soft-proof-profile-hint = Hồ sơ ICC của máy in và giấy, cho RGB hoặc CMYK
file-filter-color-profiles = Hồ sơ màu
settings-soft-proof-intent = Mục đích
rendering-intent = { $intent ->
   *[perceptual] Theo tri giác
    [relative-colorimetric] Đo màu tương đối
}
settings-gamut-warning = Cảnh báo gam màu
settings-gamut-warning-hint = Làm nổi các màu máy in không thể tái tạo.
settings-watermark-enabled = Đóng dấu khi xuất
settings-watermark-enabled-hint = Áp dụng cho mọi lần xuất. Việc đóng dấu của dự án ghi đè lên thiết lập này.
settings-watermark-text = Nội dung
settings-watermark-position = Vị trí
settings-watermark-size = Kích thước
settings-watermark-size-value = { $scale } chiều rộng
settings-watermark-opacity = Độ mờ đục
settings-watermark-color = Màu
watermark-position = { $position ->
   *[top-center] Trên giữa
    [top-left] Trên trái
    [top-right] Trên phải
    [center-left] Giữa trái
    [center] Giữa
    [center-right] Giữa phải
    [bottom-left] Dưới trái
    [bottom-center] Dưới giữa
    [bottom-right] Dưới phải
}
watermark-color = { $color ->
   *[white] Trắng
    [black] Đen
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Một trợ lý đã thay đổi thư viện
status-assistant-changed = { $count ->
    [one] Một trợ lý đã thay đổi một ảnh
   *[other] Một trợ lý đã thay đổi { $count } ảnh
}
status-assistant-edited-photo = { $author } đã chỉnh sửa ảnh này. Bạn có thể hoàn tác
status-assistant-edited-photo-default = Một trợ lý đã chỉnh sửa ảnh này. Bạn có thể hoàn tác
error-assistant-read-edits = Không thể đọc các chỉnh sửa được thực hiện ở nơi khác: { $technical-details }
error-edited-elsewhere = Ảnh đã được chỉnh sửa ở nơi khác cùng lúc
settings-assistants-title = Trợ lý
settings-assistants-description = Các trợ lý có MCP, như Claude, có thể nhập ảnh, tìm kiếm thư viện của bạn, xếp hạng và chỉnh sửa ảnh. Điều này cũng hoạt động khi Lumenark đang mở.
settings-assistants-allow-changes = Cho phép thay đổi
settings-assistants-allow-changes-hint = Trợ lý không bao giờ được xóa ảnh hoặc thay đổi các tệp gốc
settings-assistants-install-instructions = Thêm phần này vào cài đặt MCP của trợ lý và khởi động lại nó:
action-copy = Sao chép
status-assistant-settings-copied = Đã sao chép cài đặt cho trợ lý của bạn
settings-assistants-privacy = Trợ lý có thể gửi những gì chúng thấy đến nhà cung cấp của chúng, cả bản xem trước của ảnh.
settings-assistants-show-changes-hint = Những gì trợ lý đã làm trong thư viện này
settings-assistants-show-changes = Hiện thay đổi…
status-compare-on = So sánh trước/sau đang bật — kéo vạch chia
status-compare-off = So sánh trước/sau đang tắt

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Ảnh
error-open-photo = Không thể mở ảnh: { $technical-details }
status-opening-photo = Đang mở { $path }…
status-needs-original = Thao tác này cần ảnh gốc, hiện đang ở máy tính khác và chưa có ở đây
error-open-image = Không thể mở hình: { $technical-details }
status-photo-loaded = Đã tải: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Đã tải: { $filename } ({ $width }x{ $height }). Phát hiện chỉnh sửa từ nơi khác: { $fields }. Các trường toàn cục được hỗ trợ sẽ được nhập khi tương thích
opening-report-title = { $report-kind ->
   *[develop] Tương thích Phát triển của { $filename }
    [combined] Báo cáo nhập của { $filename }
    [comments] Vấn đề nhập bình luận của { $filename }
}
status-project-preset-applied = Đã áp dụng thiết lập sẵn của dự án "{ $preset-name }"
error-open-compare-photo = Không thể mở ảnh so sánh: { $technical-details }
dialog-edits-save-confirm = Không thể lưu các chỉnh sửa gần nhất: { $technical-details }{ "\u000A\u000A" }Tiếp tục và mất chúng?
error-file-missing = Tệp bị thiếu hoặc ổ đĩa của nó chưa được kết nối: { $path }
error-photo-missing = Ảnh bị thiếu hoặc ổ đĩa của nó chưa được kết nối
error-file-changed = Tệp đã bị chương trình khác thay đổi sau khi nhập: { $path }
error-project-folder-not-found = Không tìm thấy thư mục trên đĩa của dự án “{ $project }”: { $path }. Hãy kết nối ổ đĩa của nó hoặc chọn thư mục khác trong cài đặt dự án
error-image-not-in-catalog = Ảnh không có trong danh mục: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Bản sao lưu đã biến mất: { $path }
error-restore-from-itself = Tệp này chính là danh mục. Hãy chọn một bản sao lưu
error-damaged-copy = Bản sao khác với tệp gốc
error-would-overwrite-original = Từ chối ghi đè lên hình gốc: { $path }
error-destination-exists = Tệp đích đã tồn tại: { $path }
error-destination-required = Ảnh trên máy ảnh hoặc thẻ nhớ phải được sao chép vào một thư mục
error-folder-missing = Thư mục này không tồn tại: { $path }
error-source-missing = Thư mục nguồn bị thiếu hoặc ổ đĩa của nó chưa được kết nối: { $path }
error-destination-missing = Thư mục đích bị thiếu hoặc ổ đĩa của nó chưa được kết nối: { $path }
error-copy-changed = Thư viện có ảnh này nhưng tệp của nó bị thiếu hoặc đã bị thay đổi: { $path }
error-camera-locked = Máy ảnh không hiển thị ảnh nào. Hãy mở khóa và cho phép truy cập tệp nếu máy hỏi
error-camera-in-use = Chương trình khác đang dùng máy ảnh. Đóng các chương trình hiển thị ảnh của nó rồi kết nối lại
error-camera-not-allowed = Hệ thống không cho phép truy cập máy ảnh
error-camera-disconnected = Đã mất kết nối với máy ảnh
error-camera-missing = Máy ảnh này chưa được kết nối: { $camera }. Hãy kết nối và bật nó rồi tiếp tục
error-photo-not-on-camera = Ảnh không còn trên máy ảnh nữa
error-job-missing = Tác vụ nhập này không còn tồn tại
error-job-running = Tác vụ nhập này đang chạy rồi
error-job-not-startable = Tác vụ nhập này đã hoàn tất
error-job-version = Tác vụ nhập này được lưu bởi phiên bản khác của ứng dụng (định dạng { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Dự án vẫn đang được chia sẻ
error-no-camera-jpeg = Ảnh này không có JPEG từ máy ảnh
error-destination-on-camera = Thư mục đích nằm trên máy ảnh hoặc thẻ nhớ
error-camera-not-watchable = Chỉ thư mục mới được theo dõi, không phải máy ảnh
error-relative-destination = Thư mục đích cần một đường dẫn đầy đủ
error-nested-rule = Thư mục thông minh không thể dựa trên một thư mục thông minh khác
error-no-repair-source = Không có phần nào khác của ảnh đủ lớn. Hãy dùng kích thước nhỏ hơn
error-repair-not-found = Bản sửa không còn tồn tại
error-unknown-denoise-network = Nhiễu của ảnh này được khử bằng phiên bản mới hơn của ứng dụng
error-cancelled = Đã hủy
error-no-subject = Không có chủ thể nào nổi bật ở đó. Hãy vẽ khung sát quanh nó hoặc dùng cọ
error-no-people = Không tìm thấy điều này trong ảnh. Người phải đủ lớn và nhìn rõ
error-no-faces = Không tìm thấy khuôn mặt nào trong ảnh. Khuôn mặt phải đủ lớn và nhìn rõ
error-no-sky = Không tìm thấy bầu trời trong ảnh này. Hãy dùng cọ hoặc gradient thay thế
error-lens-profile-library-full = Thư viện hồ sơ ống kính đã đạt giới hạn tệp hoặc kích thước giải mã
error-no-lines = Không đủ đường nét rõ ràng. Hãy vẽ vài đường dọc theo tường hoặc cạnh
error-nothing-to-group = Không có lớp nào để nhóm
error-reimport-changed = Sidecar hoặc trạng thái danh mục đã thay đổi sau khi xem trước nhập lại: { $path }. Hãy xem trước lại
error-file-of-other-photo = Tệp này thuộc về một ảnh khác trong thư viện: { $path }
error-different-file = Đây không phải cùng một ảnh vì nội dung khác nhau: { $path }
error-different-kind = Tệp RAW và một định dạng khác không thể thay thế cho nhau: { $path }
error-preset-missing = Thiết lập sẵn Phát triển "{ $preset }" không còn tồn tại
error-camera-ambiguous = Nhiều máy ảnh cùng model đang được kết nối: { $camera }. Chỉ kết nối chiếc đúng
error-not-a-brush = Thành phần mặt nạ { $index } không phải là cọ
error-mask-index-out-of-bounds = Chỉ số thành phần mặt nạ { $index } vượt giới hạn
error-layer-not-found = Không tìm thấy lớp: { $layer }
error-not-a-group = Lớp { $layer } không phải là nhóm
error-merged-not-added = Ảnh ghép đã được lưu nhưng không thể thêm vào thư viện: { $technical-details } ({ $path })
error-camera-reported = Máy ảnh báo lỗi: { $technical-details }
error-job-store = Không thể lưu tiến trình nhập: { $technical-details }
error-job-damaged = Tệp của tác vụ nhập này bị hỏng: { $technical-details }
error-network = Mạng AI gặp lỗi: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Không thể dùng tệp mẫu: { $problem-kind ->
    [no-templates-to-export] không có mẫu nào để xuất
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] tệp không phải là một đối tượng JSON
    [no-valid-format] tệp không có định dạng hợp lệ
    [wrong-file-kind] đây là một loại tệp khác
    [no-valid-version] tệp không có phiên bản hợp lệ
    [unsupported-version] không hỗ trợ phiên bản tệp mẫu lớp { $problem-version }; cần { $problem-expected }
    [no-template-array] tệp không có mảng mẫu
    [no-templates] tệp không chứa mẫu nào
    [template-not-object] mẫu { $problem-index } không phải là một đối tượng JSON
    [template-unknown-fields] mẫu { $problem-index } có trường không rõ hoặc thiếu
    [name-empty-or-whitespace] mẫu { $problem-index } { $problem-name-debug }: tên trống hoặc có khoảng trắng bao quanh
    [source-size-invalid] mẫu { $problem-index } { $problem-name-debug }: kích thước nguồn phải hữu hạn và dương
    [mask-image] mẫu { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] mặt nạ chủ thể không có hình
        [not-an-object] hình của mặt nạ chủ thể không phải là một đối tượng
        [no-valid-width] mặt nạ chủ thể không có chiều rộng hợp lệ
        [no-valid-height] mặt nạ chủ thể không có chiều cao hợp lệ
        [invalid-dimensions] kích thước mặt nạ chủ thể không hợp lệ { $mask-width }×{ $mask-height }
        [no-valid-runs] mặt nạ chủ thể không có các run hợp lệ
        [incomplete-run] mặt nạ chủ thể có một run không hoàn chỉnh
        [invalid-value] mặt nạ chủ thể có giá trị không hợp lệ
        [invalid-run-length] mặt nạ chủ thể có độ dài run không hợp lệ
        [too-large] mặt nạ chủ thể quá lớn
        [runs-dont-match-dimensions] các run của mặt nạ chủ thể không khớp với kích thước của nó
        [expanded-masks-too-large] các mặt nạ đã mở rộng quá lớn
        [expanded-masks-exceed-limit] các mặt nạ chủ thể đã mở rộng vượt quá 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] mẫu { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] mẫu { $problem-index } { $problem-name-debug }: đồ thị chỉnh sửa chứa cài đặt bên ngoài ngăn xếp lớp
    [no-layers] mẫu { $problem-index } { $problem-name-debug }: mẫu không chứa lớp nào
    [layer-count-mismatch] mẫu { $problem-index } { $problem-name-debug }: số lớp không khớp với đồ thị chỉnh sửa của nó
    [edit-graph-validation] mẫu { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = Không thể dùng “{ $name }”: { $technical-details }
error-lens-profile-file = Không thể dùng “{ $name }” làm hồ sơ ống kính: { $technical-details }
error-invalid-parameter = Tham số không hợp lệ: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Không thể giải mã hình tại { $path }: { $technical-details }
error-image-heif = Không thể mở { $path }: { $technical-details }
error-image-codec = Không thể { $operation } { $format } tại { $path }: { $technical-details }
error-image-unsupported-format = Định dạng hình không được hỗ trợ: { $format }
error-image-lens-correction = Hiệu chỉnh ống kính nằm ngoài dải số được hỗ trợ
error-image-io = Lỗi IO: { $technical-details }
error-image-invalid-dimensions = Kích thước hình không hợp lệ: { $width }x{ $height }
error-image-raw = Không thể đọc tệp RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Chọn từ 2 đến { $count } ảnh
error-merge-not-raw = Chỉ ảnh RAW mới được ghép. { $name } không phải
error-merge-other-camera = { $name } từ một máy ảnh khác
error-merge-other-size = { $name } có kích thước khác
error-merge-unknown-exposure = { $name } không cho biết cách phơi sáng
error-merge-other-scene = { $name } hiển thị nội dung khác các ảnh còn lại
error-merge-same-exposure = Các ảnh có cùng độ phơi sáng
error-merge-other-focal-length = { $name } được chụp với tiêu cự khác
error-merge-no-overlap = { $name } không chồng lấn đủ với các ảnh khác
error-merge-moved = Các ảnh không khớp với nhau. Máy ảnh có thể đã di chuyển giữa các lần chụp
error-merge-write = Không thể lưu ảnh ghép: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Lỗi cơ sở dữ liệu: { $technical-details }
error-catalog-not-found = Không tìm thấy danh mục tại đường dẫn: { $path }
error-catalog-unsupported-version = Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
error-catalog-name-exists = Tên { $name } đã được dùng ở đây
error-catalog-entry-not-found = Không tìm thấy thư mục hoặc từ khóa trong danh mục
error-catalog-inside-itself = Không thể di chuyển thứ gì vào chính nó
error-catalog-smart-folder = Thư mục thông minh chứa các ảnh khớp với quy tắc của nó, không gì khác
error-catalog-project-nesting = Dự án phải ở cấp cao nhất, không thể di chuyển vào thư mục
error-catalog-rule = Không thể đọc hoặc ghi quy tắc của thư mục thông minh: { $technical-details }
error-catalog-invalid-keyword = Từ khóa cần một tên không chứa /
error-catalog-damaged = Danh mục bị hỏng: { $technical-details }
error-catalog-invalid-comment = Bình luận không hợp lệ: { $technical-details }
error-catalog-edits-serialization = Không thể đọc hoặc ghi chỉnh sửa: Lỗi tuần tự hóa: { $technical-details }
error-catalog-edits-unsupported-edit-version = Không thể đọc hoặc ghi chỉnh sửa: Chỉnh sửa dùng phiên bản định dạng { $found }, nhưng ứng dụng này hỗ trợ đến { $supported }
error-catalog-edits-unsupported-capture-time-version = Không thể đọc hoặc ghi chỉnh sửa: Chi tiết thời gian chụp dùng phiên bản { $found }, nhưng ứng dụng này hỗ trợ { $supported }
error-catalog-edits-invalid-capture-time-details = Không thể đọc hoặc ghi chỉnh sửa: Chi tiết thời gian chụp không hợp lệ: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Không thể dùng mẫu: Lỗi tuần tự hóa: { $technical-details }
error-template-unsupported-edit-version = Không thể dùng mẫu: Chỉnh sửa dùng phiên bản định dạng { $found }, nhưng ứng dụng này hỗ trợ đến { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Tìm kiếm trong ảnh thất bại: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Phóng to bằng AI
print-enlarge-hint = Ảnh có ít pixel hơn bản in sẽ nhận chi tiết mới từ một mạng trên máy này, đến bốn lần chiều rộng. Mất vài giây cho mỗi ảnh khi có card đồ họa và vài phút khi không có. Bản xem trước không hiển thị điều này
print-enlarge-count = { $count ->
    [one] Phóng to { $count } ảnh
   *[other] Phóng to { $count } ảnh
}
print-enlarge-none = Mọi ảnh đều đủ pixel cho bản in này
print-progress-photo = Ảnh { $current } trên { $total }
print-progress-photo-part = Ảnh { $current } trên { $total }, { $percent }%
print-progress-pages = Đang chuẩn bị các trang
print-cancel = Hủy
print-cancel-hint = Dừng mà không in hoặc ghi tệp
# A button in the status bar. It stops preparing the current print.
print-stop = Dừng in
print-stopping = Đang dừng…
status-print-saved = Đã lưu đến { $path }
status-print-sent = Đã gửi đến { $printer }
status-print-stopped = Đã dừng in
error-print = In thất bại: { $technical-details }
error-printer-list = Không thể liệt kê máy in: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Một bản in vẫn đang được chuẩn bị
closing-print-waiting = Lumenark đóng sau khi in
closing-print-hint = Nếu bạn dừng bây giờ, không có gì được in hoặc lưu.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Sao lưu danh mục
backup-content = Một bản sao lưu chứa thư viện, mọi chỉnh sửa, thiết lập sẵn và cài đặt của bạn. Cả các look đã nhập, hồ sơ máy ảnh và ống kính, plugin và các hồ sơ màu bạn đã chọn, nhưng không chứa chính các ảnh.
backup-file-filter-catalogs = Danh mục
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Mỗi lần
    [daily] Mỗi ngày một lần
    [weekly] Mỗi tuần một lần
   *[never] Không bao giờ
}
backup-interval-hint = Chỉ khi có gì đó thay đổi kể từ lần sao lưu trước
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Khi đóng
    [manual] Thủ công
    [before-restore] Trước khi khôi phục
   *[before-update] Trước khi cập nhật
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Hồ sơ máy ảnh
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Hỏi khi đóng
backup-ask-me = Hỏi tôi
backup-and-keep = và giữ
backup-keep-hint = Các bản cũ hơn bị xóa, trừ những bản bạn tạo ở đây
backup-folder-button = Thư mục…
backup-folder-hint = Chọn một thư mục trên ổ đĩa khác, phòng khi ổ này hỏng
backup-default-folder = Mặc định
backup-back-up-now = Sao lưu ngay
backup-no-backups = Không có bản sao lưu nào trong thư mục này.
backup-restore-button = Khôi phục…
backup-restore-from-file = Khôi phục từ tệp…
backup-restore-from-file-hint = Ví dụ sau khi chuyển sang máy tính khác
backup-restore-page-button = Khôi phục một bản sao lưu…
backup-progress = Đang sao lưu danh mục…
backup-restoring-progress = Đang khôi phục danh mục…
backup-update-progress = Đang sao lưu thư viện trước khi cập nhật…
backup-status-backed-up = Đã sao lưu đến { $path }
backup-status-updated = Thư viện đã được cập nhật cho phiên bản này. Bản sao lưu nằm ở { $path }
backup-close-hub-recovery = Lưu mã khôi phục của Hub trước khi đóng Lumenark
backup-catalog-restore-hint = Khôi phục một bản sao lưu để tiếp tục. Danh mục bị hỏng được giữ lại.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Bản sao khác với tệp gốc
    [catalog-unsupported-version] Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Danh mục đang được sử dụng
    [catalog-damaged] Danh mục bị hỏng: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Bản sao khác với tệp gốc
    [catalog-unsupported-version] Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Danh mục đang được sử dụng
    [catalog-damaged] Danh mục bị hỏng: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Không thể sao lưu danh mục: Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Không thể sao lưu danh mục: Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Không thể sao lưu danh mục: Bản sao khác với tệp gốc
    [catalog-unsupported-version] Không thể sao lưu danh mục: Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Không thể sao lưu danh mục: Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Không thể sao lưu danh mục: Danh mục đang được sử dụng
    [catalog-damaged] Không thể sao lưu danh mục: Danh mục bị hỏng: { $technical-details }
   *[raw] Không thể sao lưu danh mục: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Không thể đọc thư mục sao lưu: Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Không thể đọc thư mục sao lưu: Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Không thể đọc thư mục sao lưu: Bản sao khác với tệp gốc
    [catalog-unsupported-version] Không thể đọc thư mục sao lưu: Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Không thể đọc thư mục sao lưu: Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Không thể đọc thư mục sao lưu: Danh mục đang được sử dụng
    [catalog-damaged] Không thể đọc thư mục sao lưu: Danh mục bị hỏng: { $technical-details }
   *[raw] Không thể đọc thư mục sao lưu: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Danh mục đã không được khôi phục: Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Danh mục đã không được khôi phục: Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Danh mục đã không được khôi phục: Bản sao khác với tệp gốc
    [catalog-unsupported-version] Danh mục đã không được khôi phục: Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Danh mục đã không được khôi phục: Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Danh mục đã không được khôi phục: Danh mục đang được sử dụng
    [catalog-damaged] Danh mục đã không được khôi phục: Danh mục bị hỏng: { $technical-details }
   *[raw] Danh mục đã không được khôi phục: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Bản sao khác với tệp gốc
    [catalog-unsupported-version] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Danh mục đang được sử dụng
    [catalog-damaged] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: Danh mục bị hỏng: { $technical-details }
   *[raw] Danh mục không có sẵn, các chỉnh sửa sẽ không được lưu: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Không thể mở danh mục: Tệp này chính là danh mục. Hãy chọn một bản sao lưu
    [backup-missing] Không thể mở danh mục: Bản sao lưu đã biến mất: { $path }
    [damaged-copy] Không thể mở danh mục: Bản sao khác với tệp gốc
    [catalog-unsupported-version] Không thể mở danh mục: Phiên bản lược đồ danh mục { $found } mới hơn phiên bản được hỗ trợ { $supported }
    [catalog-not-found] Không thể mở danh mục: Không tìm thấy danh mục tại đường dẫn: { $path }
    [catalog-in-use] Không thể mở danh mục: Danh mục đang được sử dụng
    [catalog-damaged] Không thể mở danh mục: Danh mục bị hỏng: { $technical-details }
   *[raw] Không thể mở danh mục: { $technical-details }
}
closing-backup-question = Sao lưu danh mục trước khi đóng?
closing-backup-accept = Sao lưu và đóng
closing-backup-without = Đóng không sao lưu
closing-backup-failed-title = Danh mục đã không được sao lưu
closing-backup-close-anyway = Vẫn đóng
closing-export-title = Ảnh vẫn đang được xuất
closing-export-waiting-current = Lumenark đóng sau ảnh hiện tại
closing-export-waiting = Lumenark đóng sau khi xuất
closing-export-hint = Nếu bạn dừng bây giờ, bạn có thể tiếp tục phần còn lại lần sau.
closing-work-finish = Hoàn tất rồi đóng
closing-work-stop = Dừng và đóng
closing-work-cancel-hint = Không đóng
updating-failed-title = Thư viện đã không được sao lưu
updating-warning = Phiên bản Lumenark này phải cập nhật thư viện của bạn. Các phiên bản cũ hơn không thể mở nó sau đó và nếu không có bản sao lưu, bạn không thể quay lại.
updating-continue = Cập nhật không sao lưu
updating-close = Đóng Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Khôi phục { $name }?
backup-restore-list-question = Khôi phục bản sao lưu từ { $time }?
backup-restore-question-text = Thư viện và mọi chỉnh sửa quay về như lúc đó. Các thay đổi kể từ đó bị mất, trừ khi bạn khôi phục bản sao lưu được tạo ngay bây giờ. Tệp ảnh không thay đổi. Lịch sử nhập bị xóa, cả của các tác vụ nhập chưa hoàn tất.
backup-restore-accept = Khôi phục
backup-restore-with-settings = Khôi phục cả cài đặt và thiết lập sẵn
backup-restore-with-settings-hint = Cũng thêm các hồ sơ màu (ICC) còn thiếu. Cài đặt của các bản sao lưu được giữ nguyên
backup-restore-missing-add-ons = Các look, hồ sơ máy ảnh và plugin còn thiếu luôn được thêm vào.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Đã khôi phục danh mục, gồm { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Bản bị hỏng được giữ lại dưới tên { $damaged }
}{ $settings-kind ->
    [missing] . Bản sao lưu không chứa cài đặt và thiết lập sẵn
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Đã thêm { $added ->
        [one] { $added } look, hồ sơ hoặc plugin
       *[other] { $added } look, hồ sơ hoặc plugin
    }
}
backup-settings-restore-failed = Cài đặt và thiết lập sẵn đã không được khôi phục: { $technical-details }
backup-add-ons-title = Một số ảnh có thể trông khác
backup-add-ons-missing-label = Ảnh dùng những thứ này nhưng chúng không có trên máy này:
backup-add-ons-missing-help = Nhập look và hồ sơ máy ảnh trong mục “Look” ở Phát triển và cài plugin trong cài đặt. Ảnh giữ các chỉnh sửa và trông như trước sau đó.
backup-add-ons-failed-label = Những thứ này bị hỏng trong bản sao lưu hoặc không thể lưu:
backup-add-ons-other-versions-label = Các plugin này được cài trong một phiên bản khác đã được giữ lại:
backup-add-on-failure-look-list = danh sách look
backup-add-on-failure-plugin-disabled-list = danh sách plugin đã tắt
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Chi tiết kỹ thuật: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] giá trị không hợp lệ
    [out-of-range] ngoài dải được hỗ trợ
    [duplicate-property] thuộc tính trùng lặp
    [unsupported-process-version] phiên bản xử lý không được hỗ trợ
    [missing-process-version] thiếu phiên bản xử lý
    [conflicting-settings] cài đặt xung đột
    [native-graph-present] đồ thị chỉnh sửa gốc của Lumenark được ưu tiên
    [catalog-conflict] chỉnh sửa danh mục cần xác nhận rõ ràng
   *[unsupported-field] trường phát triển không được hỗ trợ
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } video
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } ảnh
   *[other] { $photos } ảnh
} và { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}

# Generic action labels shared by several Library dialogs.
action-save = Lưu
action-add = Thêm
action-delete = Xóa
action-edit = Sửa
action-remove = Gỡ
action-replace = Thay thế
action-rename = Đổi tên
action-change = Đổi
action-stop = Dừng
action-merge = Ghép
library-stopping = Đang dừng…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Không thể đọc thư viện: { $technical-details }
library-error-change = Không thể thay đổi thư viện: { $technical-details }
library-status-opening-video = Đang mở { $filename } trong trình phát video…
library-status-removed-from-folder = Đã gỡ khỏi thư mục: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-status-keyword-removed = Đã gỡ từ khóa: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-not-available = Thư viện không có sẵn. Bạn vẫn có thể mở từng ảnh.
library-open-photo = Mở ảnh…
library-no-match = Không ảnh nào khớp với bộ lọc.
library-no-photos-here = Không có ảnh ở đây. Kéo vài ảnh vào một thư mục để thêm chúng.
library-empty = Thư viện của bạn trống
library-import-photos = Nhập ảnh…
library-copy-badge = Bản sao { $variant }
library-new-feedback-badge = 💬 { $count } mới
library-missing = Thiếu
library-open = Mở
library-export = Xuất…
library-export-hint = Xuất các ảnh đã chọn
library-edits-menu = Chỉnh sửa
library-edits-menu-hint = Sao chép và dán chỉnh sửa, dùng thiết lập sẵn hoặc đặt lại
library-folders-menu = Thư mục
library-change-capture-time = Đổi thời gian chụp…
library-change-capture-time-hint = Nếu đồng hồ của máy ảnh bị sai
library-remove-from-library = Gỡ khỏi thư viện…
library-delete-from-disk = ⚠ Xóa khỏi đĩa…
library-delete-from-disk-hint = Di chuyển ảnh gốc, sidecar XMP và tệp đi kèm RAW+JPEG vào thùng rác của hệ điều hành. Đây không phải là gỡ chỉ khỏi danh mục
library-open-hint-video = Phát video này trong trình phát mặc định của hệ thống
library-open-hint-awaited = Hiện bản xem trước của ảnh này
library-open-hint-edit = Chỉnh sửa ảnh này
library-no-preview = Không có bản xem trước
library-missing-codec-heic = { $os ->
    [linux] Ảnh HEIC cần libheif với bộ giải mã HEVC. Trên Fedora, cài libheif-freeworld từ RPM Fusion; trên Ubuntu và Debian, cài libheif1 và libheif-plugin-libde265. Sau đó khởi động lại ứng dụng
    [windows] Ảnh HEIC cần “HEIF Image Extensions” và “HEVC Video Extensions” từ Microsoft Store. Sau đó khởi động lại ứng dụng
    [macos] Ảnh HEIC cần bộ giải mã HEVC của hệ thống. Sau đó khởi động lại ứng dụng
   *[other] Không thể mở ảnh HEIC trên hệ thống này
}
library-missing-codec-avif = { $os ->
    [linux] Ảnh AVIF cần libheif với bộ giải mã AV1. Cài libheif và plugin giải mã AV1 của nó (tên gói khác nhau tùy bản phân phối). Sau đó khởi động lại ứng dụng
    [windows] Ảnh AVIF cần libheif với bộ giải mã AV1 đã cài. Sau đó khởi động lại ứng dụng
    [macos] Ảnh AVIF cần libheif với bộ giải mã AV1 đã cài. Sau đó khởi động lại ứng dụng
   *[other] Ảnh AVIF cần libheif với bộ giải mã AV1 đã cài. Sau đó khởi động lại ứng dụng
}
library-missing-codec-jxl = { $os ->
    [linux] Ảnh JPEG XL cần libjxl. Trên Fedora, cài libjxl; trên Ubuntu và Debian, cài libjxl0.7 hoặc libjxl0.11. Sau đó khởi động lại ứng dụng
    [windows] Ảnh JPEG XL cần libjxl. Cài thư viện JPEG XL cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
    [macos] Ảnh JPEG XL cần libjxl. Cài thư viện JPEG XL cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
   *[other] Ảnh JPEG XL cần libjxl. Cài thư viện JPEG XL cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
}
library-missing-codec-webp-decode = { $os ->
    [linux] Ảnh WebP cần libwebp. Trên Fedora, cài libwebp; trên Ubuntu và Debian, cài libwebp7. Sau đó khởi động lại ứng dụng
    [windows] Ảnh WebP cần libwebp. Cài thư viện WebP cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
    [macos] Ảnh WebP cần libwebp. Cài thư viện WebP cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
   *[other] Ảnh WebP cần libwebp. Cài thư viện WebP cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
}
library-missing-codec-webp-export = { $os ->
    [linux] Xuất WebP cần libwebp và libwebpmux. Trên Fedora, cài libwebp; trên Ubuntu và Debian, cài libwebp7 và libwebpmux3. Sau đó khởi động lại ứng dụng
    [windows] Xuất WebP cần libwebp và libwebpmux. Cài cả hai thư viện WebP cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
    [macos] Xuất WebP cần libwebp và libwebpmux. Cài cả hai thư viện WebP cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
   *[other] Xuất WebP cần libwebp và libwebpmux. Cài cả hai thư viện WebP cho hệ điều hành của bạn, ví dụ bằng Homebrew trên macOS. Sau đó khởi động lại ứng dụng
}
library-not-for-videos = Chỉ hoạt động với ảnh. Nhấp đúp vào video để phát
library-back-to-grid = Về lưới (Esc)
library-no-reference-photo = Không có ảnh tham chiếu
library-loading = Đang tải…
library-reference = Tham chiếu
library-candidate = Ứng viên
library-previous-candidate = Ứng viên trước (phím mũi tên trái)
library-next-candidate = Ứng viên tiếp (phím mũi tên phải)
library-right-filename = Phải: { $filename }
library-no-photo-selected = Chưa chọn ảnh
library-back-to-grid-button = Về lưới
library-previous-photo = Ảnh trước (phím mũi tên trái)
library-next-photo = Ảnh tiếp (phím mũi tên phải)
library-position-of = { $position } trên { $total }
library-grid = Lưới
library-error-compare-preview = Không thể cập nhật bản xem trước so sánh: { $technical-details }
library-error-preview-update = Không thể cập nhật bản xem trước: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Theo dõi một thư mục…
library-watch-folder-hint = Nhập ảnh mới ngay khi chúng xuất hiện trong một thư mục, ví dụ khi chụp với máy ảnh đã kết nối
library-find-similar = Tìm ảnh tương tự…
library-find-similar-hint = So sánh giao diện các ảnh đang hiển thị, ví dụ để tìm các bản sao nhỏ hơn. Thao tác đọc mỗi ảnh một lần, có thể mất lâu nhưng không có gì thay đổi cho đến khi bạn quyết định
library-all-photos = Tất cả ảnh
library-unsorted = Không trong thư mục nào
library-projects = Dự án
library-folders = Thư mục
library-keywords = Từ khóa
library-projects-empty = Tạo một dự án để nhóm một loạt tác phẩm.
library-folders-empty = Tạo một thư mục rồi kéo ảnh vào nó.
library-keywords-empty = Chọn ảnh để thêm từ khóa cho chúng.
library-project-settings-title = Cài đặt dự án
library-default-develop-preset = Thiết lập sẵn Phát triển mặc định
library-default-develop-preset-hint = Áp dụng khi mở một ảnh chưa có chỉnh sửa trong dự án này
library-export-preset = Thiết lập sẵn xuất
library-export-preset-hint = Áp dụng khi xuất ảnh của dự án này
library-project-disk-folder = Thư mục trên đĩa
library-project-disk-folder-hint = Cho các tệp của dự án này, như ảnh mới và bản xuất. Các tệp đã tồn tại giữ nguyên vị trí
library-project-disk-folder-none = Không có. Chọn một thư mục hoặc nhập đường dẫn của nó
library-project-disk-folder-note = Nó chỉ chứa tệp. Các chỉnh sửa, xếp hạng và từ khóa nằm trong thư viện nên bản sao của thư mục không chứa chúng.
library-project-originals-name = Thư mục con cho ảnh mới
library-project-exports-name = Thư mục con cho bản xuất
library-project-folder-used = Thư mục này thuộc dự án “{ $project }”, nằm bên trong thư mục của nó hoặc chứa nó. Hãy chọn thư mục khác.
library-project-folder-names = Các thư mục con cần hai tên khác nhau không chứa ký tự như / hoặc :
library-project-folder-missing = Thư mục này và thư mục bao quanh nó không tồn tại hoặc ổ đĩa của chúng chưa được kết nối.
library-project-folder-relative = Nhập toàn bộ đường dẫn của thư mục.
library-project-folder-on-camera = Thư mục này nằm trên máy ảnh hoặc thẻ nhớ. Hãy chọn một thư mục trên máy này hoặc ổ đĩa khác.
library-project-folder-failed = Không thể tạo thư mục: { $technical-details }
library-project-folder-lost = Thư mục của dự án này không còn ở đó. Ổ đĩa của nó có thể chưa được kết nối. Nếu nó đã được di chuyển hoặc đổi tên, hãy chọn vị trí mới và lưu: các ảnh có cùng nội dung sẽ được tìm lại ở đó.
library-project-all-inside = Mọi ảnh của dự án này được lưu trong đó
library-project-elsewhere = { $count } trên { $total } ảnh được lưu ở nơi khác
library-show-them = Hiện chúng
library-only-elsewhere = Chỉ hiển thị ảnh nằm ngoài thư mục trên đĩa của dự án
library-show-all-again = Hiện tất cả
library-status-already-in = Đã có trong { $name }
library-status-added-to = Đã thêm { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} vào { $name }
library-delete-smart-folder-title = Xóa thư mục thông minh { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Mọi ảnh vẫn ở trong thư viện. Nó không còn được đồng bộ ở đây nhưng vẫn nằm trong Hub và trên các máy tính khác. Bạn có thể hoàn tác điều này đến khi đóng Lumenark.
   *[no] Mọi ảnh vẫn ở trong thư viện. Bạn có thể hoàn tác điều này đến khi đóng Lumenark.
}
library-delete-folder-title = Xóa thư mục { $name }?
library-delete-folder-text = { $shared ->
    [yes] Các thư mục con của nó cũng bị xóa. Mọi ảnh vẫn ở trong thư viện. Nó không còn được đồng bộ ở đây nhưng vẫn nằm trong Hub và trên các máy tính khác. Bạn có thể hoàn tác điều này đến khi đóng Lumenark.
   *[no] Các thư mục con của nó cũng bị xóa. Mọi ảnh vẫn ở trong thư viện. Bạn có thể hoàn tác điều này đến khi đóng Lumenark.
}
library-delete-keyword-title = Xóa từ khóa { $name }?
library-delete-keyword-text = Nó bị gỡ khỏi mọi ảnh cùng với các từ khóa bên trong nó. Ảnh vẫn ở trong thư viện. Bạn có thể hoàn tác điều này đến khi đóng Lumenark.
library-folders-hint = Thư mục chỉ tồn tại trong Lumenark. Một ảnh có thể nằm trong nhiều thư mục và tệp của nó không bao giờ bị di chuyển
library-keywords-hint = Ảnh có từ khóa cũng được tìm thấy qua các từ khóa xung quanh nó
library-header-menu-hint = Đổi những gì được chọn bên dưới
library-header-menu-disabled-hint = Chọn thứ gì đó bên dưới trước
library-new-folder-hint = Thư mục mới
library-new-keyword-hint = Từ khóa mới
library-shared-project-locked = Bạn không được thay đổi dự án chia sẻ này
library-shared-project-menu = Dự án chia sẻ…
library-invite-members = Mời và thành viên…
library-members = Thành viên…
library-sync-now = Đồng bộ ngay
library-stop-sharing = Dừng chia sẻ…
library-leave = Rời khỏi…
library-share = Chia sẻ…
library-edit-rule = Sửa quy tắc
library-project-settings-menu = Cài đặt dự án…
library-import-into-folder = Nhập vào thư mục…
library-new-subfolder = Thư mục con mới
library-new-keyword-inside = Từ khóa mới bên trong
library-move-to = Di chuyển đến
library-top-level = Cấp cao nhất
library-merge-into = Ghép vào
library-merge-into-hint = Thay từ khóa này bằng từ khóa khác trên mọi ảnh
library-delete-menu = Xóa…
library-none-choice = — không có —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Tìm kiếm
library-at-least = Ít nhất
library-flag-picks = Đã chọn
library-flag-none = Không cờ
library-flag-rejects = Đã loại
library-flag-pick = Chọn
library-flag-reject = Loại
library-date-from = Từ
library-date-to = đến
library-any-time = Mọi lúc
library-last-days = { $days } ngày gần nhất
library-any-camera = Mọi máy ảnh
library-any-lens = Mọi ống kính
library-selected-cameras = { $count } máy ảnh
library-selected-lenses = { $count } ống kính
library-clear-filter = Xóa bộ lọc
library-shown-selected = Hiện { $shown } trên { $total }, đã chọn { $selected }
library-select-all = Chọn tất cả
library-select-none = Bỏ chọn tất cả
library-save-as-smart-folder = Lưu thành thư mục thông minh
library-save-as-smart-folder-hint = Một thư mục luôn chứa các ảnh đang hiển thị và các ảnh mới khớp
library-rule-of = Quy tắc của { $name }:
library-rule-hint = Chọn một thư mục hoặc từ khóa bên trái và một bộ lọc ở trên.
library-save-rule = Lưu quy tắc
library-save-rule-disabled-hint = Thư mục thông minh không thể dựa trên một thư mục thông minh khác
library-match-all = Tất cả
library-match-all-hint = Mọi điều kiện phải được đáp ứng (AND)
library-match-any = Bất kỳ
library-match-any-hint = Bất kỳ điều kiện nào được đáp ứng (OR)
library-photo-size-hint = Kích thước của ảnh
library-second-window-hint = Hiện ảnh đã chọn ở kích thước lớn trên màn hình khác
library-second-window = Cửa sổ thứ hai
library-focus-mode-hint = Chỉ hiện ảnh, không có bảng
library-focus-mode = Chế độ tập trung
library-select-photo-first = Chọn một ảnh trước
library-compare = So sánh
library-compare-hint = So sánh hai ảnh cạnh nhau
library-loupe = Phóng to
library-loupe-hint = Hiện ảnh đã chọn ở kích thước lớn
library-grid-hint = Hiện ảnh nhỏ
library-date-hint = Năm-tháng-ngày
library-color-label = { $color ->
    [red] Đỏ
    [orange] Cam
    [yellow] Vàng
    [green] Xanh lá
    [blue] Xanh dương
    [purple] Tím
   *[magenta] Hồng cánh sen
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Chọn một ảnh để xếp hạng hoặc thêm nó vào các thư mục.
library-double-click-hint = Nhấp đúp vào ảnh để chỉnh sửa hoặc vào video để phát.
library-edits-menu-button = Chỉnh sửa ⏷
library-folders-menu-button = Thư mục ⏷
library-shared-no-edit = Bạn không được chỉnh sửa một số ảnh này của các dự án chia sẻ.
library-suggest-keywords = Gợi ý từ khóa
library-suggest-keywords-hint = Để AI tìm từ khóa cho các ảnh đã chọn
library-file-missing = Tệp bị thiếu
library-file = Tệp
library-jpeg = JPEG
library-taken = Đã chụp
library-size = Kích thước
# An example of a keyword below another one.
library-keyword-example-hint = Địa điểm/Ý
library-keyword-remove-hint = { $path }{ "\u000A" }Nhấp để gỡ
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Thư mục mới
library-remove-from-folder = Gỡ khỏi thư mục này
library-remove-from-folder-hint = Ảnh vẫn ở trong thư viện và trong các thư mục khác của nó

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Đổi thời gian chụp của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-capture-time-originals-stay = Các tệp gốc được giữ nguyên.
library-capture-time-local-unchanged = Giá trị ngày và giờ địa phương không đổi.
library-unknown = Không rõ
library-new-utc-offset = Độ lệch UTC mới: { $offset }
library-capture-time-restore-original = Khôi phục giá trị tệp gốc, gồm cả độ lệch và múi giờ của nó.
library-capture-time-offset-error = Nhập độ lệch như +02:00 hoặc -05:30, hoặc để trống
library-capture-time-exact-error = Nhập ngày và giờ như 2025-12-31 18:30:00
library-reset-to-original = Đặt lại về gốc
library-move-by-amount = Dịch theo một khoảng
library-move-by-amount-hint = Ví dụ sau một chuyến đi với múi giờ sai
library-later = Muộn hơn
library-earlier = Sớm hơn
library-days = Ngày
library-hours = Giờ
library-minutes = Phút
library-seconds = Giây
library-exact-time-of-photo = Nhập giờ chính xác của một ảnh
library-exact-time-hint = Ví dụ của một đồng hồ trong ảnh hoặc từ máy ảnh khác
library-others-move-same = Các ảnh còn lại dịch cùng một khoảng.
library-year-month-day-hours-minutes = Năm-tháng-ngày giờ:phút
library-change-utc-offset = Đổi độ lệch UTC
library-change-utc-offset-hint = Ví dụ +02:00 hoặc -05:30. Các múi giờ có tên không được chuyển đổi.
library-offset-empty-hint = Để trống khi không rõ độ lệch. Giờ địa phương không đổi.
library-same-offset-all = Cùng một độ lệch được áp dụng cho mọi ảnh đã chọn.
library-previous-photo-hint = Ảnh trước
library-next-photo-hint = Ảnh tiếp
library-photo = Ảnh
library-now = Bây giờ
library-new = Mới
library-stays-as-it-is = Giữ nguyên
library-and-more = Và { $count } nữa
library-no-time-to-change = Không có thời gian để đổi nên chúng được giữ nguyên: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-status-capture-time-changed = Đã đổi thời gian chụp: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-status-capture-time-offset-changed = Đã đổi độ lệch thời gian chụp: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-status-capture-time-reset = Đã đặt lại thời gian chụp: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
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
        [estimated] ước tính từ thời điểm sửa tệp
        [edited] đã chỉnh sửa
       *[legacy] cũ
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ước tính từ thời điểm sửa tệp
        [edited] đã chỉnh sửa
       *[legacy] cũ
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ước tính từ thời điểm sửa tệp
        [edited] đã chỉnh sửa
       *[legacy] cũ
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ước tính từ thời điểm sửa tệp
        [edited] đã chỉnh sửa
       *[legacy] cũ
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Bình luận
library-comments-multiple = Bình luận được sửa từng ảnh một. Chọn một ảnh để đọc và viết bình luận của nó.
library-comments-video = Video không có bình luận trong phiên bản này.
library-no-comments-yet = Chưa có bình luận nào.
library-comment-signed-hint = Bình luận mới được ký “{ $author }”. Đổi tên trong cài đặt Cộng tác.
library-write-comment = Viết bình luận
library-delete-comment-question = Xóa bình luận này?
library-status-comment-added = Đã thêm bình luận
library-status-comment-saved = Đã lưu bình luận
library-status-comment-deleted = Đã xóa bình luận

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Tiêu đề
    [caption] Chú thích
    [creator] Tác giả
   *[copyright] Bản quyền
}
library-description-field-in-text = { $field ->
    [title] tiêu đề
    [caption] chú thích
    [creator] tác giả
   *[copyright] bản quyền
}
library-gps-location-in-text = vị trí GPS
library-custom-field = Trường tùy chỉnh
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Gỡ { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Tiêu đề
        [caption] Chú thích
        [creator] Tác giả
        [location] GPS
       *[copyright] Bản quyền
    }
    [custom] { $name }
   *[custom-missing] Trường tùy chỉnh
} đã đổi: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-remove-field-question = Gỡ { $field } của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
library-replace-field-question = Thay { $field } của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
library-description-question-text = Một số đã có sẵn.
library-fill-creator-copyright = Điền tác giả và bản quyền
library-fill-creator-copyright-hint = Dùng các văn bản trong cài đặt ở những nơi còn thiếu
library-status-creator-copyright-changed = Tác giả và bản quyền: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} đã đổi
library-custom-fields-button = Trường tùy chỉnh…
library-custom-fields-hint = Thêm trường cho thông tin khác, như khách hàng hoặc số công việc
library-fill-in-menu = Điền vào ⏷
library-fill-in-hint = Dùng mẫu cho các trường tùy chỉnh chưa có giá trị
library-status-template-nothing = { $name }: không có gì để điền
library-status-template-changed = { $name }: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} đã đổi
library-error-gps-location = Đây không phải vị trí GPS: dùng độ như 48.505, 2.26
library-different-values = Giá trị khác nhau
library-location-hint = Như 48.505, 2.26
library-error-find-photos-without-metadata = Không thể tìm ảnh không có siêu dữ liệu: { $technical-details }
library-error-read-photos-metadata = Không thể đọc siêu dữ liệu của ảnh: { $technical-details }
library-template-added-hint = Được thêm vào các ảnh đã nhập chưa có tác giả hoặc bản quyền.
library-your-name-hint = Tên của bạn
library-copyright-hint = © { "{year}" } Tên của bạn
library-year-hint = { "{year}" } là năm mà một ảnh được chụp.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Ghép thành HDR…
library-merge-to-hdr-hint = Tạo một ảnh từ các ảnh RAW cùng cảnh với độ phơi sáng khác nhau. Ảnh có chi tiết ở phần sáng và tối và có thể chỉnh sửa như ảnh RAW
library-merge-to-panorama = Ghép thành toàn cảnh…
library-merge-to-panorama-hint = Tạo một ảnh rộng từ các ảnh RAW chồng lấn. Ảnh có thể được chỉnh sửa như ảnh RAW
library-status-merge-wait = Đợi đến khi các ảnh khác được ghép
library-status-merge-select-two = Chọn ít nhất hai ảnh khác nhau
library-merge-title = Ghép { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} thành { $kind ->
    [hdr] HDR
   *[panorama] ảnh toàn cảnh
}
library-merge-saved-as = Nó được lưu thành tệp DNG cạnh các ảnh. Chúng được giữ nguyên.
library-merge-problem-raw-only = Chỉ ảnh RAW mới được ghép
library-merge-problem-too-many = Chọn nhiều nhất { $max } ảnh
library-merge-problem-cameras = Các ảnh từ các máy ảnh khác nhau
library-status-merging = Đang ghép ảnh…
library-status-merging-stopped = Đã dừng ghép
library-error-merge = Không thể ghép ảnh: { $technical-details }
library-merge-progress = Đang ghép ảnh
library-hdr-description = Ảnh mới trông như ảnh có độ phơi sáng trung bình nhưng giữ chi tiết ở phần sáng và tối. Trong Phát triển, giảm Phơi sáng và tăng Vùng tối để hiện chúng.
library-hdr-align = Căn chỉnh ảnh
library-hdr-align-hint = Cho ảnh được chụp không có chân máy
library-hdr-remove-movement = Khử chuyển động
library-hdr-remove-movement-hint = Chỉ dùng một ảnh ở nơi có gì đó chuyển động, ví dụ người hoặc lá
library-panorama-description = Các ảnh phải chồng lấn, tốt nhất một phần ba, và được chụp từ cùng một chỗ. Thứ tự của chúng không quan trọng.
library-projection = Phép chiếu
library-projection-name = { $projection ->
    [automatic] Tự động
    [perspective] Phối cảnh
    [cylinder] Trụ
   *[sphere] Cầu
}
library-projection-hint = { $projection ->
    [automatic] Chọn phép chiếu theo mức độ ảnh hiển thị
    [perspective] Mọi đường thẳng giữ nguyên thẳng. Cho góc nhìn hẹp
    [cylinder] Đường thẳng đứng giữ nguyên thẳng. Cho góc nhìn rộng
   *[sphere] Cho góc nhìn rộng và cao, đến toàn cảnh xung quanh
}
library-panorama-crop = Cắt cạnh trống
library-panorama-crop-hint = Cạnh của ảnh toàn cảnh không thẳng. Nếu không có, các phần xung quanh sẽ đen
library-status-merged = Đã ghép thành { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } ảnh
       *[other] { $not-aligned } ảnh
    } không thể căn chỉnh
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Tìm tệp bị thiếu…
library-find-missing-file-hint = Chọn nơi tệp đang ở. Các ảnh bị thiếu khác được di chuyển theo cùng cách cũng được tìm thấy
library-search-folder-button = Tìm trong một thư mục các tệp bị thiếu…
library-search-folder-hint = Tìm mọi tệp bị thiếu của thư viện trong một thư mục và các thư mục con, theo tên và nội dung
library-missing-files = Tệp bị thiếu: { $count }
library-missing-files-hint = Tệp của chúng đã được di chuyển, đổi tên hoặc xóa, hoặc đĩa của chúng chưa được kết nối
library-show-only-these = Chỉ hiện những ảnh này
library-status-wait-search-import = Đợi đến khi lượt tìm hoặc nhập hiện tại hoàn tất
library-status-looking-for-missing = Đang tìm tệp bị thiếu…
library-error-check-files = Không thể kiểm tra các tệp: { $technical-details }
library-error-no-file-found = Không tìm lại được tệp nào: { $technical-details }
library-stop-search = Dừng tìm
library-progress-of = { $done } trên { $total }
library-status-search-result = { $state ->
    [stopped] Đã dừng tìm
   *[finished] Đã tìm xong
}: { $found ->
    [one] { $found } ảnh
   *[other] { $found } ảnh
} được tìm lại{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG của ảnh RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } vẫn thiếu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } không đọc được
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Tìm { $name }
library-search-folder-dialog-title = Tìm trong một thư mục các tệp bị thiếu

# Library RAW+JPEG pairs.
library-combine-pairs = Kết hợp RAW và JPEG
library-combine-pairs-hint = Các ảnh RAW và JPEG hoặc HEIC đã chọn có cùng tên trở thành một ảnh nếu chúng nằm trong cùng thư mục hoặc được chụp cùng lúc. Các tệp giữ nguyên vị trí
library-separate-pairs = Tách RAW và JPEG
library-separate-pairs-hint = JPEG trở thành một ảnh riêng, với cùng siêu dữ liệu nhưng không có chỉnh sửa
library-error-find-pairs = Không thể tìm các cặp RAW và JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Không kết hợp vì JPEG có các bản sao ảo. Hãy gỡ chúng trước
library-status-pairs-none-selected = Không có ảnh RAW và JPEG cùng tên nào được chọn
library-status-pairs-combined = Đã kết hợp RAW và JPEG: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-error-combine-pairs = Không thể kết hợp RAW và JPEG: { $technical-details }
library-pair-question-title = Kết hợp RAW và JPEG của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
library-pair-question-text = Ảnh RAW và ảnh JPEG có xếp hạng, nhãn, cờ hoặc văn bản khác nhau, hoặc JPEG có chỉnh sửa. Bạn muốn giữ những gì? Từ khóa và thư mục của cả hai được giữ.
action-combine = Kết hợp
library-pair-raw-choice = Những gì của ảnh RAW
library-pair-raw-hint = Các chỉnh sửa của ảnh JPEG bị xóa. Không thể hoàn tác.
library-pair-jpeg-choice = Những gì của ảnh JPEG
library-pair-jpeg-hint = Nếu nó có chỉnh sửa, chúng thay thế các chỉnh sửa của ảnh RAW, vốn nằm trong lịch sử. Chúng có thể trông khác trên ảnh RAW.
library-error-separate-pairs = Không thể tách RAW và JPEG: { $technical-details }
library-status-pairs-separated = Đã tách RAW và JPEG: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } thất bại
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Đang tìm ảnh tương tự…
library-error-find-similar = Không thể tìm ảnh tương tự: { $technical-details }
library-similar-photos-button = Ảnh tương tự: { $count ->
    [one] { $count } nhóm
   *[other] { $count } nhóm
}…
library-show-kept-button = Hiện { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} đã giữ trước…
library-show-kept-hint = Quyết định lại về các ảnh tương tự bạn muốn giữ
library-similar-stop-hint = Ảnh đã được so sánh không được đọc lại lần sau
library-similar-progress-hint = Đang tìm ảnh tương tự
library-status-similar-found = { $state ->
    [stopped] Đã dừng tìm ảnh tương tự. Lần sau tiếp tục từ đó
    [no-new] Không có ảnh tương tự mới trong { $count ->
        [one] { $count } ảnh
       *[other] { $count } ảnh
    }
    [none] Không có ảnh tương tự trong { $count ->
        [one] { $count } ảnh
       *[other] { $count } ảnh
    }
   *[found] { $groups ->
        [one] { $groups } nhóm
       *[other] { $groups } nhóm
    } ảnh tương tự trong { $count ->
        [one] { $count } ảnh
       *[other] { $count } ảnh
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } đã giữ trước
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } không thể so sánh
}
library-similar-choice-name = { $choice ->
    [skip] Gỡ
    [replace] Thay thế
   *[keep-both] Giữ cả hai
}
library-similar-choice-description = { $choice ->
    [skip] Chỉ giữ ảnh bên trái
    [replace] Tệp của ảnh bên phải, chỉnh sửa của ảnh bên trái
   *[keep-both] Cả hai giữ nguyên và không được tìm thấy cùng nhau nữa
}
library-similar-choice-key-hint = { $choice ->
    [skip] Ảnh bên phải bị gỡ khỏi thư viện khi bạn áp dụng.
    [replace] Ảnh bên trái giữ mọi thứ trừ tệp của nó. Mục bên phải bị gỡ cùng với các chỉnh sửa riêng. Tệp trước đó vẫn ở trên đĩa.
   *[keep-both] Đến khi một trong hai có tệp khác.
} Cũng phím { $number }
library-similar-choice-disabled-hint = Tệp RAW và một định dạng khác không thể thay thế cho nhau, và ảnh gồm một tệp RAW và một tệp JPEG cũng vậy
library-similar-kept-before = Đã giữ trước
library-similar-undecided = Chưa quyết định
library-similar-stays = Giữ nguyên
library-similar-similar = Tương tự
library-similar-better-hint = Nó được giữ thay cho ảnh bên trái và bạn quyết định về ảnh đó sau
library-similar-remove-rest = Gỡ phần còn lại
library-similar-remove-rest-hint = Gỡ mọi ảnh của nhóm này mà bạn chưa quyết định. Không có gì xảy ra trước khi bạn áp dụng các lựa chọn
library-similar-measuring = Đang so sánh độ nét…
library-similar-undecided-count = { $count } chưa quyết định
library-similar-apply = Áp dụng lựa chọn
library-similar-apply-confirm = Áp dụng lựa chọn…
library-similar-apply-disabled-hint = Chưa có lựa chọn nào. Ảnh chưa quyết định được giữ
library-similar-decisions-summary = Gỡ: { $removed } · Thay thế: { $replaced } · Giữ: { $kept }
library-status-similar-applied = Ảnh tương tự: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } đã thay thế
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } đã gỡ
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } đã giữ
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } ảnh
       *[other] { $replaced } ảnh
    } sẽ dùng tệp khác và giữ các chỉnh sửa.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } ảnh
       *[other] { $removed } ảnh
    } sẽ bị gỡ cùng với bản sao ảo, chỉnh sửa, xếp hạng và từ khóa.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } ảnh
       *[other] { $kept } ảnh
    } sẽ được giữ và không được tìm thấy là tương tự nữa.
}
library-similar-close-question = Đóng mà không áp dụng { $count ->
    [one] { $count } lựa chọn
   *[other] { $count } lựa chọn
}?
library-similar-close-text = Mọi ảnh được giữ nguyên.
action-close = Đóng
library-similar-apply-question = Áp dụng { $count ->
    [one] { $count } lựa chọn
   *[other] { $count } lựa chọn
}?
action-apply = Áp dụng
library-similar-undo-hint = Bạn có thể hoàn tác điều này đến khi đóng Lumenark.
library-similar-undo-hover-hint = Bạn có thể hoàn tác điều này đến khi đóng Lumenark
library-similar-show-kept-button = Hiện { $count } đã giữ trước…
library-similar-show-kept-hint = Tìm lại, với các ảnh tương tự bạn muốn giữ
library-similar-keep-files = Giữ các tệp đã gỡ trên đĩa
library-similar-trash-files = Di chuyển các tệp đã gỡ vào thùng rác
library-similar-trash-warning = ⚠ Ảnh gốc, sidecar XMP và tệp JPEG của ảnh RAW rời khỏi thư mục của chúng. Bạn không thể hoàn tác và các thay đổi trước đó của thư viện cũng không thể hoàn tác sau đó
library-status-similar-wait-loaded = Đợi đến khi cả hai ảnh được tải rồi thử lại
library-error-similar-save-edits = Không có gì thay đổi vì lưu chỉnh sửa thất bại: { $technical-details }
library-similar-all-photos = Tất cả ảnh
library-similar-all-photos-hint = Về tất cả ảnh (Esc)
library-similar-group-of = Nhóm { $group } trên { $groups }, { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-similar-identical = Các tệp giống hệt nhau
library-similar-look-alike = Chúng trông giống nhau. Đây có thể là một bản sao hoặc một ảnh khác của cùng chủ thể
library-similar-not-compared = Chưa so sánh: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-similar-missing-files = Tệp bị thiếu: { $count }
library-similar-not-read = Chưa đọc
library-similar-apply-first = Áp dụng các lựa chọn của bạn trước
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Hoàn tác
library-redo = Làm lại
library-undo-hint = { $travel ->
    [undo] Hoàn tác
   *[redo] Làm lại
}: { $step ->
    [add-to-folder] Thêm vào thư mục
    [remove-from-folder] Gỡ khỏi thư mục
    [create-folder] Tạo thư mục
    [create-smart-folder] Tạo thư mục thông minh
    [create-project] Tạo dự án
    [project-settings] Cài đặt dự án
    [change-smart-folder] Đổi thư mục thông minh
    [move-folder] Di chuyển thư mục
    [rename-folder] Đổi tên thư mục
    [delete-folder] Xóa thư mục
    [add-keyword] Thêm từ khóa
    [create-keyword] Tạo từ khóa
    [remove-keyword] Gỡ từ khóa
    [rename-keyword] Đổi tên từ khóa
    [move-keyword] Di chuyển từ khóa
    [merge-keywords] Ghép từ khóa
    [delete-keyword] Xóa từ khóa
    [custom-field] Trường tùy chỉnh
    [metadata-template] Mẫu siêu dữ liệu
    [remove-from-library] Gỡ khỏi thư viện
    [resolve-similar] Quyết định về ảnh tương tự
    [rating] Xếp hạng
    [label] Nhãn
    [flag] Cờ
    [title] Tiêu đề
    [caption] Chú thích
    [creator] Tác giả
    [copyright] Bản quyền
    [location] Vị trí
    [creator-and-copyright] Tác giả và bản quyền
    [capture-time] Thời gian chụp
    [capture-time-offset] Độ lệch thời gian chụp
    [import] Nhập
   *[reset-capture-time] Đặt lại thời gian chụp
}
library-nothing-to-undo = { $travel ->
    [undo] Không có gì để hoàn tác
   *[redo] Không có gì để làm lại
}
library-status-nothing-to-travel = { $travel ->
    [undo] Không có gì để hoàn tác trong thư viện
   *[redo] Không có gì để làm lại trong thư viện
}
library-status-travel = { $verb ->
    [undo] Đã hoàn tác
   *[redo] Đã làm lại
}: { $step ->
    [add-to-folder] Thêm vào thư mục
    [remove-from-folder] Gỡ khỏi thư mục
    [create-folder] Tạo thư mục
    [create-smart-folder] Tạo thư mục thông minh
    [create-project] Tạo dự án
    [project-settings] Cài đặt dự án
    [change-smart-folder] Đổi thư mục thông minh
    [move-folder] Di chuyển thư mục
    [rename-folder] Đổi tên thư mục
    [delete-folder] Xóa thư mục
    [add-keyword] Thêm từ khóa
    [create-keyword] Tạo từ khóa
    [remove-keyword] Gỡ từ khóa
    [rename-keyword] Đổi tên từ khóa
    [move-keyword] Di chuyển từ khóa
    [merge-keywords] Ghép từ khóa
    [delete-keyword] Xóa từ khóa
    [custom-field] Trường tùy chỉnh
    [metadata-template] Mẫu siêu dữ liệu
    [remove-from-library] Gỡ khỏi thư viện
    [resolve-similar] Quyết định về ảnh tương tự
    [rating] Xếp hạng
    [label] Nhãn
    [flag] Cờ
    [title] Tiêu đề
    [caption] Chú thích
    [creator] Tác giả
    [copyright] Bản quyền
    [location] Vị trí
    [creator-and-copyright] Tác giả và bản quyền
    [capture-time] Thời gian chụp
    [capture-time-offset] Độ lệch thời gian chụp
    [import] Nhập
   *[reset-capture-time] Đặt lại thời gian chụp
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }không còn gì để đổi
   *[count] { ", " }{ $count ->
        [one] { $count } ảnh
       *[other] { $count } ảnh
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Hoàn tác nhập { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
library-undo-import-text = Chúng bị gỡ khỏi thư viện cùng với mọi thứ bạn đã đổi kể từ khi nhập. Tệp của chúng vẫn ở trên đĩa và các ảnh thư viện đã có trước đó được giữ nguyên. Làm lại đưa mọi thứ trở lại đến khi bạn đổi thứ khác trong thư viện hoặc đóng Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Những người khác có dự án chia sẻ được thông báo và tệp của họ cũng được giữ.
   *[told-and-deleted] { " " }Những người khác có dự án chia sẻ được thông báo và các tệp họ nhận được chuyển vào thùng rác của họ.
}
library-undo-import-confirm = Hoàn tác nhập
library-undo-import-decline = Giữ các ảnh
library-remove-question = Gỡ { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} khỏi thư viện?
library-remove-text = Các chỉnh sửa, xếp hạng và từ khóa của chúng bị xóa. Bạn có thể hoàn tác điều này đến khi đóng Lumenark. Các tệp vẫn ở trên đĩa. Để chỉ ẩn ảnh ở đây, hãy gỡ chúng khỏi thư mục thay thế.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Những người khác có dự án chia sẻ được thông báo và tệp của họ cũng được giữ.
   *[told-and-deleted] { " " }Những người khác có dự án chia sẻ được thông báo và các tệp họ nhận được chuyển vào thùng rác của họ.
}
library-remove-confirm = Gỡ khỏi thư viện
library-status-removed-from-library = Đã gỡ { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} khỏi thư viện
library-error-save-edits = Không thể lưu các chỉnh sửa: { $technical-details }
library-trash-question = Di chuyển { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} vào thùng rác?
library-trash-text = Các ảnh gốc, sidecar XMP hiện có (cả hai quy ước đặt tên) và tệp đi kèm RAW+JPEG cùng sidecar của chúng sẽ được di chuyển vào thùng rác của hệ điều hành, không bị xóa vĩnh viễn. Sau khi mọi tệp của một ảnh di chuyển thành công, các mục danh mục, chỉnh sửa, xếp hạng và từ khóa của nó bị gỡ. Ảnh gốc được chia sẻ với các bản sao ảo chưa chọn được bỏ qua. Nếu các tác vụ nhập, thư mục được theo dõi, xuất, ghi sidecar hoặc tải ảnh đang hoạt động, Lumenark yêu cầu bạn đợi và thử lại. Lumenark không thể hoàn tác hành động này và xóa lịch sử hoàn tác/làm lại của thư viện. Nếu một tệp thất bại, các tệp trước có thể đã vào thùng rác; báo cáo liệt kê chúng. Khôi phục qua hệ điều hành và nhập lại{ $note-kind ->
    [zero] { "" }
    [told] { " " }Những người khác có dự án chia sẻ được thông báo và tệp của họ cũng được giữ.
   *[told-and-deleted] { " " }Những người khác có dự án chia sẻ được thông báo và các tệp họ nhận được chuyển vào thùng rác của họ.
}
action-move-to-trash = Di chuyển vào thùng rác
library-trash-warning = ⚠ Các tệp rời khỏi thư mục hiện tại của chúng. Điều này tách biệt với gỡ chỉ khỏi danh mục
library-error-trash-save-edits = Các tệp không được di chuyển vì lưu chỉnh sửa thất bại: { $technical-details }
library-error-files-not-moved-busy = Các tệp không được di chuyển: Đợi các tác vụ nhập, thư mục được theo dõi, xuất, ghi sidecar và tải ảnh hoàn tất rồi thử lại
library-status-trash = { $removed-kind ->
    [zero] Không ảnh nào bị gỡ khỏi thư viện
   *[nonzero] Đã di chuyển { $removed ->
        [one] { $removed } ảnh
       *[other] { $removed } ảnh
    } vào thùng rác
}{ $failed-kind ->
    [zero] { " (" }{ $files } tệp{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Các tệp đã được di chuyển nhưng làm mới thư viện thất bại: { $technical-details }
        [recheck-photo-failed] Không thể kiểm tra lại ảnh trước khi xử lý: { $technical-details }
        [changed-before-processing] Danh mục hoặc tệp đã đổi trước khi xử lý. Các mục của nó được giữ; hãy thử lại hành động thùng rác
        [catalog-changed-during-move] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; không có tệp nào khác được di chuyển
        [recheck-catalog-failed] Không thể kiểm tra lại danh mục trong khi các tệp được di chuyển: { $technical-details }. Các mục của nó được giữ; không có tệp nào khác được di chuyển
        [move-failed] Không thể di chuyển { $problem-path } vào thùng rác: { $technical-details }
        [catalog-changed-retry] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; hãy thử lại hành động thùng rác
        [catalog-remove-failed] Các tệp đã được di chuyển vào thùng rác nhưng gỡ các mục danh mục thất bại: { $technical-details }
        [same-file-as-companion] Ảnh gốc và tệp đi kèm của nó là cùng một tệp
        [compare-companion-failed] Không thể so sánh ảnh gốc và tệp đi kèm: { $technical-details }
        [inspect-sidecars-failed] Không thể kiểm tra sidecar cho { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } cũng được lập danh mục như ảnh { $problem-other }
        [check-sidecar-cataloged-failed] Không thể kiểm tra sidecar { $problem-path } có được lập danh mục hay không: { $technical-details }
        [check-sidecar-ownership-failed] Không thể kiểm tra quyền sở hữu sidecar cho { $problem-path }: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } cũng được { $problem-other } dùng; hãy chọn mọi ảnh dùng chung nó
        [file-shared] { $problem-path } cũng được { $problem-other } dùng (ID danh mục { $problem-catalog-id }). Hãy chọn mọi bản sao ảo và tham chiếu trước khi di chuyển nó vào thùng rác
        [not-regular-file] { $problem-path } không phải là tệp thông thường
        [file-missing] { $problem-path } bị thiếu
        [file-inaccessible] Không thể truy cập { $problem-path }: { $technical-details }
        [check-shared-failed] Không thể kiểm tra { $problem-path } có được chia sẻ hay không: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } có nhiều hơn một đường dẫn trong kế hoạch xóa; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
        [same-file-check-failed] Không thể kiểm tra { $problem-path } và { $problem-other } có phải cùng một tệp không: { $technical-details }; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Hành động thùng rác cần chú ý
library-trash-report-text = Các ảnh thất bại vẫn ở trong thư viện. Các tệp đã di chuyển nằm trong thùng rác của hệ điều hành và Lumenark không thể hoàn tác
library-trash-failure = { $path }{ "\u000A" }Chi tiết kỹ thuật: { $problem-kind ->
    [refresh-failed] Các tệp đã được di chuyển nhưng làm mới thư viện thất bại: { $technical-details }
    [recheck-photo-failed] Không thể kiểm tra lại ảnh trước khi xử lý: { $technical-details }
    [changed-before-processing] Danh mục hoặc tệp đã đổi trước khi xử lý. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-changed-during-move] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [recheck-catalog-failed] Không thể kiểm tra lại danh mục trong khi các tệp được di chuyển: { $technical-details }. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [move-failed] Không thể di chuyển { $problem-path } vào thùng rác: { $technical-details }
    [catalog-changed-retry] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-remove-failed] Các tệp đã được di chuyển vào thùng rác nhưng gỡ các mục danh mục thất bại: { $technical-details }
    [same-file-as-companion] Ảnh gốc và tệp đi kèm của nó là cùng một tệp
    [compare-companion-failed] Không thể so sánh ảnh gốc và tệp đi kèm: { $technical-details }
    [inspect-sidecars-failed] Không thể kiểm tra sidecar cho { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } cũng được lập danh mục như ảnh { $problem-other }
    [check-sidecar-cataloged-failed] Không thể kiểm tra sidecar { $problem-path } có được lập danh mục hay không: { $technical-details }
    [check-sidecar-ownership-failed] Không thể kiểm tra quyền sở hữu sidecar cho { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } cũng được { $problem-other } dùng; hãy chọn mọi ảnh dùng chung nó
    [file-shared] { $problem-path } cũng được { $problem-other } dùng (ID danh mục { $problem-catalog-id }). Hãy chọn mọi bản sao ảo và tham chiếu trước khi di chuyển nó vào thùng rác
    [not-regular-file] { $problem-path } không phải là tệp thông thường
    [file-missing] { $problem-path } bị thiếu
    [file-inaccessible] Không thể truy cập { $problem-path }: { $technical-details }
    [check-shared-failed] Không thể kiểm tra { $problem-path } có được chia sẻ hay không: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } có nhiều hơn một đường dẫn trong kế hoạch xóa; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
    [same-file-check-failed] Không thể kiểm tra { $problem-path } và { $problem-other } có phải cùng một tệp không: { $technical-details }; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Đã di chuyển vào thùng rác:{ $moved }
}
library-trash-see-report = Xem báo cáo
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Chi tiết kỹ thuật: { $problem-kind ->
    [refresh-failed] Các tệp đã được di chuyển nhưng làm mới thư viện thất bại: { $technical-details }
    [recheck-photo-failed] Không thể kiểm tra lại ảnh trước khi xử lý: { $technical-details }
    [changed-before-processing] Danh mục hoặc tệp đã đổi trước khi xử lý. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-changed-during-move] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [recheck-catalog-failed] Không thể kiểm tra lại danh mục trong khi các tệp được di chuyển: { $technical-details }. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [move-failed] Không thể di chuyển { $problem-path } vào thùng rác: { $technical-details }
    [catalog-changed-retry] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-remove-failed] Các tệp đã được di chuyển vào thùng rác nhưng gỡ các mục danh mục thất bại: { $technical-details }
    [same-file-as-companion] Ảnh gốc và tệp đi kèm của nó là cùng một tệp
    [compare-companion-failed] Không thể so sánh ảnh gốc và tệp đi kèm: { $technical-details }
    [inspect-sidecars-failed] Không thể kiểm tra sidecar cho { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } cũng được lập danh mục như ảnh { $problem-other }
    [check-sidecar-cataloged-failed] Không thể kiểm tra sidecar { $problem-path } có được lập danh mục hay không: { $technical-details }
    [check-sidecar-ownership-failed] Không thể kiểm tra quyền sở hữu sidecar cho { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } cũng được { $problem-other } dùng; hãy chọn mọi ảnh dùng chung nó
    [file-shared] { $problem-path } cũng được { $problem-other } dùng (ID danh mục { $problem-catalog-id }). Hãy chọn mọi bản sao ảo và tham chiếu trước khi di chuyển nó vào thùng rác
    [not-regular-file] { $problem-path } không phải là tệp thông thường
    [file-missing] { $problem-path } bị thiếu
    [file-inaccessible] Không thể truy cập { $problem-path }: { $technical-details }
    [check-shared-failed] Không thể kiểm tra { $problem-path } có được chia sẻ hay không: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } có nhiều hơn một đường dẫn trong kế hoạch xóa; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
    [same-file-check-failed] Không thể kiểm tra { $problem-path } và { $problem-other } có phải cùng một tệp không: { $technical-details }; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Lưu chỉnh sửa và siêu dữ liệu vào sidecar
library-save-sidecars-hint = Tạo hoặc cập nhật tệp XMP cạnh mỗi ảnh. Các ứng dụng khác có thể đọc xếp hạng, từ khóa, tiêu đề và hơn thế từ nó. Chỉnh sửa được bao gồm nhưng chỉ Lumenark hiểu chúng
library-reimport-sidecars = Nhập lại siêu dữ liệu từ sidecar…
library-error-find-sidecar-changes = Không thể tìm thay đổi cho sidecar: { $technical-details }
library-error-write-sidecars = Không thể ghi sidecar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar chưa được ghi, xem cài đặt
   *[other] { $count } sidecar chưa được ghi, xem cài đặt
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar có siêu dữ liệu khác chưa được ghi đè, xem cài đặt
   *[other] { $count } sidecar có siêu dữ liệu khác chưa được ghi đè, xem cài đặt
}
library-error-sidecars-save-edits = Sidecar không được lưu vì lưu chỉnh sửa thất bại: { $technical-details }
library-status-saving-sidecars = Đang lưu sidecar…
library-error-save-sidecars = Không thể lưu sidecar: { $technical-details }
library-status-sidecars-saved = Sidecar: { $saved } đã lưu{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } không có gì để lưu
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } không được lưu vì bản sao ảo không có sidecar
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } có siêu dữ liệu khác chưa được ghi đè
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } thất bại
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Ghi đè sidecar của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
library-overwrite-text = Các tệp này chứa xếp hạng, từ khóa, tiêu đề hoặc chỉnh sửa không có trong thư viện. Các giá trị chuẩn đó có thể bị mất nếu bạn ghi đè các tệp. Để giữ chúng, hãy hủy và nhập lại siêu dữ liệu trước. Chỉnh sửa của các ứng dụng khác vẫn ở trong tệp. Bình luận không rõ hoặc mới hơn vẫn chặn ghi đè; hãy nhập lại chúng rõ ràng để các chuỗi có thể được ghép.
action-overwrite = Ghi đè
library-error-overwrite-sidecars = Không thể ghi đè sidecar: { $technical-details }
library-overwrite-sidecars-question = Ghi đè các sidecar?
library-overwrite-sidecars-text = Xếp hạng, từ khóa, tiêu đề và các giá trị chuẩn khác chỉ có trong các tệp này có thể bị mất. Chỉnh sửa của các ứng dụng khác vẫn ở trong tệp. Bình luận không rõ hoặc mới hơn vẫn chặn ghi đè và yêu cầu nhập lại rõ ràng để các chuỗi có thể được ghép.
library-reimport-question = Nhập lại siêu dữ liệu từ sidecar?
library-reimport-text = Siêu dữ liệu chuẩn trong thư viện, như xếp hạng và từ khóa, được thay bằng những gì trong sidecar XMP. Không thể hoàn tác. Chỉnh sửa chỉ được thay nếu Lumenark đã ghi chúng và chúng nằm trong lịch sử. Bình luận được ghép theo ID và bản sửa đổi ổn định thay vì bị thay; các phong bì bình luận không đọc được được báo cáo và không được nhập một phần.
action-reimport = Nhập lại
library-reimport-preview-question = Nhập lại { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
library-reimport-preview-text = Siêu dữ liệu chuẩn và tùy chỉnh được thay bằng lần nhập lại này. Bình luận được ghép theo ID và bản sửa đổi ổn định nên các mục chỉ có ở một bên vẫn tồn tại; một phong bì không đọc được được báo cáo mà không nhập một phần các mục của nó. Hãy xem lại các ánh xạ phát triển từ bên ngoài và mọi vấn đề tương thích. Các ánh xạ từ bên ngoài đã xác nhận chỉ đổi các điều khiển toàn cục tương ứng; các chỉnh sửa phát triển không liên quan và XMP từ bên ngoài được giữ nguyên.
library-error-preview-reimport = Không thể xem trước nhập lại: { $technical-details }
library-error-reimport = Không thể nhập lại siêu dữ liệu: { $technical-details }
library-status-reimport = Siêu dữ liệu: { $replaced } đã nhập lại{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } không có sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } không có chỉnh sửa, vốn thuộc về một bản sao đã gỡ
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } ánh xạ phát triển từ bên ngoài
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } có bình luận chưa được nhập
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } thất bại
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Đồ thị gốc của Lumenark được ưu tiên hơn các cài đặt từ bên ngoài.
library-sidecar-custom-metadata = Siêu dữ liệu tùy chỉnh
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Phong bì siêu dữ liệu tùy chỉnh không hợp lệ
    [unsupported-version] Phiên bản siêu dữ liệu tùy chỉnh không được hỗ trợ
    [invalid-definition] Định nghĩa trường tùy chỉnh không hợp lệ
    [unsupported-definition] Định nghĩa trường tùy chỉnh không được hỗ trợ
    [definition-conflict] Định nghĩa trường tùy chỉnh xung đột
    [duplicate-field] Trường tùy chỉnh trùng lặp
   *[invalid-value] Giá trị trường tùy chỉnh không hợp lệ
}
library-sidecar-comments-not-imported = Bình luận chưa được nhập: { $reason }
library-sidecar-assumed-process = giả định Process 2012
library-sidecar-unknown-process = không rõ
library-sidecar-mapping-summary = { $source } — ánh xạ v{ $mapping-version }, process { $process }. Ánh xạ tham số không đảm bảo đồng nhất pixel.
library-sidecar-not-read = Sidecar chưa được đọc
library-sidecar-settings-text = Ghi sidecar XMP cạnh các ảnh
library-sidecar-settings-hint = Các ứng dụng khác có thể đọc xếp hạng, từ khóa, tiêu đề và hơn thế từ chúng. Chỉnh sửa được bao gồm nhưng chỉ Lumenark hiểu chúng. Việc này cũng tạo tệp cho các ảnh đã có trong thư viện.
library-sidecar-naming = Tên của tệp mới
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Đang ghi sidecar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } ảnh không tìm thấy. Kết nối ổ đĩa của chúng để ghi các sidecar.
   *[other] { $count } ảnh không tìm thấy. Kết nối ổ đĩa của chúng để ghi các sidecar.
}
library-sidecar-not-written = Chưa ghi
library-sidecar-unread-title = Chứa siêu dữ liệu không có trong thư viện
library-sidecar-unread-hint = Để giữ nó, hãy chọn các ảnh trong thư viện và nhập lại siêu dữ liệu của chúng.
action-try-again = Thử lại
library-sidecar-overwrite = Ghi đè…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Phản hồi mới từ album: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}
library-error-feedback-ask = Không thể hỏi phản hồi của các album: { $technical-details }
library-error-feedback-store = Không thể lưu một thay đổi: { $technical-details }
library-status-feedback-hidden = Khách xem không còn thấy nó nữa
library-status-feedback-shown = Khách xem lại thấy nó
library-error-feedback-change-visible = Không thể đổi những gì khách xem thấy: { $technical-details }
library-error-feedback-change-visible-not-found = Không thể đổi những gì khách xem thấy: Hub không thể làm điều này: Hub không biết nó
library-status-feedback-one-new = Một bình luận hoặc xếp hạng mới trong album của bạn
library-status-feedback-new = { $count } bình luận hoặc xếp hạng mới trong album của bạn
library-error-feedback-store-gallery = Không thể lưu phản hồi của một album: { $technical-details }
library-error-feedback-read = Không thể đọc phản hồi của các album: { $technical-details }
library-error-feedback-store-seen = Không thể lưu những gì bạn đã xem: { $technical-details }
library-status-feedback-busy = Lumenark đang hỏi Hub. Thử lại sau một lát
library-status-feedback-connect-hub = Kết nối với Hub trước, trong Cài đặt ở trang Cộng tác
library-feedback-from-galleries = Từ album
library-feedback-average = ★ { $average } từ { $count } khách xem
action-use = Dùng
library-feedback-use-hint = Tự bạn cho ảnh như vậy
library-feedback-used-hint = Ảnh đã có như vậy từ bạn
library-feedback-visitor = Khách xem
library-feedback-author-hint = “{ $author }”, khách xem của album “{ $gallery }”, { $time }
library-feedback-new-badge = Mới
library-feedback-gallery = Album “{ $gallery }”
library-feedback-hidden = Đã ẩn
action-show-again = Hiện lại
library-feedback-show-again-hint = Mọi khách xem của album lại thấy nó
action-hide = Ẩn
library-feedback-hide-hint = Không khách xem nào của album còn thấy nó

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Bạn không còn truy cập “{ $name }” nữa. Nó vẫn ở trên máy này đến khi bạn xóa nó
library-status-received-changes = Đã nhận thay đổi của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} trong “{ $name }”
library-status-removed-for-everyone = Ai đó đã gỡ { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} cho mọi người. Các tệp nằm trong thùng rác
library-error-read-shared-projects = Không thể đọc các dự án chia sẻ: { $technical-details }
library-error-shared-not-synced = Các dự án chia sẻ chưa được đồng bộ: { $technical-details }
library-shared-removed-by = { $by } đã gỡ ảnh này khỏi dự án chia sẻ
library-shared-removed-note = Nó vẫn ở trên máy này. Những gì bạn làm với nó không được gửi cho người khác.
library-shared-removed-hint = Các chỉnh sửa, xếp hạng và mô tả được chia sẻ của nó đã được đặt lại
library-shared-bring-back = Lấy lại chỉnh sửa
library-shared-remove-here = Gỡ ở đây luôn…
library-shared-newer-edits = Ai đó đã chỉnh sửa ảnh này bằng phiên bản Lumenark mới hơn. Cập nhật Lumenark để xem. Đến lúc đó, các chỉnh sửa của bạn vẫn ở trên máy này.
library-error-bring-edits-back = Không thể lấy lại các chỉnh sửa: { $technical-details }
library-status-edits-back = Các chỉnh sửa đã trở lại. Bạn có thể hoàn tác chúng trong lịch sử
library-shared-limits-view = Bạn chỉ được xem ảnh này của dự án chia sẻ. Để chỉnh sửa, hãy tạo một bản sao ảo mà người khác không thấy hoặc hỏi chủ dự án để được cấp quyền.
library-shared-limits-comment = Bạn được bình luận về ảnh này của dự án chia sẻ và xếp hạng nó. Để chỉnh sửa, hãy tạo một bản sao ảo mà người khác không thấy hoặc hỏi chủ dự án để được cấp quyền.
library-note-for-others-delete =  Những người khác có dự án chia sẻ được thông báo và các tệp họ nhận được chuyển vào thùng rác của họ.
library-note-for-others-keep =  Những người khác có dự án chia sẻ được thông báo và tệp của họ cũng được giữ.
library-error-retry-sync = Không thể thử lại: { $technical-details }
library-sign-synced = Đã chia sẻ, đã đồng bộ
library-sign-busy = Đã chia sẻ, đang đồng bộ
library-sign-off = Đã chia sẻ, ngoại tuyến
library-sign-attention = Đã chia sẻ, cần chú ý
library-sign-ended = Bạn không còn truy cập dự án này nữa. Nó vẫn ở trên máy này đến khi bạn xóa nó
library-sign-conflict-one = Bạn và người khác đã đổi cùng một giá trị. Nhấp để quyết định
library-sign-conflicts = Bạn và những người khác đã đổi cùng { $count } giá trị. Nhấp để quyết định
library-sign-refused = { $count ->
    [one] Hub đã không chấp nhận một thay đổi
   *[other] Hub đã không chấp nhận { $count } thay đổi
}
library-sign-too-new = Ai đó đã chỉnh sửa ảnh bằng phiên bản Lumenark mới hơn. Cập nhật nó để xem chúng
library-sign-hub-off = Lumenark Hub đang tắt hoặc dự án này nằm trên một Hub khác{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Một ảnh hoặc thư mục đang chờ được gửi" }
   *[many] { ". " }{ $waiting } ảnh hoặc thư mục đang chờ được gửi
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Một ảnh hoặc thư mục đang chờ được gửi" }
   *[many] { ". " }{ $waiting } ảnh hoặc thư mục đang chờ được gửi
}
library-sign-trash-problem = Ai đó đã gỡ ảnh cho mọi người nhưng { $problem-kind ->
    [refresh-failed] Các tệp đã được di chuyển nhưng làm mới thư viện thất bại: { $technical-details }
    [recheck-photo-failed] Không thể kiểm tra lại ảnh trước khi xử lý: { $technical-details }
    [changed-before-processing] Danh mục hoặc tệp đã đổi trước khi xử lý. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-changed-during-move] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [recheck-catalog-failed] Không thể kiểm tra lại danh mục trong khi các tệp được di chuyển: { $technical-details }. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [move-failed] Không thể di chuyển { $problem-path } vào thùng rác: { $technical-details }
    [catalog-changed-retry] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-remove-failed] Các tệp đã được di chuyển vào thùng rác nhưng gỡ các mục danh mục thất bại: { $technical-details }
    [same-file-as-companion] Ảnh gốc và tệp đi kèm của nó là cùng một tệp
    [compare-companion-failed] Không thể so sánh ảnh gốc và tệp đi kèm: { $technical-details }
    [inspect-sidecars-failed] Không thể kiểm tra sidecar cho { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } cũng được lập danh mục như ảnh { $problem-other }
    [check-sidecar-cataloged-failed] Không thể kiểm tra sidecar { $problem-path } có được lập danh mục hay không: { $technical-details }
    [check-sidecar-ownership-failed] Không thể kiểm tra quyền sở hữu sidecar cho { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } cũng được { $problem-other } dùng; hãy chọn mọi ảnh dùng chung nó
    [file-shared] { $problem-path } cũng được { $problem-other } dùng (ID danh mục { $problem-catalog-id }). Hãy chọn mọi bản sao ảo và tham chiếu trước khi di chuyển nó vào thùng rác
    [not-regular-file] { $problem-path } không phải là tệp thông thường
    [file-missing] { $problem-path } bị thiếu
    [file-inaccessible] Không thể truy cập { $problem-path }: { $technical-details }
    [check-shared-failed] Không thể kiểm tra { $problem-path } có được chia sẻ hay không: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } có nhiều hơn một đường dẫn trong kế hoạch xóa; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
    [same-file-check-failed] Không thể kiểm tra { $problem-path } và { $problem-other } có phải cùng một tệp không: { $technical-details }; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
   *[raw] { $technical-details }
}
library-sign-waiting-files = Đã chia sẻ. Đang chờ tệp của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} từ máy tính khác
library-sign-synced-time = Đã chia sẻ. Mọi thứ đã được đồng bộ{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", lần cuối lúc " }{ $time }
}
library-sign-syncing = Đã chia sẻ. Đang đồng bộ{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Một ảnh hoặc thư mục đang chờ được gửi" }
   *[many] { ". " }{ $waiting } ảnh hoặc thư mục đang chờ được gửi
}

# Library awaited-photo previews.
library-awaited-video-short = Không có trên máy này
library-awaited-video-long = Video này nằm trên máy tính khác. Chỉ bản xem trước của ảnh được chia sẻ trong dự án này
library-awaited-no-file-short = Tệp chưa có ở đây
library-awaited-no-file-long = Tệp nằm trên máy tính khác. Nó đến khi Lumenark được mở ở đó
library-awaited-outdated-short = Đang chờ bản xem trước mới
library-awaited-outdated-long = Ai đó đã chỉnh sửa ảnh này sau khi bản xem trước được tạo. Bản mới đến khi Lumenark được mở trên máy có ảnh gốc
library-awaited-preview-short = Xem trước
library-awaited-preview-original-long = Ảnh gốc đang trên đường đến. Bạn có thể chỉnh sửa ảnh khi nó đến đây
library-awaited-preview-only-long = Chỉ bản xem trước được chia sẻ trong dự án này. Bạn có thể xếp hạng và mô tả ảnh nhưng không được chỉnh sửa

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Của bạn
    [edit] Bạn được chỉnh sửa
    [comment-and-rate] Bạn được bình luận và xếp hạng
   *[view] Bạn được xem
}
library-connect-hub = Kết nối với Hub trước, trong Cài đặt ở trang Cộng tác
library-connect-hub-page = Kết nối với Hub trước, trong Cài đặt ở trang Cộng tác.
library-shared-projects-title = Dự án chia sẻ
library-shared-on-this-computer = Trên máy này
library-shared-none-can-share = Không có. Để chia sẻ một dự án, chọn “Chia sẻ…” trong menu của nó.
library-shared-none-cannot-share = Không có. Để tham gia một dự án, nhập mã lời mời.
library-waiting-for-hub = Đang chờ Hub…
library-shared-too-large = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} không thể được gửi vì Hub không nhận tệp có kích thước này
library-shared-show-photos = Hiện ảnh
library-shared-decide = Quyết định…
library-shared-delete-received = Xóa tệp đã nhận…
library-shared-keep-normal = Giữ thành dự án thường…
library-shared-keep-only-here = Chỉ giữ ở đây
library-shared-keep-only-here-hint = Không gửi các thay đổi Hub đã không chấp nhận. Người khác không thấy chúng
library-shared-only-in-hub = Chỉ trong Hub
library-shared-none-other = Không có. Các dự án bạn chia sẻ hoặc tham gia trên máy tính khác xuất hiện ở đây.
library-shared-add-to-computer = Thêm vào máy này
library-shared-join-with-code = Tham gia bằng mã
library-shared-code-hint = Mã của lời mời
library-shared-join = Tham gia
library-share-question = Chia sẻ “{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} cùng với chỉnh sửa, xếp hạng, từ khóa, mô tả, vị trí và bình luận của chúng được gửi đến { $server }, và các thay đổi sau đó cũng vậy. Bất kỳ ai chạy Hub này đều có thể thấy chúng.
library-share-send-originals = Gửi tệp gốc
library-share-originals-hint = Người khác có thể chỉnh sửa ảnh và thấy mọi chỉnh sửa ngay lập tức.
library-share-previews-hint = Người khác chỉ nhận ảnh nhỏ hơn, mà họ có thể xếp hạng và mô tả.
library-share-files-hint = Tệp được gửi khi Lumenark đang mở trên máy này.
action-share = Chia sẻ
library-stop-sharing-question = Dừng chia sẻ?
library-stop-sharing-text = Nó trở thành dự án thường trên máy này, với mọi ảnh và chỉnh sửa. Các thay đổi chưa được gửi chỉ ở lại đây.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Ảnh gốc của { $without ->
        [one] { $without } ảnh
       *[other] { $without } ảnh
    } không có trên máy này. Chúng sẽ không đến nữa và sau đó không có bản xem trước của chúng.
}
library-stop-sharing-accept = Dừng chia sẻ
library-stop-for-everybody = Cho mọi người
library-stop-for-everybody-hint = Người khác giữ những gì họ có nhưng không nhận thêm thay đổi.
library-leave-question = Rời khỏi dự án?
library-leave-text = Bạn không nhận thêm thay đổi nào trên bất kỳ máy tính nào của bạn. Chủ sở hữu có thể mời bạn lại. Các thay đổi của bạn chưa được gửi chỉ ở lại đây.
action-leave = Rời khỏi
library-leave-delete-received = Xóa những gì tôi đã nhận
library-leave-delete-hint = Tệp của người khác vào thùng rác và ảnh của họ cùng chỉnh sửa của bạn về chúng bị gỡ khỏi thư viện. Bạn không thể hoàn tác điều đó trong Lumenark. Ảnh bạn đã thêm được giữ.
library-leave-keep-hint = Nó trở thành dự án thường trên máy này, với mọi ảnh và chỉnh sửa.
library-delete-received-question = Xóa tệp đã nhận?
library-delete-received-text = Tệp của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} từ người khác vào thùng rác. Ảnh và chỉnh sửa của bạn về chúng bị gỡ khỏi thư viện. Bạn không thể hoàn tác điều đó trong Lumenark. Ảnh bạn đã thêm được giữ.
library-keep-normal-question = Giữ nó thành dự án thường?
library-keep-normal-text = Mọi ảnh và chỉnh sửa được giữ. Nó không còn được kết nối với dự án chia sẻ nữa.
action-keep = Giữ
library-status-project-shared = “{ $name }” đã được chia sẻ
library-error-share-project = Không thể chia sẻ dự án: { $technical-details }
library-status-project-not-shared = Dự án không còn được chia sẻ trên máy này nữa
library-error-stop-sharing = Không thể dừng chia sẻ: { $technical-details }
library-status-project-already-here = Dự án này đã có trên máy này
library-status-receiving-project = Đang nhận “{ $name }”
library-error-add-project = Không thể thêm dự án: { $technical-details }
library-error-leave-project = Không thể rời khỏi dự án: { $technical-details }
library-status-moving-received-files = Đang di chuyển tệp đã nhận vào thùng rác…
library-error-delete-received-files = Không thể xóa các tệp đã nhận: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} không thể xóa và vẫn ở trong thư viện: { $problem-kind ->
    [refresh-failed] Các tệp đã được di chuyển nhưng làm mới thư viện thất bại: { $technical-details }
    [recheck-photo-failed] Không thể kiểm tra lại ảnh trước khi xử lý: { $technical-details }
    [changed-before-processing] Danh mục hoặc tệp đã đổi trước khi xử lý. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-changed-during-move] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [recheck-catalog-failed] Không thể kiểm tra lại danh mục trong khi các tệp được di chuyển: { $technical-details }. Các mục của nó được giữ; không có tệp nào khác được di chuyển
    [move-failed] Không thể di chuyển { $problem-path } vào thùng rác: { $technical-details }
    [catalog-changed-retry] Danh mục đã đổi trong khi các tệp được di chuyển. Các mục của nó được giữ; hãy thử lại hành động thùng rác
    [catalog-remove-failed] Các tệp đã được di chuyển vào thùng rác nhưng gỡ các mục danh mục thất bại: { $technical-details }
    [same-file-as-companion] Ảnh gốc và tệp đi kèm của nó là cùng một tệp
    [compare-companion-failed] Không thể so sánh ảnh gốc và tệp đi kèm: { $technical-details }
    [inspect-sidecars-failed] Không thể kiểm tra sidecar cho { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } cũng được lập danh mục như ảnh { $problem-other }
    [check-sidecar-cataloged-failed] Không thể kiểm tra sidecar { $problem-path } có được lập danh mục hay không: { $technical-details }
    [check-sidecar-ownership-failed] Không thể kiểm tra quyền sở hữu sidecar cho { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } cũng được { $problem-other } dùng; hãy chọn mọi ảnh dùng chung nó
    [file-shared] { $problem-path } cũng được { $problem-other } dùng (ID danh mục { $problem-catalog-id }). Hãy chọn mọi bản sao ảo và tham chiếu trước khi di chuyển nó vào thùng rác
    [not-regular-file] { $problem-path } không phải là tệp thông thường
    [file-missing] { $problem-path } bị thiếu
    [file-inaccessible] Không thể truy cập { $problem-path }: { $technical-details }
    [check-shared-failed] Không thể kiểm tra { $problem-path } có được chia sẻ hay không: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } có nhiều hơn một đường dẫn trong kế hoạch xóa; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
    [same-file-check-failed] Không thể kiểm tra { $problem-path } và { $problem-other } có phải cùng một tệp không: { $technical-details }; không tệp nào được di chuyển cho các đơn vị bị ảnh hưởng
   *[raw] { $technical-details }
}
library-status-removed-others = Đã gỡ { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} của người khác khỏi máy này
library-status-changes-stay-here = Các thay đổi này chỉ ở lại trên máy này
library-error-keep-changes = Không thể giữ các thay đổi: { $technical-details }
library-error-store-project-settings = Không thể lưu cài đặt của dự án: { $technical-details }
library-member-rights = { $rights ->
    [view] Xem
    [comment-and-rate] Bình luận và xếp hạng
    [edit] Chỉnh sửa
   *[owner] Chủ sở hữu
}
library-member-rights-hint = { $rights ->
    [view] Họ thấy ảnh với mọi chỉnh sửa và nhận các tệp.
    [comment-and-rate] Họ cũng có thể viết bình luận, cho sao và đặt nhãn màu.
   *[edit] Họ có thể đổi mọi thứ và cũng thêm, gỡ ảnh.
}
library-members-owner-only = Chỉ chủ sở hữu dự án mới được mời và gỡ người.
library-members-delete-files = Xóa tệp cho mọi người
library-members-delete-files-hint = Nếu ai đó gỡ một ảnh khỏi dự án, tệp mà người khác đã nhận vào thùng rác của họ. Tệp họ tự thêm luôn được giữ, và ảnh có thay đổi chưa được gửi cũng vậy. Nếu không có tùy chọn này, tệp đã nhận không bao giờ bị xóa.
library-members-header = Thành viên
action-refresh = Làm mới
library-members-nobody = Không ai khác có quyền truy cập.
library-members-since = từ { $date }
library-members-remove = Gỡ…
library-members-invite = Mời ai đó
library-members-no-permissions = Phiên bản Hub này không có quyền hạn nên mọi người bạn mời đều có thể đổi mọi thứ. Cập nhật Hub để chọn họ được làm gì.
library-members-they-can = Họ được
library-members-create-code = Tạo mã
library-members-invitation-text = Cho một người, với quyền “{ $rights }”. Nó hoạt động thêm { $minutes } phút nữa.
library-members-invitation-hint = Họ cũng cần địa chỉ của Hub. Họ nhập cả hai trong Cài đặt, ở trang Cộng tác, hoặc chỉ mã trong “Dự án chia sẻ” nếu họ đã dùng Hub này.
library-members-title = Những người trong “{ $name }”
library-members-remove-question = Gỡ { $name } khỏi dự án?
library-members-remove-text = Họ không nhận thêm thay đổi nào trên bất kỳ máy tính nào của họ. Tệp và chỉnh sửa họ đã nhận vẫn ở với họ và không ai có thể lấy lại.
library-conflict-field = { $field ->
    [edits] Chỉnh sửa
    [rating] Xếp hạng
    [color] Nhãn màu
    [flag] Cờ
    [title] Tiêu đề
    [caption] Chú thích
    [creator] Tác giả
    [copyright] Bản quyền
    [location] Vị trí
    [capture-time] Thời gian chụp
    [custom] Trường tùy chỉnh
    [name] Tên
   *[value] Giá trị
}
library-conflict-value-none = Không có
library-conflict-value-rating = { $value } trên 5 sao
library-conflict-value-rejected = Đã loại
library-conflict-value-picked = Đã chọn
library-conflict-value-removed = Đã gỡ
library-conflicts-title = Được đổi bởi bạn và người khác
library-conflicts-text = Bạn và người khác đã đổi các giá trị này cùng lúc. Ảnh của bạn giữ giá trị của bạn đến khi bạn quyết định và người khác giữ giá trị của họ.
library-conflicts-keep-mine = Giữ tất cả của tôi…
library-conflicts-use-theirs = Dùng tất cả của họ…
library-conflicts-field-of = { $field } của { $name }
library-conflicts-you = Bạn
library-conflicts-keep-mine-button = Giữ của tôi
library-conflicts-use-theirs-button = Dùng của họ
library-conflicts-use-all-question = Dùng { $count } giá trị của người khác?
library-conflicts-keep-all-question = Giữ { $count } giá trị của bạn?
library-conflicts-use-all-text = Giá trị của bạn được thay. Chỉnh sửa của bạn vẫn nằm trong lịch sử của ảnh nhưng xếp hạng, nhãn và mô tả của bạn không thể lấy lại.
library-conflicts-keep-all-text = Chúng thay các giá trị của người khác trên mọi máy tính. Chỉnh sửa vẫn nằm trong lịch sử của ảnh.
library-conflicts-use-for-all = Dùng cho tất cả
library-error-read-conflicts = Không thể đọc những gì bạn phải quyết định: { $technical-details }
library-error-store-decision = Không thể lưu quyết định của bạn: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Chưa bắt đầu nhập
    [running] Đang nhập
    [interrupted] Nhập bị gián đoạn
    [failed] Nhập thất bại
    [cancelled] Đã dừng nhập
   *[completed] Đã nhập xong
}: { $added } đã thêm{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG được kết hợp với RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } đã có trong thư viện
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } được tìm lại
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } đã thay
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } có sidecar XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } ở định dạng khác bị bỏ qua
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } thất bại
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } chưa gỡ khỏi nguồn
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } có ánh xạ phát triển từ bên ngoài
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } còn lại
}

import-report-title = Báo cáo nhập

import-report-not-imported = Chưa được nhập

import-report-not-removed = Đã nhập nhưng vẫn còn trên máy ảnh hoặc thẻ

import-report-failed-sidecars = Đã nhập không có sidecar XMP

import-report-comment-issues = Đã nhập không có bình luận (siêu dữ liệu chuẩn được giữ)

import-report-foreign-edits-title = Đã phát hiện chỉnh sửa của các ứng dụng khác

import-report-foreign-edits-description = Các trường toàn cục được hỗ trợ được nhập khi có thể. XMP từ bên ngoài vẫn nằm trong tệp.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}

import-report-develop-title = Tương thích phát triển từ bên ngoài

import-report-develop-summary = { $image } — { $source } (ánh xạ v{ $mapping-version }, process { $process-kind ->
    [version] { $process }
    [assumed-2012] giả định Process 2012
   *[unknown] không rõ
})

import-report-develop-counts = { $mapped } đã ánh xạ, { $changed } đã đổi; { $applied ->
    [applied] đã áp dụng
   *[not-applied] chưa áp dụng
}

status-importing-photos = Đang nhập ảnh…

status-import-stopping = Đang dừng…

import-action-stop = Dừng nhập
import-stop-question = Dừng tác vụ nhập này?
import-stop-text = { $done } trên { $total } tệp đã xong. Ảnh đã được nhập vẫn ở trong thư viện và bạn có thể tiếp tục với các ảnh còn lại sau. Việc nhập tiếp tục đến khi bạn quyết định.
import-stop-decline = Tiếp tục nhập

import-progress = { $done } trên { $total }

import-job-problem = { $state ->
    [pending] Chưa bắt đầu nhập
    [running] Đang nhập
    [interrupted] Nhập bị gián đoạn
    [failed] Nhập thất bại
    [cancelled] Đã dừng nhập
   *[completed] Đã nhập xong
}: { $technical-details }

error-import-not-finished = Việc nhập chưa hoàn tất: { $technical-details }

error-import-history-read = Không thể đọc các lần nhập gần nhất: { $technical-details }

error-import-history = Không thể cập nhật lịch sử nhập: { $technical-details }

import-interrupted = Một tác vụ nhập đã bị gián đoạn

import-left-to-import = { $count ->
    [one] { $count } ảnh còn lại để nhập
   *[other] { $count } ảnh còn lại để nhập
}

import-action-show = Hiện

import-action-continue = Tiếp tục

import-action-continue-import = Tiếp tục nhập

import-continue-hint = Nhập phần còn lại với cùng lựa chọn

import-interrupted-count = { $count ->
    [one] { $count } tác vụ nhập đã bị gián đoạn
   *[other] { $count } tác vụ nhập đã bị gián đoạn
}

import-history-title = Lịch sử nhập

import-history-preserved = Ảnh vẫn ở trong thư viện nếu bạn gỡ một lần nhập khỏi danh sách này.

import-history-empty = Chưa có lần nhập nào

import-history-running = Đang nhập. Thanh trạng thái hiển thị tiến trình

import-history-unreadable = Không thể đọc các mục này

import-action-retry-failed = Thử lại các tệp thất bại

import-retry-hint = Nhập lại các tệp thất bại, ví dụ sau khi bạn dọn chỗ trên đĩa

import-action-show-report = Hiện báo cáo

import-report-hint = Liệt kê các tệp có vấn đề

import-action-remove = Gỡ

import-remove-hint = Quên lần nhập này. Ảnh vẫn ở trong thư viện

import-wait-finished = Đợi đến khi lần nhập hiện tại hoàn tất

import-dropped-files = { $count ->
    [one] 1 tệp đã thả
   *[other] { $count } tệp đã thả
}

import-drop-mixed = Thả tệp hoặc một thư mục duy nhất để nhập chúng

import-none = Không có

import-button = Nhập { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } ảnh
   *[other] { $photos } ảnh
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
   *[both] { $photos ->
    [one] { $photos } ảnh
   *[other] { $photos } ảnh
} và { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bỏ qua { $skipped }
}

import-folder-in-library = Thư mục trong thư viện

import-create-folder-inside = Tạo thư mục mới bên trong nó

import-create-folder = Tạo thư mục mới

import-folder-name-hint = Tên của thư mục

import-missing-select-photos = Chọn ảnh để nhập trước

import-missing-destination = Chọn thư mục cho ảnh trước

import-missing-folder-name = Nhập tên cho thư mục mới trước

import-from = Từ

import-folder-with-photos = Thư mục có ảnh

import-memory-card = Thẻ nhớ: { $name }

import-camera = Máy ảnh: { $name }

import-looking-for-devices = Đang tìm máy ảnh và thẻ nhớ…

import-no-devices = Không có máy ảnh hoặc thẻ nhớ nào được kết nối.

import-search-again = Tìm lại

import-include-subfolders = Gồm cả thư mục con

import-create-source-folders = Tạo các thư mục của nguồn

import-only-new-photos = Chỉ ảnh mới

import-only-show-new-photos = Chỉ hiện ảnh mới

import-all-formats = Mọi định dạng

import-select-all = Chọn tất cả

import-select-none = Bỏ chọn tất cả

import-photo-size-hint = Kích thước của ảnh

import-compare-library = So sánh { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} với thư viện…

import-compare-library-hint = Thư viện có thể đã có các ảnh này. Chọn bỏ qua chúng, thay ảnh trong thư viện hoặc giữ cả hai

import-filter-shown = Hiện { $shown } trên { $all }, đã chọn { $selected }

import-comparing-library = Đang so sánh với thư viện: { $checked } trên { $all }

import-looking-similar = Đang tìm ảnh tương tự: còn { $count }

import-library-not-compared = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} của thư viện chưa được so sánh

import-unsupported-count = Ở định dạng khác: { $count }

import-exports-left-out = Thư mục có bản xuất, không hiển thị: { $count }

import-exports-left-out-hint = Bản xuất của dự án không phải ảnh để nhập. Chọn chính thư mục đó để nhập chúng.

import-unreadable-folders = Thư mục không thể đọc: { $count }

import-not-read = Chưa đọc

import-looking-for-photos = Đang tìm ảnh…

import-choose-source = Chọn một máy ảnh hoặc một thư mục có ảnh.

import-no-photos = Không có ảnh nào ở đây.

import-no-filter-match = Không ảnh nào khớp với bộ lọc.

import-compare-with-library = So sánh với thư viện

import-compare-with-similar-new = So sánh với ảnh mới tương tự

import-compare-with-similar-new-ellipsis = So sánh với ảnh mới tương tự…

import-compare-with-library-ellipsis = So sánh với thư viện…

import-choose = Chọn…

import-combine-raw-jpeg = Kết hợp RAW và JPEG

import-combine-raw-jpeg-hint = Một tệp RAW và một tệp JPEG hoặc HEIC cùng tên trong cùng thư mục trở thành một ảnh. Lumenark chỉnh sửa tệp RAW và giữ tệp kia cùng với nó

import-include-videos = Gồm cả video

import-include-videos-hint = Video nhận xếp hạng, từ khóa và thư mục như ảnh. Chúng mở trong trình phát mặc định của hệ thống

import-look-for-similar = Tìm ảnh tương tự

import-look-for-similar-hint = So sánh giao diện ảnh mới với các ảnh của thư viện, ví dụ để tìm bản sao nhỏ hơn. Thao tác đọc hoàn toàn mỗi ảnh nên mất lâu hơn. Ảnh tương tự được nhập trừ khi bạn quyết định khác

import-similar-library-hint = Ảnh tương tự chỉ được tìm thấy nếu thư viện đã được so sánh trước. Dùng “Tìm ảnh tương tự…” trong Thư viện cho việc đó

import-similar-disabled-camera = Không dùng cho máy ảnh vì bản xem trước của chúng quá nhỏ

import-leave-files = Để chúng ở nguyên vị trí

import-camera-copy-disabled-hint = Ảnh trên máy ảnh hoặc thẻ nhớ phải được sao chép vì nó không phải lúc nào cũng được kết nối

import-copy-to-folder = Sao chép chúng vào một thư mục

import-source-stays = Nguồn được giữ nguyên

import-move-to-folder = Di chuyển chúng vào một thư mục

import-move-hint = Mỗi ảnh bị xóa khỏi nguồn sau khi kiểm tra bản sao của nó

import-destination-folder = Thư mục cho ảnh

import-by-date = Dùng thư mục con cho năm, tháng và ngày

import-back-to-library-hint = Về thư viện (Esc)

import-folder-missing = Thư mục này không tồn tại: { $path }

import-project-folder = Trong thư mục trên đĩa của dự án

import-project-folder-hint = Được đề xuất vì các ảnh dành cho dự án này. Tệp đã có trong thư mục của nó giữ nguyên vị trí. Lựa chọn khác chỉ có hiệu lực lần này.

import-new-photos = Ảnh mới

import-preset = Thiết lập sẵn

import-edits = Chỉnh sửa

import-keywords = Từ khóa

import-keywords-example-hint = Khách hàng X, Địa điểm/Ý

import-keywords-separator-hint = Cách nhau bằng dấu phẩy. Dấu / đưa một từ khóa vào trong từ khóa khác

import-metadata = Siêu dữ liệu

import-template-deleted = Một mẫu đã bị xóa

import-custom-template-hint = Điền các trường tùy chỉnh mà ảnh chưa có giá trị

import-same-as-previous = Giống ảnh trước

import-previous-edits-hint = Các điều chỉnh của nó, không có lớp, bản sửa và cắt

import-no-develop-presets = Lưu thiết lập sẵn trong Phát triển để chọn chúng ở đây

import-only-watched-folder = Chỉ cho thư mục được theo dõi

import-delete = Xóa

import-delete-preset-hint = Thư viện không thay đổi

import-save-ellipsis = Lưu…

import-save-preset-hint = Lưu các lựa chọn bên dưới để dùng lại

import-preset-name-hint = Tên thiết lập sẵn

import-action-save = Lưu

import-action-replace = Thay thế

import-save-presets-error = Không thể lưu thiết lập sẵn: { $technical-details }

import-edits-as-imported = Như khi được nhập

import-edits-from-library = Những gì của ảnh trong thư viện

import-choice-name = { $choice ->
    [skip] Bỏ qua
    [replace] Thay thế
    [keep-both] Giữ cả hai
   *[undecided] Chưa quyết định
}

import-choice-description = { $choice ->
    [skip] Chỉ giữ ảnh trong thư viện
    [replace] Dùng tệp mới, với chỉnh sửa và xếp hạng của thư viện
   *[keep-both] Nhập tệp mới thành một ảnh khác
}

import-badge = { $kind ->
    [replaces] Thay thế
    [keep-both] Giữ cả hai
    [keep] Giữ
    [in-library] Trong thư viện
    [same-shot] Cùng lần chụp trong thư viện
    [similar-in-library] Tương tự trong thư viện
    [similar-new] Ảnh mới tương tự
    [sharpest] Nét hơn
    [stays] Giữ nguyên
   *[similar] Tương tự
}

import-review-title = { $side ->
    [new-file] Tệp mới
    [in-library] Trong thư viện
    [stays] Giữ nguyên
   *[similar] Tương tự
}

import-facts-label = { $field ->
    [name] Tên
    [pixels] Pixel
    [file-size] Kích thước tệp
    [taken] Đã chụp
    [folder] Thư mục
   *[edits] Chỉnh sửa
}

import-edits-text = { $state ->
    [edited] Đã chỉnh sửa
   *[not-edited] Chưa chỉnh sửa
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bản sao ảo { $variant }
}

import-loading = Đang tải…

import-only-small-preview = Chỉ bản xem trước nhỏ, đến khi nó được nhập

import-all-photos = Tất cả ảnh

import-back-to-all-photos-hint = Về tất cả ảnh (Esc)

import-previous-photo-hint = Ảnh trước (phím mũi tên trái)

import-next-photo-hint = Ảnh tiếp (phím mũi tên phải)

import-review-similar-look = Trông giống nhau. Đây có thể là bản sao hoặc ảnh khác của cùng chủ thể

import-review-same-shot = Cùng tên và thời gian nhưng tệp khác

import-review-camera-same = Cùng tên, kích thước và thời gian

import-review-identical = Các tệp giống hệt nhau

import-copy-number = Bản sao { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Phím { $number }
    [replace] Tệp trước không bị xóa. Bản sao ảo cũng dùng tệp mới. Phím { $number }
   *[keep-both] Ảnh trong thư viện không thay đổi. Phím { $number }
}

import-choice-disabled-hint = Thư viện có tệp này như JPEG của một ảnh RAW, hoặc chỉ một trong hai là tệp RAW. Cùng chỉnh sửa sẽ không khớp

import-use-choice-for-all = Dùng “{ $choice ->
    [skip] Bỏ qua
    [replace] Thay thế
   *[keep-both] Giữ cả hai
}” cho tất cả { $count } ảnh { $kind ->
    [identical] giống hệt
   *[matching] khớp
}

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Bỏ qua: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Thay thế: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Giữ cả hai: { $keep-both }
}

import-watch-folder-with-new-photos = Thư mục có ảnh mới

import-watch-combine-hint = Tệp RAW và JPEG của một lần chụp trở thành một ảnh

import-watch-show-each-large = Hiện từng ảnh mới ở kích thước lớn

import-watch-description = Ảnh mới trong thư mục này được nhập ngay. Chọn thư mục nơi phần mềm của máy ảnh lưu ảnh.

import-watch-folder-to-watch = Thư mục để theo dõi

import-watch-import-existing = Nhập các ảnh đã có ở đó

import-watch-missing-folder = Chọn thư mục để theo dõi trước

import-watch-title = Theo dõi một thư mục

import-watch-start = Bắt đầu theo dõi

import-watching = Đang theo dõi { $folder }

import-watching-without-exports = Đang theo dõi { $folder }, không có bản xuất của dự án

import-watch-session-ended = Phiên đã kết thúc: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} đã được thêm

import-watch-stopped = Đã dừng theo dõi thư mục: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} đã được thêm

import-watch-internal-error = Đã dừng theo dõi thư mục: đã có lỗi nội bộ

import-watch-new-photos = Ảnh mới: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}

import-watch-stop = Dừng theo dõi

import-watch-show-new-photos = Hiện ảnh mới

import-watch-show-new-photos-hint = Hiện từng ảnh mới ở kích thước lớn khi Thư viện đang mở

import-watch-not-imported = { $count } chưa được nhập

import-watch-retry-hint = Đã thử lại tự động

import-watch-unavailable = Thư mục được theo dõi không có sẵn

import-watch-session-count = { $name }: { $count } mới

import-watch-folder-count = Đang theo dõi { $name }: { $count } mới

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Thư mục cho mọi phiên
import-tether-subfolders = { $subfolders ->
    [none] Không có thư mục con
    [by-hour] Một thư mục con cho mỗi giờ
   *[by-shot-number] Một thư mục con cho mỗi 100 lần chụp
}
import-tether-missing-library = Cài libgphoto2 trước
import-tether-missing-session-name = Nhập tên cho phiên trước
import-tether-missing-folder = Chọn nơi lưu ảnh trước
import-tether-install-macos = Cài nó bằng Homebrew: brew install libgphoto2
import-tether-install-linux = Cài gói libgphoto2 (Fedora) hoặc libgphoto2-6 (Debian và Ubuntu)
import-tether-library-missing = Điều khiển máy ảnh cần thư viện miễn phí libgphoto2, nhưng không tìm thấy nó.
import-tether-error-library-missing = libgphoto2 chưa được cài: { $technical-details }
import-tether-error-in-use = Chương trình khác đang dùng máy ảnh. Đóng các chương trình hiển thị ảnh của nó
import-tether-error-disconnected = Đã mất kết nối với máy ảnh
import-tether-error-busy = Máy ảnh đang bận
import-tether-error-not-supported = Máy ảnh không hỗ trợ điều này
import-tether-check-again = Kiểm tra lại
import-tether-watch-works = “Theo dõi một thư mục…” hoạt động mà không cần nó.
import-tether-description = Ảnh của một phiên được lưu trong thư mục riêng và được nhập.
import-tether-session-label = Phiên
import-tether-session-name-hint = Tên của phiên
import-tether-save-folder-in = Lưu thư mục của nó trong
import-tether-session-exists = Phiên này đã tồn tại và được tiếp tục.
import-tether-session-title = Phiên chụp kết nối
import-tether-start-session = Bắt đầu phiên
import-tether-next-photos-title = Ảnh tiếp theo
import-tether-next-photos-description = Các ảnh tiếp theo của phiên này nhận được gì khi chúng được nhập.
import-tether-use-for-next = Dùng cho ảnh tiếp theo
import-tether-setting-name = { $kind ->
    [shutter-speed] Tốc độ màn trập
    [aperture] Khẩu độ
    [iso] ISO
    [exposure-compensation] Bù phơi sáng
    [white-balance] Cân bằng trắng
    [focus-mode] Chế độ lấy nét
   *[storage] Lưu ảnh trên
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Nét
   *[storage] Lưu trên
}
import-tether-setting-fixed-hint = { $name }, do máy ảnh chọn
import-tether-storage-choice = { $storage ->
    [internal-ram] Chỉ máy này
   *[memory-card] Cả thẻ nhớ
}
import-tether-capturing = Đang chụp…
import-tether-capture = Chụp
import-tether-take-photo = Chụp một ảnh
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware không rõ
import-tether-live-view = Xem trực tiếp
import-tether-connecting = Đang kết nối…
import-tether-disconnect = Ngắt kết nối
import-tether-session-ellipsis = Phiên chụp kết nối…
import-tether-button-hint = Điều khiển máy ảnh được kết nối bằng USB và nhập ảnh của nó ngay
import-tether-session-started = Đã bắt đầu “{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Đang lưu các ảnh cuối…
import-tether-connect-hint = Kết nối máy ảnh bằng cáp USB và bật nó.
import-tether-connect-camera = Kết nối { $model }
import-tether-next-photos-hint = Chọn chỉnh sửa và từ khóa mà các ảnh tiếp theo nhận
import-tether-next-photos-ellipsis = Ảnh tiếp theo…
import-tether-end-session = Kết thúc phiên
import-tether-live-view-of = Xem trực tiếp của { $model }
import-tether-close-live-view = Đóng xem trực tiếp

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Nhóm ảnh tương tự
import-stacks-toggle-hint = Hiện các ảnh mới trông giống nhau thành một. Tất cả được nhập trừ khi bạn quyết định khác
import-groups-decided = { $groups ->
    [one] { $groups } nhóm, { $decided } đã quyết định
   *[other] { $groups } nhóm, { $decided } đã quyết định
}
import-groups-review = Xem lại nhóm…
import-groups-review-hint = So sánh ảnh mới tương tự cạnh nhau và chọn ảnh nào để nhập
# Short labels on a small photo.
import-stack-identical = Tệp giống hệt
import-stack-burst = Chụp liên tiếp · { $seconds } s
import-stack-same-time = Cùng thời gian
import-stack-similar = Tương tự
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } tệp giống hệt
   *[other] { $count } tệp giống hệt
}
import-stack-title-burst = { $count ->
    [one] Chụp liên tiếp · { $count } ảnh trong { $seconds } s
   *[other] Chụp liên tiếp · { $count } ảnh trong { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } ảnh tương tự cùng thời gian
   *[other] { $count } ảnh tương tự cùng thời gian
}
import-stack-title-similar = { $count ->
    [one] { $count } ảnh tương tự
   *[other] { $count } ảnh tương tự
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } trên { $count }
import-stack-library = { $count } tương tự trong thư viện
import-stack-open-hint = Nhấp để hiện tất cả
import-stack-close-hint = Nhấp để ẩn lại
import-stack-compare = So sánh…
import-stack-compare-hint = So sánh các ảnh này cạnh nhau (phím cách)
import-stack-keep-all = Giữ tất cả
import-stack-keep-all-hint = Nhập tất cả, cả tệp giống hệt, và không tìm thấy chúng cùng nhau nữa
import-stack-collapse = Thu gọn
import-stack-collapse-hint = Hiện chúng thành một nhóm lại (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Tốt nhất đến giờ
import-group-number = Nhóm { $number } trên { $total }
import-group-counts = { $kept } đã giữ · { $skipped } đã bỏ qua · { $undecided } chưa quyết định
import-group-previous-hint = Nhóm trước (phím mũi tên lên)
import-group-next-hint = Nhóm tiếp (phím mũi tên xuống)
import-group-skip = Bỏ qua
import-group-skip-text = Không nhập ảnh bên phải
import-group-skip-hint = Tệp giữ nguyên vị trí
import-group-keep = Giữ
import-group-keep-text = Nhập cả hai và không tìm thấy chúng cùng nhau nữa
import-group-keep-hint = Ảnh chưa có quyết định cũng được nhập nhưng Thư viện tìm lại chúng
import-group-better = Tốt hơn
import-group-better-text = So sánh các ảnh còn lại với ảnh bên phải
import-group-better-hint = Nó trở thành ảnh tốt nhất đến giờ. Bạn quyết định về ảnh trước đó sau
import-group-undecided = Chưa quyết định
import-group-skip-rest = Bỏ qua phần còn lại
import-group-skip-rest-hint = Chỉ nhập ảnh tốt nhất của nhóm này và những ảnh bạn đã giữ
import-group-keep-rest = Giữ phần còn lại
import-group-keep-rest-hint = Giữ mọi ảnh của nhóm này mà bạn chưa quyết định
import-group-undo = Hoàn tác
import-group-undo-hint = Lấy lại quyết định cuối (Ctrl+Z hoặc Cmd+Z trên Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Nét hơn
import-sharpest-hint = Rõ ràng nét hơn các ảnh khác của nhóm này. Tự kiểm tra khuôn mặt vì nền nét cũng được tính
import-group-identical-hint = Chỉ một trong các tệp này được nhập trừ khi bạn giữ thêm
import-groups-all-decided = Bạn đã quyết định về mọi nhóm
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Look
develop-tab-light = Ánh sáng
develop-tab-color = Màu
develop-tab-detail = Chi tiết
develop-tab-mask = Mặt nạ
develop-tab-lens = Ống kính
develop-tab-crop = Cắt
develop-tab-history = Lịch sử
develop-tab-looks-help = Hồ sơ máy ảnh, look và thiết lập sẵn
develop-tab-light-help = Phơi sáng, độ tương phản và đường cong
develop-tab-color-help = Cân bằng trắng, độ bão hòa, đen trắng, màu đơn và phối màu
develop-tab-detail-help = Làm nét, giảm nhiễu, da mịn, vignette và hạt
develop-tab-mask-help = Độ mờ đục, chế độ hòa trộn và vùng của lớp đã chọn
develop-tab-lens-help = Sửa méo, viền màu và góc tối
develop-tab-crop-help = Cắt, làm thẳng, sửa phối cảnh, xoay hoặc lật ảnh
develop-tab-history-photo-help = Ảnh chụp nhanh, các bước chỉnh sửa và thông tin ảnh

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Thông tin
develop-info-file = Tệp
develop-info-format = Định dạng
develop-info-size = Kích thước
develop-info-cropped = Đã cắt
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Vùng sáng đến { $stops } stop trên trắng
develop-info-taken = Đã chụp
develop-info-camera = Máy ảnh
develop-info-lens = Ống kính
develop-info-focal-length = Tiêu cự
develop-info-aperture = Khẩu độ
develop-info-iso = ISO
develop-info-shutter = Màn trập
develop-info-location = Vị trí
develop-info-focus-area = Vùng lấy nét
develop-info-focus-distance = Khoảng cách lấy nét

# Develop history panel chrome.
develop-history-snapshot-name-hint = Tên ảnh chụp nhanh
develop-history-new-snapshot = Ảnh chụp nhanh mới
develop-history-rename-snapshot = Đổi tên ảnh chụp nhanh
develop-history-snapshots-section = Ảnh chụp nhanh
develop-history-steps-section = Bước

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Chưa chỉnh sửa
develop-history-first-edits = Chỉnh sửa đầu tiên
develop-history-back = Về một bước trước
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } thay đổi
   *[other] { $count } thay đổi
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Hồ sơ máy ảnh
develop-history-part-ai-noise-removal = Khử nhiễu AI
develop-history-part-repair = Sửa
develop-history-part-lens-correction = Hiệu chỉnh ống kính
develop-history-part-crop = Cắt
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Giảm nhiễu
    [skin] Da
    [white-balance] Cân bằng trắng
    [light] Ánh sáng
    [curves] Đường cong
    [mixer] Trộn màu
    [black-white] Đen & trắng
    [color] Màu
    [grading] Phối màu
    [sharpening] Làm nét
    [vignette] Vignette
   *[grain] Hạt
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Phơi sáng
    [brightness] Độ sáng
    [contrast] Độ tương phản
    [highlights] Vùng sáng
    [shadows] Vùng tối
    [whites] Trắng
   *[blacks] Đen
}
# { $name } is the raw look name.
develop-history-part-look = Look “{ $name }”
develop-history-part-no-look = Không look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Thêm “{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Thêm { $count } lớp
   *[other] Thêm { $count } lớp
}
develop-history-part-layer-removed-one = Xóa “{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Xóa { $count } lớp
   *[other] Xóa { $count } lớp
}
develop-history-part-layers-changed = Lớp
develop-history-part-layer-one = Lớp “{ $name }”
develop-history-part-layer-order = Thứ tự lớp

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Lớp
develop-variant-original = Gốc
develop-variant-copy = Bản sao { $number }
develop-variant-new-copy = Bản sao ảo mới
develop-variant-new-copy-hint = Chỉnh sửa cùng ảnh theo cách khác. Tệp không được sao chép
develop-status-variant-created = Đã tạo bản sao ảo { $number }
develop-error-variant-create = Không thể tạo bản sao ảo: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Đang hiện: Gốc
   *[copy] Đang hiện: Bản sao { $number }
}
develop-error-variant-open = Không thể mở bản sao: { $technical-details }
develop-error-histogram = Không thể tính histogram: { $technical-details }
develop-no-photo-open = Không có ảnh nào được mở
develop-background-title = Nền
develop-background-hint = Đổi toàn bộ ảnh. Thêm một lớp để đổi một phần của nó.
develop-dust-repair-count = { $count ->
    [one] { $count } bản sửa
   *[other] { $count } bản sửa
}
develop-error-preview-update = Không thể cập nhật bản xem trước: { $technical-details }
develop-error-preview-before-update = Không thể cập nhật trước khi xem trước: { $technical-details }
develop-error-mask-edit = Không thể sửa mặt nạ: { $technical-details }
develop-status-no-mixer-color = Không có màu nào để đổi. Nhấp vào thứ gì đó ít xám hơn
develop-error-mixer-color-pick = Không thể chọn màu trộn: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Đã chọn Đỏ trong trộn màu
    [orange] Đã chọn Cam trong trộn màu
    [yellow] Đã chọn Vàng trong trộn màu
    [green] Đã chọn Xanh lá trong trộn màu
    [aqua] Đã chọn Xanh ngọc trong trộn màu
    [blue] Đã chọn Xanh dương trong trộn màu
    [purple] Đã chọn Tím trong trộn màu
   *[magenta] Đã chọn Hồng cánh sen trong trộn màu
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Ảnh này trông khác ở nơi nó được chỉnh sửa. Không có trên máy này: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Chọn xám
develop-wb-pick-gray-hint = Nhấp vào thứ gì đó trong ảnh lẽ ra phải xám
develop-wb-kelvin = Kelvin
develop-wb-presets = Thiết lập sẵn:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Ban ngày
    [cloudy] Nhiều mây
    [shade] Bóng râm
    [tungsten] Đèn vonfram
    [fluorescent] Đèn huỳnh quang
    [flash] Đèn flash
   *[other] { $name }
}
develop-wb-temperature = Nhiệt độ
develop-wb-tint = Sắc thái
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Đỏ
    [green] Xanh lá
   *[blue] Xanh dương
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Gỡ điểm
develop-curve-remove-point-hint = Nhấp vào đường cong để thêm hoặc chọn một điểm
develop-mixer-not-used-bw = Không dùng trong đen trắng
develop-sharpening-amount = Mức
develop-sharpening-radius = Bán kính
develop-sharpening-threshold = Ngưỡng
develop-sharpening-hint = Bán kính: kích thước của chi tiết. Ngưỡng: bỏ qua nhiễu và vùng mịn.
develop-noise-luminance = Độ chói
develop-noise-keep-detail = Giữ chi tiết
develop-noise-color = Màu
develop-skin-smoothness = Độ mịn
develop-skin-even-color = Màu đều
develop-skin-keep-pores = Giữ lỗ chân lông
develop-skin-size = Kích thước
develop-skin-hint = Cho một lớp chọn da. Màu đều: làm yếu vùng đỏ. Kích thước: của chỗ gồ ghề lớn nhất trong ảnh, khoảng bề rộng của một mụn.
develop-vignette-amount = Mức
develop-vignette-midpoint = Điểm giữa
develop-vignette-roundness = Độ tròn
develop-vignette-feather = Độ mềm
develop-vignette-hint = Điểm giữa: khoảng cách từ tâm. Độ tròn: bên trái là hình chữ nhật, bên phải là hình tròn. Độ mềm: mức độ mềm của cạnh.
develop-grain-amount = Mức
develop-grain-size = Kích thước
develop-grain-roughness = Độ thô
develop-grain-hint = Phóng to 100% để đánh giá. Ảnh nhỏ hiển thị ít hơn.
develop-color-vibrance = Độ sống động
develop-color-saturation = Độ bão hòa
develop-slider-reset-hint = Nhấp đúp để đặt lại

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Đỏ
    [orange] Cam
    [yellow] Vàng
    [green] Xanh lá
    [aqua] Xanh ngọc
    [blue] Xanh dương
    [purple] Tím
   *[magenta] Hồng cánh sen
}
develop-pick-from-photo = Chọn từ ảnh
develop-mixer-pick-hint = Nhấp vào một màu trong ảnh để chọn nó ở đây
develop-mixer-hue = Sắc độ
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Trái: thêm { $before ->
    [red] đỏ
    [orange] cam
    [yellow] vàng
    [green] xanh lá
    [aqua] xanh ngọc
    [blue] xanh dương
    [purple] tím
   *[magenta] hồng cánh sen
}. Phải: thêm { $after ->
    [red] đỏ
    [orange] cam
    [yellow] vàng
    [green] xanh lá
    [aqua] xanh ngọc
    [blue] xanh dương
    [purple] tím
   *[magenta] hồng cánh sen
}.
develop-mixer-saturation = Độ bão hòa
develop-mixer-luminance = Độ chói
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Vùng tối
    [midtones] Vùng trung
   *[highlights] Vùng sáng
}
develop-grading-wheel-hint = Kéo trong bánh xe để thêm một màu. Nhấp đúp để gỡ nó
develop-grading-hue = Sắc độ
develop-grading-saturation = Độ bão hòa
develop-grading-luminance = Độ chói
develop-grading-blending = Hòa trộn
develop-grading-balance = Cân bằng
develop-grading-hint = Hòa trộn: mức độ các tông chồng lấn. Cân bằng: bên trái tính nhiều tông như vùng tối, bên phải như vùng sáng.
develop-bw-remove-color = Gỡ màu
develop-bw-remove-color-hint = Phối màu vẫn hoạt động, ví dụ cho sepia
develop-bw-filter = Bộ lọc
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Không có
    [yellow] Vàng
    [orange] Cam
    [red] Đỏ
    [green] Xanh lá
    [blue] Xanh dương
   *[other] { $name }
}
develop-bw-filter-custom = Tùy chỉnh
develop-bw-filter-hint = Như một bộ lọc màu trước ống kính

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Nhấp vào một màu trong ảnh để chuyển dải đến đó
develop-hue-wheel-hint = Kéo dải đến các màu khác, các cạnh để làm nó rộng hơn và các đường cong để chọn mức bão hòa của màu.{ "\u000A" }Xám ở giữa. Nhấp ra ngoài để chuyển dải đến đó
develop-hue-hue = Sắc độ
develop-hue-width = Độ rộng
develop-hue-least-saturated = Ít bão hòa nhất
develop-hue-most-saturated = Bão hòa nhất
develop-hue-smoothness = Độ mịn
develop-error-hue-pick = Không thể chọn màu: { $technical-details }
develop-status-hue-gray = Đây là màu xám. Nhấp vào thứ gì đó có màu

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Không thể chọn cân bằng trắng: { $technical-details }
develop-status-grey-too-dark = Quá tối để thấy màu ở đó. Nhấp vào một màu xám sáng hơn
develop-status-grey-too-bright = Ở đó quá sáng nên màu bị mất. Nhấp vào một màu xám tối hơn
develop-status-grey-out-of-range = Màu này quá mạnh để trở thành xám. Cân bằng trắng đang ở giới hạn
develop-status-grey-set = Đã đặt cân bằng trắng
develop-grey-hint-too-dark = Quá tối
develop-grey-hint-too-bright = Quá sáng
develop-grey-hint-gray = Đã xám
develop-grey-hint-colorful = Quá nhiều màu
develop-grey-hint-click = Nhấp để làm xám

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Nhấp để chuyển giữa màu và độ sáng
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Nhấp để chuyển giữa màu và độ sáng{ "\u000A" }Bên phải vạch sáng: vùng sáng sáng hơn trắng, đến { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stop
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Vùng tối
   *[highlights] Vùng sáng
} { $percent }
develop-histogram-clipping-shadows-hint = Vùng tối: phần ảnh bị mất chi tiết ở ít nhất một kênh màu
develop-histogram-clipping-highlights-hint = Vùng sáng: phần ảnh bị mất chi tiết ở ít nhất một kênh màu
develop-histogram-clipping-highlights-hdr-hint = Vùng sáng: phần ảnh sáng hơn màn hình này có thể hiển thị

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Khử nhiễu AI
develop-denoise-toggle-hint = Cho ảnh chụp với ít ánh sáng. Một mạng nơ-ron trên máy này khử nhiễu và giữ chi tiết. Ảnh không được gửi đi đâu
develop-denoise-amount = Mức
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Đang khử nhiễu… { $percent }%
develop-error-denoise = Không thể khử nhiễu: { $technical-details }
develop-status-denoise-fallback = Đã khử nhiễu không có card đồ họa, chậm hơn ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Làm sáng và làm tối
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Làm sáng
   *[burn] Làm tối
}
develop-dodge-burn-dodge-hint = Làm các phần của ảnh sáng hơn
develop-dodge-burn-burn-hint = Làm các phần của ảnh tối hơn
develop-dodge-burn-change-label = Thay đổi
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Mọi tông
    [shadows] Vùng tối
    [midtones] Vùng trung
   *[highlights] Vùng sáng
}
develop-dodge-burn-tones-hint = Phần nào phản ứng, theo độ sáng của chúng trong ảnh chưa chỉnh sửa
develop-dodge-burn-hint = Tô lại một chỗ để làm nó mạnh hơn. Alt gỡ bớt một phần.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Hồ sơ mới từ bảng màu…
develop-chart-new-profile-hint = Tạo hồ sơ cho máy ảnh từ ảnh của một bảng màu 24 ô, như Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Không tìm thấy bảng màu. Di chuyển các góc đến các ô của nó
develop-error-chart-search = Không thể tìm bảng màu: { $technical-details }
develop-chart-title = Hồ sơ từ bảng màu
develop-chart-searching = Đang tìm bảng…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Chênh lệch màu trung bình trong ảnh này: { $before } khi không có và { $after } khi có hồ sơ
develop-chart-difference-hint = Đo trên 24 ô với cân bằng trắng đã sửa (CIEDE2000). Khoảng 1 thì khó thấy
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Cân bằng trắng của máy ảnh không khớp với ánh sáng này. Nếu bạn đặt nó trong máy ảnh và chụp lại, chênh lệch có thể là { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Bảng không ở vị trí này. Di chuyển các góc đến các ô của 24 ô màu
    [too-bright] ⚠ Ô trắng quá sáng để đo. Chụp ảnh với ít phơi sáng hơn
    [too-dark] ⚠ Bảng quá tối. Chụp ảnh với nhiều phơi sáng hơn
    [unusable] ⚠ Không hồ sơ nào khớp với các màu này. Chụp ảnh trong ánh sáng đều không có phản chiếu
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Di chuyển các góc đến các ô của 24 ô màu
develop-chart-name = Tên
develop-chart-set-wb = Đặt cân bằng trắng
develop-chart-set-wb-hint = Làm các ô xám thành xám trong ảnh này
develop-chart-set-exposure = Đặt phơi sáng
develop-chart-set-exposure-hint = Cho các ô xám ánh sáng mà chúng phản chiếu, 18% cho xám trung
develop-chart-make-profile = Tạo hồ sơ
develop-chart-find-again = Tìm lại
# { $name } is the raw made-profile name.
develop-chart-profile-made = Đã tạo hồ sơ “{ $name }”. Bạn có thể sao chép nó sang các ảnh khác trong ánh sáng này
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Không thể tạo hồ sơ: Bảng không ở vị trí này. Di chuyển các góc đến các ô của 24 ô màu
    [too-bright] Không thể tạo hồ sơ: Ô trắng quá sáng để đo. Chụp ảnh với ít phơi sáng hơn
    [too-dark] Không thể tạo hồ sơ: Bảng quá tối. Chụp ảnh với nhiều phơi sáng hơn
    [unusable] Không thể tạo hồ sơ: Không hồ sơ nào khớp với các màu này. Chụp ảnh trong ánh sáng đều không có phản chiếu
   *[other] Không thể tạo hồ sơ: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Không thể tạo hồ sơ: { $technical-details }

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
    [standard] Chuẩn
    [neutral] Trung tính
    [flat] Phẳng
    [linear] Tuyến tính
    [embedded] Từ ảnh
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Màu và độ tương phản khớp với máy ảnh
    [neutral] Ít tương phản hơn, với nhiều chi tiết hơn ở vùng tối và sáng
    [flat] Ít tương phản, làm điểm bắt đầu cho chỉnh sửa của bạn
    [linear] Ánh sáng như đã đo, trông tối
    [embedded] Hồ sơ mà máy ảnh hoặc ứng dụng khác đã lưu
   *[file] Một hồ sơ đã nhập
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Một hồ sơ đã nhập cho { $camera }
   *[any] Một hồ sơ đã nhập cho mọi máy ảnh
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Sao chép chỉnh sửa
develop-copy-edits-hint = Sao chép các điều chỉnh, look và hồ sơ máy ảnh của ảnh này. Không gồm lớp, cắt, hiệu chỉnh ống kính và bản sửa
develop-paste-edits = Dán chỉnh sửa
develop-paste-edits-hint = Dùng các điều chỉnh đã sao chép cho ảnh này
develop-paste-edits-disabled-hint = Sao chép chỉnh sửa của một ảnh khác trước
develop-paste-edits-hint-selection = Dùng chỉnh sửa đã sao chép cho mọi ảnh đã chọn
develop-paste-edits-disabled-hint-selection = Sao chép chỉnh sửa của một ảnh trước
develop-paste-repairs = Dán bản sửa
develop-use-preset-menu = Dùng thiết lập sẵn
develop-reset-edits = Đặt lại chỉnh sửa…
develop-camera-profile-menu = Hồ sơ máy ảnh
develop-camera-profile-disabled-hint = Chỉ ảnh RAW có hồ sơ máy ảnh
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Đã sao chép { $count ->
    [one] { $count } cài đặt
   *[other] { $count } cài đặt
}
develop-status-nothing-to-copy = Ảnh này không có điều chỉnh nào để sao chép
develop-error-copy-edits = Không thể sao chép các điều chỉnh: { $technical-details }
develop-status-nothing-to-paste = Không có gì để dán. Sao chép chỉnh sửa của một ảnh trước
develop-error-change-edits = Không thể đổi chỉnh sửa: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Đang kiểm tra hồ sơ máy ảnh cho { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}…
develop-error-check-profile = Không thể kiểm tra hồ sơ máy ảnh: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Đã dán { $settings ->
    [one] { $settings } cài đặt
   *[other] { $settings } cài đặt
} vào { $changed ->
    [one] { $changed } ảnh
   *[other] { $changed } ảnh
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } ảnh
       *[other] { $unfit } ảnh
    } không thể dùng hồ sơ máy ảnh
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}
develop-status-profile-used = Đã dùng hồ sơ máy ảnh “{ $name }” cho { $changed ->
    [one] { $changed } ảnh
   *[other] { $changed } ảnh
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } ảnh
       *[other] { $unfit } ảnh
    } không thể dùng hồ sơ máy ảnh
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}
develop-status-preset-used = Đã dùng “{ $name }” cho { $changed ->
    [one] { $changed } ảnh
   *[other] { $changed } ảnh
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } ảnh
       *[other] { $unfit } ảnh
    } không thể dùng hồ sơ máy ảnh
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}
develop-status-reset = Đã đặt lại { $changed ->
    [one] { $changed } ảnh
   *[other] { $changed } ảnh
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } ảnh
       *[other] { $unfit } ảnh
    } không thể dùng hồ sơ máy ảnh
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Không có gì thay đổi. Ảnh đã trông như vậy
   *[nonzero] Không có gì thay đổi. { $unfit ->
        [one] { $unfit } ảnh
       *[other] { $unfit } ảnh
    } không thể dùng hồ sơ máy ảnh
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Đặt lại chỉnh sửa của { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}?
develop-reset-text = Các điều chỉnh, lớp, cắt và bản sửa bị gỡ. Lịch sử của mỗi ảnh trong Phát triển giữ các chỉnh sửa trước.
develop-reset-accept = Đặt lại chỉnh sửa

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Thiết lập sẵn
develop-save-as-preset = Lưu thành thiết lập sẵn…
develop-save-as-preset-hint = Lưu các điều chỉnh và look cho các ảnh khác
develop-save-as-preset-disabled-hint = Ảnh này không có điều chỉnh nào để lưu
develop-rename-or-delete = Đổi tên hoặc xóa…
develop-no-presets = Không có thiết lập sẵn đã lưu
develop-save-preset-title = Lưu thành thiết lập sẵn
develop-preset-name-hint = Tên
develop-preset-replace-warning = Thao tác này thay thiết lập sẵn có cùng tên
develop-action-save = Lưu
develop-action-replace = Thay thế
develop-action-rename = Đổi tên
develop-action-delete = Xóa
develop-action-close = Đóng
develop-action-import = Nhập…
develop-action-export = Xuất…
develop-action-export-all = Xuất tất cả…
# { $name } is the raw preset name.
develop-status-preset-saved = Đã lưu thiết lập sẵn “{ $name }”
# { $name } is the raw new preset name.
develop-status-preset-renamed = Đã đổi tên thiết lập sẵn thành “{ $name }”
develop-status-preset-name-taken = Đã có thiết lập sẵn với tên này
develop-error-preset-rename = Không thể đổi tên thiết lập sẵn: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Đã xóa thiết lập sẵn “{ $name }”
develop-error-import-presets-save = Không thể lưu thiết lập sẵn nhập: { $technical-details }
develop-error-presets-save = Không thể lưu các thiết lập sẵn: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } cài đặt
   *[other] { $count } cài đặt
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Không có gì được lưu
develop-rename-disabled-hint = Nhập một tên chưa được dùng

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Thêm mẫu lớp
develop-templates-menu = Mẫu
develop-templates-menu-hint = Dùng cùng các lớp trong nhiều ảnh
develop-no-templates = Chưa có mẫu nào
develop-save-as-template = Lưu thành mẫu…
develop-save-as-template-hint = Lưu các lớp với mặt nạ để dùng trong các ảnh khác
develop-save-as-template-disabled-hint = Ảnh này không có lớp
develop-manage-templates = Quản lý mẫu…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Thêm { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Mặt nạ này được vẽ cho một ảnh khác. Kiểm tra xem nó có khớp không
    [found-subject] Đã tìm lại điều này trong ảnh. Kiểm tra xem có đúng vùng không
   *[missing-subject] Không tìm thấy gì phù hợp trong ảnh này nên lớp bị ẩn. Chọn vùng của nó rồi hiện lớp
}.{ "\u000A" }Nhấp để gỡ dấu này.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Đã thêm { $added ->
    [one] { $added } lớp
   *[other] { $added } lớp
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } lớp không có vùng khớp bị ẩn
       *[other] { $missing } lớp không có vùng khớp bị ẩn
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Kiểm tra các mặt nạ được đánh dấu ⚠
}
develop-layer-templates-title = Mẫu lớp
# { $name } is the raw template name.
develop-status-template-saved = Đã lưu mẫu “{ $name }”
# { $name } is the raw new template name.
develop-status-template-renamed = Đã đổi tên mẫu thành “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Đã xóa mẫu “{ $name }”
develop-status-no-layers-to-save = Không có lớp nào để lưu
develop-error-template-save = Không thể lưu mẫu: { $technical-details }
develop-error-templates-save = Không thể lưu các mẫu: { $technical-details }
develop-error-templates-import = Không thể nhập mẫu lớp: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Đã nhập { $count ->
    [one] { $count } mẫu
   *[other] { $count } mẫu
} từ { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Xung đột đã được đổi tên; tên cuối: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Kiểm tra mặt nạ được đánh dấu ⚠ sau khi áp dụng
}
develop-status-template-gone = Một mẫu không còn được lưu nữa
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Đã xuất { $count ->
    [one] { $count } mẫu
   *[other] { $count } mẫu
} đến { $path }
develop-error-templates-export = Không thể xuất mẫu lớp: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Đang thêm “{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Đang thêm “{ $name }” vào { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}…
develop-error-add-layers = Không thể thêm các lớp: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Đã thêm lớp vào { $changed ->
    [one] { $changed } ảnh
   *[other] { $changed } ảnh
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Kiểm tra mặt nạ của { $check ->
        [one] { $check } ảnh
       *[other] { $check } ảnh
    } trong Phát triển, được đánh dấu ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Mẫu lớp
develop-save-template-title = Lưu lớp thành mẫu
develop-template-name-hint = Tên, như Chân dung
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Chỉ những lớp được chọn ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Toàn bộ ngăn xếp ({ $count })
develop-template-masks-note = Mặt nạ cũng được lưu. Chủ thể, người và bầu trời được tìm lại trong mỗi ảnh.
develop-template-replace-warning = Thao tác này thay mẫu có cùng tên

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Hiệu chỉnh ống kính
develop-lens-correct-hint = Tắt để so sánh. Các cài đặt được giữ.
develop-lens-profile-title = Hồ sơ
develop-lens-manual-title = Thủ công
develop-lens-reset = Đặt lại
develop-lens-fringes-title = Viền ở cạnh sáng
develop-lens-zoom-hint = Phóng to 100% để đánh giá.
develop-lens-applies-hint = Áp dụng cho toàn bộ ảnh, trước mọi lớp.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Méo
develop-lens-corners = Góc
develop-lens-red-cyan = Đỏ / Xanh lơ
develop-lens-blue-yellow = Xanh dương / Vàng
develop-lens-purple = Tím
develop-lens-green = Xanh lá
develop-lens-use-profile = Dùng hồ sơ ống kính
develop-lens-use-profile-hint = Từ Lensfun, một hồ sơ XML đã nhập hoặc chính ảnh
develop-lens-choose = Chọn ống kính…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Nhập hồ sơ ống kính Lensfun XML hoặc XML.GZ
develop-lens-source-database = Cơ sở dữ liệu
develop-lens-source-database-hint = Từ Lensfun hoặc từ một hồ sơ bạn đã nhập
develop-lens-source-embedded = Từ ảnh
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Được máy ảnh lưu trong ảnh
# { $name } is the raw detected lens name.
develop-lens-found = Đã tìm thấy: { $name }
develop-lens-photo-contains-profile = Ảnh chứa một hồ sơ.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Chắc chắn không tìm thấy: { $lens }
   *[unknown] Ảnh không chứa tên ống kính.
}
develop-lens-finished-photo-hint = Nhiều máy ảnh đã hiệu chỉnh ảnh hoàn chỉnh. Kiểm tra đường thẳng trước.
develop-lens-search-hint = Tìm kiếm, ví dụ: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (đã nhập)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Không tìm thấy ống kính
    [some] Đã tìm thấy { $count }
   *[capped] Hiện { $shown } trên { $count }
}
develop-lens-focal-length-hint = Tiêu cự
develop-lens-aperture-hint = Khẩu độ. Cần để sửa góc tối
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Ảnh không chứa thông tin này hoặc không ở dạng đã biết
   *[database] Chưa được đo cho ống kính này
}
develop-lens-remove-fringes = Gỡ viền màu
develop-error-lens-correction = Không thể dùng hiệu chỉnh ống kính này: { $technical-details }
develop-status-lens-profile-unusable = Không thể dùng hồ sơ ống kính này cho ảnh này
develop-error-lens-profiles-import = Không thể nhập hồ sơ ống kính: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Hồ sơ Lensfun XML
develop-status-lens-profile-already-imported = Tệp hồ sơ ống kính này đã được nhập
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Đã nhập { $added ->
    [one] { $added } mục hồ sơ ống kính
   *[other] { $added } mục hồ sơ ống kính
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; đã đổi tên " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; đã đổi tên " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; đã đổi tên " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; đã đổi tên " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, và { $more } nữa
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Hồ sơ máy ảnh
develop-look-profile-label-hint = Ánh sáng máy ảnh đo được trở thành màu như thế nào
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Hồ sơ không được dùng: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Dùng cho ảnh mới từ { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Màu
    [film] Phim
    [cinema] Điện ảnh
    [black-white] Đen trắng
   *[imported] Đã nhập
}
develop-look-empty-hint = Nhập bảng màu (.cube) để dùng chúng ở đây.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Bảng màu (.cube) và hồ sơ máy ảnh (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” không được dùng: { $technical-details }
develop-look-amount = Mức
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Không có
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Look
   *[some] Look: { $name }
}
develop-look-remove-from-list = Gỡ khỏi danh sách
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Gỡ “{ $name }” khỏi danh sách. Ảnh dùng nó được giữ nguyên và bạn có thể nhập lại nó
develop-error-look-previews = Không thể hiện các look: { $technical-details }
develop-error-look-list-store = Không thể lưu danh sách look: { $technical-details }
develop-error-look-import = Không thể nhập look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Đã nhập look “{ $name }”
    [profile-camera] Đã nhập hồ sơ “{ $name }” cho { $camera }
   *[profile] Đã nhập hồ sơ “{ $name }”
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Look và hồ sơ máy ảnh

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
develop-layers-add-menu = + Lớp
develop-layers-add-question = Nó nên đổi vùng nào?
develop-layers-whole-photo = Toàn bộ ảnh
develop-layers-add-menu-hint = Thêm một lớp với mọi điều chỉnh, cho toàn bộ ảnh hoặc một phần của nó
develop-layers-action-group = Nhóm
develop-layers-action-duplicate = Nhân bản
develop-layers-action-ungroup = Tách nhóm
develop-layers-save-as-template = Lưu thành mẫu…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Nhóm các lớp đã chọn
develop-layers-duplicate-hint = Nhân bản các lớp đã chọn
develop-layers-delete-hint = Xóa các lớp đã chọn
develop-layers-select-first-hint = Chọn một lớp trước
develop-layers-nodes-toggle = Nút
develop-layers-nodes-toggle-hint = Hiện các lớp và mặt nạ thành các nút được kết nối, để di chuyển mặt nạ giữa các lớp
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Điều chỉnh toàn bộ ảnh
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Hiện hoặc ẩn
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Hiện các lớp trong nhóm này
   *[expanded] Ẩn các lớp trong nhóm này
}
develop-layers-color-tag-hint = Đổi màu
develop-layers-move-down-hint = Di chuyển xuống
develop-layers-move-up-hint = Di chuyển lên
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Nhấp đúp để đổi tên, nhấp phải để xem thêm.{ "\u000A" }{ $modifiers }+click và Shift+click chọn nhiều lớp.
develop-layers-opacity = Độ mờ đục
develop-layers-blend-mode = Chế độ hòa trộn
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Nhóm với { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
develop-layers-add-for = Thêm một lớp cho

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Vùng
develop-layers-add-area-hint = Thêm một vùng vào mặt nạ của lớp này
develop-layers-show-mask = Hiện mặt nạ
develop-layers-show-mask-hint = Tô vùng được che màu đỏ. Lớp không có thay đổi nào luôn hiển thị nó
develop-layers-whole-photo-mask-note = Lớp đổi toàn bộ ảnh.
develop-layers-edit-mask-hint = Sửa mặt nạ này
develop-layers-remove-hint = Gỡ
develop-layers-feather = Độ mềm
develop-layers-edge-smoothness = Độ mịn cạnh
develop-layers-edge-smoothness-hint = Bỏ qua nhiễu và kết cấu mịn trong dải sáng và màu
develop-layers-density = Mật độ
develop-layers-invert = Đảo
develop-layers-linear-gradient-note = Kéo các tay nắm trên ảnh. Hiệu ứng đầy đủ bắt đầu từ màu xanh lá.
develop-layers-radial-gradient-note = Kéo các tay nắm trên ảnh: xanh lá di chuyển, đỏ đổi kích thước, xanh dương xoay.
develop-layers-brush-paint = Vẽ
develop-layers-brush-paint-hint = Thêm vào mặt nạ
develop-layers-brush-erase = Xóa
develop-layers-brush-erase-hint = Gỡ khỏi mặt nạ (hoặc giữ Alt khi vẽ)
develop-layers-brush-clear = Xóa hết
develop-layers-darkest = Tối nhất
develop-layers-brightest = Sáng nhất
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Độ mịn
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Chọn từ ảnh
develop-layers-pick-luminance-hint = Nhấp vào ảnh để chọn độ sáng ở đó
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Được chọn theo màu. Nếu thiếu gì, vẽ thêm một khung bằng công cụ Chủ thể hoặc tô bằng cọ.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Nếu thiếu hoặc thừa, thêm một cọ.
develop-layers-brush-size = Kích thước
develop-layers-brush-hardness = Độ cứng
develop-layers-brush-strength = Độ mạnh
develop-layers-pen-pressure = Lực bút
develop-layers-brush-note = Kéo trên ảnh để vẽ. [ và ] đổi kích thước.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Nhấp để gỡ
develop-areas-pick-color-hint = Nhấp vào một màu trong ảnh. Shift+click thêm một màu khác
develop-areas-tolerance = Dung sai
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG của máy ảnh
    [before] Trước
    [guides] Vẽ đường dọc theo các cạnh lẽ ra phải dọc hoặc ngang
    [repair] Nhấp vào một đốm hoặc mắt đỏ hoặc tô lên nó
    [brush-dodge] Tô để làm sáng hơn. Alt lấy lại
    [brush-burn] Tô để làm tối hơn. Alt lấy lại
    [brush] Vẽ. Alt xóa
    [linear] Kéo từ hiệu ứng đầy đủ đến nơi nó kết thúc
    [radial] Kéo từ tâm ra cạnh
    [luminance] Nhấp vào độ sáng để chọn
    [range-color] Nhấp vào màu để chọn. Shift+click thêm một màu khác
    [hue] Nhấp vào một màu hoặc chọn nó trong bánh xe màu
    [subject] Kéo một khung quanh toàn bộ chủ thể
    [mixer-color] Nhấp vào màu để đổi
    [grey] Nhấp vào thứ gì đó lẽ ra phải xám
   *[color-chart] Di chuyển các góc đến các ô của 24 ô màu
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Toàn bộ người
    [head] Đầu
    [hair] Tóc
    [clothes] Quần áo
    [face-skin] Da mặt
    [body-skin] Da cơ thể
    [eyes] Mắt
    [irises] Tròng đen
    [eyebrows] Lông mày
    [lips] Môi
   *[teeth] Răng
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Với quần áo và những gì họ cầm
    [head] Tóc, mặt, mũ và kính, không gồm cổ
    [hair] Cả râu nếu dài
    [clothes] Mọi thứ họ mặc
    [face-skin] Không gồm mắt, lông mày và miệng, ví dụ để làm mịn
    [body-skin] Cổ, tay, bàn tay và chân
    [eyes] Mọi thứ giữa hai mí của cả hai mắt
    [irises] Phần có màu của cả hai mắt, gồm đồng tử
    [eyebrows] Cả hai lông mày
    [lips] Không gồm bên trong miệng
   *[teeth] Bên trong miệng mở
}
# Also the "People" menu button of the layers panel.
develop-people-name = Người
develop-people-retouch-label = Chỉnh ảnh
develop-people-remove-blemishes = Gỡ khuyết điểm
develop-people-remove-blemishes-hint = Sửa mụn và đốm nhỏ trên mặt. Sau đó bạn có thể đổi từng bản sửa
develop-people-remove-red-eyes = Gỡ mắt đỏ
develop-people-remove-red-eyes-hint = Làm đồng tử tối đi khi bị đỏ do flash
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Làm mịn da
    [brighten-eyes] Làm sáng mắt
   *[whiten-teeth] Làm trắng răng
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Thêm một lớp làm da đều hơn và giữ lỗ chân lông. Đổi nó trong thẻ Chi tiết
    [brighten-eyes] Thêm một lớp làm mọi mắt sáng và rõ hơn
   *[whiten-teeth] Thêm một lớp làm răng sáng hơn và ít vàng hơn
}
develop-people-choose = Chọn người…
develop-people-choose-hint = Tìm lại người trong ảnh này để chỉ chọn một số
develop-people-everyone = Mọi người
develop-people-everyone-hint = Chọn các phần này của mọi người
develop-people-person-hint = Chỉ chọn người này. Nhấp vào người khác để thêm họ
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Người { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Nút
develop-nodes-photo = Ảnh
develop-nodes-look = Look
develop-nodes-result = Kết quả
develop-nodes-mask = Mặt nạ
develop-nodes-drag-layer-hint = Kéo nó lên một lớp khác để đổi thứ tự
develop-nodes-drag-mask-hint = Kéo nó lên một lớp khác để dùng ở đó. Nếu lớp đó có mặt nạ, chúng được trao đổi
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
develop-nodes-mask-empty = Trống
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Thường
    [multiply] Nhân
    [screen] Chiếu
    [overlay] Phủ
    [soft-light] Ánh sáng mềm
    [hard-light] Ánh sáng cứng
    [color] Màu
    [luminosity] Độ chói
    [hue] Sắc độ
    [saturation] Bão hòa
    [difference] Khác biệt
    [lighter-color] Màu sáng hơn
   *[darker-color] Màu tối hơn
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Cộng
    [subtract] Trừ
   *[intersect] Giao
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Gradient tuyến tính
    [radial-gradient] Gradient xuyên tâm
    [brightness-range] Dải sáng
    [color-range] Dải màu
    [color-wheel] Bánh xe màu
    [brush] Cọ
    [subject] Chủ thể
    [people] { $parts }
    [sky] Bầu trời
    [ai-subject] Chủ thể AI
   *[ai-sky] Bầu trời AI
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Đã xóa { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Đã nhân bản { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Đã nhóm { $count ->
    [one] { $count } lớp
   *[other] { $count } lớp
}
develop-status-group-dissolved = Đã giải tán nhóm
# { $name } is the raw name of the added layer.
develop-status-layer-added = Đã thêm lớp: { $name }
develop-status-looking-for-subject = Đang tìm chủ thể…
develop-status-subject-selected = Đã chọn chủ thể. Cải thiện bằng thêm khung hoặc cọ
develop-status-looking-for-sky = Đang tìm bầu trời…
develop-status-sky-selected = Đã chọn bầu trời. Cải thiện bằng cọ
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Đang tìm người…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Không tìm thấy khuôn mặt
    [one] Đã tìm thấy một khuôn mặt
   *[many] Đã tìm thấy { $count } khuôn mặt
}
develop-status-no-face-found = Không tìm thấy khuôn mặt nào. Kiểm tra xem các thứ đúng đã được chọn
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Đã chọn: { $name }. Chọn thêm phần ở bên phải
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Đã trao đổi mặt nạ của cả hai lớp
   *[moved] Đã di chuyển mặt nạ sang lớp kia
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Không thể xóa lớp: { $technical-details }
develop-error-layers-duplicate = Không thể nhân bản lớp: { $technical-details }
develop-error-layers-toggle = Không thể bật/tắt lớp: { $technical-details }
develop-error-layers-group = Không thể nhóm lớp: { $technical-details }
develop-error-layers-ungroup = Không thể tách nhóm: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Không thể bật/tắt lớp: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Không thể di chuyển lớp: { $technical-details }
develop-error-layer-color-tag = Không thể đặt thẻ màu: { $technical-details }
develop-error-layer-thumbnail = Không thể kết xuất ảnh thu nhỏ của lớp: { $technical-details }
develop-error-layer-rename = Không thể đổi tên lớp: { $technical-details }
develop-error-layer-opacity = Không thể đặt độ mờ đục: { $technical-details }
develop-error-layer-blend-mode = Không thể đặt chế độ hòa trộn: { $technical-details }
develop-error-layer-adjustments = Không thể đổi điều chỉnh: { $technical-details }
develop-error-mask-combine = Không thể đặt chế độ kết hợp: { $technical-details }
develop-error-mask-remove = Không thể gỡ mặt nạ: { $technical-details }
develop-error-mask-feather = Không thể đặt độ mềm: { $technical-details }
develop-error-mask-edge-smoothness = Không thể đặt độ mịn cạnh: { $technical-details }
develop-error-mask-density = Không thể đặt mật độ: { $technical-details }
develop-error-mask-invert = Không thể đảo mặt nạ: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Không thể đổi mặt nạ: { $technical-details }
develop-error-mask-clear-strokes = Không thể xóa nét vẽ: { $technical-details }
develop-error-mask-add = Không thể thêm mặt nạ: { $technical-details }
develop-error-layer-add = Không thể thêm lớp: { $technical-details }
develop-error-range-color-pick = Không thể chọn màu dải: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Không có gì được chọn: { $technical-details }
develop-error-nothing-changed = Không có gì thay đổi: { $technical-details }
develop-error-mask-move = Không thể di chuyển mặt nạ: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Tỷ lệ
develop-crop-ratio-free = Tự do
develop-crop-ratio-original = Gốc
develop-crop-swap = Hoán đổi
develop-crop-swap-hint = Hoán đổi chiều rộng và chiều cao
develop-crop-straighten = Làm thẳng
develop-crop-perspective-vertical = Dọc
develop-crop-perspective-horizontal = Ngang
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Trái
develop-crop-turn-left-hint = Xoay 90° ngược chiều kim đồng hồ
develop-crop-turn-right = ⟳ Phải
develop-crop-turn-right-hint = Xoay 90° theo chiều kim đồng hồ
develop-crop-flip = Lật
develop-crop-flip-hint = Hoán đổi trái và phải
develop-crop-reset = Đặt lại
develop-crop-reset-hint = Hiện toàn bộ ảnh như khi chụp
# Shared by the crop and the repair tool.
develop-done = Xong
develop-crop-done-hint = Đóng công cụ cắt (Enter)
develop-crop-straighten-by-lines = Làm thẳng bằng đường
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Cân bằng
    [vertical] Dọc
   *[full] Đầy đủ
}
develop-crop-upright-hint = { $upright ->
    [level] Chỉ xoay ảnh, bằng các đường tìm thấy trong nó
    [vertical] Làm tường và đường dọc khác song song, bằng các đường tìm thấy trong nó
   *[full] Làm đường dọc và ngang song song, bằng các đường tìm thấy trong nó
}
develop-crop-draw-lines = Vẽ đường
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Vẽ dọc theo các cạnh lẽ ra phải dọc hoặc ngang. Một đường xoay ảnh. Hai đường cùng loại cũng sửa phối cảnh
develop-crop-remove-lines = Gỡ đường
develop-crop-remove-lines-hint = Ảnh được giữ nguyên
develop-status-crop-line-too-strong = Đường này cần một hiệu chỉnh quá mạnh
develop-status-looking-for-lines = Đang tìm đường…
develop-status-photo-straightened = Ảnh đã được làm thẳng

# The repair tool.
develop-error-repairs-place = Không thể đặt bản sửa: { $technical-details }
develop-error-repair-move = Không thể di chuyển bản sửa: { $technical-details }
develop-error-repair-source-move = Không thể di chuyển nguồn: { $technical-details }
develop-error-nothing-repaired = Không có gì được sửa: { $technical-details }
develop-error-repair-delete = Không thể xóa bản sửa: { $technical-details }
develop-status-repair-deleted = Đã xóa bản sửa
develop-error-repair-change = Không thể đổi bản sửa: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Bản sửa { $number } trên { $count }
develop-repair-new = Bản sửa mới
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Chữa
    [clone] Sao chép
   *[red-eye] Mắt đỏ
}
develop-repair-kind-hint = { $kind ->
    [heal] Dùng cấu trúc của phần khác, với màu và độ sáng quanh đốm
    [clone] Sao chép một phần khác nguyên trạng
   *[red-eye] Làm đồng tử đỏ tối đi. Mọi thứ khác trong vòng tròn được giữ
}
develop-repair-size = Kích thước
develop-repair-softness = Độ mềm
develop-repair-other-source = Nguồn khác
develop-repair-other-source-hint = Dùng một phần khác của ảnh. Bạn cũng có thể kéo vòng tròn trắng
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Xóa bản sửa này
develop-repair-delete-all = Xóa tất cả
develop-error-repairs-delete = Không thể xóa các bản sửa: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Đã xóa { $count } bản sửa
develop-repair-note = Bản sửa đổi ảnh bên dưới mọi lớp và điều chỉnh.

# The repair search.
develop-repair-search-dust = Bụi
develop-repair-search-sensitivity = Độ nhạy
develop-repair-search-dust-hint = Sửa đốm tối nhỏ trên vùng mịn, ví dụ trên bầu trời
develop-repair-search-find-dust = Tìm bụi
develop-repair-search-skin = Da
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Sửa mụn và đốm nhỏ trên mặt. Nốt ruồi đậm được giữ. Nhấp vào một vòng tròn để đổi hoặc xóa bản sửa
develop-repair-search-find-blemishes = Tìm khuyết điểm
develop-repair-search-eyes = Mắt
develop-repair-search-red-eyes-hint = Làm đồng tử tối đi khi bị đỏ do flash. Để sửa thủ công một mắt, chọn Mắt đỏ ở trên và nhấp vào nó
develop-repair-search-find-red-eyes = Tìm mắt đỏ
develop-repair-search-all = Mọi bản sửa
develop-repair-search-copy = Sao chép
develop-repair-search-copy-hint = Cho các ảnh khác có cùng bụi. Để dán vào nhiều ảnh, chọn chúng trong Thư viện và nhấp phải vào một ảnh
develop-repair-search-paste = Dán
develop-repair-search-paste-hint = Sửa cùng các chỗ của cảm biến máy ảnh trong ảnh này
develop-status-looking-for-dust = Đang tìm bụi…
develop-status-looking-for-blemishes = Đang tìm khuyết điểm…
develop-status-looking-for-red-eyes = Đang tìm mắt đỏ…
develop-status-pasting-repairs = Đang dán bản sửa…
develop-status-no-repairs-to-copy = Không có gì để sao chép. Mắt đỏ ở vị trí khác trong các ảnh khác
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Đã sao chép { $count } bản sửa
   *[other] Đã sao chép { $count } bản sửa
}
develop-error-repairs-find = Không thể tìm bản sửa: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Không tìm thấy mắt đỏ
develop-status-no-red-eyes-found-with-outside = Không tìm thấy mắt đỏ. { $outside } không khớp với ảnh này
develop-status-nothing-new-to-repair = Không có gì mới để sửa
develop-status-nothing-new-to-repair-with-outside = Không có gì mới để sửa. { $outside } không khớp với ảnh này
develop-status-repairs-added = { $count ->
    [one] Đã thêm { $count } bản sửa
   *[other] Đã thêm { $count } bản sửa
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Đã thêm { $count } bản sửa. { $outside } không khớp với ảnh này
   *[other] Đã thêm { $count } bản sửa. { $outside } không khớp với ảnh này
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Đang sửa { $count } ảnh…
   *[other] Đang sửa { $count } ảnh…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Không thể dán bản sửa: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Đã sửa { $changed } ảnh
   *[other] Đã sửa { $changed } ảnh
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Đã sửa { $changed } ảnh
   *[other] Đã sửa { $changed } ảnh
}. { $outside ->
    [one] { $outside } bản sửa
   *[other] { $outside } bản sửa
} không khớp
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Đã sửa { $changed } ảnh
   *[other] Đã sửa { $changed } ảnh
}. { $failed ->
    [one] { $failed } ảnh
   *[other] { $failed } ảnh
} thất bại
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Đã sửa { $changed } ảnh
   *[other] Đã sửa { $changed } ảnh
}. { $outside ->
    [one] { $outside } bản sửa
   *[other] { $outside } bản sửa
} không khớp. { $failed ->
    [one] { $failed } ảnh
   *[other] { $failed } ảnh
} thất bại

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Vừa { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Phóng to (bánh cuộn)
develop-canvas-fit-hint = Vừa cửa sổ (nhấp đúp vào ảnh)
develop-canvas-zoom-out-hint = Thu nhỏ (bánh cuộn)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Chọn một ảnh trong thư viện

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Đang mở…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Trước
develop-focus-before-hint = Hiện ảnh không có chỉnh sửa
develop-focus-compare-hint = Bên trái chưa sửa, bên phải đã sửa
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Hiện lại các bảng
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Thoát
develop-focus-exit-hint = { $hint } hoặc Esc

# The focus points.
develop-focus-points-name = Điểm lấy nét
develop-focus-points-hint = Hiện nơi máy ảnh lấy nét
develop-focus-points-unavailable = Máy ảnh không lưu điểm lấy nét nào trong ảnh này

# The camera JPEG.
develop-camera-jpeg-name = JPEG của máy ảnh
develop-camera-jpeg-hint = Hiện JPEG máy ảnh tạo ra, không có chỉnh sửa của bạn
develop-camera-jpeg-opening = Đang mở JPEG…
develop-error-camera-jpeg-cannot-show = Không thể hiển thị JPEG: { $technical-details }
develop-error-camera-jpeg-show = Không thể hiển thị JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Kéo để xem phần khác hoặc nhấp vào ảnh
develop-error-loupe-update = Không thể cập nhật chế độ xem 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Thư viện không hiển thị ảnh nào
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } trên { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, bản sao { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, đã cắt
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Con trỏ
    [repair] Sửa
    [gray] Xám
    [brush] Cọ
    [linear] Tuyến tính
    [radial] Xuyên tâm
    [brightness] Độ sáng
    [color] Màu
    [wheel] Bánh xe
    [subject] Chủ thể
    [dodge] Làm sáng
    [sky] Bầu trời
   *[filmstrip] Dải phim
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Chọn lớp và kéo tay nắm mặt nạ
develop-tool-repair-help = Gỡ bụi, khuyết điểm và đường mảnh
develop-tool-grey-help = Nhấp vào thứ gì đó lẽ ra là xám trung tính để đặt cân bằng trắng
develop-tool-dodge-help = Làm sáng và làm tối: tô các phần của ảnh sáng hoặc tối hơn, từng chút một
develop-tool-compare-hint = Chế độ xem chia đôi: bên trái chưa sửa, bên phải đã sửa. Kéo vạch chia
develop-tool-filmstrip-hint = Hiện các ảnh của thư viện bên dưới
develop-tool-export-hint = Thêm ảnh đang mở vào hàng đợi xuất
develop-tool-export-name = Xuất
develop-tool-mask-name = Mặt nạ
develop-tool-people-select-label = Chọn
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Vẽ vùng mà một lớp đổi ({ $shortcut }).
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-brush-help-no-shortcut = Vẽ vùng mà một lớp đổi.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-linear-help = Kéo trên ảnh để có gradient từ bên này sang bên kia.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-radial-help = Kéo trên ảnh để có gradient tròn.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-brightness-help = Nhấp vào ảnh để chọn mọi thứ có độ sáng đó.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-color-help = Nhấp vào ảnh để chọn mọi thứ có màu đó.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-wheel-help = Chọn một dải màu trong bánh xe màu.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-subject-help = Vẽ một khung quanh thứ gì đó để chọn nó.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-sky-help = Chọn bầu trời, không có phản chiếu của nó.
    Thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-people-help = Chỉnh ảnh người hoặc chọn tóc, da, mắt hoặc phần khác của họ.
    Việc chọn thêm vào mặt nạ của lớp đã chọn. Nếu nền được chọn, nó tạo một lớp ({ $command }+Z gỡ nó).
develop-tool-mask-help = Tô mặt nạ của lớp đã chọn màu đỏ ({ $shortcut }).
    Lớp không có thay đổi nào luôn hiển thị nó.
develop-tool-mask-help-no-shortcut = Tô mặt nạ của lớp đã chọn màu đỏ.
    Lớp không có thay đổi nào luôn hiển thị nó.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Chọn ảnh trong Thư viện hoặc mở một ảnh trong Phát triển để in.
print-photos-not-loaded = Không thể tải các ảnh đã chọn.
print-photos-to-print = Ảnh để in:
print-photo-number = Ảnh { $number }
print-save-as-pdf = Lưu thành PDF…
print-print = In
print-presets-title = Thiết lập sẵn
print-my-presets = Thiết lập sẵn của tôi
print-save-as-preset = Lưu thành thiết lập sẵn…
print-save-as-preset-hint = Lưu cài đặt hiện tại để dùng lại
# { $name } is the raw preset name.
status-print-preset-deleted = Đã xóa thiết lập sẵn in "{ $name }"
error-print-presets-save = Không thể lưu thiết lập sẵn: { $technical-details }
status-print-preset-saved = Đã lưu thiết lập sẵn in "{ $name }"
print-preset-new-name = Tên mới của "{ $name }"
print-preset-name-label = Tên của thiết lập sẵn
print-preset-name-taken = Một thiết lập sẵn khác đã có tên này
status-print-preset-renamed = Đã đổi tên thiết lập sẵn in thành "{ $name }"
print-printer = Máy in
print-no-printers = Không tìm thấy máy in. Hãy lưu thành PDF.
print-choose-printer = Chọn một máy in
print-printer-default = { $name } (mặc định)
print-copies = Bản sao:
print-layout = Bố cục
print-template = Mẫu
print-layout-template = { $template ->
    [single-image] Một ảnh
    [contact-sheet] Bảng tiếp xúc
   *[picture-package] Gói ảnh
}
print-rotate-to-fit = Xoay cho vừa
print-alignment = Căn chỉnh
print-alignment-value = { $alignment ->
   *[center] Giữa
    [top-left] Trên trái
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Hàng: " }
print-columns-prefix = { "Cột: " }
print-spacing-prefix = { "Khoảng cách: " }
print-cells = Ô:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Thêm ô
print-page = Trang
print-paper = Giấy
print-paper-custom = Tùy chỉnh
print-orientation = Hướng
print-orientation-value = { $orientation ->
   *[portrait] Dọc
    [landscape] Ngang
}
print-margins = Lề (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Đầu ra
print-dpi-prefix = { "DPI: " }
print-sharpening = Làm nét
print-sharpening-value = { $preset ->
    [none] Không có
    [print-glossy] In bóng
    [print-matte] In mờ
   *[screen] Màn hình
}
print-sharpening-amount = Mức
print-nothing-to-preview = Không có gì để xem trước.
print-page-of = Trang { $current } trên { $total }
print-guides = Đường hướng dẫn
print-choose-printer-first = Chọn một máy in trước.
print-printer-gone = Máy in không còn. Chọn máy khác.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Cập nhật với cài đặt hiện tại
print-preset-rename-menu = Đổi tên…
print-preset-changed-hint = Cài đặt đã đổi kể từ đó. Nhấp để dùng lại thiết lập sẵn.
print-preset-apply-hint = Nhấp để áp dụng thiết lập sẵn này

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (sao chép gốc)
export-format-unknown = Không rõ
export-overwrite-policy = { $policy ->
   *[ask] Hỏi
    [rename] Đổi tên
    [skip] Bỏ qua
    [overwrite] Ghi đè
}
export-status-wait-finished = Đợi đến khi lần xuất hiện tại hoàn tất hoặc dừng nó
export-status-dropped = { $count ->
    [one] { $count } ảnh từ trước, chưa có tệp: không còn trong hàng đợi
   *[other] { $count } ảnh từ trước, chưa có tệp: không còn trong hàng đợi
}
export-status-preset-missing = Thiết lập sẵn xuất "{ $name }" của dự án không còn tồn tại
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , bản sao { $copy }
} đã thêm vào hàng đợi xuất: { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}{ $project-kind ->
    [same] { "" }
    [folder] . Dự án của ảnh đầu tiên quyết định thư mục và việc đóng dấu
   *[different] . Dự án của ảnh đầu tiên quyết định việc đóng dấu
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , bản sao { $copy }
} đã có trong hàng đợi xuất
export-status-left-over = { $count ->
    [one] { $count } ảnh còn lại từ lần xuất trước. Xóa hàng đợi để xuất ảnh khác
   *[other] { $count } ảnh còn lại từ lần xuất trước. Xóa hàng đợi để xuất ảnh khác
}
export-queue-header = { $count ->
    [one] { $count } ảnh trong hàng đợi
   *[other] { $count } ảnh trong hàng đợi
}
export-queue-clear = Xóa
export-queue-empty = Không có ảnh trong hàng đợi. Chọn Xuất trong Phát triển hoặc Thư viện.
export-queue-remove-hint = Gỡ khỏi hàng đợi. Ảnh vẫn ở trong thư viện
export-queue-photo-label-copy = { $filename }, bản sao { $number }
export-action-publish = Xuất bản…
export-action-export-and-publish = Xuất và xuất bản…
export-action-publish-hint = Hỏi về album và những gì khách xem được làm trước
export-action-not-ready-hint = Đưa ảnh vào hàng đợi và chọn nơi lưu chúng trước
export-action-export = Xuất
export-action-export-hint = Xuất các ảnh trong hàng đợi
export-camera-jpeg = JPEG máy ảnh của cặp RAW+JPEG
export-camera-jpeg-publish-hint = Xuất bản JPEG máy ảnh tạo ra, không có chỉnh sửa của bạn
export-camera-jpeg-hint = Xuất JPEG máy ảnh tạo ra, không có chỉnh sửa của bạn nhưng với mọi cài đặt bên dưới. Ảnh khác được xuất như thường.
export-camera-jpeg-disabled-hint = Bản sao của gốc luôn là tệp RAW
export-watermark = Đóng dấu
export-file = Tệp
export-format = Định dạng
export-quality = Chất lượng
export-lossless = Không mất dữ liệu
export-lossless-hint = Giữ mọi pixel nguyên trạng. Tệp lớn hơn nhiều
export-bit-depth = Độ sâu bit
export-bit-depth-value = { $depth ->
    [bits-8] 8 bit
   *[bits-16] 16 bit
}
export-hdr-color-space-hint = Không gian màu: Rec. 2020, 10 bit
export-hdr-jpeg-hint = Tệp cũng chứa ảnh thông thường nên trông đúng ở mọi nơi. Ứng dụng và màn hình có HDR hiển thị vùng sáng sáng hơn (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Tệp chỉ chứa ảnh sáng hơn (HDR10). Ứng dụng không có HDR có thể hiển thị quá tối hoặc quá sáng. Tệp JPEG trông đúng ở mọi nơi.
export-hdr = HDR: vùng sáng sáng hơn trắng
export-hdr-disabled-hint = Chọn một không gian màu thay vì hồ sơ của bạn trước
export-color-space = Không gian màu
export-profile = Hồ sơ…
export-profile-hint = Dùng tệp ICC cho RGB hoặc CMYK, ví dụ của phòng in của bạn.
export-intent = Mục đích
export-intent-hint = Điều gì xảy ra với màu không thể in. Theo tri giác nén mọi màu để dành chỗ cho chúng và đo màu tương đối chỉ cắt chúng đi. Hồ sơ không có bảng luôn làm cách sau.
export-status-cmyk-profile = Hồ sơ này dành cho CMYK. Nó hoạt động với tệp JPEG và TIFF
error-export-profile = Không thể dùng hồ sơ: { $technical-details }
export-size = Kích thước
export-resize = Đổi kích thước
export-enlarge-hint = Ảnh nhỏ hơn kích thước đã chọn nhận chi tiết mới từ một mạng trên máy này, đến bốn lần chiều rộng. Mất vài giây cho mỗi ảnh khi có card đồ họa và vài phút khi không có
export-enlarge-no-size = Chọn một kích thước để phóng to ảnh
export-sharpen-for = Làm nét cho
export-sharpen-preset = { $preset ->
    [off] Tắt
    [screen] Màn hình
    [print-glossy] In bóng
   *[print-matte] In mờ
}
export-amount = Mức
export-metadata = Siêu dữ liệu
export-metadata-copy-hint = Bản sao của gốc giữ mọi siêu dữ liệu của nó, gồm trường tùy chỉnh và vị trí. Lựa chọn siêu dữ liệu xuất không được áp dụng.
error-export-metadata-fields = Không thể liệt kê trường siêu dữ liệu tùy chỉnh: { $technical-details }
export-metadata-include = Bao gồm
export-metadata-choice = { $choice ->
   *[all] Tất cả
    [none] Không có
    [custom] Tùy chỉnh
}
export-metadata-camera = Máy ảnh, phơi sáng và ngày
export-metadata-location = Vị trí (GPS)
export-metadata-description = Tiêu đề và chú thích
export-metadata-comments = Bình luận
export-metadata-copyright = Bản quyền và tác giả
export-metadata-keywords = Từ khóa
export-metadata-rating = Xếp hạng và nhãn màu
export-metadata-edits = Chỉnh sửa của Lumenark
export-metadata-edits-hint = Người khác có thể thấy bạn đã chỉnh ảnh như thế nào
export-metadata-custom-fields = Trường siêu dữ liệu tùy chỉnh
export-metadata-no-custom-fields = Chưa có trường tùy chỉnh nào. Bạn có thể thêm chúng trong Cài đặt, ở trang Siêu dữ liệu.
export-metadata-select-all = Chọn tất cả
export-metadata-select-none = Bỏ chọn tất cả
export-watermark-copy-hint = Bản sao của gốc không được đóng dấu.
export-watermark-project-hint = Dự án của các ảnh này có dấu đóng riêng, được dùng thay thế.
export-save-to = Lưu đến
export-destination = { $destination ->
    [folder] Một thư mục
    [library-folders] Thư mục như trong Thư viện
   *[originals] Cạnh các ảnh gốc
}
export-destination-library-folders-hint = Mỗi ảnh vào một thư mục như thư mục ảo của nó, bên trong thư mục đã chọn. Ảnh nằm trong nhiều thư mục ảo được xuất một lần.
export-destination-originals-hint = Mỗi ảnh vào thư mục của ảnh gốc. Tệp ở đó không bao giờ bị thay.
export-if-file-exists = Nếu tệp tồn tại
export-folder = Thư mục
export-choose-folder = Chọn…
export-no-folder-chosen = Chưa chọn thư mục
export-only-for-project = Chỉ cho các ảnh này vì dự án của chúng có thư mục riêng trên đĩa.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Độ phân giải đầy đủ
    [long-edge] Cạnh dài { $pixels } px
    [width] Chiều rộng { $pixels } px
    [height] Chiều cao { $pixels } px
   *[percent] { $percent }% kích thước
}
export-own-size-long-edge = Cạnh dài…
export-own-size-width = Chiều rộng…
export-own-size-height = Chiều cao…
export-own-size-percent = Phần trăm…
export-resize-drag-hint-enlarged = Nhấp để nhập số hoặc kéo. Ảnh nhỏ hơn được phóng to bằng AI
export-resize-drag-hint-not-enlarged = Nhấp để nhập số hoặc kéo. Ảnh nhỏ hơn không được phóng to

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Đang chờ
export-state-not-exported = Chưa xuất
export-state-stopped-hint = Lần xuất đã bị dừng
export-state-exporting = Đang xuất…
export-state-exported = Đã xuất
export-state-skipped-hint = Tệp tồn tại: { $path }
export-state-skipped = Đã bỏ qua
export-state-failed = Thất bại
export-status-exported-file = Đã xuất: { $path }
export-status-skipped-file = Chưa xuất, tệp tồn tại: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Đã dừng xuất
   *[finished] Đã xuất xong
}: { $written } đã xuất{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } đã bỏ qua
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } thất bại
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } chưa xuất
}
export-progress-photos = { $done } trên { $total }
export-progress-enlarging = { $done } trên { $total }, đang phóng to { $percent }%
error-export-failed = Xuất thất bại: { $technical-details }
error-export-folder-missing = Xuất thất bại: không tìm thấy thư mục { $path }. Kết nối ổ đĩa của nó hoặc chọn thư mục khác
export-status-exporting = { $count ->
    [one] Đang xuất { $count } ảnh…
   *[other] Đang xuất { $count } ảnh…
}
export-stopping = Đang dừng…
export-stop = Dừng xuất
export-show = Hiện
export-continue = Tiếp tục xuất
export-continue-hint = Xuất phần còn lại với cùng cài đặt và tên
export-left-to-export = { $count ->
    [one] { $count } ảnh còn lại để xuất
   *[other] { $count } ảnh còn lại để xuất
}
error-export-queue-save = Không thể giữ hàng đợi xuất: { $technical-details }
export-stopping-after-current = Đang dừng sau ảnh hiện tại…
export-cancel-hint = Dừng sau ảnh hiện tại hoặc khi nó đang được phóng to. Tệp đã xuất được giữ
export-retry-failed = Thử lại { $count } thất bại
export-retry-remaining = Xuất { $count } còn lại
export-retry-hint = Bỏ qua các ảnh đã xong. Dùng cài đặt ở trên

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG của cặp RAW+JPEG
export-preset-summary-enlarges = Ảnh nhỏ hơn được phóng to bằng AI
export-preset-summary-watermark = Đóng dấu: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Lưu đến: Một thư mục
    [library-folders] Lưu đến: Thư mục như trong Thư viện
   *[originals] Lưu đến: Cạnh các ảnh gốc
}
export-preset-summary-folder = Thư mục: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Gốc
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] In
    [print-jpeg] In (JPEG)
    [email] Email
   *[dng-archive] DNG (Lưu trữ)
}
export-builtin-preset-description = { $preset ->
    [original] Độ phân giải đầy đủ, nén tối thiểu
    [instagram] JPEG 1080px, tối ưu cho mạng xã hội
    [web] JPEG 2048px cho album web
    [web-webp] WebP 2048px cho trình duyệt hiện đại
    [print] TIFF 16-bit độ phân giải đầy đủ trong Adobe RGB
    [print-jpeg] JPEG q95 độ phân giải đầy đủ trong Adobe RGB
    [email] JPEG 1024px để chia sẻ
   *[dng-archive] Sao chép tệp RAW gốc thành DNG
}
export-presets-title = Thiết lập sẵn
export-my-presets = Thiết lập sẵn của tôi
export-no-presets = Chưa có. Chọn cài đặt bên phải và lưu chúng.
export-save-as-preset = Lưu thành thiết lập sẵn…
export-save-as-preset-hint = Lưu cài đặt bên phải để dùng lại
status-export-preset-deleted = Đã xóa thiết lập sẵn xuất "{ $name }"
error-export-presets-save = Không thể lưu thiết lập sẵn: { $technical-details }
status-export-preset-saved = Đã lưu thiết lập sẵn xuất "{ $name }"
export-preset-new-name = Tên mới của "{ $name }"
export-preset-name-label = Tên của thiết lập sẵn
export-preset-destination-hover = { $destination ->
    [folder] Một thư mục
    [library-folders] Thư mục như trong Thư viện
   *[originals] Cạnh các ảnh gốc
}: { $folder }
export-preset-include-destination = Gồm cả nơi lưu
export-preset-name-taken = Một thiết lập sẵn khác đã có tên này
status-export-preset-renamed = Đã đổi tên thiết lập sẵn xuất thành "{ $name }"
error-export-preset-rename = Không thể đổi tên thiết lập sẵn: { $technical-details }
export-preset-update = Cập nhật với cài đặt hiện tại
export-preset-rename-menu = Đổi tên…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Cài đặt đã đổi kể từ đó. Nhấp để dùng lại thiết lập sẵn.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Trong 7 ngày
    [month] Trong 30 ngày
    [three-months] Trong 90 ngày
    [year] Trong một năm
   *[date] Vào một ngày
}
gallery-visitors-may = Khách xem được
gallery-rights = { $rights ->
   *[view] Xem
    [comment] Bình luận
    [comment-and-rate] Bình luận và xếp hạng
}
gallery-rights-view-hint = Xem ảnh. Không ai được chỉnh sửa chúng.
gallery-rights-comment-hint = Xem ảnh và viết bình luận. Không ai được chỉnh sửa chúng.
gallery-rights-comment-and-rate-hint = Xem ảnh, viết bình luận và cho sao cùng dấu màu. Không ai được chỉnh sửa chúng.
gallery-bring-back = Đưa trở lại Lumenark
gallery-bring-back-comments = Bình luận
gallery-bring-back-comments-disabled = Khách xem không được bình luận
gallery-bring-back-ratings = Sao và màu
gallery-bring-back-ratings-disabled = Khách xem không được xếp hạng
gallery-link-ends = Liên kết kết thúc
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Nhập một ngày trong tương lai, như 2027-01-31
gallery-publish-heading = { $count ->
    [one] Xuất bản { $count } ảnh
   *[other] Xuất bản { $count } ảnh
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Không có. Khách xem có thể tải ảnh về mà không bị đóng dấu
gallery-publish = Xuất bản
gallery-publish-disabled-hint = Nhập tên và thời điểm kết thúc liên kết trước
gallery-section = Album
gallery-new-gallery = Album mới
gallery-name = Tên
gallery-name-hint = Khách xem thấy nó
gallery-send-with = Gửi cùng với ảnh
gallery-send-with-hint = Mọi thứ khác vẫn ở trên máy này. Không thể đổi sau.
gallery-metadata-title = Tiêu đề
gallery-metadata-caption = Chú thích
gallery-metadata-capture-time = Thời gian chụp
gallery-metadata-camera = Máy ảnh và phơi sáng
gallery-metadata-copyright = Tác giả và bản quyền
gallery-metadata-copyright-hint = Bên trong ảnh. Album không hiển thị nó
gallery-metadata-location = Vị trí
gallery-metadata-location-hint = Khách xem có thể thấy ảnh được chụp ở đâu
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Khách xem được: { $rights ->
    [view] Xem
    [comment] Bình luận
   *[comment-and-rate] Bình luận và xếp hạng
}. Liên kết kết thúc vào { $end }.
gallery-existing-location-shown = Album này hiển thị vị trí của ảnh.
gallery-existing-location-not-shown = Album này không hiển thị vị trí của ảnh.
gallery-existing-photos-hint = Ảnh đã có trong album này nhận ảnh mới và giữ bình luận. Tiêu đề và siêu dữ liệu khác giữ như khi đã xuất bản.
gallery-estimate-now = Bạn có thể tiếp tục làm việc trong khi ảnh được gửi.
gallery-estimate-minutes = { $minutes ->
    [one] Mất khoảng một phút nếu Hub có giới hạn yêu cầu thông thường. Bạn có thể tiếp tục làm việc và đóng Lumenark. Nó tiếp tục ở lần khởi động sau.
   *[other] Mất khoảng { $minutes } phút nếu Hub có giới hạn yêu cầu thông thường. Bạn có thể tiếp tục làm việc và đóng Lumenark. Nó tiếp tục ở lần khởi động sau.
}
gallery-export-to = Xuất đến
gallery-export-to-choice = { $choice ->
   *[files] Tệp
    [gallery] Album
    [both] Cả hai
}
gallery-show-galleries = Hiện album
gallery-pictures = Ảnh của album
gallery-colors-hint = Màu là sRGB. Ảnh gốc không bao giờ được gửi đến album.
gallery-status-watermark-location = Việc đóng dấu nằm trong module Xuất ở bên phải
error-gallery-edits-save = Ảnh không được xuất bản vì không thể lưu chỉnh sửa: { $technical-details }
gallery-status-connect-hub = Kết nối với một Lumenark Hub trước
error-gallery-publish = Ảnh không được xuất bản: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} đã thêm vào album “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Đang xuất bản, còn { $count } ảnh
   *[other] Đang xuất bản, còn { $count } ảnh
}
gallery-state-not-finished = Chưa xong
gallery-state-ended = Liên kết đã kết thúc
gallery-state-link-ended-on = Liên kết kết thúc vào { $end }
gallery-state-link-works-until = Liên kết hoạt động đến { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } ảnh
   *[other] { $photos } ảnh
} · Khách xem được: { $rights ->
    [view] Xem
    [comment] Bình luận
   *[comment-and-rate] Bình luận và xếp hạng
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Một bình luận hoặc xếp hạng
       *[other] { $feedback } bình luận và xếp hạng
    }
}
gallery-copy-link = Sao chép liên kết
gallery-open = Mở
gallery-stop-publishing = Dừng xuất bản
gallery-continue = Tiếp tục
gallery-change-terms = Đổi…
gallery-change-terms-hint = Khách xem được làm gì và khi nào liên kết kết thúc
gallery-change-terms-disabled-hint = Có thể khi liên kết tồn tại
gallery-end-link = Kết thúc liên kết…
gallery-give-up = Từ bỏ…
gallery-hide-photos = Ẩn ảnh
gallery-photos = Ảnh
gallery-retry-failed = Thử lại { $count } thất bại
gallery-retry-hint = Dùng chỉnh sửa hiện tại
gallery-take-out = Lấy ra…
gallery-take-out-disabled-hint = Dừng xuất bản trước
gallery-status-ended = Album đã kết thúc. Khách xem không thể mở nó nữa
error-gallery-store-change = Không thể lưu thay đổi của album: { $technical-details }
gallery-window-title = Album
gallery-no-galleries = Chưa có album nào.
gallery-no-galleries-hint = Chọn “Album” trong module Xuất để xuất bản ảnh.
gallery-on-server = Trên { $server }
gallery-other-computers = Từ máy tính khác
gallery-other-computers-hint = Tên, liên kết và ảnh của chúng chỉ được biết ở đó.
gallery-share-dates = Tạo vào { $created }, kết thúc vào { $ends }
gallery-question-end-title = Kết thúc “{ $name }”?
gallery-question-end-body = Khách xem không thể mở album nữa. Không thể hoàn tác nhưng bạn có thể xuất bản lại ảnh với liên kết mới.
gallery-question-end-accept = Kết thúc
gallery-question-end-share-title = Kết thúc liên kết này?
gallery-question-end-share-body = Khách xem không thể mở album nữa. Không thể hoàn tác.
gallery-question-end-share-accept = Kết thúc liên kết
gallery-question-take-out-title = Lấy ảnh này ra khỏi album?
gallery-question-take-out-body = Khách xem không còn thấy nó. Ảnh vẫn ở trong thư viện của bạn.
gallery-question-take-out-accept = Lấy ra
gallery-change-title = Đổi album

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” đã được xuất bản
publishing-notice-not-finished = “{ $name }” chưa xong
error-galleries-read = Không thể đọc các album: { $technical-details }
error-gallery-read = Không thể đọc một album: { $technical-details }
error-publishing-failed = Xuất bản thất bại: { $technical-details }
error-publishing-stop = Không thể dừng xuất bản: { $technical-details }
error-publishing-pause-backup = Không thể tạm dừng các album của bản sao lưu: { $technical-details }
publishing-stop-hint = Bạn có thể tiếp tục sau, trong mục “Album” của menu
publishing-progress = { $done } trên { $total }
publishing-continues-in = Tiếp tục sau { $seconds } s
publishing-publishing = Đang xuất bản
publishing-hide-message = Ẩn thông báo này

# Shared shell controls and Settings child pages in this increment.
action-reset = Đặt lại
action-export = Xuất…
action-import = Nhập…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Hoàn tác các thay đổi trong { $name }
settings-name-label = Tên

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Chủ đề
theme-save-as = Lưu thành…
theme-save-as-hint = Lưu giao diện hiện tại dưới một tên
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Quay về “{ $name }”
theme-update = Cập nhật
# { $name } is the raw built-in or user theme name.
theme-update-hint = Lưu giao diện hiện tại vào “{ $name }”
theme-rename = Đổi tên…
theme-delete-hint = Giao diện hiện tại được giữ
theme-export-hint = Lưu giao diện hiện tại thành tệp cho máy tính khác
theme-import-hint = Thêm một chủ đề từ tệp và dùng nó
theme-name-hint = Tên
theme-save-anyway = Vẫn lưu
theme-name-disabled-hint = Chọn một tên mà chủ đề khác chưa có
theme-faint-warning = ⚠ Một số văn bản quá mờ để đọc dễ dàng. Xem danh sách bên dưới.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Đã lưu chủ đề “{ $name }”
# { $name } is the raw new theme name.
status-theme-renamed = Đã đổi tên chủ đề thành “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Đã xóa chủ đề “{ $name }”
error-themes-save = Không thể lưu các chủ đề: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Đã xuất đến { $path }
error-theme-export = Không thể xuất chủ đề: { $technical-details }
error-theme-import = Không thể nhập chủ đề: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Đã nhập chủ đề “{ $name }”
theme-file-filter = Chủ đề
theme-accent-color = Màu nhấn
theme-choose-color-hint = Chọn bất kỳ màu nào
theme-other-color = Khác
theme-around-photo = Xung quanh ảnh
theme-around-photo-hint = Chỉ xám vì một sắc thái sẽ đổi cách bạn thấy màu
theme-spacing = Khoảng cách
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Thoải mái
   *[compact] Gọn
}
theme-text-size = Cỡ chữ
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Hoặc nhấn { $key } với +, − hoặc 0
theme-legibility = Độ dễ đọc
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } trên 1
theme-contrast-good = Tốt
theme-contrast-too-faint = ⚠ Quá mờ
theme-contrast-minimum = Độ tương phản nên ít nhất 4.5 trên 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Cam
    [yellow] Vàng
    [green] Xanh lá
    [teal] Xanh mòng két
    [blue] Xanh dương
    [violet] Tím violet
   *[pink] Hồng
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Đen
    [near-black] Gần đen
    [dark-gray] Xám đậm
    [middle-gray] Xám trung
    [light-gray] Xám nhạt
   *[white] Trắng
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Chữ trên bảng
    [secondary-text-on-panels] Chữ phụ trên bảng
    [accent-on-panels] Màu nhấn trên bảng
   *[text-on-accent] Chữ trên màu nhấn
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Trường cho thông tin không có chỗ nào khác, như khách hàng hoặc số công việc. Điền chúng cạnh ảnh trong Thư viện. Chúng cũng là một phần của sidecar XMP và của bản xuất với mọi siêu dữ liệu.
custom-fields-library-unavailable = Thư viện không có sẵn.
custom-field-new-name-hint = Tên của trường mới
custom-field-delete-hint = Xóa trường này
custom-field-delete-disabled-hint = Ảnh hoặc mẫu dùng trường này hoặc đã từng dùng. Bạn chỉ có thể đổi tên nó.
custom-field-not-used = Chưa dùng
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Chưa dùng, từ { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
}, từ { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Không tìm thấy trường tùy chỉnh trong danh mục: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Trường tùy chỉnh vẫn được giá trị hoặc mẫu dùng: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Không tìm thấy mẫu siêu dữ liệu tùy chỉnh trong danh mục: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Tên siêu dữ liệu tùy chỉnh { $name } đã được dùng ở đây
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Siêu dữ liệu tùy chỉnh không hợp lệ: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Các văn bản thường giống nhau, như của một khách hàng. Dùng mẫu cạnh ảnh trong Thư viện hoặc khi nhập ảnh. Nó không bao giờ thay một giá trị.
custom-templates-add-field-first = Thêm một trường tùy chỉnh trước.
custom-template-name-hint = Khách hàng X
custom-template-value-hint = Chưa điền
custom-template-save = Lưu mẫu
custom-template-save-disabled-hint = Nhập một tên và một văn bản cho ít nhất một trường
custom-template-edit = Sửa…
custom-template-edit-hint = Đổi mẫu này. Ảnh giữ giá trị của chúng
custom-template-delete-hint = Xóa mẫu này. Ảnh giữ giá trị của chúng
custom-template-new = Mẫu mới…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Tên hiển thị mà bình luận mới được ký. Đổi nó không đổi các bình luận hiện có. Tên này chỉ thuộc về người dùng và máy tính này; hồ sơ cài đặt và tệp hồ sơ đã xuất không chứa nó. Nếu bạn kết nối một Lumenark Hub, người khác thấy tên này ở đó.
collaboration-name-title = Tên cho bình luận mới
collaboration-save-name = Lưu tên
collaboration-reset-os-name = Đặt lại về tên hệ điều hành
collaboration-reset-os-name-hint = Dùng lại tên của tài khoản người dùng trên máy này
status-collaboration-name-os = Tên lại là tên tài khoản hệ điều hành
status-collaboration-name-saved = Tên cộng tác đã được lưu
collaboration-name-error-empty = Bình luận không hợp lệ: tác giả bình luận không được để trống
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Bình luận không hợp lệ: tác giả bình luận không được vượt quá { $max } ký tự
collaboration-name-error-control = Bình luận không hợp lệ: tác giả bình luận chứa ký tự điều khiển không được hỗ trợ

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Hoàn tác
    [redo] Làm lại
    [copy-adjustments] Sao chép điều chỉnh
    [paste-adjustments] Dán điều chỉnh
    [new-layer] Lớp mới
    [group-layers] Nhóm lớp
    [ungroup-layers] Tách nhóm lớp
    [duplicate-layer] Nhân bản lớp
    [toggle-layer] Hiện hoặc ẩn lớp
    [brush-size-down] Giảm cỡ cọ
    [brush-size-up] Tăng cỡ cọ
    [previous-photo] Ảnh trước
    [next-photo] Ảnh tiếp
    [show-before] Hiện trước
    [toggle-compare] So sánh trước và sau
    [toggle-filmstrip] Dải phim
    [toggle-mask-overlay] Lớp phủ mặt nạ
    [toggle-focus-points] Điểm lấy nét
    [show-camera-jpeg] JPEG máy ảnh
    [toggle-focus-mode] Chế độ tập trung
    [toggle-second-window] Cửa sổ thứ hai
    [tool-cursor] Công cụ con trỏ
    [tool-crop] Công cụ cắt
    [tool-brush] Công cụ cọ
    [tool-dodge-burn] Làm sáng và làm tối
    [tool-repair] Công cụ sửa
    [tool-grey] Chọn xám trung tính
    [show-grid] Lưới
    [show-loupe] Phóng to
    [compare-photos] So sánh hai ảnh
    [select-all] Chọn mọi ảnh
    [open-photo] Mở ảnh
    [rating-0] Xếp hạng: không sao
    [rating-1] Xếp hạng: 1 sao
    [rating-2] Xếp hạng: 2 sao
    [rating-3] Xếp hạng: 3 sao
    [rating-4] Xếp hạng: 4 sao
    [rating-5] Xếp hạng: 5 sao
    [flag-pick] Cờ: chọn
    [flag-reject] Cờ: loại
    [flag-none] Cờ: không
    [label-red] Nhãn: đỏ
    [label-orange] Nhãn: cam
    [label-yellow] Nhãn: vàng
    [label-green] Nhãn: xanh lá
    [label-blue] Nhãn: xanh dương
    [label-purple] Nhãn: tím
    [label-magenta] Nhãn: hồng cánh sen
    [capture] Chụp ảnh bằng máy ảnh
    [delete] Xóa (lớp, bản sửa hoặc ảnh)
    [cancel] Hủy hoặc đóng
    [import] Nhập ảnh
    [export] Xuất ảnh
   *[settings] Cài đặt
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Chung
    [library] Thư viện
    [rating-flags-labels] Xếp hạng, cờ và nhãn
    [edit] Sửa
    [tools] Công cụ
    [layers] Lớp
   *[view] Xem
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] trong Thư viện
    [develop] trong Phát triển
   *[everywhere] { "" }
}
shortcut-search = Tìm kiếm
shortcut-reset-all = Đặt lại tất cả
shortcut-export-hint = Lưu phím tắt thành tệp cho máy tính khác
shortcut-same-key-hint = Cùng một phím có thể làm việc khác nhau trong Thư viện và trong Phát triển.
shortcut-nothing-found = Không tìm thấy gì
shortcut-press-key = Nhấn một phím…
shortcut-no-key = Không có phím
shortcut-no-binding = Không có
shortcut-choose-key-hint = Nhấp để chọn phím khác
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Cũng dùng cho { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } đã được dùng cho { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Khi đó không có phím cho { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Dùng nó cho “{ $action }”
shortcut-choose-another-key = Chọn phím khác
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” và “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” và { $rest }
shortcut-file-filter = Phím tắt bàn phím
# { $path } is the raw export destination.
status-shortcuts-exported = Đã xuất đến { $path }
error-shortcuts-export = Không thể xuất phím tắt: { $technical-details }
status-shortcuts-imported = Đã nhập phím tắt
error-shortcuts-import = Không thể nhập phím tắt: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Tự động
settings-screen-colors-hint = Các màu màn hình của bạn có thể hiển thị
settings-screen-colors-profile-button = Hồ sơ…
settings-screen-colors-profile-hint = Dùng hồ sơ của màn hình đã hiệu chuẩn (tệp ICC)
settings-screen-colors-each-screen = Mỗi màn hình có lựa chọn riêng. Với màn hình khác, di chuyển cửa sổ Lumenark đến đó trước.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS chuyển đổi màu cho từng màn hình của bạn nên không có gì để chọn. Nó nhận màu ở Display P3, chứa nhiều màu hơn sRGB.
    [from-srgb-macos] macOS chuyển đổi màu cho từng màn hình của bạn nên không có gì để chọn.
    [from-srgb] HDR hoặc quản lý màu tự động đang bật cho màn hình này nên Windows chuyển đổi màu. Lựa chọn của bạn được dùng lại khi cả hai tắt.
    [own-choice] Đây là lựa chọn của bạn, dù hệ thống đặt gì.
    [probably-from-srgb] Máy tính để bàn của bạn chuyển đổi màu cho màn hình và mong đợi sRGB. Chỉ chọn thứ khác nếu bạn biết máy của mình không làm vậy.
    [no-profile] Không có hồ sơ màu nào được đặt cho màn hình này trong hệ thống nên sRGB được dùng.
    [unusable] Hồ sơ màu được đặt trong hệ thống không thể dùng nên sRGB được dùng.
   *[system-profile] Hồ sơ màu được đặt cho màn hình này trong hệ thống được dùng.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Hiện vùng sáng sáng hơn trắng
screens-hdr-problem = { $kind ->
    [no-brighter] Màn hình này không hiển thị gì sáng hơn trắng.
    [off-windows] Màn hình này không có HDR hoặc nó đang tắt trong cài đặt Windows, trong System > Display.
    [needs-wayland] Trên Linux, điều này cần máy tính để bàn có Wayland, ví dụ GNOME 48 hoặc KDE Plasma 6.3 trở lên.
    [desktop-unsupported] Máy tính để bàn của bạn không hỗ trợ điều này. Nó cần GNOME 48 hoặc KDE Plasma 6.3 trở lên.
    [driver-too-old] HDR đang tắt cho màn hình này hoặc driver của card đồ họa quá cũ. Nó cần Mesa 25.1 trở lên hoặc một bản gần đây từ NVIDIA.
   *[off-system] HDR đang tắt trong cài đặt hệ thống, trong Displays, hoặc màn hình không có.
}
screens-hdr-peak-label = Vùng sáng nhất của màn hình
screens-hdr-peak-unknown = Không rõ
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Máy tính để bàn của bạn không cho biết điều này. Nó nằm trong dữ liệu kỹ thuật của màn hình, ví dụ 600 cho DisplayHDR 600.
screens-hdr-headroom-note = Vùng sáng sáng hơn trắng đến { $headroom } lần. Các bản xem thử in, ảnh thu nhỏ và tệp cho màn hình thường không có vùng sáng sáng hơn.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Không thể dùng hồ sơ màu của màn hình: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Nơi máy tính để bàn đặt nó
screens-second-screen-missing = { $screen }, chưa kết nối
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Cửa sổ lấp đầy màn hình này khi nó mở
status-second-screen-disconnected = Màn hình của cửa sổ thứ hai đã bị ngắt kết nối

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Hiện ảnh trong một cửa sổ cho màn hình khác
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Cửa sổ thứ hai – Lumenark
error-second-window-update = Không thể cập nhật cửa sổ thứ hai: { $technical-details }
screens-second-window-full-screen-hint = Không có khung
screens-second-window-full-screen = Toàn màn hình
screens-second-window-leave-full-screen = Thoát toàn màn hình

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Không gì
    [size] Kích thước
    [strength] Độ mạnh
   *[both] Kích thước và độ mạnh
}
pen-pressure-use-hint = Nhấn bút mạnh hơn đổi điều gì. Nét đã xong được giữ nguyên.
pen-settings-brush-title = Cọ
pen-settings-pressure-changes = Thay đổi theo lực
pen-settings-feel = Cảm giác
pen-settings-feel-soft = Mềm
pen-settings-feel-firm = Cứng
pen-settings-feel-hint = Bạn phải nhấn mạnh thế nào. Nhấp đúp cho mức giữa.
pen-settings-smallest-size = Kích thước nhỏ nhất
pen-settings-smallest-size-hint = Kích thước cọ với lực rất nhẹ
pen-settings-smallest-size-disabled = Lực không đổi kích thước
pen-settings-smallest-strength = Độ mạnh nhỏ nhất
pen-settings-smallest-strength-hint = Độ mạnh của cọ với lực rất nhẹ
pen-settings-smallest-strength-disabled = Lực không đổi độ mạnh
pen-settings-smooth-strokes = Nét mịn
pen-settings-smooth-strokes-hint = Làm đều tay run. Đường đi theo bút sau.
pen-settings-try-title = Thử bút
pen-settings-second-window-title = Cửa sổ thứ hai
pen-settings-touch-title = Chạm
pen-settings-fingers-move = Ngón tay di chuyển và thu phóng ảnh
pen-settings-fingers-move-hint = Nếu không, chúng vẽ. Lòng bàn tay được bỏ qua khi dùng bút.
pen-settings-found-tablets-title = Máy tính bảng đã tìm thấy
pen-settings-tablet-keys-title = Phím và bàn xoay của máy tính bảng

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Không tìm thấy máy tính bảng. Bút hoạt động như chuột trên Windows; lực cần "Windows Ink" trong driver của máy tính bảng.
    [macos] Không tìm thấy máy tính bảng. Trên macOS, Lumenark chưa đọc được bút; chúng hoạt động như chuột.
   *[other] Không tìm thấy máy tính bảng. Trên Wayland, máy tính để bàn phải hỗ trợ giao thức máy tính bảng. Trên X11, bút hoạt động như chuột. Nếu máy tính để bàn không hiện máy tính bảng trong cài đặt, driver có thể trình bày bút như chuột.
}
pen-device-capabilities = { $capabilities ->
    [none] không báo cáo khả năng nào
    [pressure] lực
    [tilt] nghiêng
    [eraser] tẩy
    [pressure-tilt] lực, nghiêng
    [pressure-eraser] lực, tẩy
    [tilt-eraser] nghiêng, tẩy
   *[pressure-tilt-eraser] lực, nghiêng, tẩy
}
pen-now-label = Bút hiện tại:
pen-now-away = xa
pen-now-tip = đầu bút
pen-now-eraser = tẩy
pen-button-name = { $button ->
    [tip] Đầu bút
    [lower] Nút dưới
   *[upper] Nút trên
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Vẽ ở đây. Ảnh không thay đổi.
pen-trial-clear = Xóa
pen-trial-pressure = Lực { $percent } %
pen-trial-no-pressure = Không tìm thấy lực
pen-no-pressure-help = { $platform ->
    [windows] Đây là chuột hoặc bút không có lực. Với bút, bật "Windows Ink" trong cài đặt của driver máy tính bảng.
    [macos] Trên macOS, Lumenark chưa đọc được lực của bút.
   *[other] Đây là chuột hoặc bút không có lực. Lumenark đọc lực trên Wayland, chưa trên X11. Nếu máy tính để bàn không hiện máy tính bảng trong cài đặt, driver có thể trình bày bút như chuột.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Khi dùng bút ở đó
    [always] Luôn
   *[never] Không bao giờ
}
pen-tablet-move-photo-hint = Di chuyển ảnh
pen-tablet-brush-hint = Vẽ mặt nạ của lớp
pen-tablet-erase-hint = Xóa khỏi mặt nạ
pen-tablet-slider-size = Kích thước
pen-tablet-slider-strength = Độ mạnh
pen-tablet-mask-hint = Tô mặt nạ của lớp đã chọn màu đỏ

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Hiện cùng một ảnh, cho máy tính bảng có màn hình hoặc màn hình bất kỳ. Máy tính để bàn phải mở rộng màn hình chính, không sao chép nó.
pen-second-window-screen = Màn hình
pen-second-window-tools = Công cụ
pen-second-window-tools-hint = Cọ, tẩy và sửa trong cửa sổ thứ hai
pen-second-window-side-label = Bên của công cụ
pen-second-window-side-left = Trái
pen-second-window-side-right = Phải
pen-second-window-open-with-app = Mở nó bằng ứng dụng nếu màn hình được kết nối
pen-second-window-open-with-app-disabled = Chọn một màn hình trước
pen-second-window-show-pen = Hiện cả bút trong cửa sổ chính
pen-second-window-main-follows = Cửa sổ chính hiển thị cùng phần của ảnh
pen-second-window-main-follows-hint = Thu phóng và di chuyển trong cửa sổ thứ hai làm điều tương tự trong cửa sổ chính
pen-second-window-close = Đóng cửa sổ thứ hai
pen-second-window-open = Mở cửa sổ thứ hai

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Không gì
    [brush-size] Cỡ cọ
    [brush-strength] Độ mạnh cọ
    [zoom] Thu phóng
    [photos] Ảnh tiếp và trước
   *[history] Làm lại và hoàn tác
}
pen-no-keys-help = { $platform ->
    [linux] Máy tính để bàn không báo cáo phím hoặc bàn xoay nào. Nó làm vậy trên Wayland cho các máy tính bảng nó biết, miễn là chúng không có công dụng khác trong cài đặt của nó. Nếu driver gửi phím tắt bàn phím cho chúng, chọn các phím đó trong driver và tra cứu hoặc đổi chúng ở đây:
   *[other] Trên hệ thống này, driver của máy tính bảng gửi phím tắt bàn phím cho các phím và bàn xoay của nó. Chọn các phím đó trong driver và tra cứu hoặc đổi chúng ở đây:
}
pen-tablet-keys-shortcuts-button = Phím tắt…
pen-tablet-keys-hint = Nhấn một phím hoặc xoay bàn xoay để tìm nó ở đây. Trong lúc đó, chúng không làm gì khác.
pen-tablet-fallback-name = Máy tính bảng
pen-dial-kind-name = { $kind ->
    [dial] Bàn xoay
    [ring] Vòng
   *[strip] Dải
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Bàn xoay { $number }
    [ring] Vòng { $number }
   *[strip] Dải { $number }
}
pen-key-name = Phím { $number }
pen-key-action-nothing = Không gì

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Khử nhiễu
    [sharpen] Làm nét
    [super-resolution] Siêu phân giải
    [subject-masking] Mặt nạ chủ thể
    [sky-masking] Mặt nạ bầu trời
    [background-masking] Mặt nạ nền
    [auto-tagging] Tự động gắn thẻ
    [culling-assist] Hỗ trợ chọn lọc
    [content-aware-remove] Gỡ theo nội dung
    [natural-language-edit] Chỉnh sửa bằng ngôn ngữ tự nhiên
   *[other] { $capability }
}
ai-feature-suggest-keywords = Gợi ý từ khóa
ai-provider-choice = { $provider ->
    [ollama-local] Với Ollama
    [mistral-cloud] Với Mistral AI ☁
    [claude-cloud] Với Anthropic Claude ☁
    [openai-compatible] Với máy chủ khác (tương thích OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Tắt
ai-settings-empty-hint = Từ khóa được gợi ý được thêm bằng “Gợi ý từ khóa” trong Thư viện.
ai-introduction-ollama = Ollama là ứng dụng miễn phí chạy các mô hình AI trên máy tính của bạn. Cài nó từ ollama.com rồi cài một mô hình có thể xem ảnh, như llava.
ai-introduction-mistral = Bạn cần một tài khoản tại Mistral AI, một công ty ở Pháp, và một khóa API từ console.mistral.ai. Mistral AI có thể tính phí bạn cho mỗi ảnh.
ai-introduction-anthropic = Bạn cần một tài khoản tại Anthropic, một công ty ở Mỹ, và một khóa API từ platform.claude.com. Anthropic tính phí bạn cho mỗi ảnh. Mô hình claude-haiku-5-5 rẻ hơn nhiều so với mặc định.
ai-introduction-openai-compatible = OpenAI và nhiều nhà cung cấp khác, cả các chương trình cho máy tính của bạn như LM Studio. Hầu hết nhà cung cấp cần một khóa API và tính phí bạn cho mỗi ảnh.
ai-settings-address = Địa chỉ
ai-settings-model = Mô hình
ai-settings-endpoint-hint = Như https://api.openai.com/v1
ai-settings-model-hint = Một mô hình có thể xem ảnh
ai-permission-local = Ảnh vẫn ở trên máy này.
ai-permission-remote = ☁ Ảnh được gửi đến { $server }
ai-permission-explanation = Chỉ khi bạn yêu cầu từ khóa hoặc một trợ lý mà bạn cho phép bên dưới. Chúng là bản sao thu nhỏ không có vị trí và siêu dữ liệu khác. Nhà cung cấp quyết định giữ chúng bao lâu.
ai-permission-allow = Cho phép gửi ảnh đến đó
ai-permission-assistants = Trợ lý cũng có thể gửi ảnh đến đó
ai-permission-assistants-hint = Cho các trợ lý bạn đã kết nối trong mục Trợ lý. Chúng chọn ảnh và nhà cung cấp có thể tính phí bạn cho mỗi ảnh
ai-api-key-label = Khóa API
ai-api-key-temporary = ✔ Được giữ đến khi bạn đóng Lumenark
ai-api-key-keychain = ✔ Trong chuỗi khóa của máy này
ai-api-key-remove = Gỡ khóa
ai-api-key-save = Lưu khóa
ai-check-connection = Kiểm tra kết nối
ai-check-no-photo-hint = Không gửi ảnh
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Sẵn sàng dùng mô hình { $model }
    [reachable-unknown] Có thể đến { $provider } nhưng nó không cho biết có { $model } hay không
    [model-missing] { $provider } không có mô hình { $model }
    [model-cannot-see] Mô hình { $model } không thể xem ảnh
    [ollama-status] Ollama trả về trạng thái { $status }
    [ollama-missing] Ollama không có mô hình { $model }. Cài nó bằng: ollama pull { $model }{"\u000A"}Mô hình đã cài: { $installed-kind ->
        [none] không có
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Chọn cách gợi ý từ khóa trong cài đặt trước
ai-allow-photos-first = Cho phép gửi ảnh đến nhà cung cấp trong cài đặt trước
ai-no-catalog-open = Không có danh mục nào được mở
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Không thể gợi ý từ khóa: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Không thể xóa khóa API khỏi chuỗi khóa: { $kind ->
    [missing] Khóa API không có trên máy này. Nhập lại nó trong cài đặt
    [locked] Chuỗi khóa của máy này bị khóa hoặc không có sẵn
    [not-working] Chuỗi khóa của máy này không hoạt động
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Nhập địa chỉ trước
ai-config-invalid-address = Đây không phải là địa chỉ
ai-config-invalid-endpoint = { $endpoint } không phải là địa chỉ
ai-config-enter-model = Nhập tên của một mô hình có thể xem ảnh
ai-config-invalid-model = Đây không phải là tên của một mô hình
ai-config-enter-api-key = Nhập khóa API của bạn trước
ai-config-insecure-api-key-address = Địa chỉ phải bắt đầu bằng https:// vì nếu không người khác có thể đọc khóa API
ai-config-invalid-api-key-characters = Khóa API chứa ký tự không hợp lệ
ai-config-provider-not-set-up = Nhà cung cấp { $provider } chưa được thiết lập
ai-keychain-missing = Khóa API không có trên máy này. Nhập lại nó trong cài đặt
ai-keychain-locked = Chuỗi khóa của máy này bị khóa hoặc không có sẵn
ai-keychain-not-working = Chuỗi khóa của máy này không hoạt động
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Không có ảnh
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } không trả lời kịp thời
    [unreachable] Không thể đến { $server }. Kiểm tra địa chỉ và kết nối internet
    [too-much-data] { $server } đã gửi quá nhiều dữ liệu
    [no-usable-answer] { $provider } không gửi câu trả lời nào dùng được
    [declined] { $provider } đã từ chối ảnh này
    [key-required] { $provider } cần một khóa API. Nhập nó trong cài đặt
    [key-rejected] { $provider } không chấp nhận khóa API. Kiểm tra nó trong cài đặt
    [no-credit] Tài khoản của bạn tại { $provider } không có tín dụng{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } không cho phép điều này với khóa API của bạn{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } không có mô hình { $model } hoặc địa chỉ sai{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } nhận quá nhiều yêu cầu hoặc tín dụng của bạn đã hết{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } đã chuyển. Nhập địa chỉ mới của nó trong cài đặt
    [server-problem] { $provider } đang có vấn đề ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } đã từ chối ảnh ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Không thể đến Ollama tại { $endpoint }. Cài nó từ ollama.com và khởi động nó
    [ollama-health-invalid-response] Phản hồi không hợp lệ từ Ollama: { $technical-details }
    [ollama-generate-unreachable] Không thể đến Ollama tại { $endpoint }: { $technical-details }. `ollama serve` có đang chạy không?
    [ollama-model-missing] Lỗi Ollama { $status }: { $technical-details }
    [ollama-provider-status] Lỗi Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON không hợp lệ từ Ollama: { $technical-details }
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
ai-error-unsupported-capability = nhà cung cấp '{ $provider }' không hỗ trợ khả năng { $capability ->
    [denoise] Khử nhiễu
    [sharpen] Làm nét
    [super-resolution] Siêu phân giải
    [subject-masking] Mặt nạ chủ thể
    [sky-masking] Mặt nạ bầu trời
    [background-masking] Mặt nạ nền
    [auto-tagging] Tự động gắn thẻ
    [culling-assist] Hỗ trợ chọn lọc
    [content-aware-remove] Gỡ theo nội dung
    [natural-language-edit] Chỉnh sửa bằng ngôn ngữ tự nhiên
   *[other] { $capability }
}
ai-error-no-keywords = Câu trả lời không có từ khóa
ai-error-cancelled = thao tác đã hủy
ai-error-no-provider = không có nhà cung cấp nào được gán cho khả năng { $capability ->
    [denoise] Khử nhiễu
    [sharpen] Làm nét
    [super-resolution] Siêu phân giải
    [subject-masking] Mặt nạ chủ thể
    [sky-masking] Mặt nạ bầu trời
    [background-masking] Mặt nạ nền
    [auto-tagging] Tự động gắn thẻ
    [culling-assist] Hỗ trợ chọn lọc
    [content-aware-remove] Gỡ theo nội dung
    [natural-language-edit] Chỉnh sửa bằng ngôn ngữ tự nhiên
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Đợi các ảnh khác hoặc dừng tìm từ khóa
ai-keyword-start = Đang tìm từ khóa cho { $count ->
    [one] { $count } ảnh
   *[other] { $count } ảnh
} với { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Không có từ khóa nào được thêm
   *[nonzero] Đã thêm từ khóa vào { $tagged ->
        [one] { $tagged } ảnh
       *[other] { $tagged } ảnh
    }
}{ $stopped-kind ->
    [stopped] , và đã dừng trước khi tất cả { $total } hoàn tất
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } ảnh
       *[other] { $failed } ảnh
    } thất bại: { $problem }
}
ai-keyword-progress-hint = Đang tìm từ khóa với { $provider }
ai-keyword-progress-count = { $done } trên { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Ảnh được gửi đến { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Thay đổi bởi trợ lý
assistant-log-description = Những gì trợ lý đã làm trong thư viện này, mới nhất trước. Chỉnh sửa của một ảnh có thể được hoàn tác trong Phát triển.
assistant-log-read-error = Không thể đọc các thay đổi: { $technical-details }
assistant-log-empty = Trợ lý chưa thay đổi gì
assistant-log-only-last = Chỉ { $count } cuối cùng được hiển thị.
assistant-log-title = { $tool ->
    [rating] Xếp hạng
    [color-label] Nhãn màu
    [flag] Cờ
    [keywords] Từ khóa
    [new-folder] Thư mục mới
    [custom-fields] Trường tùy chỉnh
    [preset] Thiết lập sẵn
    [new-layer] Lớp mới
    [layer] Lớp
    [import-started] Đã bắt đầu nhập
    [import-stopped] Đã dừng nhập
    [import-ended] Đã kết thúc nhập
    [asked-for-keywords] Đã yêu cầu từ khóa
    [ai-keywords] Từ khóa AI
    [ai-denoise] Khử nhiễu AI
    [server-settings] Cài đặt của máy chủ
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Xếp hạng: { $value }
    [color-label] Nhãn màu: { $value }
    [flag] Cờ: { $value }
    [keywords] Từ khóa: { $value }
    [new-folder] Thư mục mới: { $value }
    [preset] Thiết lập sẵn: { $value }
    [new-layer] Lớp mới: { $value }
    [layer] Lớp: { $value }
    [import-started] Đã bắt đầu nhập: { $value }
    [import-ended] Đã kết thúc nhập: { $value }
    [asked-for-keywords] Đã yêu cầu từ khóa: { $value }
    [ai-keywords] Từ khóa AI: { $value }
    [ai-denoise] Khử nhiễu AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Chưa xong
    [partial] Chỉ một phần hoạt động
    [error] Thất bại
    [rejected] Bị từ chối, không có gì thay đổi
    [unknown] Bị gián đoạn, có thể đã thay đổi gì đó
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } ảnh hoặc hơn
   *[other] { $count } ảnh hoặc hơn
}
assistant-log-show = Hiện
assistant-log-show-hint = Chọn các ảnh này trong Thư viện
assistant-log-disabled-import = Hoàn tất nhập hoặc so sánh trước
assistant-log-disabled-missing = Thư viện không còn các ảnh này nữa
assistant-log-no-photos = Không có ảnh
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Một máy chủ do bạn hoặc người bạn quen chạy, cho album và dự án chia sẻ. Lumenark hoạt động đầy đủ mà không cần nó.
hub-settings-toggle = Dùng một Lumenark Hub
hub-status-waiting = Đang chờ Hub…
hub-field-server = Máy chủ
hub-field-port = Cổng
hub-address-https-hint = Lumenark kết nối bằng HTTPS. Để trống cổng nếu bạn không biết.
hub-button-connect = Kết nối
hub-setup-found = ✔ Đã tìm thấy Hub { $version }. Bạn muốn kết nối máy này thế nào?
hub-setup-kind-first = Hub mới
hub-setup-kind-add = Tôi có máy tính khác
hub-setup-kind-join = Tôi được mời
hub-setup-kind-recover = Tôi mất các máy tính
hub-setup-desc-first = Máy này trở thành máy tính đầu tiên của Hub. Bạn nhận một mã khôi phục cần giữ ở nơi an toàn.
hub-setup-desc-add = Mở trang này trên một máy tính đã kết nối, chọn “Thêm một máy tính” và nhập mã ở đây. Máy này sau đó nhận mọi quyền của bạn.
hub-setup-desc-join = Nhập mã ai đó đã cho bạn cho dự án của họ. Mã chỉ dùng một lần và trong 15 phút.
hub-setup-desc-recover = Nhập mã khôi phục của bạn. Mọi máy tính khác của bạn mất quyền truy cập. Mã chỉ dùng một lần và bạn nhận một mã mới.
hub-field-recovery-code = Mã khôi phục
hub-field-code = Mã
hub-field-computer-name = Tên của máy này
hub-field-your-name = Tên của bạn
hub-field-your-name-hint = Người khác thấy nó
hub-button-set-up = Thiết lập Hub
hub-button-connect-computer = Kết nối máy này
hub-button-join-project = Tham gia dự án
hub-button-recover = Khôi phục quyền truy cập
hub-connected-server = Máy chủ: { $server }
hub-button-change-server = Đổi…
hub-status-connected = ✔ Đã kết nối, phiên bản { $version }
hub-guest-description = Hub này thuộc về người khác. Bạn có thể tham gia dự án của họ nhưng không được chia sẻ dự án của mình hoặc xuất bản album.
hub-computers-guest = Máy tính của bạn có quyền truy cập:
hub-computers-owner = Máy tính có quyền truy cập:
hub-computer-since = từ { $date }
hub-computer-this = Máy này
hub-warning-lost-code = Bạn không có mã khôi phục nào hoạt động vì câu trả lời của Hub với nó đã bị mất. Tạo một mã mới để bạn không mất quyền truy cập.
hub-button-add-computer = Thêm một máy tính
hub-button-add-computer-hint = Cho người khác, hãy chia sẻ một dự án và mời họ ở đó
hub-button-new-recovery-code = Mã khôi phục mới…
hub-button-new-recovery-code-hint = Nếu bạn không tìm thấy mã của mình hoặc người khác đã thấy nó
hub-button-disconnect = Ngắt kết nối máy này
hub-button-disconnect-local = Ngắt kết nối mà không báo Hub
hub-button-disconnect-local-hint = Xóa khóa khỏi máy này. Hub vẫn liệt kê máy tính đến khi bạn gỡ nó trên máy khác
hub-pairing-code-label = Nhập mã này trên máy tính kia:
hub-pairing-code-expiry = Nó chỉ dùng một lần và thêm { $minutes } phút nữa.
hub-pairing-code-warning = Chỉ cho máy tính của bạn: ai có mã này nhận mọi quyền của bạn.
hub-question-remove-title = Gỡ “{ $name }”?
hub-question-remove-text = Nó mất quyền truy cập Hub ngay lập tức. Ảnh và chỉnh sửa của nó vẫn ở trên nó.
hub-question-disconnect-title = Ngắt kết nối máy này?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Máy này mất quyền truy cập Hub. Ảnh và chỉnh sửa của bạn vẫn ở đây.{ $only-kind ->
    [only] { " " }Nó là máy tính duy nhất có quyền truy cập nên bạn chỉ có thể lấy lại bằng mã khôi phục.
   *[other] { "" }
}
hub-question-change-server-title = Đổi máy chủ?
hub-question-change-server-text = Một máy chủ khác cần thiết lập riêng và các dự án chia sẻ dừng đồng bộ. Máy này giữ quyền truy cập vào máy chủ hiện tại. Nếu bạn không muốn vậy, ngắt kết nối nó trước.
hub-question-new-recovery-code-title = Tạo mã khôi phục mới?
hub-question-new-recovery-code-text = Mã bạn đang có ngừng hoạt động ngay lập tức. Mọi máy tính giữ quyền truy cập.
hub-button-disconnect-confirm = Ngắt kết nối
hub-button-create-confirm = Tạo
hub-recovery-code-title = Lưu mã khôi phục của bạn
hub-recovery-code-description = Nếu bạn mất mọi máy tính, mã này là cách duy nhất quay lại Hub của bạn. Các mã trước không hoạt động nữa. Nó không được hiện lại và Lumenark không lưu nó.
hub-recovery-code-saved-toggle = Tôi đã lưu mã ở nơi an toàn
hub-button-done = Xong
hub-status-disconnected = Máy này đã ngắt kết nối khỏi Hub
hub-status-disconnected-removal = Đã ngắt kết nối. Gỡ cả máy này khỏi danh sách trên máy khác
hub-status-connected-success = Máy này đã kết nối với Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Có thể nó đã hoạt động, hãy thử lại
hub-problem-name-not-saved = Hub không nhận tên của bạn. Lưu lại nó. { $problem }
hub-problem-key-refused-access-lost = Hub không còn chấp nhận khóa của máy này nữa. Kết nối lại nó. Ảnh và chỉnh sửa của bạn vẫn ở đây

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Nhập địa chỉ của máy chủ
    [invalid] “{ $server }” không phải là địa chỉ của máy chủ
    [has-credentials] Địa chỉ không được chứa tên người dùng hoặc mật khẩu
    [has-extra] Chỉ nhập máy chủ, như { $host }, không có phần sau nó
    [needs-https] Lumenark chỉ kết nối bằng HTTPS vì nếu không người khác trong mạng có thể đọc khóa. Hub cần một chứng chỉ
    [invalid-port] Cổng phải từ 1 đến 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } đã kết thúc kết nối
    [certificate] Máy này không tin chứng chỉ của { $server }. Cài chứng chỉ trong hệ điều hành hoặc kiểm tra địa chỉ
    [timeout] { $server } không trả lời kịp thời
    [unreachable] Không thể đến { $server }. Kiểm tra địa chỉ và kết nối
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Không có Lumenark Hub tại { $server }. Kiểm tra địa chỉ và cổng
hub-error-hub-is-newer = Hub này quá mới cho phiên bản Lumenark này. Cập nhật Lumenark (Hub { $version })
hub-error-hub-is-older = Hub này quá cũ cho phiên bản Lumenark này. Cập nhật Hub (Hub { $version })
hub-error-key-refused = Hub không còn chấp nhận khóa của máy này nữa. Kết nối lại
hub-error-already-set-up = Hub này đã được thiết lập. Thêm máy này bằng mã từ một máy đã kết nối
hub-error-invalid-code = Mã sai, đã được dùng hoặc đã hết hạn. Yêu cầu mã mới
hub-error-not-allowed = Bạn không có quyền làm điều này. Hỏi chủ Hub
hub-error-needs-https = Hub không chấp nhận kết nối không có HTTPS
hub-error-busy = Hub nhận quá nhiều yêu cầu. Thử lại sau { $seconds } giây
hub-error-not-found = Hub không còn có thứ này nữa
hub-error-access-ended = Bạn không còn truy cập dự án này nữa
hub-error-not-ready = Tệp chưa có trong Hub
hub-error-too-large = Hub không nhận tệp có kích thước này
hub-error-refused = Hub không thể làm điều này: { $technical-details }
hub-error-hub = Hub có vấn đề: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Plugin thêm các hiệu ứng mà bạn dùng như lớp. Chúng không thể đọc tệp của bạn hoặc dùng mạng.
plugin-install = Cài đặt…
plugin-install-hint = Chọn một tệp .wasm
plugin-none-installed = Không có plugin nào được cài.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Đã cài plugin “{ $name }”
plugin-status-updated = Đã cập nhật plugin “{ $name }”
plugin-effect-menu = Hiệu ứng
plugin-effect-menu-empty = Hiệu ứng đến từ plugin
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Hiệu ứng này không hoạt động: { $technical-details }. Ảnh được hiển thị không có nó. Để xuất ảnh, ẩn lớp này.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Không thể đổi hiệu ứng: { $technical-details }
plugin-enabled-hint = Plugin có thể được dùng hay không
plugin-remove-confirmation = Ảnh có hiệu ứng này sau đó được hiển thị không có nó. Chúng chỉ được xuất nếu lớp được ẩn.
plugin-remove-confirm = Gỡ plugin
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
plugin-file-filter = Plugin
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Không thể dùng plugin: đây không phải là plugin cho Lumenark
plugin-error-manifest = Không thể dùng plugin: mô tả của plugin sai: { $technical-details }
plugin-error-too-new = Không thể dùng plugin: plugin cần phiên bản Lumenark mới hơn
plugin-error-access = Không thể dùng plugin: plugin muốn truy cập thứ gì đó mà Lumenark không cho phép: { $technical-details }
plugin-error-incomplete = Không thể dùng plugin: plugin không hoàn chỉnh: { $technical-details }
plugin-error-damaged = Không thể dùng plugin: plugin bị hỏng: { $technical-details }
plugin-error-too-slow = Không thể dùng plugin: plugin mất quá lâu
plugin-error-stopped = Không thể dùng plugin: plugin dừng với lỗi: { $technical-details }
