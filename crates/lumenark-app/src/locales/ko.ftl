# lumenark: tag = ko
# lumenark: autonym = 한국어
# lumenark: script = Kore
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (개발 버전)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark을(를) 닫아야 합니다: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = 준비됨
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = 더 느린 CPU 렌더러 사용 중 ({ $technical-details })
status-without-effect = 효과 "{ $name }"을(를) 사용할 수 없습니다: { $technical-details }
error-folder-open = 폴더를 열지 못했습니다: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = 버전 { $version }
settings-label = 설정
shortcut-hint = { $action } ({ $shortcut })
menu-settings = 설정…
menu-plugins = 플러그인…
menu-galleries = 갤러리…
menu-shared-projects = 공유 프로젝트…
menu-import-history = 가져오기 기록…
menu-assistant-changes = 어시스턴트 변경 사항…
menu-catalog-backup = 카탈로그 백업…
menu-about = 정보…
menu-exit = 종료
menu-tooltip = 메뉴
module-library = 라이브러리
module-develop = 현상
module-export = 내보내기
module-print = 인쇄
module-export-hint-library = 먼저 내보낼 사진을 선택하세요
module-export-hint-photo = 먼저 사진을 여세요
about-title = Lumenark 정보
about-credits = 크레딧
about-license = 라이선스:
about-home-page = 홈 페이지
device-lost-saved = 그래픽 카드가 응답하지 않아 Lumenark을(를) 닫아야 합니다. 편집 내용이 저장되었습니다. Lumenark을(를) 다시 시작하세요.
device-lost-unsaved = 그래픽 카드가 응답하지 않아 Lumenark을(를) 닫아야 합니다. 최근 편집 내용을 저장하지 못했습니다. Lumenark을(를) 다시 시작하세요.
exit-save-error = 최근 편집 내용을 저장하지 못했습니다: { $technical-details }
status-photo-count = { $count }장
status-video-opened = 동영상이 기본 플레이어에서 열렸습니다
error-video-play = 동영상을 재생하지 못했습니다: { $technical-details }
error-thumbnail-create = 미리보기 이미지를 만들지 못했습니다: { $technical-details }
error-catalog-read = 카탈로그를 읽지 못했습니다: { $technical-details }
status-other-edits = { $author }님도 이 사진을 편집했습니다. 해당 편집 내용은 기록에 있습니다
status-other-edits-assistant = 어시스턴트도 이 사진을 편집했습니다. 해당 편집 내용은 기록에 있습니다
status-edits-saved-again = 편집 내용이 다시 저장됩니다
error-edits-save-retry = 편집 내용 저장에 실패했습니다. 다시 시도 중: { $technical-details }
status-shared-photo-read-only = 공유 프로젝트의 이 사진은 편집할 수 없습니다. 편집하려면 가상 사본을 만드세요
error-edits-read = 편집 내용을 읽지 못했습니다: { $technical-details }
error-soft-proof = 소프트 프루프가 꺼져 있습니다: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = 라이브러리 확인 중…
recovery-repairing = 라이브러리 복구 중. 몇 분 걸릴 수 있습니다…
recovery-replacing = 라이브러리 여는 중…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] 세부 정보: 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 세부 정보: 백업이 사라졌습니다: { $path }
    [damaged-copy] 세부 정보: 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 세부 정보: 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 세부 정보: 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 세부 정보: 카탈로그가 사용 중입니다
    [catalog-damaged] 세부 정보: 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] 세부 정보: { $technical-details }
}
recovery-damaged-title = 라이브러리가 손상되었습니다
recovery-damaged-text = 라이브러리와 편집 내용이 포함된 파일의 일부를 읽을 수 없습니다. 사진에는 영향이 없습니다. Lumenark이(가) 복구를 시도할 수 있으며, 손상된 파일은 보관합니다.
recovery-damaged-open = 복구하지 않고 계속할 수 있지만, 사진이 누락될 수 있고, 손상이 악화될 수 있으며, 지금 변경한 내용이 손실될 수 있습니다.
recovery-wait = 복구하려면 가져오기, 내보내기 및 기타 작업이 끝날 때까지 기다리세요.
recovery-repair = 복구 시도
recovery-show-backups = 백업 보기…
recovery-not-now = 나중에
recovery-close = Lumenark 닫기
recovery-try-again = 다시 시도
recovery-incomplete-title = 라이브러리를 부분적으로만 복구할 수 있습니다
recovery-saved-photos = { $count }장의 사진을 저장할 수 있습니다.
recovery-lost-photos = 최소 { $count }장의 사진이 라이브러리에서 손실되었습니다. 해당 파일은 영향받지 않으며, 다시 가져올 수 있습니다.
recovery-lost-edits = { $count }장의 사진이 이전 편집으로 돌아가거나 편집 내용이 없습니다.
recovery-lost-others = 최소 { $count }개의 다른 항목이 손실되었습니다. 기록 단계, 폴더 또는 키워드 등입니다.
recovery-left-projects = 공유 프로젝트의 연결이 끊어져 다른 사람에게서 아무것도 제거되지 않습니다. 다시 참여할 수 있습니다.
recovery-lost-files = 손실된 사진의 파일
recovery-copy-files = 목록 복사
recovery-backup = 가장 최근의 정상 백업은 { $time }이며, { $count }장의 사진이 있습니다.
recovery-no-backup = 백업 폴더에 정상 백업이 없습니다.
recovery-kept = 손상된 파일은 무엇을 선택하든 보관됩니다.
recovery-use-repaired = 복구된 라이브러리 사용
recovery-restore = 이 백업 복원
recovery-failed-title = 라이브러리를 복구할 수 없습니다
recovery-empty = 빈 라이브러리로 시작…
recovery-empty-title = 빈 라이브러리로 시작할까요?
recovery-empty-text = 사진은 원래 위치에 그대로 있고, 다시 가져올 수 있습니다. 새 라이브러리에는 편집 내용, 평가, 폴더 및 키워드가 없습니다. 손상된 파일은 보관됩니다.
recovery-empty-accept = 빈 상태로 시작
recovery-status-repaired = 라이브러리가 복구되었고 손실이 발견되지 않았습니다. { $count }장의 사진이 있습니다. 손상된 파일은 { $path }(으)로 보관됩니다
recovery-status-replaced = 라이브러리가 준비되었습니다. 손상된 파일은 { $path }(으)로 보관됩니다

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = 설정
settings-page-general = 일반
settings-page-appearance = 모양
settings-page-import = 가져오기
settings-page-metadata = 메타데이터
settings-page-collaboration = 협업
settings-page-color = 화면 및 인쇄
settings-page-pen = 펜 및 태블릿
settings-page-export = 내보내기
settings-page-codecs = 코덱
settings-page-backup = 백업
settings-page-ai = AI
settings-page-plugins = 플러그인
settings-page-shortcuts = 단축키
settings-metadata-creator = 제작자 및 저작권
settings-metadata-custom-fields = 사용자 정의 필드
settings-metadata-custom-templates = 사용자 정의 필드 템플릿
settings-metadata-sidecars = XMP 사이드카
settings-color-screen = 화면 색상
settings-color-hdr = 하이 다이나믹 레인지
settings-color-soft-proof = 소프트 프루프
settings-export-defaults-hint = 내보내기에서와 동일한 선택 사항입니다. 프리셋 없이 내보내는 모든 사진에 사용됩니다.
language-title = 언어
language-system-default = 시스템 기본값
catalog-label-source = { $autonym } · 원본
catalog-label-ai-draft = { $autonym } · AI 초안
catalog-label-ai-assisted-reviewed = { $autonym } · AI 지원 · 검토됨
catalog-label-unreviewed = { $autonym } · 미검토
catalog-label-reviewed = { $autonym } · 검토됨
language-catalog-not-loaded = 카탈로그 "{ $requested }"을(를) 로드할 수 없습니다.
language-explicit-fallback = "{ $requested }"을(를) 사용할 수 없습니다. { $active-name }({ $active-tag })(을)를 사용합니다.
language-explicit-matched = "{ $requested }"이(가) { $active-name }({ $active-tag })(으)로 일치합니다.
language-system-fallback = 설치된 카탈로그와 일치하는 시스템 언어가 없습니다. { $active-name }({ $active-tag })(을)를 사용합니다.
# The button opens the folder where users put language files.
language-open-folder = 언어 폴더 열기
language-open-folder-hint = 이 폴더에 언어 파일(.ftl)을 넣어 언어를 추가하거나 수정한 다음, 언어를 다시 선택하세요
language-progress = { $total }개 중 { $translated }개 텍스트가 번역되었습니다. 나머지는 영어로 표시됩니다.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = "{ $file }"을(를) 사용할 수 없습니다: { $technical-details }
language-file-says-english = "{ $file }"이(가) 여전히 영어라고 표시됩니다. 상단의 "# lumenark:"로 시작하는 줄을 변경하세요
language-file-right-to-left = "{ $file }"을(를) 사용할 수 없습니다: Lumenark은(는) 아직 오른쪽에서 왼쪽으로 쓰는 텍스트를 표시할 수 없습니다
language-file-outdated = "{ $file }"에 이 Lumenark 버전에 맞지 않는 텍스트가 { $count }개 있습니다. 해당 텍스트는 영어로 표시됩니다.
language-system-effective = 적용된 언어: { $active-name } ({ $active-tag }).
settings-profiles-title = 설정 프로필
settings-profiles-description = 집용, 스튜디오용 등 서로 다른 설정 집합입니다.
settings-start-with = 시작 시
settings-show-filmstrip = 사진 아래에 필름스트립 표시
settings-read-ahead = 다음 및 이전 사진을 미리 읽기
settings-read-ahead-hint = 더 빨리 열리지만 최대 1GB의 메모리가 필요합니다
settings-histogram = 히스토그램
histogram-brightness = 밝기
settings-show-photo-map = 위치 정보가 있는 사진의 지도 표시
settings-map-privacy = 지도는 OpenStreetMap에서 제공되며, 보는 영역을 알 수 있습니다. 지도가 없으면 Lumenark은(는) 연결하지 않으며, 좌표와 장소는 계속 표시됩니다.
settings-restore-panel-layout = 패널 레이아웃 복원
settings-restore-panel-layout-hint = 사진 옆의 패널을 처음 위치로 되돌립니다
status-panels-restored = 패널이 처음 위치로 돌아갔습니다
settings-interface-title = 인터페이스
settings-reset-interface = 인터페이스 초기화…
settings-reset-interface-hint = Lumenark을(를) 처음 시작했을 때 모습으로 되돌립니다
settings-reset-confirmation = 테마, 텍스트 크기, 패널과 크기, 필름스트립, 히스토그램, 미리보기 이미지 크기, Lumenark 시작 방식 및 언어가 시스템 기본값으로 초기화됩니다. 저장하지 않은 테마 변경 사항은 손실됩니다.
settings-reset-preserved = 사진, 편집 내용, 저장된 테마, 설정 프로필, 단축키 및 기타 모든 설정은 유지됩니다.
settings-reset-confirm = 초기화
dialog-cancel = 취소
status-interface-reset = 인터페이스가 처음 모습으로 돌아갔습니다
settings-import-description = 사진을 가져올 때 제안되는 사항입니다. 매번 변경할 수 있습니다.
settings-import-photos = 사진 가져오기
settings-new-raw = 새 RAW 사진
settings-sharpen-new-raw = 선명하게 하기 및 노이즈 제거로 시작
settings-sharpen-new-raw-hint = 카메라가 JPEG 사진에 하는 것과 같습니다. 노이즈 제거는 ISO 값에 따라 달라집니다. 이미 라이브러리에 있는 사진은 변경되지 않습니다.
settings-correct-lens-new-raw = 보정된 렌즈로 시작
settings-correct-lens-new-raw-hint = 렌즈 데이터베이스를 사용하거나 카메라가 사진에 저장한 정보를 사용합니다. 이미 라이브러리에 있는 사진은 변경되지 않습니다.
settings-watched-folder = 감시 폴더
settings-files = 파일
settings-tethered-sessions = 테더링 세션

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = 프로필로 저장…
profile-none = 없음
profile-selected-changed = { $name }(변경됨)
profile-no-profiles = 아직 프로필이 없습니다
profile-save-as = 다른 이름으로 저장…
profile-save-as-hint = 모든 설정과 패널 레이아웃을 이름으로 저장
profile-import = 가져오기…
profile-import-hint = 파일에서 프로필을 추가하고 사용
profile-undo-switch = 전환 취소
profile-undo-switch-hint = 이전 설정을 되돌립니다
profile-always-start = 항상 이 프로필로 시작
profile-always-start-hint = 설정 변경 사항은 프로필을 업데이트할 때만 유지됩니다
profile-name-hint = 이름
profile-rename = 이름 바꾸기
profile-rename-menu = 이름 바꾸기…
profile-replace = 바꾸기
profile-save = 저장
status-profile-previous-restored = 이전 설정이 복원되었습니다
status-profile-renamed = 프로필 이름을 "{ $name }"(으)로 변경했습니다
status-profile-deleted = 프로필 "{ $name }"을(를) 삭제했습니다
status-profile-start-with = Lumenark이(가) 프로필 "{ $name }"(으)로 시작합니다
status-profile-start-last = Lumenark이(가) 마지막 설정으로 시작합니다
error-profile-use = 프로필을 사용하지 못했습니다: { $technical-details }
profile-rejected-settings = 이 Lumenark 버전에서는 다음을 사용할 수 없습니다: { $names }
error-profile-save = 프로필을 저장하지 못했습니다: { $technical-details }
status-profile-applied = "{ $name }"의 설정이 적용되었습니다
status-profile-saved = 프로필 "{ $name }"을(를) 저장했습니다
error-profiles-save = 프로필을 저장하지 못했습니다: { $technical-details }
status-profile-exported = { $path }(으)로 내보냈습니다
error-profile-export = 프로필을 내보내지 못했습니다: { $technical-details }
error-profile-import = 프로필을 가져오지 못했습니다: { $technical-details }
status-profile-imported = 프로필 "{ $name }"을(를) 가져왔습니다
profile-import-missing-header = 이 컴퓨터에 없으므로 사용자 설정이 유지됩니다:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] 화면 색상 프로필: { $path }
    [soft-proof-profile] 소프트 프루프용 프로필: { $path }
    [export-color-profile] 내보내기용 색상 프로필: { $path }
    [export-folder] 내보내기 폴더: { $path }
    [import-folder] 가져오기 폴더: { $path }
    [watched-folder] 감시 폴더: { $path }
    [watched-destination] 감시 폴더의 사진 폴더: { $path }
    [tether-folder] 테더링 폴더: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = 업데이트
profile-update-hint = 현재 설정을 "{ $name }"에 저장
profile-update-disabled-hint = 설정이 프로필과 동일합니다
profile-more = 더 보기
profile-export-menu = 내보내기…
profile-export-hint = 다른 컴퓨터용 파일로 저장합니다. 제작자 및 저작권 텍스트와 폴더 이름이 포함되지만 백업 설정은 포함되지 않습니다
profile-delete = 삭제
profile-delete-hint = 현재 설정은 그대로 유지됩니다
profile-file-filter = 설정 프로필

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = 블랙 포인트 보상
settings-black-point-compensation-hint = 어떤 인쇄물도 화면만큼 어둡지 않으므로 그림자를 약간 밝게 합니다. 이 기능이 없으면 매우 어두운 그림자의 세부 정보가 손실됩니다. 최신 프로필(버전 4)의 지각적 테이블은 항상 이렇게 동작합니다.
settings-soft-proof-enabled = 인쇄했을 때 모습을 사진으로 표시
settings-soft-proof-no-profile = 프로필: 프로필 없음
settings-soft-proof-profile = 프로필: { $file-name }
settings-soft-proof-profile-hint = RGB 또는 CMYK용 프린터 및 용지의 ICC 프로필
file-filter-color-profiles = 색상 프로필
settings-soft-proof-intent = 인텐트
rendering-intent = { $intent ->
   *[perceptual] 지각적
    [relative-colorimetric] 상대 색도계
}
settings-gamut-warning = 색역 경고
settings-gamut-warning-hint = 프린터가 재현할 수 없는 색상을 강조 표시합니다.
settings-watermark-enabled = 내보내기 시 워터마크
settings-watermark-enabled-hint = 모든 내보내기에 적용됩니다. 프로젝트 워터마크가 이 설정을 재정의합니다.
settings-watermark-text = 텍스트
settings-watermark-position = 위치
settings-watermark-size = 크기
settings-watermark-size-value = 너비의 { $scale }
settings-watermark-opacity = 불투명도
settings-watermark-color = 색상
watermark-position = { $position ->
   *[top-center] 위쪽 가운데
    [top-left] 위쪽 왼쪽
    [top-right] 위쪽 오른쪽
    [center-left] 가운데 왼쪽
    [center] 가운데
    [center-right] 가운데 오른쪽
    [bottom-left] 아래쪽 왼쪽
    [bottom-center] 아래쪽 가운데
    [bottom-right] 아래쪽 오른쪽
}
watermark-color = { $color ->
   *[white] 흰색
    [black] 검정
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = 어시스턴트가 라이브러리를 변경했습니다
status-assistant-changed = 어시스턴트가 사진 { $count }장을 변경했습니다
status-assistant-edited-photo = { $author }님이 이 사진을 편집했습니다. 실행 취소할 수 있습니다
status-assistant-edited-photo-default = 어시스턴트가 이 사진을 편집했습니다. 실행 취소할 수 있습니다
error-assistant-read-edits = 다른 곳에서 만든 편집 내용을 읽지 못했습니다: { $technical-details }
error-edited-elsewhere = 사진이 다른 곳에서 동시에 편집되었습니다
settings-assistants-title = 어시스턴트
settings-assistants-description = Claude와 같은 MCP 어시스턴트는 사진을 가져오고, 라이브러리를 검색하며, 사진을 평가하고 편집할 수 있습니다. Lumenark이(가) 열려 있는 동안에도 작동합니다.
settings-assistants-allow-changes = 변경 허용
settings-assistants-allow-changes-hint = 어시스턴트는 사진을 삭제하거나 원본 파일을 변경할 수 없습니다
settings-assistants-install-instructions = 어시스턴트의 MCP 설정에 다음을 추가하고 다시 시작하세요:
action-copy = 복사
status-assistant-settings-copied = 어시스턴트 설정을 복사했습니다
settings-assistants-privacy = 어시스턴트는 보는 내용을 공급자에게 보낼 수 있으며, 사진 미리보기도 포함됩니다.
settings-assistants-show-changes-hint = 이 라이브러리에서 어시스턴트가 한 작업
settings-assistants-show-changes = 변경 사항 보기…
status-compare-on = 전후 비교 켜짐 — 구분선을 드래그하세요
status-compare-off = 전후 비교 꺼짐

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = 사진
error-open-photo = 사진을 열지 못했습니다: { $technical-details }
status-opening-photo = { $path } 여는 중…
status-needs-original = 원본이 필요하지만 다른 컴퓨터에 있어 아직 여기에 없습니다
error-open-image = 이미지를 열지 못했습니다: { $technical-details }
status-photo-loaded = 로드됨: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = 로드됨: { $filename } ({ $width }x{ $height }). 외부 편집 발견: { $fields }. 호환되는 경우 지원되는 전역 필드가 가져와집니다
opening-report-title = { $report-kind ->
   *[develop] { $filename }의 현상 호환성
    [combined] { $filename }의 가져오기 보고서
    [comments] { $filename }의 댓글 가져오기 문제
}
status-project-preset-applied = 프로젝트 프리셋 "{ $preset-name }" 적용됨
error-open-compare-photo = 비교 사진을 열지 못했습니다: { $technical-details }
dialog-edits-save-confirm = 최근 편집 내용을 저장하지 못했습니다: { $technical-details }{ "\u000A\u000A" }계속해서 손실할까요?
error-file-missing = 파일이 없거나 드라이브가 연결되어 있지 않습니다: { $path }
error-photo-missing = 사진이 없거나 드라이브가 연결되어 있지 않습니다
error-file-changed = 가져온 후 다른 프로그램이 파일을 변경했습니다: { $path }
error-project-folder-not-found = 프로젝트 "{ $project }"의 디스크 폴더를 찾을 수 없습니다: { $path }. 드라이브를 연결하거나 프로젝트 설정에서 다른 폴더를 선택하세요
error-image-not-in-catalog = 사진이 카탈로그에 없습니다: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = 백업이 사라졌습니다: { $path }
error-restore-from-itself = 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
error-damaged-copy = 사본이 원본 파일과 다릅니다
error-would-overwrite-original = 원본 이미지를 덮어쓰지 않습니다: { $path }
error-destination-exists = 대상 파일이 이미 있습니다: { $path }
error-destination-required = 카메라 또는 메모리 카드의 사진은 폴더로 복사해야 합니다
error-folder-missing = 이 폴더가 없습니다: { $path }
error-source-missing = 원본 폴더가 없거나 드라이브가 연결되어 있지 않습니다: { $path }
error-destination-missing = 대상 폴더가 없거나 드라이브가 연결되어 있지 않습니다: { $path }
error-copy-changed = 라이브러리에 이 사진이 있지만 파일이 없거나 변경되었습니다: { $path }
error-camera-locked = 카메라에 사진이 표시되지 않습니다. 잠금을 해제하고 요청하면 파일 접근을 허용하세요
error-camera-in-use = 다른 프로그램이 카메라를 사용 중입니다. 사진을 표시하는 프로그램을 닫은 다음 카메라를 다시 연결하세요
error-camera-not-allowed = 시스템이 카메라 접근을 허용하지 않습니다
error-camera-disconnected = 카메라 연결이 끊어졌습니다
error-camera-missing = 이 카메라가 연결되어 있지 않습니다: { $camera }. 연결하고 켠 다음 계속하세요
error-photo-not-on-camera = 사진이 더 이상 카메라에 없습니다
error-job-missing = 이 가져오기가 더 이상 없습니다
error-job-running = 이 가져오기가 이미 실행 중입니다
error-job-not-startable = 이 가져오기가 완료되었습니다
error-job-version = 이 가져오기는 다른 앱 버전에서 저장되었습니다(형식 { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = 프로젝트가 아직 공유 중입니다
error-no-camera-jpeg = 이 사진에는 카메라 JPEG가 없습니다
error-destination-on-camera = 대상 폴더가 카메라 또는 메모리 카드에 있습니다
error-camera-not-watchable = 카메라가 아닌 폴더만 감시할 수 있습니다
error-relative-destination = 대상 폴더에 전체 경로가 필요합니다
error-nested-rule = 스마트 폴더는 다른 스마트 폴더를 기반으로 할 수 없습니다
error-no-repair-source = 충분히 큰 사진의 다른 부분이 없습니다. 더 작은 크기를 사용하세요
error-repair-not-found = 복원이 더 이상 존재하지 않습니다
error-unknown-denoise-network = 이 사진의 노이즈는 더 최신 앱 버전으로 제거되었습니다
error-cancelled = 취소됨
error-no-subject = 거기에는 뚜렷한 피사체가 없습니다. 상자를 더 가깝게 그리거나 브러시를 사용하세요
error-no-people = 사진에서 찾지 못했습니다. 사람이 충분히 크고 보여야 합니다
error-no-faces = 사진에서 얼굴을 찾지 못했습니다. 충분히 크고 보여야 합니다
error-no-sky = 이 사진에서 하늘을 찾지 못했습니다. 브러시나 그라디언트를 대신 사용하세요
error-lens-profile-library-full = 렌즈 프로필 라이브러리가 파일 또는 디코딩 크기 제한에 도달했습니다
error-no-lines = 명확한 선이 충분하지 않습니다. 벽이나 가장자리를 따라 몇 개 그리세요
error-nothing-to-group = 그룹화할 레이어가 없습니다
error-reimport-changed = 다시 가져오기 미리 보기 후 사이드카 또는 카탈로그 상태가 변경되었습니다: { $path }. 다시 미리 보세요
error-file-of-other-photo = 이 파일은 라이브러리의 다른 사진에 속합니다: { $path }
error-different-file = 내용이 다르므로 같은 사진이 아닙니다: { $path }
error-different-kind = RAW 파일과 다른 형식은 서로 대체할 수 없습니다: { $path }
error-preset-missing = 현상 프리셋 "{ $preset }"이(가) 더 이상 없습니다
error-camera-ambiguous = 이 모델의 카메라 여러 대가 연결되어 있습니다: { $camera }. 올바른 것만 연결하세요
error-not-a-brush = 마스크 구성 요소 { $index }은(는) 브러시가 아닙니다
error-mask-index-out-of-bounds = 마스크 구성 요소 인덱스 { $index }이(가) 범위를 벗어났습니다
error-layer-not-found = 레이어를 찾을 수 없습니다: { $layer }
error-not-a-group = 레이어 { $layer }은(는) 그룹이 아닙니다
error-merged-not-added = 병합된 사진은 저장되었지만 라이브러리에 추가하지 못했습니다: { $technical-details } ({ $path })
error-camera-reported = 카메라가 오류를 보고했습니다: { $technical-details }
error-job-store = 가져오기 진행 상황을 저장하지 못했습니다: { $technical-details }
error-job-damaged = 이 가져오기의 파일이 손상되었습니다: { $technical-details }
error-network = AI 네트워크에 실패했습니다: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = 템플릿 파일을 사용할 수 없습니다: { $problem-kind ->
    [no-templates-to-export] 내보낼 템플릿이 없습니다
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] 파일이 JSON 객체가 아닙니다
    [no-valid-format] 파일에 유효한 형식이 없습니다
    [wrong-file-kind] 다른 종류의 파일입니다
    [no-valid-version] 파일에 유효한 버전이 없습니다
    [unsupported-version] 지원되지 않는 레이어 템플릿 파일 버전 { $problem-version }; 예상 { $problem-expected }
    [no-template-array] 파일에 템플릿 배열이 없습니다
    [no-templates] 파일에 템플릿이 없습니다
    [template-not-object] 템플릿 { $problem-index }이(가) JSON 객체가 아닙니다
    [template-unknown-fields] 템플릿 { $problem-index }에 알 수 없거나 누락된 필드가 있습니다
    [name-empty-or-whitespace] 템플릿 { $problem-index } { $problem-name-debug }: 이름이 비어 있거나 앞뒤에 공백이 있습니다
    [source-size-invalid] 템플릿 { $problem-index } { $problem-name-debug }: 원본 크기는 유한하고 양수여야 합니다
    [mask-image] 템플릿 { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] 피사체 마스크에 이미지가 없습니다
        [not-an-object] 피사체 마스크 이미지가 객체가 아닙니다
        [no-valid-width] 피사체 마스크에 유효한 너비가 없습니다
        [no-valid-height] 피사체 마스크에 유효한 높이가 없습니다
        [invalid-dimensions] 잘못된 피사체 마스크 크기 { $mask-width }×{ $mask-height }
        [no-valid-runs] 피사체 마스크에 유효한 런이 없습니다
        [incomplete-run] 피사체 마스크에 불완전한 런이 있습니다
        [invalid-value] 피사체 마스크에 잘못된 값이 있습니다
        [invalid-run-length] 피사체 마스크에 잘못된 런 길이가 있습니다
        [too-large] 피사체 마스크가 너무 큽니다
        [runs-dont-match-dimensions] 피사체 마스크의 런이 크기와 일치하지 않습니다
        [expanded-masks-too-large] 확장된 마스크가 너무 큽니다
        [expanded-masks-exceed-limit] 확장된 피사체 마스크가 64MiB를 초과합니다
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] 템플릿 { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] 템플릿 { $problem-index } { $problem-name-debug }: 편집 그래프에 레이어 스택 외부의 설정이 있습니다
    [no-layers] 템플릿 { $problem-index } { $problem-name-debug }: 템플릿에 레이어가 없습니다
    [layer-count-mismatch] 템플릿 { $problem-index } { $problem-name-debug }: 레이어 수가 편집 그래프와 일치하지 않습니다
    [edit-graph-validation] 템플릿 { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = "{ $name }"을(를) 사용할 수 없습니다: { $technical-details }
error-lens-profile-file = "{ $name }"을(를) 렌즈 프로필로 사용할 수 없습니다: { $technical-details }
error-invalid-parameter = 잘못된 매개변수: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path }에서 이미지를 디코딩하지 못했습니다: { $technical-details }
error-image-heif = { $path }을(를) 열지 못했습니다: { $technical-details }
error-image-codec = { $path }에서 { $format } { $operation }에 실패했습니다: { $technical-details }
error-image-unsupported-format = 지원되지 않는 이미지 형식: { $format }
error-image-lens-correction = 렌즈 보정이 지원되는 숫자 범위를 벗어났습니다
error-image-io = IO 오류: { $technical-details }
error-image-invalid-dimensions = 잘못된 이미지 크기: { $width }x{ $height }
error-image-raw = RAW 파일 { $path }을(를) 읽지 못했습니다: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2~{ $count }장의 사진을 선택하세요
error-merge-not-raw = RAW 사진만 병합할 수 있습니다. { $name }은(는) RAW가 아닙니다
error-merge-other-camera = { $name }은(는) 다른 카메라에서 왔습니다
error-merge-other-size = { $name }은(는) 크기가 다릅니다
error-merge-unknown-exposure = { $name }은(는) 노출 방법을 알 수 없습니다
error-merge-other-scene = { $name }은(는) 다른 사진과 다른 장면을 보여줍니다
error-merge-same-exposure = 사진의 노출이 같습니다
error-merge-other-focal-length = { $name }은(는) 다른 초점 거리로 촬영되었습니다
error-merge-no-overlap = { $name }은(는) 다른 사진과 충분히 겹치지 않습니다
error-merge-moved = 사진이 서로 맞지 않습니다. 촬영 사이에 카메라가 다른 위치로 이동했을 수 있습니다
error-merge-write = 병합된 사진을 저장하지 못했습니다: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = 데이터베이스 오류: { $technical-details }
error-catalog-not-found = 경로에서 카탈로그를 찾을 수 없습니다: { $path }
error-catalog-unsupported-version = 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
error-catalog-name-exists = 이름 { $name }이(가) 이미 여기에서 사용 중입니다
error-catalog-entry-not-found = 카탈로그에서 폴더 또는 키워드를 찾을 수 없습니다
error-catalog-inside-itself = 자기 자신 안으로 이동할 수 없습니다
error-catalog-smart-folder = 스마트 폴더는 규칙과 일치하는 사진만 포함합니다
error-catalog-project-nesting = 프로젝트는 최상위 수준에 있어야 하며 폴더 안으로 이동할 수 없습니다
error-catalog-rule = 스마트 폴더의 규칙을 읽거나 쓸 수 없습니다: { $technical-details }
error-catalog-invalid-keyword = 키워드에는 / 없이 이름이 필요합니다
error-catalog-damaged = 카탈로그가 손상되었습니다: { $technical-details }
error-catalog-invalid-comment = 잘못된 댓글: { $technical-details }
error-catalog-edits-serialization = 편집内容を 읽거나 쓸 수 없습니다: 직렬화 오류: { $technical-details }
error-catalog-edits-unsupported-edit-version = 편집内容を 읽거나 쓸 수 없습니다: 편집이 형식 버전 { $found }을(를) 사용하지만 이 앱은 최대 { $supported }까지 지원합니다
error-catalog-edits-unsupported-capture-time-version = 편집内容を 읽거나 쓸 수 없습니다: 캡처 시간 세부 정보가 버전 { $found }을(를) 사용하지만 이 앱은 { $supported }을(를) 지원합니다
error-catalog-edits-invalid-capture-time-details = 편집内容を 읽거나 쓸 수 없습니다: 잘못된 캡처 시간 세부 정보: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = 템플릿을 사용할 수 없습니다: 직렬화 오류: { $technical-details }
error-template-unsupported-edit-version = 템플릿을 사용할 수 없습니다: 편집이 형식 버전 { $found }을(를) 사용하지만 이 앱은 최대 { $supported }까지 지원합니다

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = 사진 검색에 실패했습니다: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = AI로 확대
print-enlarge-hint = 인쇄에 비해 픽셀이 적은 사진은 이 컴퓨터의 네트워크에서 최대 너비 4배까지 새 세부 정보를 얻습니다. 그래픽 카드가 있으면 사진당 몇 초, 없으면 몇 분 걸립니다. 미리 보기에는 표시되지 않습니다
print-enlarge-count = 사진 { $count }장 확대
print-enlarge-none = 모든 사진에 이 인쇄에 충분한 픽셀이 있습니다
print-progress-photo = 사진 { $current } / { $total }
print-progress-photo-part = 사진 { $current } / { $total }, { $percent }%
print-progress-pages = 페이지 준비 중
print-cancel = 취소
print-cancel-hint = 인쇄하거나 파일을 쓰지 않고 중지
# A button in the status bar. It stops preparing the current print.
print-stop = 인쇄 중지
print-stopping = 중지 중…
status-print-saved = { $path }(으)로 저장됨
status-print-sent = { $printer }(으)로 보냄
status-print-stopped = 인쇄가 중지되었습니다
error-print = 인쇄 실패: { $technical-details }
error-printer-list = 프린터 목록을 가져오지 못했습니다: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = 아직 인쇄를 준비 중입니다
closing-print-waiting = 인쇄 후 Lumenark이(가) 닫힙니다
closing-print-hint = 지금 중지하면 아무것도 인쇄되거나 저장되지 않습니다.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = 카탈로그 백업
backup-content = 백업에는 라이브러리, 모든 편집 내용, 프리셋 및 설정이 포함됩니다. 가져온 룩, 카메라 및 렌즈 프로필, 플러그인, 선택한 색상 프로필도 포함되지만 사진 자체는 포함되지 않습니다.
backup-file-filter-catalogs = 카탈로그
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] 매번
    [daily] 하루에 한 번
    [weekly] 일주일에 한 번
   *[never] 안 함
}
backup-interval-hint = 마지막 백업 이후 변경된 내용이 있는 경우에만
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] 닫을 때
    [manual] 수동
    [before-restore] 복원 전
   *[before-update] 업데이트 전
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] 룩
    [camera-profile] 카메라 프로필
   *[plugin] 플러그인
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size }KB
backup-size-megabytes = { $size }MB
backup-ask-when-closing = 닫을 때 묻기
backup-ask-me = 나에게 묻기
backup-and-keep = 및 보관
backup-keep-hint = 여기서 만든 것을 제외하고 이전 백업은 삭제됩니다
backup-folder-button = 폴더…
backup-folder-hint = 이 드라이브에 오류가 발생할 경우에 대비해 다른 드라이브에서 선택하세요
backup-default-folder = 기본값
backup-back-up-now = 지금 백업
backup-no-backups = 이 폴더에 백업이 없습니다.
backup-restore-button = 복원…
backup-restore-from-file = 파일에서 복원…
backup-restore-from-file-hint = 예를 들어 다른 컴퓨터로 이동한 후
backup-restore-page-button = 백업 복원…
backup-progress = 카탈로그 백업 중…
backup-restoring-progress = 카탈로그 복원 중…
backup-update-progress = 업데이트 전 라이브러리 백업 중…
backup-status-backed-up = { $path }(으)로 백업됨
backup-status-updated = 라이브러리가 이 버전용으로 업데이트되었습니다. 백업이 { $path }에 있습니다
backup-close-hub-recovery = Lumenark을(를) 닫기 전에 Hub 복구 코드를 저장하세요
backup-catalog-restore-hint = 계속하려면 백업을 복원하세요. 손상된 카탈로그는 보관됩니다.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 백업이 사라졌습니다: { $path }
    [damaged-copy] 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 카탈로그가 사용 중입니다
    [catalog-damaged] 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 백업이 사라졌습니다: { $path }
    [damaged-copy] 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 카탈로그가 사용 중입니다
    [catalog-damaged] 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] 카탈로그를 백업하지 못했습니다: 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 카탈로그를 백업하지 못했습니다: 백업이 사라졌습니다: { $path }
    [damaged-copy] 카탈로그를 백업하지 못했습니다: 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 카탈로그를 백업하지 못했습니다: 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 카탈로그를 백업하지 못했습니다: 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 카탈로그를 백업하지 못했습니다: 카탈로그가 사용 중입니다
    [catalog-damaged] 카탈로그를 백업하지 못했습니다: 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] 카탈로그를 백업하지 못했습니다: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] 백업 폴더를 읽지 못했습니다: 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 백업 폴더를 읽지 못했습니다: 백업이 사라졌습니다: { $path }
    [damaged-copy] 백업 폴더를 읽지 못했습니다: 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 백업 폴더를 읽지 못했습니다: 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 백업 폴더를 읽지 못했습니다: 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 백업 폴더를 읽지 못했습니다: 카탈로그가 사용 중입니다
    [catalog-damaged] 백업 폴더를 읽지 못했습니다: 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] 백업 폴더를 읽지 못했습니다: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] 카탈로그를 복원하지 못했습니다: 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 카탈로그를 복원하지 못했습니다: 백업이 사라졌습니다: { $path }
    [damaged-copy] 카탈로그를 복원하지 못했습니다: 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 카탈로그를 복원하지 못했습니다: 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 카탈로그를 복원하지 못했습니다: 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 카탈로그를 복원하지 못했습니다: 카탈로그가 사용 중입니다
    [catalog-damaged] 카탈로그를 복원하지 못했습니다: 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] 카탈로그를 복원하지 못했습니다: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 백업이 사라졌습니다: { $path }
    [damaged-copy] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 카탈로그가 사용 중입니다
    [catalog-damaged] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] 카탈로그를 사용할 수 없어 편집 내용이 저장되지 않습니다: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] 카탈로그를 열 수 없습니다: 이 파일은 카탈로그 자체입니다. 백업을 선택하세요
    [backup-missing] 카탈로그를 열 수 없습니다: 백업이 사라졌습니다: { $path }
    [damaged-copy] 카탈로그를 열 수 없습니다: 사본이 원본 파일과 다릅니다
    [catalog-unsupported-version] 카탈로그를 열 수 없습니다: 카탈로그 스키마 버전 { $found }이(가) 지원 버전 { $supported }보다 최신입니다
    [catalog-not-found] 카탈로그를 열 수 없습니다: 경로에서 카탈로그를 찾을 수 없습니다: { $path }
    [catalog-in-use] 카탈로그를 열 수 없습니다: 카탈로그가 사용 중입니다
    [catalog-damaged] 카탈로그를 열 수 없습니다: 카탈로그가 손상되었습니다: { $technical-details }
   *[raw] 카탈로그를 열 수 없습니다: { $technical-details }
}
closing-backup-question = 닫기 전에 카탈로그를 백업할까요?
closing-backup-accept = 백업하고 닫기
closing-backup-without = 백업 없이 닫기
closing-backup-failed-title = 카탈로그를 백업하지 못했습니다
closing-backup-close-anyway = 그래도 닫기
closing-export-title = 아직 사진을 내보내는 중입니다
closing-export-waiting-current = 현재 사진 후 Lumenark이(가) 닫힙니다
closing-export-waiting = 내보내기 후 Lumenark이(가) 닫힙니다
closing-export-hint = 지금 중지하면 다음에 나머지를 계속할 수 있습니다.
closing-work-finish = 마치고 닫기
closing-work-stop = 중지하고 닫기
closing-work-cancel-hint = 닫지 않음
updating-failed-title = 라이브러리를 백업하지 못했습니다
updating-warning = 이 Lumenark 버전은 라이브러리를 업데이트해야 합니다. 이후 이전 버전에서는 열 수 없으며, 백업 없이는 되돌릴 수 없습니다.
updating-continue = 백업 없이 업데이트
updating-close = Lumenark 닫기
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name }을(를) 복원할까요?
backup-restore-list-question = { $time }의 백업을 복원할까요?
backup-restore-question-text = 라이브러리와 모든 편집 내용이 당시 상태로 돌아갑니다. 그 이후 변경 사항은 지금 만드는 백업을 복원하지 않는 한 손실됩니다. 사진 파일은 변경되지 않습니다. 가져오기 기록은 완료되지 않은 가져오기를 포함하여 지워집니다.
backup-restore-accept = 복원
backup-restore-with-settings = 설정 및 프리셋도 복원
backup-restore-with-settings-hint = 누락된 색상 프로필(ICC)도 추가합니다. 백업 설정은 그대로 유지됩니다
backup-restore-missing-add-ons = 누락된 룩, 카메라 프로필 및 플러그인은 항상 추가됩니다.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = 카탈로그 복원됨, 사진 { $count }장{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . 손상된 것은 { $damaged }(으)로 보관됨
}{ $settings-kind ->
    [missing] . 백업에 설정 및 프리셋이 없음
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . 추가됨: 룩, 프로필 또는 플러그인 { $added }개
}
backup-settings-restore-failed = 설정 및 프리셋을 복원하지 못했습니다: { $technical-details }
backup-add-ons-title = 일부 사진이 다르게 보일 수 있습니다
backup-add-ons-missing-label = 사진이 다음을 사용하지만 이 컴퓨터에 없습니다:
backup-add-ons-missing-help = 현상에서 "룩" 아래에 룩과 카메라 프로필을 가져오고, 설정에서 플러그인을 설치하세요. 사진은 편집 내용을 유지하며 이후 이전처럼 보입니다.
backup-add-ons-failed-label = 백업에서 손상되었거나 저장할 수 없는 항목:
backup-add-ons-other-versions-label = 다음 플러그인은 다른 버전에 설치되어 있으며 보관되었습니다:
backup-add-on-failure-look-list = 룩 목록
backup-add-on-failure-plugin-disabled-list = 꺼진 플러그인 목록
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = 기술 세부 정보: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] 잘못된 값
    [out-of-range] 지원 범위를 벗어남
    [duplicate-property] 중복 속성
    [unsupported-process-version] 지원되지 않는 프로세스 버전
    [missing-process-version] 프로세스 버전이 누락됨
    [conflicting-settings] 충돌하는 설정
    [native-graph-present] 네이티브 Lumenark 편집 그래프가 우선함
    [catalog-conflict] 카탈로그 편집에는 명시적 확인이 필요함
   *[unsupported-field] 지원되지 않는 현상 필드
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = 동영상 { $count }개
status-photo-and-video-count = 사진 { $photos }장 및 동영상 { $videos }개

# Generic action labels shared by several Library dialogs.
action-save = 저장
action-add = 추가
action-delete = 삭제
action-edit = 편집
action-remove = 제거
action-replace = 바꾸기
action-rename = 이름 바꾸기
action-change = 변경
action-stop = 중지
action-merge = 병합
library-stopping = 중지 중…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = 라이브러리를 읽지 못했습니다: { $technical-details }
library-error-change = 라이브러리를 변경하지 못했습니다: { $technical-details }
library-status-opening-video = 비디오 플레이어에서 { $filename } 여는 중…
library-status-removed-from-folder = 폴더에서 제거됨: 사진 { $count }장
library-status-keyword-removed = 키워드 제거됨: 사진 { $count }장
library-not-available = 라이브러리를 사용할 수 없습니다. 개별 사진은 여전히 열 수 있습니다.
library-open-photo = 사진 열기…
library-no-match = 필터와 일치하는 사진이 없습니다.
library-no-photos-here = 여기에 사진이 없습니다. 사진을 폴더로 드래그하여 추가하세요.
library-empty = 라이브러리가 비어 있습니다
library-import-photos = 사진 가져오기…
library-copy-badge = 사본 { $variant }
library-new-feedback-badge = 💬 새 항목 { $count }개
library-missing = 누락됨
library-open = 열기
library-export = 내보내기…
library-export-hint = 선택한 사진 내보내기
library-edits-menu = 편집
library-edits-menu-hint = 편집 내용 복사 및 붙여넣기, 프리셋 사용 또는 초기화
library-folders-menu = 폴더
library-change-capture-time = 캡처 시간 변경…
library-change-capture-time-hint = 카메라 시계가 틀린 경우
library-remove-from-library = 라이브러리에서 제거…
library-delete-from-disk = ⚠ 디스크에서 삭제…
library-delete-from-disk-hint = 원본, XMP 사이드카 및 RAW+JPEG 동반 파일을 OS 휴지통으로 이동합니다. 카탈로그 전용 제거가 아닙니다
library-open-hint-video = 시스템 기본 플레이어에서 이 동영상 재생
library-open-hint-awaited = 이 사진의 미리 보기 표시
library-open-hint-edit = 이 사진 편집
library-no-preview = 미리 보기 없음
library-missing-codec-heic = { $os ->
    [linux] HEIC 사진에는 HEVC 디코더가 있는 libheif가 필요합니다. Fedora에서는 RPM Fusion에서 libheif-freeworld를 설치하고, Ubuntu 및 Debian에서는 libheif1 및 libheif-plugin-libde265를 설치하세요. 그런 다음 앱을 다시 시작하세요
    [windows] HEIC 사진에는 Microsoft Store의 "HEIF 이미지 확장" 및 "HEVC 비디오 확장"이 필요합니다. 그런 다음 앱을 다시 시작하세요
    [macos] HEIC 사진에는 시스템 HEVC 디코더가 필요합니다. 그런 다음 앱을 다시 시작하세요
   *[other] 이 시스템에서는 HEIC 사진을 열 수 없습니다
}
library-missing-codec-avif = { $os ->
    [linux] AVIF 사진에는 AV1 디코더가 있는 libheif가 필요합니다. libheif와 AV1 디코더 플러그인을 설치하세요(패키지 이름은 배포판에 따라 다릅니다). 그런 다음 앱을 다시 시작하세요
    [windows] AVIF 사진에는 AV1 디코더가 설치된 libheif가 필요합니다. 그런 다음 앱을 다시 시작하세요
    [macos] AVIF 사진에는 AV1 디코더가 설치된 libheif가 필요합니다. 그런 다음 앱을 다시 시작하세요
   *[other] AVIF 사진에는 AV1 디코더가 설치된 libheif가 필요합니다. 그런 다음 앱을 다시 시작하세요
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL 사진에는 libjxl이 필요합니다. Fedora에서는 libjxl을 설치하고, Ubuntu 및 Debian에서는 libjxl0.7 또는 libjxl0.11을 설치하세요. 그런 다음 앱을 다시 시작하세요
    [windows] JPEG XL 사진에는 libjxl이 필요합니다. 운영 체제용 JPEG XL 라이브러리를 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
    [macos] JPEG XL 사진에는 libjxl이 필요합니다. 운영 체제용 JPEG XL 라이브러리를 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
   *[other] JPEG XL 사진에는 libjxl이 필요합니다. 운영 체제용 JPEG XL 라이브러리를 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP 사진에는 libwebp가 필요합니다. Fedora에서는 libwebp를 설치하고, Ubuntu 및 Debian에서는 libwebp7을 설치하세요. 그런 다음 앱을 다시 시작하세요
    [windows] WebP 사진에는 libwebp가 필요합니다. 운영 체제용 WebP 라이브러리를 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
    [macos] WebP 사진에는 libwebp가 필요합니다. 운영 체제용 WebP 라이브러리를 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
   *[other] WebP 사진에는 libwebp가 필요합니다. 운영 체제용 WebP 라이브러리를 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP 내보내기에는 libwebp 및 libwebpmux가 필요합니다. Fedora에서는 libwebp를 설치하고, Ubuntu 및 Debian에서는 libwebp7 및 libwebpmux3를 설치하세요. 그런 다음 앱을 다시 시작하세요
    [windows] WebP 내보내기에는 libwebp 및 libwebpmux가 필요합니다. 운영 체제용 WebP 라이브러리 둘 다 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
    [macos] WebP 내보내기에는 libwebp 및 libwebpmux가 필요합니다. 운영 체제용 WebP 라이브러리 둘 다 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
   *[other] WebP 내보내기에는 libwebp 및 libwebpmux가 필요합니다. 운영 체제용 WebP 라이브러리 둘 다 설치하세요(예: macOS에서 Homebrew 사용). 그런 다음 앱을 다시 시작하세요
}
library-not-for-videos = 사진에서만 작동합니다. 동영상을 두 번 클릭하여 재생하세요
library-back-to-grid = 그리드로 돌아가기 (Esc)
library-no-reference-photo = 참조 사진 없음
library-loading = 로드 중…
library-reference = 참조
library-candidate = 후보
library-previous-candidate = 이전 후보 (왼쪽 화살표 키)
library-next-candidate = 다음 후보 (오른쪽 화살표 키)
library-right-filename = 오른쪽: { $filename }
library-no-photo-selected = 선택된 사진 없음
library-back-to-grid-button = 그리드로
library-previous-photo = 이전 사진 (왼쪽 화살표 키)
library-next-photo = 다음 사진 (오른쪽 화살표 키)
library-position-of = { $position } / { $total }
library-grid = 그리드
library-error-compare-preview = 비교 미리 보기를 업데이트하지 못했습니다: { $technical-details }
library-error-preview-update = 미리 보기를 업데이트하지 못했습니다: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = 폴더 감시…
library-watch-folder-hint = 폴더에 새 사진이 나타나면 즉시 가져옵니다(예: 연결된 카메라로 촬영하는 동안)
library-find-similar = 비슷한 사진 찾기…
library-find-similar-hint = 현재 표시된 사진의 모양을 비교합니다(예: 더 작은 사본 찾기). 각 사진을 한 번 읽으므로 오래 걸릴 수 있지만 결정할 때까지 아무것도 변경되지 않습니다
library-all-photos = 모든 사진
library-unsorted = 폴더 없음
library-projects = 프로젝트
library-folders = 폴더
library-keywords = 키워드
library-projects-empty = 프로젝트를 만들어 작업 모음을 그룹화하세요.
library-folders-empty = 폴더를 만든 다음 사진을 드래그하세요.
library-keywords-empty = 키워드를 추가할 사진을 선택하세요.
library-project-settings-title = 프로젝트 설정
library-default-develop-preset = 기본 현상 프리셋
library-default-develop-preset-hint = 이 프로젝트 내에서 편집 내용이 없는 사진을 열 때 적용됩니다
library-export-preset = 내보내기 프리셋
library-export-preset-hint = 이 프로젝트의 사진을 내보낼 때 적용됩니다
library-project-disk-folder = 디스크의 폴더
library-project-disk-folder-hint = 새 사진 및 내보내기 등 이 프로젝트의 파일용입니다. 이미 있는 파일은 원래 위치에 유지됩니다
library-project-disk-folder-none = 없음. 폴더를 선택하거나 경로를 입력하세요
library-project-disk-folder-note = 파일만 포함합니다. 편집 내용, 평가 및 키워드는 라이브러리에 유지되므로 폴더 사본에는 포함되지 않습니다.
library-project-originals-name = 새 사진용 하위 폴더
library-project-exports-name = 내보내기용 하위 폴더
library-project-folder-used = 이 폴더는 프로젝트 "{ $project }"에 속하거나 그 폴더 안에 있거나 그것을 포함합니다. 다른 것을 선택하세요.
library-project-folder-names = 하위 폴더에는 / 또는 : 같은 문자 없이 서로 다른 두 이름이 필요합니다
library-project-folder-missing = 이 폴더와 주변 폴더가 없거나 드라이브가 연결되어 있지 않습니다.
library-project-folder-relative = 폴더의 전체 경로를 입력하세요.
library-project-folder-on-camera = 이 폴더는 카메라 또는 메모리 카드에 있습니다. 이 컴퓨터나 다른 드라이브에서 선택하세요.
library-project-folder-failed = 폴더를 만들지 못했습니다: { $technical-details }
library-project-folder-lost = 이 프로젝트의 폴더가 없습니다. 드라이브가 연결되지 않았을 수 있습니다. 이동하거나 이름을 바꾼 경우 새 위치를 선택하고 저장하세요: 같은 내용의 사진을 다시 찾습니다.
library-project-all-inside = 이 프로젝트의 모든 사진이 여기에 저장됩니다
library-project-elsewhere = { $total }장 중 { $count }장이 다른 곳에 저장됨
library-show-them = 보기
library-only-elsewhere = 프로젝트의 디스크 폴더 밖에 있는 사진만 표시됨
library-show-all-again = 모두 보기
library-status-already-in = 이미 { $name }에 있음
library-status-added-to = { $name }(으)로 사진 { $count }장 추가됨
library-delete-smart-folder-title = 스마트 폴더 { $name }을(를) 삭제할까요?
library-delete-smart-folder-text = { $shared ->
    [yes] 모든 사진이 라이브러리에 유지됩니다. 여기서는 더 이상 동기화되지 않지만 Hub 및 다른 컴퓨터에는 유지됩니다. Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다.
   *[no] 모든 사진이 라이브러리에 유지됩니다. Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다.
}
library-delete-folder-title = 폴더 { $name }을(를) 삭제할까요?
library-delete-folder-text = { $shared ->
    [yes] 하위 폴더도 삭제됩니다. 모든 사진이 라이브러리에 유지됩니다. 여기서는 더 이상 동기화되지 않지만 Hub 및 다른 컴퓨터에는 유지됩니다. Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다.
   *[no] 하위 폴더도 삭제됩니다. 모든 사진이 라이브러리에 유지됩니다. Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다.
}
library-delete-keyword-title = 키워드 { $name }을(를) 삭제할까요?
library-delete-keyword-text = 포함된 키워드와 함께 모든 사진에서 제거됩니다. 사진은 라이브러리에 유지됩니다. Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다.
library-folders-hint = 폴더는 Lumenark에만 존재합니다. 사진은 여러 폴더에 있을 수 있으며 파일은 절대 이동되지 않습니다
library-keywords-hint = 키워드가 있는 사진은 주변 키워드로도 찾습니다
library-header-menu-hint = 아래에서 선택된 항목 변경
library-header-menu-disabled-hint = 먼저 아래에서 무언가를 선택하세요
library-new-folder-hint = 새 폴더
library-new-keyword-hint = 새 키워드
library-shared-project-locked = 이 공유 프로젝트를 변경할 수 없습니다
library-shared-project-menu = 공유 프로젝트…
library-invite-members = 초대 및 멤버…
library-members = 멤버…
library-sync-now = 지금 동기화
library-stop-sharing = 공유 중지…
library-leave = 나가기…
library-share = 공유…
library-edit-rule = 규칙 편집
library-project-settings-menu = 프로젝트 설정…
library-import-into-folder = 폴더로 가져오기…
library-new-subfolder = 새 하위 폴더
library-new-keyword-inside = 안에 새 키워드
library-move-to = 이동
library-top-level = 최상위
library-merge-into = 병합 대상
library-merge-into-hint = 모든 사진에서 이 키워드를 다른 키워드로 바꾸기
library-delete-menu = 삭제…
library-none-choice = — 없음 —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = 검색
library-at-least = 최소
library-flag-picks = 선택 항목
library-flag-none = 플래그 없음
library-flag-rejects = 제외 항목
library-flag-pick = 선택
library-flag-reject = 제외
library-date-from = 시작
library-date-to = 종료
library-any-time = 모든 시간
library-last-days = 최근 { $days }일
library-any-camera = 모든 카메라
library-any-lens = 모든 렌즈
library-selected-cameras = 카메라 { $count }대
library-selected-lenses = 렌즈 { $count }개
library-clear-filter = 필터 지우기
library-shown-selected = { $total } 중 { $shown } 표시, { $selected } 선택됨
library-select-all = 모두 선택
library-select-none = 선택 해제
library-save-as-smart-folder = 스마트 폴더로 저장
library-save-as-smart-folder-hint = 현재 표시된 사진과 일치하는 새 사진을 항상 포함하는 폴더
library-rule-of = { $name }의 규칙:
library-rule-hint = 왼쪽에서 폴더 또는 키워드를 선택하고 위에서 필터를 선택하세요.
library-save-rule = 규칙 저장
library-save-rule-disabled-hint = 스마트 폴더는 다른 스마트 폴더를 기반으로 할 수 없습니다
library-match-all = 모두
library-match-all-hint = 모든 조건이 충족되어야 함 (AND)
library-match-any = 아무거나
library-match-any-hint = 어떤 조건이든 충족될 수 있음 (OR)
library-photo-size-hint = 사진 크기
library-second-window-hint = 선택한 사진을 다른 화면에 크게 표시
library-second-window = 두 번째 창
library-focus-mode-hint = 패널 없이 사진만 표시
library-focus-mode = 집중 모드
library-select-photo-first = 먼저 사진을 선택하세요
library-compare = 비교
library-compare-hint = 두 사진을 나란히 비교
library-loupe = 루페
library-loupe-hint = 선택한 사진을 크게 표시
library-grid-hint = 작은 사진 표시
library-date-hint = 년-월-일
library-color-label = { $color ->
    [red] 빨강
    [orange] 주황
    [yellow] 노랑
    [green] 초록
    [blue] 파랑
    [purple] 보라
   *[magenta] 자홍
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = 평가하거나 폴더에 추가할 사진을 선택하세요.
library-double-click-hint = 사진을 두 번 클릭하여 편집하거나 동영상을 재생하세요.
library-edits-menu-button = 편집 ⏷
library-folders-menu-button = 폴더 ⏷
library-shared-no-edit = 공유 프로젝트의 일부 사진은 편집할 수 없습니다.
library-suggest-keywords = 키워드 제안
library-suggest-keywords-hint = AI가 선택한 사진의 키워드를 찾도록 하기
library-file-missing = 파일이 없음
library-file = 파일
library-jpeg = JPEG
library-taken = 촬영
library-size = 크기
# An example of a keyword below another one.
library-keyword-example-hint = 장소/이탈리아
library-keyword-remove-hint = { $path }{ "\u000A" }클릭하여 제거
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + 새 폴더
library-remove-from-folder = 이 폴더에서 제거
library-remove-from-folder-hint = 사진은 라이브러리와 다른 폴더에 유지됩니다

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = 사진 { $count }장의 캡처 시간 변경
library-capture-time-originals-stay = 원본 파일은 그대로 유지됩니다.
library-capture-time-local-unchanged = 현지 날짜 및 시간 값은 변경되지 않습니다.
library-unknown = 알 수 없음
library-new-utc-offset = 새 UTC 오프셋: { $offset }
library-capture-time-restore-original = 오프셋 및 영역을 포함한 원본 파일 값 복원.
library-capture-time-offset-error = +02:00 또는 -05:30 같은 오프셋을 입력하거나 비워 두세요
library-capture-time-exact-error = 2025-12-31 18:30:00 같은 날짜 및 시간을 입력하세요
library-reset-to-original = 원본으로 초기화
library-move-by-amount = 지정량만큼 이동
library-move-by-amount-hint = 예를 들어 잘못된 시간대의 여행 후
library-later = 나중
library-earlier = 이전
library-days = 일
library-hours = 시간
library-minutes = 분
library-seconds = 초
library-exact-time-of-photo = 사진의 정확한 시간 입력
library-exact-time-hint = 예를 들어 사진 속 시계 또는 다른 카메라에서
library-others-move-same = 나머지도 같은 양만큼 이동합니다.
library-year-month-day-hours-minutes = 년-월-일 시:분
library-change-utc-offset = UTC 오프셋 변경
library-change-utc-offset-hint = 예를 들어 +02:00 또는 -05:30. 이름이 있는 영역은 변환되지 않습니다.
library-offset-empty-hint = 오프셋을 모르면 비워 두세요. 현지 시간은 변경되지 않습니다.
library-same-offset-all = 모든 선택한 사진에 같은 오프셋이 적용됩니다.
library-previous-photo-hint = 이전 사진
library-next-photo-hint = 다음 사진
library-photo = 사진
library-now = 지금
library-new = 새 값
library-stays-as-it-is = 그대로 유지
library-and-more = 외 { $count }개 더
library-no-time-to-change = 변경할 시간이 없어 그대로 유지됨: 사진 { $count }장
library-status-capture-time-changed = 캡처 시간 변경됨: 사진 { $count }장
library-status-capture-time-offset-changed = 캡처 시간 오프셋 변경됨: 사진 { $count }장
library-status-capture-time-reset = 캡처 시간 초기화됨: 사진 { $count }장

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
        [estimated] 파일 수정에서 추정
        [edited] 편집됨
       *[legacy] 레거시
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] 파일 수정에서 추정
        [edited] 편집됨
       *[legacy] 레거시
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] 파일 수정에서 추정
        [edited] 편집됨
       *[legacy] 레거시
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] 파일 수정에서 추정
        [edited] 편집됨
       *[legacy] 레거시
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = 댓글
library-comments-multiple = 댓글은 한 번에 한 사진씩 편집합니다. 댓글을 읽고 쓰려면 사진 하나를 선택하세요.
library-comments-video = 이 버전에서는 동영상에 댓글이 없습니다.
library-no-comments-yet = 아직 댓글이 없습니다.
library-comment-signed-hint = 새 댓글은 "{ $author }"(으)로 서명됩니다. 협업 설정에서 이름을 변경하세요.
library-write-comment = 댓글 쓰기
library-delete-comment-question = 이 댓글을 삭제할까요?
library-status-comment-added = 댓글 추가됨
library-status-comment-saved = 댓글 저장됨
library-status-comment-deleted = 댓글 삭제됨

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] 제목
    [caption] 캡션
    [creator] 제작자
   *[copyright] 저작권
}
library-description-field-in-text = { $field ->
    [title] 제목
    [caption] 캡션
    [creator] 제작자
   *[copyright] 저작권
}
library-gps-location-in-text = GPS 위치
library-custom-field = 사용자 정의 필드
library-custom-field-in-text = "{ $name }"
library-remove-field-hint = { $field } 제거
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] 제목
        [caption] 캡션
        [creator] 제작자
        [location] GPS
       *[copyright] 저작권
    }
    [custom] { $name }
   *[custom-missing] 사용자 정의 필드
} 변경됨: 사진 { $count }장
library-remove-field-question = 사진 { $count }장의 { $field }을(를) 제거할까요?
library-replace-field-question = 사진 { $count }장의 { $field }을(를) 바꿀까요?
library-description-question-text = 일부에는 이미 있습니다.
library-fill-creator-copyright = 제작자 및 저작권 입력
library-fill-creator-copyright-hint = 누락된 곳에서 설정의 텍스트 사용
library-status-creator-copyright-changed = 제작자 및 저작권: 사진 { $count }장 변경됨
library-custom-fields-button = 사용자 정의 필드…
library-custom-fields-hint = 고객 또는 작업 번호 같은 다른 정보를 위한 필드 추가
library-fill-in-menu = 입력 ⏷
library-fill-in-hint = 아직 값이 없는 사용자 정의 필드에 템플릿 사용
library-status-template-nothing = { $name }: 입력할 것이 없었습니다
library-status-template-changed = { $name }: 사진 { $count }장 변경됨
library-error-gps-location = GPS 위치가 아닙니다: 48.505, 2.26 같은 도 단위 사용
library-different-values = 다른 값
library-location-hint = 48.505, 2.26처럼
library-error-find-photos-without-metadata = 메타데이터가 없는 사진을 찾지 못했습니다: { $technical-details }
library-error-read-photos-metadata = 사진의 메타데이터를 읽지 못했습니다: { $technical-details }
library-template-added-hint = 제작자 또는 저작권이 없는 가져온 사진에 추가됨.
library-your-name-hint = 이름
library-copyright-hint = © { "{year}" } 이름
library-year-hint = { "{year}" }은(는) 사진을 촬영한 연도입니다.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR로 병합…
library-merge-to-hdr-hint = 노출이 다른 같은 장면의 RAW 사진으로 한 장의 사진을 만듭니다. 밝은 부분과 어두운 부분에 세부 정보가 있으며 RAW 사진처럼 편집할 수 있습니다
library-merge-to-panorama = 파노라마로 병합…
library-merge-to-panorama-hint = 겹치는 RAW 사진으로 넓은 사진 한 장을 만듭니다. RAW 사진처럼 편집할 수 있습니다
library-status-merge-wait = 다른 사진이 병합될 때까지 기다리세요
library-status-merge-select-two = 서로 다른 사진을 최소 두 장 선택하세요
library-merge-title = 사진 { $count }장을(를) { $kind ->
    [hdr] HDR
   *[panorama] 파노라마
}(으)로 병합
library-merge-saved-as = 사진 옆에 DNG 파일로 저장됩니다. 원본은 그대로 유지됩니다.
library-merge-problem-raw-only = RAW 사진만 병합할 수 있습니다
library-merge-problem-too-many = 최대 { $max }장의 사진을 선택하세요
library-merge-problem-cameras = 사진이 다른 카메라에서 왔습니다
library-status-merging = 사진 병합 중…
library-status-merging-stopped = 병합이 중지되었습니다
library-error-merge = 사진을 병합하지 못했습니다: { $technical-details }
library-merge-progress = 사진 병합 중
library-hdr-description = 새 사진은 중간 노출 사진처럼 보이지만 밝은 부분과 어두운 부분의 세부 정보를 유지합니다. 현상에서 노출을 낮추고 그림자를 높여 확인하세요.
library-hdr-align = 사진 정렬
library-hdr-align-hint = 삼각대 없이 촬영한 사진용
library-hdr-remove-movement = 움직임 제거
library-hdr-remove-movement-hint = 사람이나 나뭇잎처럼 무언가 움직인 곳에서는 사진 하나만 사용합니다
library-panorama-description = 사진이 겹쳐야 하며, 3분의 1 정도가 가장 좋고, 같은 장소에서 촬영해야 합니다. 순서는 중요하지 않습니다.
library-projection = 투영
library-projection-name = { $projection ->
    [automatic] 자동
    [perspective] 원근
    [cylinder] 원통
   *[sphere] 구
}
library-projection-hint = { $projection ->
    [automatic] 사진이 보여주는 양에 따라 투영 선택
    [perspective] 모든 직선이 직선으로 유지됩니다. 좁은 시야용
    [cylinder] 수직선이 직선으로 유지됩니다. 넓은 시야용
   *[sphere] 넓고 높은 시야용, 최대 전방향
}
library-panorama-crop = 빈 가장자리 자르기
library-panorama-crop-hint = 파노라마의 가장자리는 직선이 아닙니다. 이 기능이 없으면 주변 부분이 검정색으로 표시됩니다
library-status-merged = { $name }(으)로 병합됨{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $not-aligned }장을 정렬할 수 없었음
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = 누락된 파일 찾기…
library-find-missing-file-hint = 파일이 지금 있는 위치를 선택하세요. 같은 방식으로 이동된 다른 누락 사진도 찾습니다
library-search-folder-button = 폴더에서 누락된 파일 검색…
library-search-folder-hint = 폴더와 하위 폴더에서 이름과 내용으로 라이브러리의 모든 누락 파일을 찾습니다
library-missing-files = 누락된 파일: { $count }개
library-missing-files-hint = 파일이 이동, 이름 변경 또는 삭제되었거나 디스크가 연결되어 있지 않습니다
library-show-only-these = 이것만 보기
library-status-wait-search-import = 현재 검색 또는 가져오기가 끝날 때까지 기다리세요
library-status-looking-for-missing = 누락된 파일 찾는 중…
library-error-check-files = 파일을 확인하지 못했습니다: { $technical-details }
library-error-no-file-found = 다시 찾은 파일이 없습니다: { $technical-details }
library-stop-search = 검색 중지
library-progress-of = { $done } / { $total }
library-status-search-result = { $state ->
    [stopped] 검색 중지됨
   *[finished] 검색 완료됨
}: 사진 { $found }장을(를) 다시 찾음{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }RAW 사진의 JPEG { $companions }개
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }여전히 누락 { $missing }개
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }읽지 못함 { $failed }개
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } 찾기
library-search-folder-dialog-title = 폴더에서 누락된 파일 검색

# Library RAW+JPEG pairs.
library-combine-pairs = RAW 및 JPEG 결합
library-combine-pairs-hint = 같은 폴더에 있거나 같은 시간에 촬영된 같은 이름의 선택한 RAW 및 JPEG 또는 HEIC 사진이 하나가 됩니다. 파일은 원래 위치에 유지됩니다
library-separate-pairs = RAW 및 JPEG 분리
library-separate-pairs-hint = JPEG가 같은 메타데이터를 가지지만 편집 내용 없이 자체 사진이 됩니다
library-error-find-pairs = RAW 및 JPEG 쌍을 찾지 못했습니다: { $technical-details }
library-status-pairs-not-combined-copies = 결합되지 않음, JPEG에 가상 사본이 있기 때문입니다. 먼저 제거하세요
library-status-pairs-none-selected = 같은 이름의 RAW 및 JPEG 사진이 선택되지 않았습니다
library-status-pairs-combined = RAW 및 JPEG 결합됨: 사진 { $count }장
library-error-combine-pairs = RAW 및 JPEG를 결합하지 못했습니다: { $technical-details }
library-pair-question-title = 사진 { $count }장의 RAW 및 JPEG를 결합할까요?
library-pair-question-text = RAW 및 JPEG 사진의 평가, 레이블, 플래그 또는 텍스트가 다르거나 JPEG에 편집 내용이 있습니다. 어떤 것을 유지할까요? 둘의 키워드 및 폴더는 유지됩니다.
action-combine = 결합
library-pair-raw-choice = RAW 사진의 것
library-pair-raw-hint = JPEG 사진의 편집 내용은 삭제됩니다. 실행 취소할 수 없습니다.
library-pair-jpeg-choice = JPEG 사진의 것
library-pair-jpeg-hint = 편집 내용이 있으면 RAW 사진의 것을 대체하며 기록에 유지됩니다. RAW 사진에서 다르게 보일 수 있습니다.
library-error-separate-pairs = RAW 및 JPEG를 분리하지 못했습니다: { $technical-details }
library-status-pairs-separated = RAW 및 JPEG 분리됨: 사진 { $count }장{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }실패 { $failed }개
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = 비슷한 사진 찾는 중…
library-error-find-similar = 비슷한 사진을 찾지 못했습니다: { $technical-details }
library-similar-photos-button = 비슷한 사진: { $count }개 그룹…
library-show-kept-button = 이전에 유지한 사진 { $count }장 보기…
library-show-kept-hint = 유지하려는 비슷한 사진에 대해 다시 결정
library-similar-stop-hint = 이미 비교한 사진은 다음에 다시 읽지 않습니다
library-similar-progress-hint = 비슷한 사진 찾는 중
library-status-similar-found = { $state ->
    [stopped] 비슷한 사진 검색이 중지되었습니다. 다음에 거기서 계속합니다
    [no-new] 사진 { $count }장 중에서 새로운 비슷한 사진이 없습니다
    [none] 사진 { $count }장 중에서 비슷한 사진이 없습니다
   *[found] 사진 { $count }장 중에서 비슷한 사진 { $groups }개 그룹
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }이전에 유지 { $kept }개
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }비교할 수 없음 { $left-out }개
}
library-similar-choice-name = { $choice ->
    [skip] 제거
    [replace] 바꾸기
   *[keep-both] 둘 다 유지
}
library-similar-choice-description = { $choice ->
    [skip] 왼쪽 사진만 유지
    [replace] 오른쪽 사진의 파일, 왼쪽의 편집 내용
   *[keep-both] 둘 다 유지되며 다시 함께 찾지 않음
}
library-similar-choice-key-hint = { $choice ->
    [skip] 적용하면 오른쪽 사진이 라이브러리에서 제거됩니다.
    [replace] 왼쪽 사진은 파일을 제외하고 모든 것을 유지합니다. 오른쪽 항목은 자체 편집 내용과 함께 제거됩니다. 이전 파일은 디스크에 유지됩니다.
   *[keep-both] 둘 중 하나에 다른 파일이 생길 때까지.
} 키 { $number }도(도) 사용
library-similar-choice-disabled-hint = RAW 파일과 다른 형식은 서로 대체할 수 없으며, RAW 및 JPEG 파일로 구성된 사진도 마찬가지입니다
library-similar-kept-before = 이전에 유지됨
library-similar-undecided = 미결정
library-similar-stays = 유지됨
library-similar-similar = 비슷함
library-similar-better-hint = 왼쪽 사진 대신 유지되며 나중에 그것에 대해 결정합니다
library-similar-remove-rest = 나머지 제거
library-similar-remove-rest-hint = 이 그룹에서 결정하지 않은 모든 사진을 제거합니다. 선택을 적용하기 전에는 아무 일도 일어나지 않습니다
library-similar-measuring = 선명도 비교 중…
library-similar-undecided-count = 미결정 { $count }개
library-similar-apply = 선택 적용
library-similar-apply-confirm = 선택 적용…
library-similar-apply-disabled-hint = 아직 선택이 없습니다. 미결정 사진은 유지됩니다
library-similar-decisions-summary = 제거: { $removed } · 바꾸기: { $replaced } · 유지: { $kept }
library-status-similar-applied = 비슷한 사진: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] 바뀜 { $replaced }개
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }제거됨 { $removed }개
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }유지됨 { $kept }개
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] 사진 { $replaced }장이(가) 다른 파일을 사용하며 편집 내용을 유지합니다.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }사진 { $removed }장이(가) 가상 사본, 편집 내용, 평가 및 키워드와 함께 제거됩니다.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }사진 { $kept }장이(가) 유지되며 다시 비슷하다고 찾지 않습니다.
}
library-similar-close-question = 선택 { $count }개를 적용하지 않고 닫을까요?
library-similar-close-text = 모든 사진이 그대로 유지됩니다.
action-close = 닫기
library-similar-apply-question = 선택 { $count }개를 적용할까요?
action-apply = 적용
library-similar-undo-hint = Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다.
library-similar-undo-hover-hint = Lumenark을(를) 닫을 때까지 실행 취소할 수 있습니다
library-similar-show-kept-button = 이전에 유지한 { $count }개 보기…
library-similar-show-kept-hint = 유지하려는 비슷한 사진으로 다시 검색
library-similar-keep-files = 제거된 파일을 디스크에 유지
library-similar-trash-files = 제거된 파일을 휴지통으로 이동
library-similar-trash-warning = ⚠ 원본, XMP 사이드카 및 RAW 사진의 JPEG 파일이 폴더를 떠납니다. 실행 취소할 수 없으며 이후 라이브러리의 이전 변경 사항도 실행 취소할 수 없습니다
library-status-similar-wait-loaded = 두 사진이 모두 로드될 때까지 기다린 다음 다시 시도하세요
library-error-similar-save-edits = 편집 내용 저장에 실패했으므로 아무것도 변경되지 않았습니다: { $technical-details }
library-similar-all-photos = 모든 사진
library-similar-all-photos-hint = 모든 사진으로 돌아가기 (Esc)
library-similar-group-of = 그룹 { $group } / { $groups }, 사진 { $count }장
library-similar-identical = 파일이 동일합니다
library-similar-look-alike = 비슷해 보입니다. 사본이거나 같은 피사체의 다른 사진일 수 있습니다
library-similar-not-compared = 비교하지 않음: 사진 { $count }장
library-similar-missing-files = 누락된 파일: { $count }개
library-similar-not-read = 읽지 않음
library-similar-apply-first = 먼저 선택을 적용하세요
library-similar-video = 동영상

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = 실행 취소
library-redo = 다시 실행
library-undo-hint = { $travel ->
    [undo] 실행 취소
   *[redo] 다시 실행
}: { $step ->
    [add-to-folder] 폴더에 추가
    [remove-from-folder] 폴더에서 제거
    [create-folder] 폴더 만들기
    [create-smart-folder] 스마트 폴더 만들기
    [create-project] 프로젝트 만들기
    [project-settings] 프로젝트 설정
    [change-smart-folder] 스마트 폴더 변경
    [move-folder] 폴더 이동
    [rename-folder] 폴더 이름 바꾸기
    [delete-folder] 폴더 삭제
    [add-keyword] 키워드 추가
    [create-keyword] 키워드 만들기
    [remove-keyword] 키워드 제거
    [rename-keyword] 키워드 이름 바꾸기
    [move-keyword] 키워드 이동
    [merge-keywords] 키워드 병합
    [delete-keyword] 키워드 삭제
    [custom-field] 사용자 정의 필드
    [metadata-template] 메타데이터 템플릿
    [remove-from-library] 라이브러리에서 제거
    [resolve-similar] 비슷한 사진 결정
    [rating] 평가
    [label] 레이블
    [flag] 플래그
    [title] 제목
    [caption] 캡션
    [creator] 제작자
    [copyright] 저작권
    [location] 위치
    [creator-and-copyright] 제작자 및 저작권
    [capture-time] 캡처 시간
    [capture-time-offset] 캡처 시간 오프셋
    [import] 가져오기
   *[reset-capture-time] 캡처 시간 초기화
}
library-nothing-to-undo = { $travel ->
    [undo] 실행 취소할 것 없음
   *[redo] 다시 실행할 것 없음
}
library-status-nothing-to-travel = { $travel ->
    [undo] 라이브러리에서 실행 취소할 것 없음
   *[redo] 라이브러리에서 다시 실행할 것 없음
}
library-status-travel = { $verb ->
    [undo] 실행 취소됨
   *[redo] 다시 실행됨
}: { $step ->
    [add-to-folder] 폴더에 추가
    [remove-from-folder] 폴더에서 제거
    [create-folder] 폴더 만들기
    [create-smart-folder] 스마트 폴더 만들기
    [create-project] 프로젝트 만들기
    [project-settings] 프로젝트 설정
    [change-smart-folder] 스마트 폴더 변경
    [move-folder] 폴더 이동
    [rename-folder] 폴더 이름 바꾸기
    [delete-folder] 폴더 삭제
    [add-keyword] 키워드 추가
    [create-keyword] 키워드 만들기
    [remove-keyword] 키워드 제거
    [rename-keyword] 키워드 이름 바꾸기
    [move-keyword] 키워드 이동
    [merge-keywords] 키워드 병합
    [delete-keyword] 키워드 삭제
    [custom-field] 사용자 정의 필드
    [metadata-template] 메타데이터 템플릿
    [remove-from-library] 라이브러리에서 제거
    [resolve-similar] 비슷한 사진 결정
    [rating] 평가
    [label] 레이블
    [flag] 플래그
    [title] 제목
    [caption] 캡션
    [creator] 제작자
    [copyright] 저작권
    [location] 위치
    [creator-and-copyright] 제작자 및 저작권
    [capture-time] 캡처 시간
    [capture-time-offset] 캡처 시간 오프셋
    [import] 가져오기
   *[reset-capture-time] 캡처 시간 초기화
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }변경할 것이 더 이상 없음
   *[count] { ", " }사진 { $count }장
}

library-undo-import-question = 사진 { $count }장의 가져오기를 실행 취소할까요?

library-undo-import-text = 가져온 사진은 라이브러리에서 제거되고, 가져온 후 변경한 모든 내용도 함께 삭제됩니다. 파일은 디스크에 남아 있으며, 가져오기 전에 라이브러리에 있던 사진은 그대로 유지됩니다. 라이브러리에서 다른 내용을 변경하거나 Lumenark을(를) 닫기 전까지 다시 실행하여 모든 것을 복원할 수 있습니다.{ $note-kind ->
    [zero] { "" }
    [told] { " " }공유 프로젝트를 사용하는 다른 사용자에게 알리고, 그 사용자의 파일도 그대로 유지됩니다.
   *[told-and-deleted] { " " }해당 공유 프로젝트의 다른 사용자에게 알리고, 그 사용자가 받은 파일은 휴지통으로 이동합니다.
}

library-undo-import-confirm = 가져오기 실행 취소

library-undo-import-decline = 사진 유지

library-remove-question = 사진 { $count }장을 라이브러리에서 제거할까요?

library-remove-text = 편집 내용, 평가 및 키워드가 삭제됩니다. Lumenark을(를) 닫기 전까지 실행 취소할 수 있습니다. 파일은 디스크에 남아 있습니다. 이 컴퓨터에서만 사진을 숨기려면 대신 폴더에서 제거하세요.{ $note-kind ->
    [zero] { "" }
    [told] { " " }공유 프로젝트를 사용하는 다른 사용자에게 알리고, 그 사용자의 파일도 그대로 유지됩니다.
   *[told-and-deleted] { " " }해당 공유 프로젝트의 다른 사용자에게 알리고, 그 사용자가 받은 파일은 휴지통으로 이동합니다.
}

library-remove-confirm = 라이브러리에서 제거

library-trash-question = 사진 { $count }장을 휴지통으로 이동할까요?

library-trash-text = 원본 사진, 기존 XMP 사이드카(두 가지 명명 규칙 모두) 및 해당 사이드카가 있는 RAW+JPEG 동반 파일이 OS 휴지통으로 이동되며 영구 삭제되지 않습니다. 사진의 모든 파일이 성공적으로 이동하면 카탈로그 항목, 편집 내용, 평가 및 키워드가 제거됩니다. 선택하지 않은 가상 사본과 연결된 공유 원본은 건너뜁니다. 가져오기, 감시 폴더, 내보내기, 사이드카 쓰기 또는 사진 불러오기가 진행 중이면 Lumenark이(가) 기다렸다가 다시 시도하라고 요청합니다. Lumenark은(는) 이 작업을 실행 취소할 수 없으며 라이브러리의 실행 취소 및 다시 실행 기록을 지웁니다. 파일 하나가 실패하면 이전 파일은 이미 휴지통에 있을 수 있으며 보고서에 나열됩니다. OS에서 복구한 다음 다시 가져오세요{ $note-kind ->
    [zero] { "" }
    [told] { " " }공유 프로젝트를 사용하는 다른 사용자에게 알리고, 그 사용자의 파일도 그대로 유지됩니다.
   *[told-and-deleted] { " " }해당 공유 프로젝트의 다른 사용자에게 알리고, 그 사용자가 받은 파일은 휴지통으로 이동합니다.
}

library-trash-warning = ⚠ 파일이 현재 폴더에서 이동됩니다. 카탈로그에서만 제거하는 작업과는 다릅니다

library-trash-report-title = ⚠ 휴지통 작업에 주의가 필요합니다

library-trash-report-text = 실패한 사진은 라이브러리에 남아 있습니다. 이미 이동한 파일은 OS 휴지통에 있으며 Lumenark에서 되돌릴 수 없습니다

library-trash-failure = { $path }{ "\u000A" }기술 세부 정보: { $problem-kind ->
    [refresh-failed] 파일은 이동했지만 라이브러리를 새로 고치지 못했습니다: { $technical-details }
    [recheck-photo-failed] 처리하기 전에 사진을 다시 확인하지 못했습니다: { $technical-details }
    [changed-before-processing] 처리 전에 카탈로그 또는 파일이 변경되었습니다. 해당 항목은 유지했습니다. 휴지통 작업을 다시 시도하세요
    [catalog-changed-during-move] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 해당 항목은 유지했으며 더 이상 파일을 이동하지 않았습니다
    [recheck-catalog-failed] 파일을 이동하는 동안 카탈로그를 다시 확인하지 못했습니다: { $technical-details }. 해당 항목은 유지했으며 더 이상 파일을 이동하지 않았습니다
    [move-failed] { $problem-path }을(를) 휴지통으로 이동하지 못했습니다: { $technical-details }
    [catalog-changed-retry] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 해당 항목은 유지했습니다. 휴지통 작업을 다시 시도하세요
    [catalog-remove-failed] 파일은 휴지통으로 이동했지만 카탈로그 항목을 제거하지 못했습니다: { $technical-details }
    [same-file-as-companion] 원본과 동반 파일이 같은 파일입니다
    [compare-companion-failed] 원본과 동반 파일을 비교하지 못했습니다: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }의 사이드카를 검사하지 못했습니다: { $technical-details }
    [sidecar-cataloged-as-photo] 사이드카 { $problem-path }이(가) 사진 { $problem-other }(으)로도 카탈로그에 등록되어 있습니다
    [check-sidecar-cataloged-failed] 사이드카 { $problem-path }이(가) 카탈로그에 등록되어 있는지 확인하지 못했습니다: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }의 사이드카 소유권을 확인하지 못했습니다: { $technical-details }
    [sidecar-shared] 사이드카 { $problem-path }은(는) { $problem-other }에서도 사용됩니다. 이를 공유하는 모든 사진을 선택하세요
    [file-shared] { $problem-path }은(는) { $problem-other }(카탈로그 ID { $problem-catalog-id })에서도 사용됩니다. 휴지통으로 이동하기 전에 모든 가상 사본과 참조를 선택하세요
    [not-regular-file] { $problem-path }은(는) 일반 파일이 아닙니다
    [file-missing] { $problem-path }이(가) 없습니다
    [file-inaccessible] { $problem-path }에 접근할 수 없습니다: { $technical-details }
    [check-shared-failed] { $problem-path }이(가) 공유된 파일인지 확인하지 못했습니다: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }은(는) 삭제 계획에 경로가 둘 이상 있습니다. 영향을 받는 항목에 대해 파일은 이동하지 않았습니다
    [same-file-check-failed] { $problem-path }과(와) { $problem-other }이(가) 같은 파일인지 확인하지 못했습니다: { $technical-details }; 영향을 받는 항목에 대해 파일은 이동하지 않았습니다
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }이미 휴지통으로 이동함:{ $moved }
}

library-trash-see-report = 보고서 보기

library-save-sidecars-hint = 각 사진 옆에 XMP 파일을 만들거나 업데이트합니다. 다른 애플리케이션에서 평가, 키워드, 제목 등을 읽을 수 있습니다. 편집 내용도 포함되지만 Lumenark만 이해할 수 있습니다

library-reimport-sidecars = 사이드카에서 메타데이터 다시 가져오기…

library-reimport-question = 사이드카에서 메타데이터를 다시 가져올까요?

library-reimport-text = 라이브러리의 평가 및 키워드 같은 표준 메타데이터가 XMP 사이드카의 내용으로 바뀝니다. 이 작업은 실행 취소할 수 없습니다. 편집 내용도 Lumenark이(가) 작성한 경우에만 바뀌며 기록에는 유지됩니다. 댓글은 대체하지 않고 안정적인 ID와 개정 버전을 기준으로 병합됩니다. 읽을 수 없는 댓글 봉투는 보고되며 해당 항목은 부분적으로 가져오지 않습니다.

library-reimport-preview-question = 사진 { $count }장을 다시 가져올까요?

library-reimport-preview-text = 이번 다시 가져오기에서 표준 및 사용자 정의 메타데이터가 바뀝니다. 댓글은 안정적인 ID와 개정 버전을 기준으로 병합되므로 어느 한쪽에만 있는 항목도 유지됩니다. 읽을 수 없는 봉투는 해당 항목을 부분적으로 가져오지 않은 채 보고됩니다. 외부 현상 매핑과 모든 호환성 문제를 검토하세요. 확인한 외부 매핑은 해당하는 전역 컨트롤만 변경하며, 관련 없는 현상 편집 내용과 외부 XMP는 보존됩니다.

library-sidecar-native-graph = Lumenark 고유 그래프가 외부 설정보다 우선합니다.

library-sidecar-custom-metadata = 사용자 정의 메타데이터

library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] 잘못된 사용자 정의 메타데이터 봉투
    [unsupported-version] 지원되지 않는 사용자 정의 메타데이터 버전
    [invalid-definition] 잘못된 사용자 정의 필드 정의
    [unsupported-definition] 지원되지 않는 사용자 정의 필드 정의
    [definition-conflict] 충돌하는 사용자 정의 필드 정의
    [duplicate-field] 중복된 사용자 정의 필드
   *[invalid-value] 잘못된 사용자 정의 필드 값
}

library-sidecar-comments-not-imported = 댓글을 가져오지 않음: { $reason }

library-sidecar-assumed-process = Process 2012로 가정함

library-sidecar-unknown-process = 알 수 없음

library-sidecar-mapping-summary = { $source } — 매핑 v{ $mapping-version }, 프로세스 { $process }. 매개변수 매핑은 픽셀 단위 동일성을 보장하지 않습니다.

library-sidecar-not-read = 사이드카를 읽지 않음

library-sidecar-settings-text = 사진 옆에 XMP 사이드카 쓰기

library-sidecar-settings-hint = 다른 애플리케이션에서 평가, 키워드, 제목 등을 읽을 수 있습니다. 편집 내용도 포함되지만 Lumenark만 이해할 수 있습니다. 이미 라이브러리에 있는 사진의 파일도 만듭니다.

library-sidecar-naming = 새 파일 이름

library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)

library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)

library-sidecar-writing = 사이드카 작성 중…

library-sidecar-missing-photos = 사진 { $count }장을 찾지 못했습니다. 드라이브를 연결하여 사이드카를 작성하세요.

library-sidecar-not-written = 작성하지 않음

library-sidecar-unread-title = 라이브러리에 없는 메타데이터가 포함되어 있음

library-sidecar-unread-hint = 유지하려면 라이브러리에서 사진을 선택하고 메타데이터를 다시 가져오세요.

library-sidecar-overwrite = 덮어쓰기…

library-feedback-new = 갤러리에서 온 새 피드백: 사진 { $count }장

library-feedback-from-galleries = 갤러리에서

library-feedback-average = ★ 방문자 { $count }명의 평가 평균 { $average }

library-feedback-use-hint = 직접 같은 평가 또는 색상 레이블을 사진에 설정하세요

library-feedback-used-hint = 직접 같은 평가 또는 색상 레이블을 설정한 사진입니다

library-feedback-visitor = 방문자

library-feedback-author-hint = 갤러리 “{ $gallery }”의 방문자 “{ $author }”, { $time }

library-feedback-new-badge = 새 항목

library-feedback-gallery = 갤러리 “{ $gallery }”

library-feedback-hidden = 숨김

library-feedback-show-again-hint = 갤러리의 모든 방문자가 다시 볼 수 있습니다

library-feedback-hide-hint = 갤러리의 어떤 방문자도 더 이상 볼 수 없습니다

library-status-shared-no-access = 이제 “{ $name }”에 접근할 수 없습니다. 삭제하기 전까지 이 컴퓨터에 남아 있습니다

library-shared-removed-by = { $by }님이 공유 프로젝트에서 이 사진을 제거했습니다

library-shared-removed-note = 이 컴퓨터에는 아직 남아 있습니다. 여기서 수행한 작업은 다른 사용자에게 전송되지 않습니다.

library-shared-removed-hint = 공유된 편집 내용, 평가 및 설명이 초기화되었습니다

library-shared-bring-back = 편집 내용 복원

library-shared-remove-here = 여기에서도 제거…

library-shared-newer-edits = 다른 사용자가 더 최신 버전의 Lumenark로 이 사진을 편집했습니다. Lumenark을(를) 업데이트해야 확인할 수 있습니다. 그전까지 내 편집 내용은 이 컴퓨터에 유지됩니다.

library-shared-limits-view = 공유 프로젝트의 이 사진은 볼 수만 있습니다. 편집하려면 다른 사용자에게 보이지 않는 가상 사본을 만들거나 프로젝트 소유자에게 권한을 요청하세요.

library-shared-limits-comment = 공유 프로젝트의 이 사진에 댓글을 달고 평가할 수 있습니다. 편집하려면 다른 사용자에게 보이지 않는 가상 사본을 만들거나 프로젝트 소유자에게 권한을 요청하세요.

library-sign-synced = 공유됨, 동기화됨

library-sign-busy = 공유됨, 동기화 중

library-sign-off = 공유됨, 오프라인

library-sign-attention = 공유됨, 확인 필요

library-sign-ended = 이 프로젝트에 더 이상 접근할 수 없습니다. 삭제하기 전까지 이 컴퓨터에 남아 있습니다

library-sign-conflict-one = 나와 다른 사용자가 같은 값을 변경했습니다. 클릭하여 결정하세요

library-sign-conflicts = 나와 다른 사용자들이 같은 값 { $count }개를 변경했습니다. 클릭하여 결정하세요

library-sign-refused = Hub가 변경 사항 { $count }개를 수락하지 않았습니다

library-sign-too-new = 다른 사용자가 더 최신 버전의 Lumenark로 사진을 편집했습니다. 확인하려면 업데이트하세요

library-sign-hub-off = Lumenark Hub가 꺼져 있거나 이 프로젝트가 다른 Hub에 있습니다{ $waiting-kind ->
    [zero] { "" }
    [one] { ". One photo or folder waits for being sent" }
   *[many] { ". " }사진 또는 폴더 { $waiting }개가 전송을 기다립니다
}

library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". One photo or folder waits for being sent" }
   *[many] { ". " }사진 또는 폴더 { $waiting }개가 전송을 기다립니다
}

library-sign-trash-problem = 다른 사용자가 공유 사진을 모두에게서 제거했지만 { $problem-kind ->
    [refresh-failed] 파일은 이동했지만 라이브러리를 새로 고치지 못했습니다: { $technical-details }
    [recheck-photo-failed] 처리하기 전에 사진을 다시 확인하지 못했습니다: { $technical-details }
    [changed-before-processing] 처리 전에 카탈로그 또는 파일이 변경되었습니다. 해당 항목은 유지했습니다. 휴지통 작업을 다시 시도하세요
    [catalog-changed-during-move] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 해당 항목은 유지했으며 더 이상 파일을 이동하지 않았습니다
    [recheck-catalog-failed] 파일을 이동하는 동안 카탈로그를 다시 확인하지 못했습니다: { $technical-details }. 해당 항목은 유지했으며 더 이상 파일을 이동하지 않았습니다
    [move-failed] { $problem-path }을(를) 휴지통으로 이동하지 못했습니다: { $technical-details }
    [catalog-changed-retry] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 해당 항목은 유지했습니다. 휴지통 작업을 다시 시도하세요
    [catalog-remove-failed] 파일은 휴지통으로 이동했지만 카탈로그 항목을 제거하지 못했습니다: { $technical-details }
    [same-file-as-companion] 원본과 동반 파일이 같은 파일입니다
    [compare-companion-failed] 원본과 동반 파일을 비교하지 못했습니다: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }의 사이드카를 검사하지 못했습니다: { $technical-details }
    [sidecar-cataloged-as-photo] 사이드카 { $problem-path }이(가) 사진 { $problem-other }(으)로도 카탈로그에 등록되어 있습니다
    [check-sidecar-cataloged-failed] 사이드카 { $problem-path }이(가) 카탈로그에 등록되어 있는지 확인하지 못했습니다: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }의 사이드카 소유권을 확인하지 못했습니다: { $technical-details }
    [sidecar-shared] 사이드카 { $problem-path }은(는) { $problem-other }에서도 사용됩니다. 이를 공유하는 모든 사진을 선택하세요
    [file-shared] { $problem-path }은(는) { $problem-other }(카탈로그 ID { $problem-catalog-id })에서도 사용됩니다. 휴지통으로 이동하기 전에 모든 가상 사본과 참조를 선택하세요
    [not-regular-file] { $problem-path }은(는) 일반 파일이 아닙니다
    [file-missing] { $problem-path }이(가) 없습니다
    [file-inaccessible] { $problem-path }에 접근할 수 없습니다: { $technical-details }
    [check-shared-failed] { $problem-path }이(가) 공유된 파일인지 확인하지 못했습니다: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }은(는) 삭제 계획에 경로가 둘 이상 있습니다. 영향을 받는 항목에 대해 파일은 이동하지 않았습니다
    [same-file-check-failed] { $problem-path }과(와) { $problem-other }이(가) 같은 파일인지 확인하지 못했습니다: { $technical-details }; 영향을 받는 항목에 대해 파일은 이동하지 않았습니다
   *[raw] { $technical-details }
}

library-sign-waiting-files = 공유됨. 다른 컴퓨터에서 사진 { $count }장의 파일을 기다리는 중

library-sign-synced-time = 공유됨. 모든 항목이 동기화됨{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", last at " }{ $time }
}

library-sign-syncing = 공유됨. 동기화 중{ $waiting-kind ->
    [zero] { "" }
    [one] { ". One photo or folder waits for being sent" }
   *[many] { ". " }사진 또는 폴더 { $waiting }개가 전송을 기다립니다
}

library-awaited-video-short = 이 컴퓨터에 없음

library-awaited-video-long = 이 동영상은 다른 컴퓨터에 있습니다. 이 프로젝트에서는 사진 미리 보기만 공유됩니다

library-awaited-no-file-short = 파일이 아직 없습니다

library-awaited-no-file-long = 파일이 다른 컴퓨터에 있습니다. 그 컴퓨터에서 Lumenark이(가) 열려 있으면 도착합니다

library-awaited-outdated-short = 새 미리 보기 기다리는 중

library-awaited-outdated-long = 미리 보기를 만든 후 다른 사용자가 이 사진을 편집했습니다. 원본이 있는 컴퓨터에서 Lumenark이(가) 열리면 새 미리 보기가 도착합니다

library-awaited-preview-short = 미리 보기

library-awaited-preview-original-long = 원본이 오는 중입니다. 원본이 여기 있으면 사진을 편집할 수 있습니다

library-awaited-preview-only-long = 이 프로젝트에서는 미리 보기만 공유됩니다. 사진을 평가하고 설명할 수 있지만 편집할 수는 없습니다

library-rights-name = { $rights ->
    [owner] 내 프로젝트
    [edit] 편집 가능
    [comment-and-rate] 댓글 및 평가 가능
   *[view] 보기 가능
}

library-connect-hub = 먼저 설정의 협업 페이지에서 Hub에 연결하세요

library-connect-hub-page = 먼저 설정의 협업 페이지에서 Hub에 연결하세요.

library-shared-projects-title = 공유 프로젝트

library-shared-on-this-computer = 이 컴퓨터에 있음

library-shared-none-can-share = 없음. 프로젝트를 공유하려면 메뉴에서 “공유…”를 선택하세요.

library-shared-none-cannot-share = 없음. 프로젝트에 참여하려면 초대 코드를 입력하세요.

library-waiting-for-hub = Hub 기다리는 중…

library-shared-too-large = 파일 크기가 Hub에서 허용하는 범위를 초과하여 사진 { $count }장을 보낼 수 없습니다

library-shared-show-photos = 사진 보기

library-shared-decide = 결정…

library-shared-delete-received = 받은 파일 삭제…

library-shared-keep-normal = 일반 프로젝트로 유지…

library-shared-keep-only-here = 여기에만 유지

library-shared-keep-only-here-hint = Hub가 수락하지 않은 변경 사항은 보내지 않습니다. 다른 사용자는 볼 수 없습니다

library-shared-only-in-hub = Hub에만 있음

library-shared-none-other = 없음. 다른 컴퓨터에서 공유하거나 참여한 프로젝트가 여기에 표시됩니다.

library-shared-add-to-computer = 이 컴퓨터에 추가

library-shared-join-with-code = 코드로 참여

library-shared-code-hint = 초대 코드

library-shared-join = 참여

library-share-question = “{ $name }”을(를) 공유할까요?

library-share-question-text = 편집 내용, 평가, 키워드, 설명, 위치 및 댓글이 포함된 사진 { $count }장이 { $server }(으)로 전송되며, 이후 변경 사항도 전송됩니다. 이 Hub를 실행하는 사람은 이 내용을 볼 수 있습니다.

library-share-send-originals = 원본 파일 보내기

library-share-originals-hint = 다른 사용자가 사진을 편집하고 모든 편집 내용을 바로 볼 수 있습니다.

library-share-previews-hint = 다른 사용자는 더 작은 이미지만 받으며, 평가하고 설명할 수 있습니다.

library-share-files-hint = 이 컴퓨터에서 Lumenark이(가) 열려 있는 동안 파일이 전송됩니다.

library-stop-sharing-question = 공유를 중지할까요?

library-stop-sharing-text = 이 컴퓨터에서 모든 사진과 편집 내용이 포함된 일반 프로젝트가 됩니다. 아직 전송되지 않은 변경 사항은 여기에만 유지됩니다.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }사진 { $without }장의 원본 파일이 이 컴퓨터에 없습니다. 더 이상 도착하지 않으며, 이후에는 미리 보기도 없습니다.
}

library-stop-sharing-accept = 공유 중지

library-leave-question = 프로젝트에서 나갈까요?

library-leave-text = 어떤 컴퓨터에서도 더 이상 변경 사항을 받지 않습니다. 소유자가 다시 초대할 수 있습니다. 아직 전송되지 않은 내 변경 사항은 여기에만 유지됩니다.

library-leave-delete-received = 내가 받은 항목 삭제

library-leave-delete-hint = 다른 사용자의 파일은 휴지통으로 이동하고, 해당 사진과 내 편집 내용은 라이브러리에서 제거됩니다. Lumenark에서 실행 취소할 수 없습니다. 직접 추가한 사진은 남아 있습니다.

library-leave-keep-hint = 모든 사진과 편집 내용이 포함된 일반 프로젝트로 이 컴퓨터에 남습니다.

library-delete-received-question = 받은 파일을 삭제할까요?

library-delete-received-text = 다른 사용자의 사진 { $count }장에 대한 파일이 휴지통으로 이동합니다. 해당 사진과 내 편집 내용은 라이브러리에서 제거됩니다. Lumenark에서 실행 취소할 수 없습니다. 직접 추가한 사진은 남아 있습니다.

library-keep-normal-question = 일반 프로젝트로 유지할까요?

library-keep-normal-text = 모든 사진과 편집 내용이 유지됩니다. 더 이상 공유 프로젝트와 연결되지 않습니다.

library-status-project-shared = “{ $name }”이(가) 공유 중입니다

library-status-project-not-shared = 이 컴퓨터에서 프로젝트가 더 이상 공유되지 않습니다

library-status-project-already-here = 이 프로젝트는 이미 이 컴퓨터에 있습니다

library-status-receiving-project = “{ $name }” 수신 중

library-status-moving-received-files = 받은 파일을 휴지통으로 이동하는 중…

library-status-removed-others = 다른 사용자의 사진 { $count }장을 이 컴퓨터에서 제거했습니다

library-status-changes-stay-here = 이 변경 사항은 이 컴퓨터에만 유지됩니다

library-error-keep-changes = 변경 사항을 유지하지 못했습니다: { $technical-details }

library-error-store-project-settings = 프로젝트 설정을 저장하지 못했습니다: { $technical-details }

library-member-rights = { $rights ->
    [view] 보기
    [comment-and-rate] 댓글 및 평가
    [edit] 편집
   *[owner] 소유자
}

library-member-rights-hint = { $rights ->
    [view] 사진을 모든 편집 내용과 함께 볼 수 있고 파일을 받습니다.
    [comment-and-rate] 댓글 작성, 별점 부여, 색상 레이블 설정도 할 수 있습니다.
   *[edit] 모든 것을 변경하고 사진을 추가 및 제거할 수도 있습니다.
}

library-members-owner-only = 프로젝트 소유자만 사용자를 초대하고 제거할 수 있습니다.

library-members-delete-files = 모든 사용자의 파일 삭제

library-members-delete-files-hint = 누군가 프로젝트에서 사진을 제거하면 다른 사용자가 받은 파일은 휴지통으로 이동합니다. 직접 추가한 파일은 항상 유지되며, 아직 전송되지 않은 변경 사항이 있는 사진도 유지됩니다. 이 옵션을 사용하지 않으면 받은 파일은 절대 삭제되지 않습니다.

library-members-header = 멤버

library-members-nobody = 다른 사용자는 접근할 수 없습니다.

library-members-since = { $date }부터

library-members-remove = 제거…

library-members-invite = 사용자 초대

library-members-no-permissions = 이 Hub 버전에는 권한이 없으므로 초대하는 모든 사용자가 모든 것을 변경할 수 있습니다. Hub를 업데이트하여 허용할 작업을 선택하세요.

library-members-they-can = 가능한 작업

library-members-create-code = 코드 만들기

library-members-invitation-text = 한 사용자용이며 “{ $rights }” 권한이 있습니다. { $minutes }분 동안 더 유효합니다.

library-members-invitation-hint = Hub 주소도 필요합니다. 설정의 협업 페이지에서 둘 다 입력하거나, 이미 이 Hub를 사용 중인 경우 “공유 프로젝트”에서 코드만 입력하세요.

library-members-title = “{ $name }”의 멤버

library-members-remove-question = { $name }님을 프로젝트에서 제거할까요?

library-members-remove-text = 어떤 컴퓨터에서도 더 이상 변경 사항을 받지 않습니다. 이미 받은 파일과 편집 내용은 그대로 유지되며, 누구도 이를 되돌릴 수 없습니다.

library-conflict-field = { $field ->
    [edits] 편집 내용
    [rating] 평가
    [color] 색상 레이블
    [flag] 플래그
    [title] 제목
    [caption] 캡션
    [creator] 제작자
    [copyright] 저작권
    [location] 위치
    [capture-time] 캡처 시간
    [custom] 사용자 정의 필드
    [name] 이름
   *[value] 값
}

library-conflict-value-none = 없음

library-conflict-value-rating = 5점 만점에 { $value }점

library-conflict-value-rejected = 제외

library-conflict-value-picked = 선택

library-conflict-value-removed = 제거됨

library-conflicts-title = 나와 다른 사용자가 변경한 항목

library-conflicts-text = 나와 다른 사용자가 동시에 이 값을 변경했습니다. 결정할 때까지 내 사진에는 내 값이 유지되고, 다른 사용자에게는 해당 사용자의 값이 유지됩니다.

library-conflicts-keep-mine = 내 항목 모두 유지…

library-conflicts-use-theirs = 다른 사용자 항목 모두 사용…

library-conflicts-field-of = { $name }의 { $field }

library-conflicts-you = 나

library-conflicts-keep-mine-button = 내 항목 유지

library-conflicts-use-theirs-button = 다른 사용자 항목 사용

library-conflicts-use-all-question = 다른 사용자의 값 { $count }개를 사용할까요?

library-conflicts-keep-all-question = 내 값 { $count }개를 유지할까요?

library-conflicts-use-all-text = 내 값이 다른 사용자의 값으로 바뀝니다. 내 편집 내용은 사진 기록에 남아 있지만, 내 평가, 레이블 및 설명은 복구할 수 없습니다.

library-conflicts-keep-all-text = 모든 컴퓨터에서 다른 사용자의 값이 내 값으로 바뀝니다. 편집 내용은 사진 기록에 남아 있습니다.

library-conflicts-use-for-all = 모두에 사용

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] 가져오기가 시작되지 않음
    [running] 가져오는 중
    [interrupted] 가져오기가 중단됨
    [failed] 가져오기에 실패함
    [cancelled] 가져오기가 중지됨
   *[completed] 가져오기 완료됨
}: { $added }개 추가됨{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }RAW와 결합된 JPEG { $combined }개
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }이미 라이브러리에 있음 { $duplicates }개
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }다시 찾음 { $found-again }개
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }바꿈 { $replaced }개
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }XMP 사이드카 포함 { $with-sidecar }개
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }다른 형식이어서 건너뜀 { $unsupported }개
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }실패 { $failed }개
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }원본에서 제거되지 않음 { $not-removed }개
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }외부 현상 매핑 포함 { $developed }개
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }남음 { $left }개
}

import-report-title = 가져오기 보고서

import-report-not-imported = 가져오지 않음

import-report-not-removed = 가져왔지만 카메라 또는 카드에 여전히 있음

import-report-failed-sidecars = XMP 사이드카 없이 가져옴

import-report-comment-issues = 댓글 없이 가져옴(표준 메타데이터는 유지됨)

import-report-foreign-edits-title = 다른 애플리케이션의 편집 내용을 찾았습니다

import-report-foreign-edits-description = 가능한 경우 지원되는 전역 필드를 가져옵니다. 외부 XMP는 파일에 유지됩니다.

import-report-foreign-edit-count = { $name }: 사진 { $count }장

import-report-develop-title = 외부 현상 호환성

import-report-develop-summary = { $image } — { $source } (매핑 v{ $mapping-version }, 프로세스 { $process-kind ->
    [version] { $process }
    [assumed-2012] Process 2012로 가정함
   *[unknown] 알 수 없음
})

import-report-develop-counts = 매핑됨 { $mapped }개, 변경됨 { $changed }개; { $applied ->
    [applied] 적용됨
   *[not-applied] 적용되지 않음
}

import-action-stop = 가져오기 중지

import-stop-question = 이 가져오기를 중지할까요?

import-stop-text = { $total }개 파일 중 { $done }개 완료됨. 이미 가져온 사진은 라이브러리에 유지되며 나중에 나머지를 계속할 수 있습니다. 결정할 때까지 가져오기가 계속됩니다.

import-stop-decline = 계속 가져오기

import-progress = { $done } / { $total }

import-job-problem = { $state ->
    [pending] 가져오기가 시작되지 않음
    [running] 가져오는 중
    [interrupted] 가져오기가 중단됨
    [failed] 가져오기에 실패함
    [cancelled] 가져오기가 중지됨
   *[completed] 가져오기 완료됨
}: { $technical-details }

import-interrupted = 가져오기가 중단되었습니다

import-left-to-import = 가져올 사진 { $count }장 남음

import-action-show = 보기

import-action-continue = 계속

import-action-continue-import = 가져오기 계속

import-continue-hint = 같은 선택으로 나머지를 가져옵니다

import-interrupted-count = 중단된 가져오기 { $count }개

import-history-title = 가져오기 기록

import-history-preserved = 이 목록에서 가져오기를 제거해도 사진은 라이브러리에 유지됩니다.

import-history-empty = 아직 가져오기가 없습니다

import-history-running = 지금 가져오는 중입니다. 상태 표시줄에 진행 상황이 표시됩니다

import-history-unreadable = 읽을 수 없는 항목입니다

import-action-retry-failed = 실패한 파일 다시 시도

import-retry-hint = 실패한 파일을 다시 가져옵니다(예: 디스크에 공간을 확보한 후)

import-action-show-report = 보고서 보기

import-report-hint = 문제가 있는 파일을 나열합니다

import-action-remove = 제거

import-remove-hint = 이 가져오기를 기록에서 제거합니다. 사진은 라이브러리에 유지됩니다

import-wait-finished = 현재 가져오기가 끝날 때까지 기다리세요

import-none = 없음

import-button = { $files-kind ->
    [photos] 사진 { $photos }장
    [videos] 동영상 { $videos }개
   *[both] 사진 { $photos }장 및 동영상 { $videos }개
} 가져오기{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }건너뜀 { $skipped }개
}

import-folder-in-library = 라이브러리의 폴더

import-create-folder-inside = 안에 새 폴더 만들기

import-create-folder = 새 폴더 만들기

import-folder-name-hint = 폴더 이름

import-missing-select-photos = 먼저 가져올 사진을 선택하세요

import-missing-destination = 먼저 사진을 저장할 폴더를 선택하세요

import-missing-folder-name = 먼저 새 폴더의 이름을 입력하세요

import-from = 원본

import-folder-with-photos = 사진이 있는 폴더

import-memory-card = 메모리 카드: { $name }

import-camera = 카메라: { $name }

import-looking-for-devices = 카메라 및 메모리 카드 찾는 중…

import-no-devices = 연결된 카메라 또는 메모리 카드가 없습니다.

import-search-again = 다시 검색

import-include-subfolders = 하위 폴더 포함

import-create-source-folders = 원본의 폴더 만들기

import-only-new-photos = 새 사진만

import-only-show-new-photos = 새 사진만 표시

import-all-formats = 모든 형식

import-select-all = 모두 선택

import-select-none = 선택 해제

import-photo-size-hint = 사진 크기

import-compare-library = 사진 { $count }장을 라이브러리와 비교…

import-compare-library-hint = 라이브러리에 이미 이 사진이 있을 수 있습니다. 건너뛸지, 라이브러리의 사진을 바꿀지, 둘 다 유지할지 선택하세요

import-filter-shown = { $all } 중 { $shown } 표시, { $selected } 선택됨

import-comparing-library = 라이브러리와 비교 중: { $checked } / { $all }

import-looking-similar = 비슷한 사진 찾는 중: 남은 { $count }개

import-library-not-compared = 라이브러리 사진 { $count }장 아직 비교하지 않음

import-unsupported-count = 다른 형식: { $count }개

import-exports-left-out = 내보내기가 있는 폴더, 표시되지 않음: { $count }개

import-exports-left-out-hint = 프로젝트의 내보내기는 가져올 사진이 아닙니다. 해당 폴더 자체를 선택하여 가져오세요.

import-unreadable-folders = 읽을 수 없었던 폴더: { $count }개

import-not-read = 읽지 않음

import-looking-for-photos = 사진 찾는 중…

import-choose-source = 카메라 또는 사진이 있는 폴더를 선택하세요.

import-no-photos = 여기에 사진이 없습니다.

import-no-filter-match = 필터와 일치하는 사진이 없습니다.

import-compare-with-library = 라이브러리와 비교

import-compare-with-similar-new = 비슷한 새 사진과 비교

import-compare-with-similar-new-ellipsis = 비슷한 새 사진과 비교…

import-compare-with-library-ellipsis = 라이브러리와 비교…

import-choose = 선택…

import-combine-raw-jpeg = RAW 및 JPEG 결합

import-combine-raw-jpeg-hint = 같은 폴더에 같은 이름의 RAW 파일과 JPEG 또는 HEIC 파일이 있으면 한 장의 사진이 됩니다. Lumenark은(는) RAW 파일을 편집하고 다른 파일은 함께 유지합니다

import-include-videos = 동영상 포함

import-include-videos-hint = 동영상도 사진처럼 평가, 키워드 및 폴더를 가집니다. 시스템 기본 플레이어에서 열립니다

import-look-for-similar = 비슷한 사진 찾기

import-look-for-similar-hint = 새 사진이 라이브러리의 사진과 어떻게 보이는지 비교합니다(예: 더 작은 사본 찾기). 각 사진을 완전히 읽으므로 더 오래 걸립니다. 결정하지 않는 한 비슷한 사진도 가져옵니다

import-similar-library-hint = 라이브러리를 먼저 비교한 경우에만 비슷한 사진을 찾습니다. 그러려면 라이브러리에서 "비슷한 사진 찾기…"를 사용하세요

import-similar-disabled-camera = 미리 보기이 너무 작아서 카메라에는 사용할 수 없습니다

import-leave-files = 원래 위치에 유지

import-camera-copy-disabled-hint = 카메라 또는 메모리 카드는 항상 연결되어 있지 않으므로 사진을 복사해야 합니다

import-copy-to-folder = 폴더로 복사

import-source-stays = 원본은 그대로 유지됩니다

import-move-to-folder = 폴더로 이동

import-move-hint = 사본을 확인한 후 각 사진을 원본에서 삭제합니다

import-destination-folder = 사진을 저장할 폴더

import-by-date = 연, 월, 일별 하위 폴더 사용

import-back-to-library-hint = 라이브러리로 돌아가기 (Esc)

import-folder-missing = 이 폴더가 없습니다: { $path }

import-project-folder = 프로젝트의 디스크 폴더에

import-project-folder-hint = 사진이 이 프로젝트용이므로 제안됩니다. 이미 해당 폴더에 있는 파일은 원래 위치에 유지됩니다. 다른 선택은 이번에만 적용됩니다.

import-new-photos = 새 사진

import-preset = 프리셋

import-edits = 편집

import-keywords = 키워드

import-keywords-example-hint = 고객 X, 장소/이탈리아

import-keywords-separator-hint = 쉼표로 구분합니다. /는 키워드를 다른 키워드 안에 넣습니다

import-metadata = 메타데이터

import-template-deleted = 삭제된 템플릿

import-custom-template-hint = 사진에 값이 없는 사용자 정의 필드를 채웁니다

import-same-as-previous = 이전 사진과 동일

import-previous-edits-hint = 레이어, 복원 및 자르기 없이 조정 사항만

import-no-develop-presets = 여기서 선택하려면 현상에서 프리셋을 저장하세요

import-only-watched-folder = 감시 폴더에만 해당

import-delete = 삭제

import-delete-preset-hint = 라이브러리는 변경되지 않습니다

import-save-ellipsis = 저장…

import-save-preset-hint = 아래 선택을 저장하여 다시 사용합니다

import-preset-name-hint = 프리셋 이름

import-action-save = 저장

import-action-replace = 바꾸기

import-save-presets-error = 프리셋을 저장하지 못했습니다: { $technical-details }

import-edits-as-imported = 가져올 때 그대로

import-edits-from-library = 라이브러리에 있는 사진의 것

import-choice-name = { $choice ->
    [skip] 건너뛰기
    [replace] 바꾸기
    [keep-both] 둘 다 유지
   *[undecided] 미결정
}

import-choice-description = { $choice ->
    [skip] 라이브러리의 사진만 유지
    [replace] 새 파일을 사용하고 라이브러리의 편집 내용 및 평가는 유지
   *[keep-both] 새 파일을 다른 사진으로 가져옴
}

import-badge = { $kind ->
    [replaces] 바꿈
    [keep-both] 둘 다 유지
    [keep] 유지
    [in-library] 라이브러리에 있음
    [same-shot] 라이브러리에 같은 샷
    [similar-in-library] 라이브러리에 비슷함
    [similar-new] 비슷한 새 사진
    [sharpest] 더 선명함
    [stays] 유지됨
   *[similar] 비슷함
}

import-review-title = { $side ->
    [new-file] 새 파일
    [in-library] 라이브러리에 있음
    [stays] 유지됨
   *[similar] 비슷함
}

import-facts-label = { $field ->
    [name] 이름
    [pixels] 픽셀
    [file-size] 파일 크기
    [taken] 촬영
    [folder] 폴더
   *[edits] 편집
}

import-edits-text = { $state ->
    [edited] 편집됨
   *[not-edited] 편집되지 않음
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }가상 사본 { $variant }
}

import-loading = 로드 중…

import-only-small-preview = 가져올 때까지 작은 미리 보기만 표시

import-all-photos = 모든 사진

import-back-to-all-photos-hint = 모든 사진으로 돌아가기 (Esc)

import-previous-photo-hint = 이전 사진 (왼쪽 화살표 키)

import-next-photo-hint = 다음 사진 (오른쪽 화살표 키)

import-review-similar-look = 비슷해 보입니다. 사본이거나 같은 피사체의 다른 사진일 수 있습니다

import-review-same-shot = 이름과 시간은 같지만 다른 파일

import-review-camera-same = 이름, 크기 및 시간이 같음

import-review-identical = 파일이 동일합니다

import-copy-number = 사본 { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] 키 { $number }
    [replace] 이전 파일은 삭제되지 않습니다. 가상 사본도 새 파일을 사용합니다. 키 { $number }
   *[keep-both] 라이브러리의 사진은 변경되지 않습니다. 키 { $number }
}

import-choice-disabled-hint = 라이브러리에 이 파일이 RAW 사진의 JPEG로 있거나 둘 중 하나만 RAW 파일입니다. 같은 편집 내용이 맞지 않습니다

import-use-choice-for-all = "{ $choice ->
    [skip] 건너뛰기
    [replace] 바꾸기
   *[keep-both] 둘 다 유지
}"(을)를 모든 { $kind ->
    [identical] 동일한
   *[matching] 일치하는
} 사진 { $count }장에 사용

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] 건너뛰기: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}바꾸기: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}둘 다 유지: { $keep-both }
}

import-watch-folder-with-new-photos = 새 사진이 있는 폴더

import-watch-combine-hint = 샷의 RAW 및 JPEG 파일이 한 장의 사진이 됩니다

import-watch-show-each-large = 각 새 사진을 크게 표시

import-watch-description = 이 폴더의 새 사진은 즉시 가져옵니다. 카메라 소프트웨어가 사진을 저장하는 폴더를 선택하세요.

import-watch-folder-to-watch = 감시할 폴더

import-watch-import-existing = 이미 있는 사진 가져오기

import-watch-missing-folder = 먼저 감시할 폴더를 선택하세요

import-watch-title = 폴더 감시

import-watch-start = 감시 시작

import-watching = { $folder } 감시 중

import-watching-without-exports = { $folder } 감시 중, 프로젝트의 내보내기 제외

import-watch-session-ended = 세션이 끝났습니다: 사진 { $count }장 추가됨

import-watch-stopped = 폴더 감시 중지됨: 사진 { $count }장 추가됨

import-watch-internal-error = 폴더 감시 중지됨: 내부 오류 발생

import-watch-new-photos = 새 사진: { $count }장

import-watch-stop = 감시 중지

import-watch-show-new-photos = 새 사진 보기

import-watch-show-new-photos-hint = 라이브러리가 열려 있는 동안 각 새 사진을 크게 표시

import-watch-not-imported = 가져오지 않음 { $count }개

import-watch-retry-hint = 자동으로 다시 시도함

import-watch-unavailable = 감시 폴더를 사용할 수 없음

import-watch-session-count = { $name }: 새 항목 { $count }개

import-watch-folder-count = { $name } 감시 중: 새 항목 { $count }개

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = 모든 세션의 폴더

import-tether-subfolders = { $subfolders ->
    [none] 하위 폴더 없음
    [by-hour] 시간별 하위 폴더
   *[by-shot-number] 100샷마다 하위 폴더
}

import-tether-missing-library = 먼저 libgphoto2를 설치하세요

import-tether-missing-session-name = 먼저 세션 이름을 입력하세요

import-tether-missing-folder = 먼저 사진을 저장할 위치를 선택하세요

import-tether-install-macos = Homebrew로 설치: brew install libgphoto2

import-tether-install-linux = libgphoto2(Fedora) 또는 libgphoto2-6(Debian 및 Ubuntu) 패키지 설치

import-tether-library-missing = 카메라 제어에는 무료 라이브러리 libgphoto2가 필요한데 찾지 못했습니다.

import-tether-error-library-missing = libgphoto2가 설치되어 있지 않습니다: { $technical-details }

import-tether-error-in-use = 다른 프로그램이 카메라를 사용 중입니다. 사진을 표시하는 프로그램을 닫으세요

import-tether-error-disconnected = 카메라 연결이 끊어졌습니다

import-tether-error-busy = 카메라가 사용 중입니다

import-tether-error-not-supported = 카메라가 이 기능을 지원하지 않습니다

import-tether-check-again = 다시 확인

import-tether-watch-works = "폴더 감시…"는 이것 없이도 작동합니다.

import-tether-description = 세션의 사진은 자체 폴더에 저장된 후 가져옵니다.

import-tether-session-label = 세션

import-tether-session-name-hint = 세션 이름

import-tether-save-folder-in = 폴더 저장 위치

import-tether-session-exists = 이 세션은 이미 있으며 이어서 계속됩니다.

import-tether-session-title = 테더링 세션

import-tether-start-session = 세션 시작

import-tether-next-photos-title = 다음 사진

import-tether-next-photos-description = 가져올 때 이 세션의 다음 사진에 적용되는 것.

import-tether-use-for-next = 다음 사진에 사용

import-tether-setting-name = { $kind ->
    [shutter-speed] 셔터 속도
    [aperture] 조리개
    [iso] ISO
    [exposure-compensation] 노출 보정
    [white-balance] 화이트 밸런스
    [focus-mode] 초점 모드
   *[storage] 사진 저장 위치
}

import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] 초점
   *[storage] 저장 위치
}

import-tether-setting-fixed-hint = { $name }, 카메라가 선택함

import-tether-storage-choice = { $storage ->
    [internal-ram] 이 컴퓨터만
   *[memory-card] 메모리 카드에도
}

import-tether-capturing = 촬영 중…

import-tether-capture = 촬영

import-tether-take-photo = 사진 촬영

import-tether-firmware = 펌웨어 { $version }

import-tether-firmware-unknown = 펌웨어 정보 없음

import-tether-live-view = 라이브 뷰

import-tether-connecting = 연결 중…

import-tether-disconnect = 연결 해제

import-tether-session-ellipsis = 테더링 세션…

import-tether-button-hint = USB로 연결된 카메라를 제어하고 사진을 즉시 가져옵니다

import-tether-session-started = "{ $name }" 시작됨

import-tether-camera-lost = { $model }: { $technical-details }

import-tether-saving = 마지막 사진 저장 중…

import-tether-connect-hint = USB 케이블로 카메라를 연결하고 켜세요.

import-tether-connect-camera = { $model } 연결

import-tether-next-photos-hint = 다음 사진에 적용할 편집 내용 및 키워드를 선택하세요

import-tether-next-photos-ellipsis = 다음 사진…

import-tether-end-session = 세션 종료

import-tether-live-view-of = { $model } 라이브 뷰

import-tether-close-live-view = 라이브 뷰 닫기

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = 비슷한 사진 스택으로 묶기

import-stacks-toggle-hint = 비슷해 보이는 새 사진을 하나로 표시합니다. 결정하지 않는 한 모두 가져옵니다

import-groups-decided = 그룹 { $groups }개, 결정됨 { $decided }개

import-groups-review = 그룹 검토…

import-groups-review-hint = 비슷한 새 사진을 나란히 비교하고 가져올 사진을 선택하세요

# Short labels on a small photo.
import-stack-identical = 동일한 파일

import-stack-burst = 연사 · { $seconds }초

import-stack-same-time = 같은 시간

import-stack-similar = 비슷함

# The same for the title of an open stack.
import-stack-title-identical = 동일한 파일 { $count }개

import-stack-title-burst = 연사 · { $seconds }초에 사진 { $count }장

import-stack-title-same-time = 같은 시간의 비슷한 사진 { $count }장

import-stack-title-similar = 비슷한 사진 { $count }장

# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }

import-stack-library = 라이브러리에 비슷함 { $count }개

import-stack-open-hint = 클릭하여 모두 표시

import-stack-close-hint = 클릭하여 다시 숨기기

import-stack-compare = 비교…

import-stack-compare-hint = 이 사진을 나란히 비교 (스페이스 바)

import-stack-keep-all = 모두 유지

import-stack-keep-all-hint = 동일한 파일을 포함하여 모두 가져오고 다시 함께 찾지 않음

import-stack-collapse = 접기

import-stack-collapse-hint = 다시 하나의 스택으로 표시 (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = 지금까지 최선

import-group-number = 그룹 { $number } / { $total }

import-group-counts = 유지 { $kept } · 건너뜀 { $skipped } · 미결정 { $undecided }

import-group-previous-hint = 이전 그룹 (위쪽 화살표 키)

import-group-next-hint = 다음 그룹 (아래쪽 화살표 키)

import-group-skip = 건너뛰기

import-group-skip-text = 오른쪽 사진을 가져오지 않음

import-group-skip-hint = 파일은 원래 위치에 유지됩니다

import-group-keep = 유지

import-group-keep-text = 둘 다 가져오고 다시 함께 찾지 않음

import-group-keep-hint = 결정하지 않은 사진도 가져오지만 라이브러리에서 다시 찾습니다

import-group-better = 더 나음

import-group-better-text = 나머지를 오른쪽 사진과 비교

import-group-better-hint = 지금까지 최선 사진이 됩니다. 이전 사진은 나중에 결정합니다

import-group-undecided = 미결정

import-group-skip-rest = 나머지 건너뛰기

import-group-skip-rest-hint = 이 그룹의 최선 사진과 유지한 사진만 가져옵니다

import-group-keep-rest = 나머지 유지

import-group-keep-rest-hint = 결정하지 않은 이 그룹의 모든 사진을 유지합니다

import-group-undo = 실행 취소

import-group-undo-hint = 마지막 결정 취소 (Ctrl+Z, Mac에서는 Cmd+Z)

# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })

# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · 더 선명함

import-sharpest-hint = 이 그룹의 다른 사진보다 확실히 더 선명합니다. 선명한 배경도 계산되므로 얼굴을 직접 확인하세요

import-group-identical-hint = 더 유지하지 않는 한 이 파일 중 하나만 가져옵니다

import-groups-all-decided = 모든 그룹에 대해 결정했습니다

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = 룩
develop-tab-light = 라이트
develop-tab-color = 색상
develop-tab-detail = 디테일
develop-tab-mask = 마스크
develop-tab-lens = 렌즈
develop-tab-crop = 자르기
develop-tab-history = 기록
develop-tab-looks-help = 카메라 프로필, 룩 및 프리셋
develop-tab-light-help = 노출, 대비 및 커브
develop-tab-color-help = 화이트 밸런스, 채도, 흑백, 개별 색상 및 색상 그레이딩
develop-tab-detail-help = 선명하게, 노이즈 제거, 부드러운 피부, 비네트 및 그레인
develop-tab-mask-help = 선택한 레이어의 불투명도, 블렌드 모드 및 영역
develop-tab-lens-help = 왜곡, 색수차 및 어두운 모서리 보정
develop-tab-crop-help = 사진 자르기, 수평 맞추기, 원근 보정, 회전 또는 뒤집기
develop-tab-history-photo-help = 스냅샷, 편집 단계 및 사진 정보

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = 정보
develop-info-file = 파일
develop-info-format = 형식
develop-info-size = 크기
develop-info-cropped = 잘린 크기
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = 흰색보다 최대 { $stops }스톱 밝은 하이라이트
develop-info-taken = 촬영
develop-info-camera = 카메라
develop-info-lens = 렌즈
develop-info-focal-length = 초점 거리
develop-info-aperture = 조리개
develop-info-iso = ISO
develop-info-shutter = 셔터
develop-info-location = 위치
develop-info-focus-area = 초점 영역
develop-info-focus-distance = 촬영 거리

# Develop history panel chrome.
develop-history-snapshot-name-hint = 스냅샷 이름
develop-history-new-snapshot = 새 스냅샷
develop-history-rename-snapshot = 스냅샷 이름 바꾸기
develop-history-snapshots-section = 스냅샷
develop-history-steps-section = 단계

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = 편집되지 않음
develop-history-first-edits = 첫 편집
develop-history-back = 이전 단계로 돌아감
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = 변경 { $count }개
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = 카메라 프로필
develop-history-part-ai-noise-removal = AI 노이즈 제거
develop-history-part-repair = 복원
develop-history-part-lens-correction = 렌즈 보정
develop-history-part-crop = 자르기
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] 노이즈 제거
    [skin] 피부
    [white-balance] 화이트 밸런스
    [light] 라이트
    [curves] 커브
    [mixer] 색상 믹서
    [black-white] 흑백
    [color] 색상
    [grading] 색상 그레이딩
    [sharpening] 선명하게
    [vignette] 비네트
   *[grain] 그레인
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] 노출
    [brightness] 밝기
    [contrast] 대비
    [highlights] 하이라이트
    [shadows] 그림자
    [whites] 밝은색
   *[blacks] 어두운색
}
# { $name } is the raw look name.
develop-history-part-look = 룩 "{ $name }"
develop-history-part-no-look = 룩 없음
# { $name } is the raw layer name.
develop-history-part-layer-added-one = "{ $name }" 추가
develop-history-part-layer-added-count = 레이어 { $count }개 추가
develop-history-part-layer-removed-one = "{ $name }" 삭제
develop-history-part-layer-removed-count = 레이어 { $count }개 삭제
develop-history-part-layers-changed = 레이어
develop-history-part-layer-one = 레이어 "{ $name }"
develop-history-part-layer-order = 레이어 순서

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = 레이어
develop-variant-original = 원본
develop-variant-copy = 사본 { $number }
develop-variant-new-copy = 새 가상 사본
develop-variant-new-copy-hint = 같은 사진을 다른 방식으로 편집합니다. 파일은 복사되지 않습니다
develop-status-variant-created = 가상 사본 { $number }을(를) 만들었습니다
develop-error-variant-create = 가상 사본을 만들지 못했습니다: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] 표시됨: 원본
   *[copy] 표시됨: 사본 { $number }
}
develop-error-variant-open = 사본을 열지 못했습니다: { $technical-details }
develop-background-title = 배경
develop-background-hint = 사진 전체를 변경합니다. 일부를 변경하려면 레이어를 추가하세요.
develop-dust-repair-count = 복원 { $count }개
develop-error-preview-update = 미리 보기를 업데이트하지 못했습니다: { $technical-details }
develop-error-preview-before-update = 편집 전 미리 보기를 업데이트하지 못했습니다: { $technical-details }
develop-error-mask-edit = 마스크를 편집하지 못했습니다: { $technical-details }
develop-status-no-mixer-color = 변경할 색상이 없습니다. 덜 회색인 부분을 클릭하세요
develop-error-mixer-color-pick = 믹서 색상을 선택하지 못했습니다: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] 색상 믹서에서 빨강을 선택했습니다
    [orange] 색상 믹서에서 주황을 선택했습니다
    [yellow] 색상 믹서에서 노랑을 선택했습니다
    [green] 색상 믹서에서 초록을 선택했습니다
    [aqua] 색상 믹서에서 아쿠아를 선택했습니다
    [blue] 색상 믹서에서 파랑을 선택했습니다
    [purple] 색상 믹서에서 보라를 선택했습니다
   *[magenta] 색상 믹서에서 자홍을 선택했습니다
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = 이 사진은 편집한 곳에서 다르게 보입니다. 이 컴퓨터에 없음: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = 회색 선택
develop-wb-pick-gray-hint = 사진에서 회색이어야 할 부분을 클릭하세요
develop-wb-kelvin = 켈빈
develop-wb-presets = 프리셋:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] 주광
    [cloudy] 흐림
    [shade] 그늘
    [tungsten] 텅스텐
    [fluorescent] 형광등
    [flash] 플래시
   *[other] { $name }
}
develop-wb-temperature = 색온도
develop-wb-tint = 색조
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] 빨강
    [green] 초록
   *[blue] 파랑
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = 점 제거
develop-curve-remove-point-hint = 커브를 클릭하여 점을 추가하거나 선택하세요
develop-mixer-not-used-bw = 흑백에서 사용 안 함
develop-sharpening-amount = 양
develop-sharpening-radius = 반경
develop-sharpening-threshold = 임계값
develop-sharpening-hint = 반경: 세부 정보의 크기입니다. 임계값: 노이즈와 매끄러운 영역을 제외합니다.
develop-noise-luminance = 휘도
develop-noise-keep-detail = 세부 정보 유지
develop-noise-color = 색상
develop-skin-smoothness = 부드러움
develop-skin-even-color = 고른 색상
develop-skin-keep-pores = 모공 유지
develop-skin-size = 크기
develop-skin-hint = 피부를 선택하는 레이어용입니다. 고른 색상: 붉은 영역을 약하게 합니다. 크기: 사진에서 가장 큰 불균일의 크기로, 여드름 너비 정도입니다.
develop-vignette-amount = 양
develop-vignette-midpoint = 중간점
develop-vignette-roundness = 둥글기
develop-vignette-feather = 페더
develop-vignette-hint = 중간점: 중심에서 거리입니다. 둥글기: 왼쪽은 직사각형, 오른쪽은 원입니다. 페더: 가장자리의 부드러움입니다.
develop-grain-amount = 양
develop-grain-size = 크기
develop-grain-roughness = 거칠기
develop-grain-hint = 100%로 확대하여 확인하세요. 작은 사진에서는 덜 보입니다.
develop-color-vibrance = 생동감
develop-color-saturation = 채도
develop-slider-reset-hint = 두 번 클릭하여 초기화

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] 빨강
    [orange] 주황
    [yellow] 노랑
    [green] 초록
    [aqua] 아쿠아
    [blue] 파랑
    [purple] 보라
   *[magenta] 자홍
}
develop-pick-from-photo = 사진에서 선택
develop-mixer-pick-hint = 사진에서 색상을 클릭하여 여기서 선택하세요
develop-mixer-hue = 색상
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = 왼쪽: { $before ->
    [red] 빨강
    [orange] 주황
    [yellow] 노랑
    [green] 초록
    [aqua] 아쿠아
    [blue] 파랑
    [purple] 보라
   *[magenta] 자홍
} 추가. 오른쪽: { $after ->
    [red] 빨강
    [orange] 주황
    [yellow] 노랑
    [green] 초록
    [aqua] 아쿠아
    [blue] 파랑
    [purple] 보라
   *[magenta] 자홍
} 추가.
develop-mixer-saturation = 채도
develop-mixer-luminance = 휘도
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] 그림자
    [midtones] 중간톤
   *[highlights] 하이라이트
}
develop-grading-wheel-hint = 휠 안에서 드래그하여 색상을 추가하세요. 두 번 클릭하면 제거됩니다
develop-grading-hue = 색상
develop-grading-saturation = 채도
develop-grading-luminance = 휘도
develop-grading-blending = 블렌딩
develop-grading-balance = 밸런스
develop-grading-hint = 블렌딩: 톤이 겹치는 정도입니다. 밸런스: 왼쪽은 더 많은 톤을 그림자로, 오른쪽은 하이라이트로 계산합니다.
develop-bw-remove-color = 색상 제거
develop-bw-remove-color-hint = 색상 그레이딩은 여전히 작동합니다(예: 세피아)
develop-bw-filter = 필터
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] 없음
    [yellow] 노랑
    [orange] 주황
    [red] 빨강
    [green] 초록
    [blue] 파랑
   *[other] { $name }
}
develop-bw-filter-custom = 사용자 정의
develop-bw-filter-hint = 렌즈 앞의 컬러 필터와 같습니다

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = 사진에서 색상을 클릭하여 범위를 그곳으로 이동하세요
develop-hue-wheel-hint = 범위를 드래그하여 다른 색상으로 이동하고, 양쪽을 드래그하여 넓히며, 곡선을 드래그하여 채도를 선택하세요.{ "\u000A" }회색은 가운데에 있습니다. 바깥쪽을 클릭하여 범위를 그곳으로 이동하세요
develop-hue-hue = 색상
develop-hue-width = 너비
develop-hue-least-saturated = 최소 채도
develop-hue-most-saturated = 최대 채도
develop-hue-smoothness = 부드러움

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = 화이트 밸런스를 선택하지 못했습니다: { $technical-details }
develop-status-grey-too-dark = 너무 어두워 거기서 색을 볼 수 없습니다. 더 밝은 회색을 클릭하세요
develop-status-grey-too-bright = 거기가 너무 밝아 색이 손실되었습니다. 더 어두운 회색을 클릭하세요
develop-status-grey-out-of-range = 이 색은 회색이 되기에는 너무 강합니다. 화이트 밸런스가 한계에 도달했습니다
develop-status-grey-set = 화이트 밸런스가 설정되었습니다
develop-grey-hint-too-dark = 너무 어두움
develop-grey-hint-too-bright = 너무 밝음
develop-grey-hint-gray = 이미 회색
develop-grey-hint-colorful = 색이 너무 강함
develop-grey-hint-click = 클릭하여 회색으로 만들기

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = 클릭하여 색상과 밝기 전환
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = 클릭하여 색상과 밝기 전환{ "\u000A" }밝은 선의 오른쪽: 흰색보다 밝은 하이라이트, 최대 { $stops }스톱
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] 그림자
   *[highlights] 하이라이트
} { $percent }
develop-histogram-clipping-shadows-hint = 그림자: 하나 이상의 색상 채널에서 세부 정보가 손실된 사진 부분
develop-histogram-clipping-highlights-hint = 하이라이트: 하나 이상의 색상 채널에서 세부 정보가 손실된 사진 부분
develop-histogram-clipping-highlights-hdr-hint = 하이라이트: 이 화면이 표시할 수 있는 것보다 밝은 사진 부분

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI 노이즈 제거
develop-denoise-toggle-hint = 빛이 적은 곳에서 촬영한 사진용입니다. 이 컴퓨터의 신경망이 노이즈를 제거하고 세부 정보를 유지합니다. 사진은 어디에도 전송되지 않습니다
develop-denoise-amount = 양
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = 노이즈 제거 중… { $percent }%

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = 밝게 하기 및 어둡게 하기
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] 밝게 하기
   *[burn] 어둡게 하기
}
develop-dodge-burn-dodge-hint = 사진의 일부를 밝게 합니다
develop-dodge-burn-burn-hint = 사진의 일부를 어둡게 합니다
develop-dodge-burn-change-label = 변경
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] 모든 톤
    [shadows] 그림자
    [midtones] 중간톤
   *[highlights] 하이라이트
}
develop-dodge-burn-tones-hint = 편집하지 않은 사진의 밝기에 따라 반응하는 부분
develop-dodge-burn-hint = 같은 부분을 다시 칠하면 강해집니다. Alt를 누르면 일부 제거됩니다.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = 색상 차트로 새 프로필…
develop-chart-new-profile-hint = Calibrite ColorChecker Passport Photo 2 같은 24개 패치 색상 차트의 사진으로 카메라용 프로필을 만듭니다
develop-chart-not-found = 색상 차트를 찾지 못했습니다. 모서리를 패치에 맞추세요
develop-chart-title = 색상 차트의 프로필
develop-chart-searching = 차트 찾는 중…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = 이 사진의 평균 색상 차이: 프로필 없이 { $before }, 프로필 사용 시 { $after }
develop-chart-difference-hint = 화이트 밸런스를 보정한 24개 패치에서 측정합니다(CIEDE2000). 약 1은 거의 보이지 않습니다
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ 카메라의 화이트 밸런스가 이 빛에 맞지 않습니다. 카메라에서 설정하고 사진을 다시 촬영하면 차이가 { $best }일 수 있습니다
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ 차트가 이 위치에 없습니다. 모서리를 24개 색상 패치의 모서리에 맞추세요
    [too-bright] ⚠ 흰색 패치가 너무 밝아 측정할 수 없습니다. 노출을 낮춰 촬영하세요
    [too-dark] ⚠ 차트가 너무 어둡습니다. 노출을 높여 촬영하세요
    [unusable] ⚠ 이 색상에 맞는 프로필이 없습니다. 반사 없이 고른 빛에서 촬영하세요
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = 모서리를 24개 색상 패치의 모서리에 맞추세요
develop-chart-name = 이름
develop-chart-set-wb = 화이트 밸런스 설정
develop-chart-set-wb-hint = 이 사진에서 회색 패치를 회색으로 만듭니다
develop-chart-set-exposure = 노출 설정
develop-chart-set-exposure-hint = 회색 패치가 반사하는 빛을 부여합니다. 중간 회색은 18%입니다
develop-chart-make-profile = 프로필 만들기
develop-chart-find-again = 다시 찾기
# { $name } is the raw made-profile name.
develop-chart-profile-made = 프로필 "{ $name }"을(를) 만들었습니다. 이 빛에서 촬영한 다른 사진에 복사할 수 있습니다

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
    [standard] 표준
    [neutral] 중립
    [flat] 플랫
    [linear] 리니어
    [embedded] 사진에서 가져옴
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] 카메라에 맞는 색상과 대비입니다
    [neutral] 대비가 낮고 어두운 영역과 밝은 영역의 세부 정보가 더 많습니다
    [flat] 대비가 거의 없어 직접 편집을 시작하기 좋습니다
    [linear] 측정된 그대로의 빛으로 어둡게 보입니다
    [embedded] 카메라 또는 다른 응용 프로그램이 저장한 프로필입니다
   *[file] 가져온 프로필입니다
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera }용으로 가져온 프로필입니다
   *[any] 모든 카메라용으로 가져온 프로필입니다
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = 편집 내용 복사
develop-copy-edits-hint = 이 사진의 조정, 룩 및 카메라 프로필을 복사합니다. 레이어, 자르기, 렌즈 보정 및 복원은 포함하지 않습니다
develop-paste-edits = 편집 내용 붙여넣기
develop-paste-edits-hint = 복사한 조정을 이 사진에 사용합니다
develop-paste-edits-disabled-hint = 먼저 다른 사진의 편집 내용을 복사하세요
develop-paste-edits-hint-selection = 복사한 편집 내용을 선택한 모든 사진에 사용합니다
develop-paste-edits-disabled-hint-selection = 먼저 사진의 편집 내용을 복사하세요
develop-use-preset-menu = 프리셋 사용
develop-reset-edits = 편집 내용 초기화…
develop-camera-profile-menu = 카메라 프로필
develop-camera-profile-disabled-hint = RAW 사진만 카메라 프로필을 가집니다
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = 설정 { $count }개를 복사했습니다
develop-status-nothing-to-copy = 이 사진에는 복사할 조정이 없습니다
develop-error-copy-edits = 조정을 복사하지 못했습니다: { $technical-details }
develop-status-nothing-to-paste = 붙여넣을 것이 없습니다. 먼저 사진의 편집 내용을 복사하세요
develop-error-change-edits = 편집 내용을 변경하지 못했습니다: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = 사진 { $count }장의 카메라 프로필 확인 중…
develop-error-check-profile = 카메라 프로필을 확인하지 못했습니다: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = 사진 { $changed }장에 설정 { $settings }개를 붙여넣었습니다{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $unfit }장은(는) 카메라 프로필을 사용할 수 없습니다
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $failed }장에서 실패했습니다
}
develop-status-profile-used = 사진 { $changed }장에 카메라 프로필 "{ $name }"을(를) 사용했습니다{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $unfit }장은(는) 카메라 프로필을 사용할 수 없습니다
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $failed }장에서 실패했습니다
}
develop-status-preset-used = 사진 { $changed }장에 "{ $name }"을(를) 사용했습니다{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $unfit }장은(는) 카메라 프로필을 사용할 수 없습니다
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $failed }장에서 실패했습니다
}
develop-status-reset = 사진 { $changed }장을 초기화했습니다{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $unfit }장은(는) 카메라 프로필을 사용할 수 없습니다
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $failed }장에서 실패했습니다
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] 변경된 것이 없습니다. 사진이 이미 그렇게 보입니다
   *[nonzero] 변경된 것이 없습니다. 사진 { $unfit }장은(는) 카메라 프로필을 사용할 수 없습니다
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $failed }장에서 실패했습니다
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = 사진 { $count }장의 편집 내용을 초기화할까요?
develop-reset-text = 조정, 레이어, 자르기 및 복원이 제거됩니다. 현상에서 각 사진의 기록은 이전 편집 내용을 유지합니다.
develop-reset-accept = 편집 내용 초기화

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = 프리셋
develop-save-as-preset = 프리셋으로 저장…
develop-save-as-preset-hint = 조정과 룩을 다른 사진용으로 저장합니다
develop-save-as-preset-disabled-hint = 이 사진에는 저장할 조정이 없습니다
develop-rename-or-delete = 이름 바꾸기 또는 삭제…
develop-no-presets = 저장된 프리셋이 없습니다
develop-save-preset-title = 프리셋으로 저장
develop-preset-name-hint = 이름
develop-preset-replace-warning = 같은 이름의 프리셋을 바꿉니다
develop-action-save = 저장
develop-action-replace = 바꾸기
develop-action-rename = 이름 바꾸기
develop-action-delete = 삭제
develop-action-close = 닫기
develop-action-import = 가져오기…
develop-action-export = 내보내기…
develop-action-export-all = 모두 내보내기…
# { $name } is the raw preset name.
develop-status-preset-saved = 프리셋 "{ $name }"을(를) 저장했습니다
# { $name } is the raw new preset name.
develop-status-preset-renamed = 프리셋 이름을 "{ $name }"(으)로 변경했습니다
develop-status-preset-name-taken = 이 이름의 프리셋이 이미 있습니다
develop-error-preset-rename = 프리셋 이름을 바꾸지 못했습니다: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = 프리셋 "{ $name }"을(를) 삭제했습니다
develop-error-import-presets-save = 가져오기 프리셋을 저장하지 못했습니다: { $technical-details }
develop-error-presets-save = 프리셋을 저장하지 못했습니다: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = 설정 { $count }개

# The shared manage list of preset_dialog.rs.
develop-manage-empty = 저장된 것이 없습니다
develop-rename-disabled-hint = 아직 사용되지 않은 이름을 입력하세요

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = 레이어 템플릿 추가
develop-templates-menu = 템플릿
develop-templates-menu-hint = 여러 사진에서 같은 레이어 사용
develop-no-templates = 아직 템플릿이 없습니다
develop-save-as-template = 템플릿으로 저장…
develop-save-as-template-hint = 레이어를 마스크와 함께 저장하여 다른 사진에서 사용
develop-save-as-template-disabled-hint = 이 사진에는 레이어가 없습니다
develop-manage-templates = 템플릿 관리…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = 레이어 { $count }개 추가
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = 레이어 { $count }개
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] 이 마스크는 다른 사진을 위해 그려졌습니다. 맞는지 확인하세요
    [found-subject] 이 사진에서 다시 검색되었습니다. 올바른 영역인지 확인하세요
   *[missing-subject] 이 사진에서 적합한 것을 찾지 못했으므로 레이어가 숨겨져 있습니다. 영역을 선택한 다음 레이어를 표시하세요
}.{ "\u000A" }이 표시를 제거하려면 클릭하세요.
develop-layer-templates-title = 레이어 템플릿
# { $name } is the raw template name.
develop-status-template-saved = 템플릿 "{ $name }"을(를) 저장했습니다
# { $name } is the raw new template name.
develop-status-template-renamed = 템플릿 이름을 "{ $name }"(으)로 변경했습니다
# { $name } is the raw deleted template name.
develop-status-template-deleted = 템플릿 "{ $name }"을(를) 삭제했습니다
develop-status-no-layers-to-save = 저장할 레이어가 없습니다
develop-error-template-save = 템플릿을 저장하지 못했습니다: { $technical-details }
develop-error-templates-save = 템플릿을 저장하지 못했습니다: { $technical-details }
develop-error-templates-import = 레이어 템플릿을 가져오지 못했습니다: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $path }에서 템플릿 { $count }개 가져옴{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }충돌 항목 이름 변경됨; 최종 이름: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }적용 후 ⚠로 표시된 마스크 확인
}
develop-status-template-gone = 템플릿이 더 이상 저장되어 있지 않습니다
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $path }(으)로 템플릿 { $count }개 내보냄
develop-error-templates-export = 레이어 템플릿을 내보내지 못했습니다: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = "{ $name }" 추가 중…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = 사진 { $count }장에 "{ $name }" 추가 중…
develop-error-add-layers = 레이어를 추가하지 못했습니다: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = 사진 { $changed }장에 레이어 추가됨{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }현상에서 ⚠로 표시된 사진 { $check }장의 마스크 확인
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }사진 { $failed }장 실패
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = 레이어 템플릿
develop-save-template-title = 레이어를 템플릿으로 저장
develop-template-name-hint = 이름, 예: 인물
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = 선택한 것만 ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = 전체 스택 ({ $count })
develop-template-masks-note = 마스크도 저장됩니다. 피사체, 사람 및 하늘은 모든 사진에서 다시 검색됩니다.
develop-template-replace-warning = 같은 이름의 템플릿을 바꿉니다

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = 렌즈 보정
develop-lens-correct-hint = 꺼서 비교하세요. 설정은 유지됩니다.
develop-lens-profile-title = 프로필
develop-lens-manual-title = 수동
develop-lens-reset = 초기화
develop-lens-fringes-title = 밝은 가장자리의 프린지
develop-lens-zoom-hint = 100%로 확대하여 확인하세요.
develop-lens-applies-hint = 모든 레이어 전에 전체 사진에 적용됩니다.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = 왜곡
develop-lens-corners = 코너
develop-lens-red-cyan = 빨강 / 청록
develop-lens-blue-yellow = 파랑 / 노랑
develop-lens-purple = 보라
develop-lens-green = 초록
develop-lens-use-profile = 렌즈 프로필 사용
develop-lens-use-profile-hint = Lensfun, 가져온 XML 프로필 또는 사진 자체에서
develop-lens-choose = 렌즈 선택…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML 또는 XML.GZ 렌즈 프로필 가져오기
develop-lens-source-database = 데이터베이스
develop-lens-source-database-hint = Lensfun 또는 가져온 프로필에서
develop-lens-source-embedded = 사진에서
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = 카메라가 사진에 저장함
# { $name } is the raw detected lens name.
develop-lens-found = 찾음: { $name }
develop-lens-photo-contains-profile = 사진에 프로필이 포함되어 있습니다.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] 확실히 찾지 못함: { $lens }
   *[unknown] 사진에 렌즈 이름이 포함되어 있지 않습니다.
}
develop-lens-finished-photo-hint = 많은 카메라가 이미 완성된 사진을 보정합니다. 먼저 직선을 확인하세요.
develop-lens-search-hint = 검색, 예: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name }(가져옴)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] 렌즈를 찾지 못함
    [some] { $count }개 찾음
   *[capped] { $count }개 중 { $shown }개 표시
}
develop-lens-focal-length-hint = 초점 거리
develop-lens-aperture-hint = 조리개. 어두운 코너 보정에 필요함
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] 사진에 이것이 없거나 알려진 형식이 아닙니다
   *[database] 이 렌즈에 대해 측정되지 않음
}
develop-lens-remove-fringes = 색 프린지 제거
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML 프로필

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = 카메라 프로필
develop-look-profile-label-hint = 카메라가 측정한 빛이 색상으로 되는 방식
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ 프로필이 사용되지 않습니다: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera }의 새 사진에 사용
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] 색상
    [film] 필름
    [cinema] 시네마
    [black-white] 흑백
   *[imported] 가져옴
}
develop-look-empty-hint = 색상 테이블(.cube)을 가져와 여기에서 사용하세요.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = 색상 테이블(.cube) 및 카메라 프로필(.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ "{ $name }"이(가) 사용되지 않습니다: { $technical-details }
develop-look-amount = 양
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = 없음
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] 룩
   *[some] 룩: { $name }
}
develop-look-remove-from-list = 목록에서 제거
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = 목록에서 "{ $name }"을(를) 제거합니다. 사용하는 사진은 그대로 유지되며 다시 가져올 수 있습니다
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = 룩 및 카메라 프로필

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
develop-layers-add-menu = + 레이어
develop-layers-add-question = 어떤 영역을 변경할까요?
develop-layers-whole-photo = 전체 사진
develop-layers-add-menu-hint = 전체 사진 또는 일부에 모든 조정이 포함된 레이어 추가
develop-layers-action-group = 그룹
develop-layers-action-duplicate = 복제
develop-layers-action-ungroup = 그룹 해제
develop-layers-save-as-template = 템플릿으로 저장…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = 선택한 레이어 그룹화
develop-layers-duplicate-hint = 선택한 레이어 복제
develop-layers-delete-hint = 선택한 레이어 삭제
develop-layers-select-first-hint = 먼저 레이어를 선택하세요
develop-layers-nodes-toggle = 노드
develop-layers-nodes-toggle-hint = 레이어와 마스크를 연결된 노드로 표시하여 레이어 간에 마스크 이동
# Also the hover text of the background node in the node view.
develop-layers-background-hint = 전체 사진 조정
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = 표시 또는 숨기기
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] 이 그룹의 레이어 표시
   *[expanded] 이 그룹의 레이어 숨기기
}
develop-layers-color-tag-hint = 색상 변경
develop-layers-move-down-hint = 아래로 이동
develop-layers-move-up-hint = 위로 이동
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = 두 번 클릭하여 이름 바꾸기, 마우스 오른쪽 버튼으로 클릭하여 더 보기.{ "\u000A" }{ $modifiers }+클릭 및 Shift+클릭으로 여러 레이어 선택.
develop-layers-opacity = 불투명도
develop-layers-blend-mode = 블렌드 모드
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = 레이어 { $count }개의 그룹
develop-layers-add-for = 레이어 추가 대상

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + 영역
develop-layers-add-area-hint = 이 레이어의 마스크에 영역 추가
develop-layers-show-mask = 마스크 표시
develop-layers-show-mask-hint = 마스크된 영역을 빨간색으로 표시합니다. 변경 사항이 없는 레이어는 항상 표시합니다
develop-layers-whole-photo-mask-note = 레이어가 전체 사진을 변경합니다.
develop-layers-edit-mask-hint = 이 마스크 편집
develop-layers-remove-hint = 제거
develop-layers-feather = 페더
develop-layers-edge-smoothness = 가장자리 부드러움
develop-layers-edge-smoothness-hint = 밝기 및 색상 범위에서 노이즈 및 미세한 질감 무시
develop-layers-density = 밀도
develop-layers-invert = 반전
develop-layers-linear-gradient-note = 사진에서 핸들을 드래그하세요. 전체 효과는 녹색에서 시작됩니다.
develop-layers-radial-gradient-note = 사진에서 핸들을 드래그하세요: 녹색은 이동, 빨간색은 크기 조정, 파란색은 회전.
develop-layers-brush-paint = 그리기
develop-layers-brush-paint-hint = 마스크에 추가
develop-layers-brush-erase = 지우기
develop-layers-brush-erase-hint = 마스크에서 제거 (또는 그리는 동안 Alt 누르기)
develop-layers-brush-clear = 지우기
develop-layers-darkest = 가장 어둡게
develop-layers-brightest = 가장 밝게
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = 부드러움
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = 사진에서 선택
develop-layers-pick-luminance-hint = 사진을 클릭하여 해당 위치의 밝기 선택
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = 색상으로 선택됨. 누락된 것이 있으면 피사체 도구로 다른 상자를 그리거나 브러시로 그리세요.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = 누락되거나 너무 많으면 브러시를 추가하세요.
develop-layers-brush-size = 크기
develop-layers-brush-hardness = 경도
develop-layers-brush-strength = 강도
develop-layers-pen-pressure = 펜 압력
develop-layers-brush-note = 사진에서 드래그하여 그리세요. [ 및 ]로 크기를 변경합니다.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = 클릭하여 제거
develop-areas-pick-color-hint = 사진에서 색상을 클릭하세요. Shift+클릭으로 다른 색상 추가
develop-areas-tolerance = 허용 오차
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] 카메라의 JPEG
    [before] 이전
    [guides] 수직 또는 수평이어야 하는 가장자리를 따라 선 그리기
    [repair] 반점 또는 적목을 클릭하거나 그 위를 그리기
    [brush-dodge] 밝게 하려면 그리기. Alt로 되돌리기
    [brush-burn] 어둡게 하려면 그리기. Alt로 되돌리기
    [brush] 그리기. Alt로 지우기
    [linear] 전체 효과에서 끝나는 위치까지 드래그
    [radial] 중심에서 가장자리까지 드래그
    [luminance] 선택할 밝기를 클릭
    [range-color] 선택할 색상을 클릭. Shift+클릭으로 다른 색상 추가
    [hue] 색상을 클릭하거나 색상 휠에서 선택
    [subject] 전체 피사체 주위로 상자 드래그
    [mixer-color] 변경할 색상을 클릭
    [grey] 회색이어야 하는 것을 클릭
   *[color-chart] 코너를 24개 색상 패치의 코너로 이동
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] 전체 사람
    [head] 머리
    [hair] 머리카락
    [clothes] 옷
    [face-skin] 얼굴 피부
    [body-skin] 몸 피부
    [eyes] 눈
    [irises] 홍채
    [eyebrows] 눈썹
    [lips] 입술
   *[teeth] 치아
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] 옷과 들고 있는 것 포함
    [head] 머리카락, 얼굴, 모자 및 안경, 목 제외
    [hair] 길면 수염도 포함
    [clothes] 입고 있는 모든 것
    [face-skin] 눈, 눈썹 및 입 제외, 예를 들어 부드럽게 하기 위해
    [body-skin] 목, 팔, 손 및 다리
    [eyes] 양쪽 눈의 눈꺼풀 사이 모든 것
    [irises] 동공을 포함한 양쪽 눈의 색깔 부분
    [eyebrows] 양쪽 눈썹
    [lips] 입안 제외
   *[teeth] 벌린 입안
}
# Also the "People" menu button of the layers panel.
develop-people-name = 사람
develop-people-retouch-label = 보정
develop-people-remove-blemishes = 잡티 제거
develop-people-remove-blemishes-hint = 얼굴의 여드름과 작은 반점을 복원합니다. 그런 다음 각 복원을 변경할 수 있습니다
develop-people-remove-red-eyes = 적목 제거
develop-people-remove-red-eyes-hint = 플래시로 빨갛게 된 동공을 어둡게 합니다
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] 피부 부드럽게
    [brighten-eyes] 눈 밝게
   *[whiten-teeth] 치아 하얗게
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] 피부를 더 고르게 하고 모공을 유지하는 레이어 추가. 세부 정보 탭에서 변경
    [brighten-eyes] 모든 눈을 더 밝고 선명하게 하는 레이어 추가
   *[whiten-teeth] 치아를 더 밝고 덜 노랗게 하는 레이어 추가
}
develop-people-choose = 사람 선택…
develop-people-choose-hint = 이 사진에서 사람을 다시 찾아 일부만 선택
develop-people-everyone = 모두
develop-people-everyone-hint = 모든 사람의 이 부분 선택
develop-people-person-hint = 이 사람만 선택. 다른 사람을 클릭하여 추가
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = 사람 { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = 노드
develop-nodes-photo = 사진
develop-nodes-look = 룩
develop-nodes-result = 결과
develop-nodes-mask = 마스크
develop-nodes-drag-layer-hint = 다른 레이어로 드래그하여 순서 변경
develop-nodes-drag-mask-hint = 다른 레이어로 드래그하여 거기에서 사용. 마스크가 있으면 서로 교환됩니다
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = 레이어 { $count }개
develop-nodes-mask-empty = 비어 있음
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] 보통
    [multiply] 곱하기
    [screen] 스크린
    [overlay] 오버레이
    [soft-light] 소프트 라이트
    [hard-light] 하드 라이트
    [color] 색상
    [luminosity] 휘도
    [hue] 색조
    [saturation] 채도
    [difference] 차이
    [lighter-color] 밝은 색
   *[darker-color] 어두운 색
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] 추가
    [subtract] 빼기
   *[intersect] 교차
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] 선형 그라디언트
    [radial-gradient] 방사형 그라디언트
    [brightness-range] 밝기 범위
    [color-range] 색상 범위
    [color-wheel] 색상 휠
    [brush] 브러시
    [subject] 피사체
    [people] { $parts }
    [sky] 하늘
    [ai-subject] AI 피사체
   *[ai-sky] AI 하늘
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = 레이어 { $count }개 삭제됨
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = 레이어 { $count }개 복제됨
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = 레이어 { $count }개 그룹화됨
develop-status-group-dissolved = 그룹 해제됨
# { $name } is the raw name of the added layer.
develop-status-layer-added = 레이어 추가됨: { $name }
develop-status-looking-for-subject = 피사체 찾는 중…
develop-status-subject-selected = 피사체 선택됨. 더 많은 상자나 브러시로 개선하세요
develop-status-looking-for-sky = 하늘 찾는 중…
develop-status-sky-selected = 하늘 선택됨. 브러시로 개선하세요
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = 사람 찾는 중…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] 얼굴을 찾지 못함
    [one] 얼굴 하나를 찾음
   *[many] 얼굴 { $count }개를 찾음
}
develop-status-no-face-found = 얼굴을 찾지 못했습니다. 올바른 것이 선택되었는지 확인하세요
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = 선택됨: { $name }. 오른쪽에서 더 많은 부분 선택
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] 두 레이어의 마스크를 교환했습니다
   *[moved] 마스크를 다른 레이어로 이동했습니다
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = 레이어를 삭제하지 못했습니다: { $technical-details }
develop-error-layers-duplicate = 레이어를 복제하지 못했습니다: { $technical-details }
develop-error-layers-toggle = 레이어를 전환하지 못했습니다: { $technical-details }
develop-error-layers-group = 레이어를 그룹화하지 못했습니다: { $technical-details }
develop-error-layers-ungroup = 그룹을 해제하지 못했습니다: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = 레이어를 전환하지 못했습니다: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = 레이어를 이동하지 못했습니다: { $technical-details }
develop-error-layer-color-tag = 색상 태그를 설정하지 못했습니다: { $technical-details }
develop-error-layer-thumbnail = 레이어 미리보기를 렌더링하지 못했습니다: { $technical-details }
develop-error-layer-rename = 레이어 이름을 바꾸지 못했습니다: { $technical-details }
develop-error-layer-opacity = 불투명도를 설정하지 못했습니다: { $technical-details }
develop-error-layer-blend-mode = 블렌드 모드를 설정하지 못했습니다: { $technical-details }
develop-error-layer-adjustments = 조정을 변경하지 못했습니다: { $technical-details }
develop-error-mask-combine = 결합 모드를 설정하지 못했습니다: { $technical-details }
develop-error-mask-remove = 마스크를 제거하지 못했습니다: { $technical-details }
develop-error-mask-feather = 페더를 설정하지 못했습니다: { $technical-details }
develop-error-mask-edge-smoothness = 가장자리 부드러움을 설정하지 못했습니다: { $technical-details }
develop-error-mask-density = 밀도를 설정하지 못했습니다: { $technical-details }
develop-error-mask-invert = 마스크를 반전하지 못했습니다: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = 마스크를 변경하지 못했습니다: { $technical-details }
develop-error-mask-clear-strokes = 스트로크를 지우지 못했습니다: { $technical-details }
develop-error-mask-add = 마스크를 추가하지 못했습니다: { $technical-details }
develop-error-layer-add = 레이어를 추가하지 못했습니다: { $technical-details }
develop-error-range-color-pick = 범위 색상을 선택하지 못했습니다: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = 선택된 것이 없습니다: { $technical-details }
develop-error-nothing-changed = 변경된 것이 없습니다: { $technical-details }
develop-error-mask-move = 마스크를 이동하지 못했습니다: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = 비율
develop-crop-ratio-free = 자유
develop-crop-ratio-original = 원본
develop-crop-swap = 교환
develop-crop-swap-hint = 너비와 높이 교환
develop-crop-straighten = 수평 맞추기
develop-crop-perspective-vertical = 수직
develop-crop-perspective-horizontal = 수평
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ 왼쪽
develop-crop-turn-left-hint = 90° 반시계 방향 회전
develop-crop-turn-right = ⟳ 오른쪽
develop-crop-turn-right-hint = 90° 시계 방향 회전
develop-crop-flip = 뒤집기
develop-crop-flip-hint = 왼쪽과 오른쪽 교환
develop-crop-reset = 초기화
develop-crop-reset-hint = 촬영된 그대로 전체 사진 표시
# Shared by the crop and the repair tool.
develop-done = 완료
develop-crop-done-hint = 자르기 도구 닫기 (Enter)
develop-crop-straighten-by-lines = 선으로 수평 맞추기
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] 수평
    [vertical] 수직
   *[full] 전체
}
develop-crop-upright-hint = { $upright ->
    [level] 찾은 선에 따라 사진만 회전
    [vertical] 찾은 선에 따라 벽 및 기타 수직선을 평행하게 만들기
   *[full] 찾은 선에 따라 수직 및 수평선을 평행하게 만들기
}
develop-crop-draw-lines = 선 그리기
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = 수직 또는 수평이어야 하는 가장자리를 따라 그리세요. 선 하나는 사진을 회전합니다. 같은 종류 두 개는 원근도 보정합니다
develop-crop-remove-lines = 선 제거
develop-crop-remove-lines-hint = 사진이 그대로 유지됩니다

# The repair tool.
develop-error-repairs-place = 복원을 배치하지 못했습니다: { $technical-details }
develop-error-repair-move = 복원을 이동하지 못했습니다: { $technical-details }
develop-error-repair-source-move = 소스를 이동하지 못했습니다: { $technical-details }
develop-error-nothing-repaired = 복원된 것이 없습니다: { $technical-details }
develop-error-repair-delete = 복원을 삭제하지 못했습니다: { $technical-details }
develop-status-repair-deleted = 복원 삭제됨
develop-error-repair-change = 복원을 변경하지 못했습니다: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = 복원 { $number } / { $count }
develop-repair-new = 새 복원
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] 치유
    [clone] 복제
   *[red-eye] 적목
}
develop-repair-kind-hint = { $kind ->
    [heal] 반점 주변의 색상 및 밝기와 함께 다른 부분의 구조 사용
    [clone] 다른 부분을 그대로 복사
   *[red-eye] 빨간 동공을 어둡게 합니다. 원 안의 다른 모든 것은 유지됩니다
}
develop-repair-size = 크기
develop-repair-softness = 부드러움
develop-repair-other-source = 다른 소스
develop-repair-other-source-hint = 사진의 다른 부분 사용. 흰색 원을 드래그할 수도 있습니다
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = 이 복원 삭제
develop-repair-delete-all = 모두 삭제
develop-error-repairs-delete = 복원을 삭제하지 못했습니다: { $technical-details }
develop-repair-note = 복원은 모든 레이어 및 조정 아래에서 사진을 변경합니다.

# The repair search.
develop-repair-search-dust = 먼지
develop-repair-search-sensitivity = 민감도
develop-repair-search-dust-hint = 부드러운 영역의 작은 어두운 반점 복원, 예: 하늘에서
develop-repair-search-find-dust = 먼지 찾기
develop-repair-search-skin = 피부
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = 얼굴의 여드름과 작은 반점 복원. 어두운 점은 유지됩니다. 원을 클릭하여 복원 변경 또는 삭제
develop-repair-search-find-blemishes = 잡티 찾기
develop-repair-search-eyes = 눈
develop-repair-search-red-eyes-hint = 플래시로 빨갛게 된 동공을 어둡게 합니다. 수동으로 보정하려면 위에서 적목을 선택하고 클릭하세요
develop-repair-search-find-red-eyes = 적목 찾기
develop-repair-search-all = 모든 복원
develop-repair-search-copy = 복사
develop-repair-search-copy-hint = 같은 먼지가 있는 다른 사진용. 여러 사진에 붙여넣으려면 라이브러리에서 선택하고 하나를 마우스 오른쪽 버튼으로 클릭하세요
develop-repair-search-paste = 붙여넣기
develop-repair-search-paste-hint = 이 사진에서 카메라 센서의 같은 위치 복원
develop-status-looking-for-dust = 먼지 찾는 중…
develop-status-looking-for-blemishes = 잡티 찾는 중…
develop-status-looking-for-red-eyes = 적목 찾는 중…
develop-status-pasting-repairs = 복원 붙여넣는 중…
develop-status-no-repairs-to-copy = 복사할 것이 없습니다. 적목은 다른 사진에서 다른 위치에 있습니다
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = 복원 { $count }개 복사됨
develop-error-repairs-find = 복원을 찾지 못했습니다: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = 적목을 찾지 못했습니다
develop-status-no-red-eyes-found-with-outside = 적목을 찾지 못했습니다. { $outside }개가 이 사진에 맞지 않았습니다
develop-status-nothing-new-to-repair = 새로 복원할 것이 없습니다
develop-status-nothing-new-to-repair-with-outside = 새로 복원할 것이 없습니다. { $outside }개가 이 사진에 맞지 않았습니다
develop-status-repairs-added = 복원 { $count }개 추가됨
develop-status-repairs-added-with-outside = 복원 { $count }개 추가됨. { $outside }개가 이 사진에 맞지 않았습니다
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = 사진 { $count }장 복원 중…
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = 복원을 붙여넣지 못했습니다: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = 사진 { $changed }장 복원됨
develop-status-repairs-pasted-with-outside = 사진 { $changed }장 복원됨. 복원 { $outside }개가 맞지 않았습니다
develop-status-repairs-pasted-with-failed = 사진 { $changed }장 복원됨. 사진 { $failed }장 실패
develop-status-repairs-pasted-with-outside-and-failed = 사진 { $changed }장 복원됨. 복원 { $outside }개가 맞지 않았습니다. 사진 { $failed }장 실패

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] 맞춤 { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = 확대 (스크롤 휠)
develop-canvas-fit-hint = 창에 맞춤 (사진 두 번 클릭)
develop-canvas-zoom-out-hint = 축소 (스크롤 휠)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = 라이브러리에서 선택

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  여는 중…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = 이전
develop-focus-before-hint = 편집 없이 사진 표시
develop-focus-compare-hint = 왼쪽 편집 전, 오른쪽 편집 후
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = 패널 다시 표시
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = 종료
develop-focus-exit-hint = { $hint } 또는 Esc

# The focus points.
develop-focus-points-name = 초점 포인트
develop-focus-points-hint = 카메라가 초점을 맞춘 위치 표시
develop-focus-points-unavailable = 카메라가 이 사진에 초점 포인트를 저장하지 않았습니다

# The camera JPEG.
develop-camera-jpeg-name = 카메라 JPEG
develop-camera-jpeg-hint = 편집 없이 카메라가 만든 JPEG 표시
develop-camera-jpeg-opening = JPEG 여는 중…
develop-error-camera-jpeg-cannot-show = JPEG를 표시할 수 없습니다: { $technical-details }
develop-error-camera-jpeg-show = JPEG를 표시하지 못했습니다: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = 드래그하여 다른 부분 보기 또는 사진 클릭
develop-error-loupe-update = 100% 보기를 업데이트하지 못했습니다: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = 라이브러리에 표시할 사진이 없습니다
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } / { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, 사본 { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, 잘림
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] 커서
    [repair] 복원
    [gray] 회색
    [brush] 브러시
    [linear] 선형
    [radial] 방사형
    [brightness] 밝기
    [color] 색상
    [wheel] 휠
    [subject] 피사체
    [dodge] 닷지
    [sky] 하늘
   *[filmstrip] 필름스트립
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = 레이어 선택 및 마스크 핸들 드래그
develop-tool-repair-help = 먼지, 잡티 및 가는 선 제거
develop-tool-grey-help = 중성 회색이어야 하는 것을 클릭하여 화이트 밸런스 설정
develop-tool-dodge-help = 닷지 앤 번: 사진의 부분을 조금씩 밝게 또는 어둡게 그리기
develop-tool-compare-hint = 분할 보기: 왼쪽 편집 전, 오른쪽 편집 후. 구분선 드래그
develop-tool-filmstrip-hint = 아래에 라이브러리 사진 표시
develop-tool-export-hint = 열린 사진을 내보내기 대기열에 추가
develop-tool-export-name = 내보내기
develop-tool-mask-name = 마스크
develop-tool-people-select-label = 선택
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = 레이어가 변경하는 영역 그리기 ({ $shortcut }).
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-brush-help-no-shortcut = 레이어가 변경하는 영역 그리기.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-linear-help = 사진에서 드래그하여 한쪽에서 다른 쪽으로 그라디언트 만들기.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-radial-help = 사진에서 드래그하여 원형 그라디언트 만들기.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-brightness-help = 사진을 클릭하여 해당 밝기의 모든 것 선택.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-color-help = 사진을 클릭하여 해당 색상의 모든 것 선택.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-wheel-help = 색상 휠에서 색상 범위 선택.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-subject-help = 무언가 주위로 상자를 그려 선택.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-sky-help = 반사 없이 하늘 선택.
    선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-people-help = 사람 보정 또는 머리카락, 피부, 눈 또는 다른 부분 선택.
    선택하면 선택한 레이어의 마스크에 추가합니다. 배경이 선택된 경우 레이어를 만듭니다 ({ $command }+Z로 제거).
develop-tool-mask-help = 선택한 레이어의 마스크를 빨간색으로 표시 ({ $shortcut }).
    변경 사항이 없는 레이어는 항상 표시합니다.
develop-tool-mask-help-no-shortcut = 선택한 레이어의 마스크를 빨간색으로 표시.
    변경 사항이 없는 레이어는 항상 표시합니다.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = 라이브러리에서 사진을 선택하거나 현상에서 하나를 열어 인쇄하세요.
print-photos-not-loaded = 선택한 사진을 로드할 수 없습니다.
print-photos-to-print = 인쇄할 사진:
print-photo-number = 사진 { $number }
print-save-as-pdf = PDF로 저장…
print-print = 인쇄
print-presets-title = 프리셋
print-my-presets = 내 프리셋
print-save-as-preset = 프리셋으로 저장…
print-save-as-preset-hint = 현재 설정을 저장하여 다시 사용
status-print-preset-deleted = 인쇄 프리셋 "{ $name }"을(를) 삭제했습니다
error-print-presets-save = 프리셋을 저장하지 못했습니다: { $technical-details }
status-print-preset-saved = 인쇄 프리셋 "{ $name }"을(를) 저장했습니다
print-preset-new-name = "{ $name }"의 새 이름
print-preset-name-label = 프리셋 이름
print-preset-name-taken = 다른 프리셋이 이 이름을 사용 중입니다
status-print-preset-renamed = 인쇄 프리셋 이름을 "{ $name }"(으)로 변경했습니다
print-printer = 프린터
print-no-printers = 프린터를 찾지 못했습니다. 대신 PDF로 저장하세요.
print-choose-printer = 프린터 선택
print-printer-default = { $name }(기본값)
print-copies = 부수:
print-layout = 레이아웃
print-template = 템플릿
print-layout-template = { $template ->
    [single-image] 단일 이미지
    [contact-sheet] 콘택트 시트
   *[picture-package] 픽처 패키지
}
print-rotate-to-fit = 맞추기 위해 회전
print-alignment = 정렬
print-alignment-value = { $alignment ->
   *[center] 가운데
    [top-left] 위쪽 왼쪽
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "행: " }
print-columns-prefix = { "열: " }
print-spacing-prefix = { "간격: " }
print-cells = 셀:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + 셀 추가
print-page = 페이지
print-paper = 용지
print-paper-custom = 사용자 정의
print-orientation = 방향
print-orientation-value = { $orientation ->
   *[portrait] 세로
    [landscape] 가로
}
print-margins = 여백 (mm):
print-margin-side = { $side ->
    [top] { "위 " }
    [right] { "오른쪽 " }
    [bottom] { "아래 " }
   *[left] { "왼쪽 " }
}
print-output = 출력
print-dpi-prefix = { "DPI: " }
print-sharpening = 선명하게 하기
print-sharpening-value = { $preset ->
    [none] 없음
    [print-glossy] 유광 인쇄
    [print-matte] 무광 인쇄
   *[screen] 화면
}
print-sharpening-amount = 양
print-nothing-to-preview = 미리 볼 것이 없습니다.
print-page-of = 페이지 { $current } / { $total }
print-guides = 가이드
print-choose-printer-first = 먼저 프린터를 선택하세요.
print-printer-gone = 프린터가 사라졌습니다. 다른 것을 선택하세요.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = 현재 설정으로 업데이트
print-preset-rename-menu = 이름 바꾸기…
print-preset-changed-hint = 설정이 이후 변경되었습니다. 클릭하여 프리셋을 다시 사용하세요.
print-preset-apply-hint = 클릭하여 이 프리셋 적용

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (원본 복사)
export-format-unknown = 알 수 없음
export-overwrite-policy = { $policy ->
   *[ask] 묻기
    [rename] 이름 바꾸기
    [skip] 건너뛰기
    [overwrite] 덮어쓰기
}
export-status-wait-finished = 현재 내보내기가 끝날 때까지 기다리거나 중지하세요
export-status-dropped = 이전 사진 { $count }장, 파일이 아직 없음: 더 이상 대기열에 없음
export-status-preset-missing = 프로젝트의 내보내기 프리셋 "{ $name }"이(가) 더 이상 없습니다
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , 사본 { $copy }
} 내보내기 대기열에 추가됨: 사진 { $count }장{ $project-kind ->
    [same] { "" }
    [folder] . 첫 번째 사진의 프로젝트가 폴더와 워터마크를 결정합니다
   *[different] . 첫 번째 사진의 프로젝트가 워터마크를 결정합니다
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , 사본 { $copy }
}은(는) 이미 내보내기 대기열에 있습니다
export-status-left-over = 마지막 내보내기에서 사진 { $count }장 남음. 대기열을 비워 다른 사진을 내보내세요
export-queue-header = 사진 { $count }장 대기열에 있음
export-queue-clear = 지우기
export-queue-empty = 대기열에 사진이 없습니다. 현상 또는 라이브러리에서 내보내기를 선택하세요.
export-queue-remove-hint = 대기열에서 제거. 사진은 라이브러리에 유지됩니다
export-queue-photo-label-copy = { $filename }, 사본 { $number }
export-action-publish = 게시…
export-action-export-and-publish = 내보내기 및 게시…
export-action-publish-hint = 먼저 갤러리와 방문자가 할 수 있는 것을 묻습니다
export-action-not-ready-hint = 먼저 사진을 대기열에 추가하고 저장 위치를 선택하세요
export-action-export = 내보내기
export-action-export-hint = 대기열에 있는 사진 내보내기
export-camera-jpeg = RAW+JPEG 쌍의 카메라 JPEG
export-camera-jpeg-publish-hint = 편집 내용 없이 카메라가 만든 JPEG를 게시합니다
export-camera-jpeg-hint = 편집 내용은 없이, 아래의 모든 설정은 포함하여 카메라가 만든 JPEG를 내보냅니다. 다른 사진은 평소처럼 내보내집니다.
export-camera-jpeg-disabled-hint = 원본의 사본은 항상 RAW 파일입니다
export-watermark = 워터마크
export-file = 파일
export-format = 형식
export-quality = 품질
export-lossless = 무손실
export-lossless-hint = 모든 픽셀을 그대로 유지합니다. 파일이 훨씬 커집니다
export-bit-depth = 비트 깊이
export-bit-depth-value = { $depth ->
    [bits-8] 8비트
   *[bits-16] 16비트
}
export-hdr-color-space-hint = 색 공간: Rec. 2020, 10비트
export-hdr-jpeg-hint = 파일에 일반 사진도 포함되어 어디서나 올바르게 보입니다. HDR 앱과 화면은 더 밝은 하이라이트를 표시합니다(Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = 파일에 더 밝은 사진만 포함됩니다(HDR10). HDR이 없는 앱은 너무 어둡거나 밝게 표시할 수 있습니다. JPEG 파일은 어디서나 올바르게 보입니다.
export-hdr = HDR: 흰색보다 밝은 하이라이트
export-hdr-disabled-hint = 먼저 사용자 프로필 대신 색 공간을 선택하세요
export-color-space = 색 공간
export-profile = 프로필…
export-profile-hint = RGB 또는 CMYK용 ICC 파일을 사용하세요. 예: 인쇄소의 프로필.
export-intent = 인텐트
export-intent-hint = 인쇄할 수 없는 색상에 어떻게 할지 정합니다. 지각적은 모든 색상을 압축해 공간을 만들고, 상대 색도계는 그것만 잘라냅니다. 테이블이 없는 프로필은 항상 후자를 합니다.
export-status-cmyk-profile = 이 프로필은 CMYK용입니다. JPEG 및 TIFF 파일에서 작동합니다
error-export-profile = 프로필을 사용할 수 없습니다: { $technical-details }
export-size = 크기
export-resize = 크기 조정
export-enlarge-hint = 선택한 크기보다 작은 사진은 이 컴퓨터의 네트워크에서 최대 너비 4배까지 새 세부 정보를 얻습니다. 그래픽 카드가 있으면 사진당 몇 초, 없으면 몇 분 걸립니다
export-enlarge-no-size = 사진을 확대할 크기를 선택하세요
export-sharpen-for = 선명하게 하기 대상
export-sharpen-preset = { $preset ->
    [off] 끔
    [screen] 화면
    [print-glossy] 유광 인쇄
   *[print-matte] 무광 인쇄
}
export-amount = 양
export-metadata = 메타데이터
export-metadata-copy-hint = 원본 사본은 사용자 정의 필드와 위치를 포함한 모든 메타데이터를 유지합니다. 내보내기 메타데이터 선택은 적용되지 않습니다.
error-export-metadata-fields = 사용자 정의 메타데이터 필드를 나열하지 못했습니다: { $technical-details }
export-metadata-include = 포함
export-metadata-choice = { $choice ->
   *[all] 모두
    [none] 없음
    [custom] 사용자 정의
}
export-metadata-camera = 카메라, 노출 및 날짜
export-metadata-location = 위치 (GPS)
export-metadata-description = 제목 및 캡션
export-metadata-comments = 댓글
export-metadata-copyright = 저작권 및 제작자
export-metadata-keywords = 키워드
export-metadata-rating = 평가 및 색상 레이블
export-metadata-edits = Lumenark 편집 내용
export-metadata-edits-hint = 다른 사람이 사진을 어떻게 편집했는지 볼 수 있습니다
export-metadata-custom-fields = 사용자 정의 메타데이터 필드
export-metadata-no-custom-fields = 아직 사용자 정의 필드가 없습니다. 설정의 메타데이터 페이지에서 추가할 수 있습니다.
export-metadata-select-all = 모두 선택
export-metadata-select-none = 선택 해제
export-watermark-copy-hint = 원본 사본에는 워터마크가 없습니다.
export-watermark-project-hint = 이 사진의 프로젝트에 자체 워터마크가 있어 대신 사용됩니다.
export-save-to = 저장 위치
export-destination = { $destination ->
    [folder] 한 폴더
    [library-folders] 라이브러리와 같은 폴더
   *[originals] 원본 옆
}
export-destination-library-folders-hint = 각 사진은 선택한 폴더 안에 가상 폴더와 같은 폴더로 들어갑니다. 여러 가상 폴더에 있는 사진은 한 번만 내보내집니다.
export-destination-originals-hint = 각 사진은 원본의 폴더로 들어갑니다. 그곳의 파일은 절대 바뀌지 않습니다.
export-if-file-exists = 파일이 있는 경우
export-folder = 폴더
export-choose-folder = 선택…
export-no-folder-chosen = 선택된 폴더 없음
export-only-for-project = 이 사진에만 해당합니다. 프로젝트에 디스크의 자체 폴더가 있기 때문입니다.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] 전체 해상도
    [long-edge] 긴 변 { $pixels } px
    [width] 너비 { $pixels } px
    [height] 높이 { $pixels } px
   *[percent] 크기의 { $percent }%
}
export-own-size-long-edge = 긴 변…
export-own-size-width = 너비…
export-own-size-height = 높이…
export-own-size-percent = 백분율…
export-resize-drag-hint-enlarged = 클릭하여 숫자를 입력하거나 드래그하세요. 작은 사진은 AI로 확대됩니다
export-resize-drag-hint-not-enlarged = 클릭하여 숫자를 입력하거나 드래그하세요. 작은 사진은 확대되지 않습니다

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = 대기 중
export-state-not-exported = 내보내지 않음
export-state-stopped-hint = 내보내기가 중지되었습니다
export-state-exporting = 내보내는 중…
export-state-exported = 내보냄
export-state-skipped-hint = 파일이 있습니다: { $path }
export-state-skipped = 건너뜀
export-state-failed = 실패
export-status-exported-file = 내보냄: { $path }
export-status-skipped-file = 내보내지 않음, 파일이 있음: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] 내보내기 중지됨
   *[finished] 내보내기 완료됨
}: { $written }개 내보냄{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped }개 건너뜀
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed }개 실패
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining }개 내보내지 않음
}
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }, 확대 중 { $percent }%
error-export-failed = 내보내기 실패: { $technical-details }
error-export-folder-missing = 내보내기 실패: 폴더 { $path }을(를) 찾지 못했습니다. 드라이브를 연결하거나 다른 것을 선택하세요
export-status-exporting = 사진 { $count }장 내보내는 중…
export-stopping = 중지 중…
export-stop = 내보내기 중지
export-show = 보기
export-continue = 내보내기 계속
export-continue-hint = 같은 설정과 이름으로 나머지 내보내기
export-left-to-export = 내보낼 사진 { $count }장 남음
error-export-queue-save = 내보내기 대기열을 유지하지 못했습니다: { $technical-details }
export-stopping-after-current = 현재 사진 후 중지 중…
export-cancel-hint = 현재 사진 후 또는 확대하는 동안 중지. 이미 내보낸 파일은 유지됩니다
export-retry-failed = 실패한 { $count }개 다시 시도
export-retry-remaining = 나머지 { $count }개 내보내기
export-retry-hint = 완료된 사진은 제외합니다. 위의 설정을 사용합니다

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG 쌍의 JPEG
export-preset-summary-enlarges = 작은 사진은 AI로 확대됩니다
export-preset-summary-watermark = 워터마크: { $text }
export-preset-summary-destination = { $destination ->
    [folder] 저장 위치: 한 폴더
    [library-folders] 저장 위치: 라이브러리와 같은 폴더
   *[originals] 저장 위치: 원본 옆
}
export-preset-summary-folder = 폴더: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] 원본
    [instagram] Instagram
    [web] 웹
    [web-webp] 웹 (WebP)
    [print] 인쇄
    [print-jpeg] 인쇄 (JPEG)
    [email] 이메일
   *[dng-archive] DNG (보관)
}
export-builtin-preset-description = { $preset ->
    [original] 전체 해상도, 최소 압축
    [instagram] 1080px JPEG, 소셜 미디어에 최적화됨
    [web] 웹 갤러리용 2048px JPEG
    [web-webp] 최신 브라우저용 2048px WebP
    [print] Adobe RGB의 전체 해상도 16비트 TIFF
    [print-jpeg] Adobe RGB의 전체 해상도 JPEG q95
    [email] 공유용 1024px JPEG
   *[dng-archive] 원본 RAW 파일을 DNG로 복사
}
export-presets-title = 프리셋
export-my-presets = 내 프리셋
export-no-presets = 아직 없습니다. 오른쪽에서 설정을 선택하고 저장하세요.
export-save-as-preset = 프리셋으로 저장…
export-save-as-preset-hint = 오른쪽의 설정을 저장하여 다시 사용
status-export-preset-deleted = 내보내기 프리셋 "{ $name }"을(를) 삭제했습니다
error-export-presets-save = 프리셋을 저장하지 못했습니다: { $technical-details }
status-export-preset-saved = 내보내기 프리셋 "{ $name }"을(를) 저장했습니다
export-preset-new-name = "{ $name }"의 새 이름
export-preset-name-label = 프리셋 이름
export-preset-destination-hover = { $destination ->
    [folder] 한 폴더
    [library-folders] 라이브러리와 같은 폴더
   *[originals] 원본 옆
}: { $folder }
export-preset-include-destination = 저장 위치 포함
export-preset-name-taken = 다른 프리셋이 이 이름을 사용 중입니다
status-export-preset-renamed = 내보내기 프리셋 이름을 "{ $name }"(으)로 변경했습니다
error-export-preset-rename = 프리셋 이름을 바꾸지 못했습니다: { $technical-details }
export-preset-update = 현재 설정으로 업데이트
export-preset-rename-menu = 이름 바꾸기…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = 설정이 이후 변경되었습니다. 클릭하여 프리셋을 다시 사용하세요.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7일 후
    [month] 30일 후
    [three-months] 90일 후
    [year] 1년 후
   *[date] 지정 날짜
}
gallery-visitors-may = 방문자 권한
gallery-rights = { $rights ->
   *[view] 보기
    [comment] 댓글
    [comment-and-rate] 댓글 및 평가
}
gallery-rights-view-hint = 사진을 봅니다. 아무도 편집할 수 없습니다.
gallery-rights-comment-hint = 사진을 보고 댓글을 씁니다. 아무도 편집할 수 없습니다.
gallery-rights-comment-and-rate-hint = 사진을 보고, 댓글을 쓰며, 별과 색상 표시를 줍니다. 아무도 편집할 수 없습니다.
gallery-bring-back = Lumenark으로 가져오기
gallery-bring-back-comments = 댓글
gallery-bring-back-comments-disabled = 방문자가 댓글을 쓸 수 없음
gallery-bring-back-ratings = 별 및 색상
gallery-bring-back-ratings-disabled = 방문자가 평가할 수 없음
gallery-link-ends = 링크 종료
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = 2027-01-31 같은 미래 날짜를 입력하세요
gallery-publish-heading = 사진 { $count }장 게시
gallery-watermark-value = "{ $text }"
gallery-watermark-none = 없음. 방문자가 워터마크 없이 사진을 다운로드할 수 있습니다
gallery-publish = 게시
gallery-publish-disabled-hint = 먼저 이름과 링크 종료를 입력하세요
gallery-section = 갤러리
gallery-new-gallery = 새 갤러리
gallery-name = 이름
gallery-name-hint = 방문자가 봅니다
gallery-send-with = 사진과 함께 보내기
gallery-send-with-hint = 나머지는 이 컴퓨터에 유지됩니다. 나중에 변경할 수 없습니다.
gallery-metadata-title = 제목
gallery-metadata-caption = 캡션
gallery-metadata-capture-time = 캡처 시간
gallery-metadata-camera = 카메라 및 노출
gallery-metadata-copyright = 제작자 및 저작권
gallery-metadata-copyright-hint = 사진 내부에 있습니다. 갤러리는 표시하지 않습니다
gallery-metadata-location = 위치
gallery-metadata-location-hint = 방문자가 사진 촬영 위치를 볼 수 있습니다
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = 방문자 권한: { $rights ->
    [view] 보기
    [comment] 댓글
   *[comment-and-rate] 댓글 및 평가
}. 링크는 { $end }에 종료됩니다.
gallery-existing-location-shown = 이 갤러리는 사진의 위치를 표시합니다.
gallery-existing-location-not-shown = 이 갤러리는 사진의 위치를 표시하지 않습니다.
gallery-existing-photos-hint = 이미 이 갤러리에 있는 사진은 새 그림을 받고 댓글을 유지합니다. 제목과 다른 메타데이터는 게시된 대로 유지됩니다.
gallery-estimate-now = 사진이 보내지는 동안 계속 작업할 수 있습니다.
gallery-estimate-minutes = Hub에 일반적인 요청 제한이 있으면 약 { $minutes }분 걸립니다. 계속 작업하고 Lumenark을(를) 닫을 수 있습니다. 다음 시작 시 계속됩니다.
gallery-export-to = 내보내기 대상
gallery-export-to-choice = { $choice ->
   *[files] 파일
    [gallery] 갤러리
    [both] 둘 다
}
gallery-show-galleries = 갤러리 보기
gallery-pictures = 갤러리 사진
gallery-colors-hint = 색상은 sRGB입니다. 원본은 갤러리로 보내지지 않습니다.
gallery-status-watermark-location = 워터마크는 오른쪽의 내보내기 모듈에 있습니다
error-gallery-edits-save = 편집 내용을 저장할 수 없어 사진을 게시하지 못했습니다: { $technical-details }
gallery-status-connect-hub = 먼저 Lumenark Hub에 연결하세요
error-gallery-publish = 사진을 게시하지 못했습니다: { $technical-details }
status-gallery-added = 갤러리 "{ $name }"에 사진 { $count }장 추가됨

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = 게시 중, 사진 { $count }장 남음
gallery-state-not-finished = 완료되지 않음
gallery-state-ended = 링크가 종료됨
gallery-state-link-ended-on = 링크가 { $end }에 종료됨
gallery-state-link-works-until = 링크가 { $end }까지 작동
gallery-row-summary = 사진 { $photos }장 · 방문자 권한: { $rights ->
    [view] 보기
    [comment] 댓글
   *[comment-and-rate] 댓글 및 평가
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }댓글 또는 평가 { $feedback }개
}
gallery-copy-link = 링크 복사
gallery-open = 열기
gallery-stop-publishing = 게시 중지
gallery-continue = 계속
gallery-change-terms = 변경…
gallery-change-terms-hint = 방문자가 할 수 있는 것과 링크 종료 시기
gallery-change-terms-disabled-hint = 링크가 있으면 가능
gallery-end-link = 링크 종료…
gallery-give-up = 포기…
gallery-hide-photos = 사진 숨기기
gallery-photos = 사진
gallery-retry-failed = 실패한 { $count }개 다시 시도
gallery-retry-hint = 현재 편집 내용 사용
gallery-take-out = 빼기…
gallery-take-out-disabled-hint = 먼저 게시를 중지하세요
gallery-status-ended = 갤러리가 종료되었습니다. 방문자가 더 이상 열 수 없습니다
error-gallery-store-change = 갤러리 변경 사항을 저장하지 못했습니다: { $technical-details }
gallery-window-title = 갤러리
gallery-no-galleries = 아직 갤러리가 없습니다.
gallery-no-galleries-hint = 사진을 게시하려면 내보내기 모듈에서 "갤러리"를 선택하세요.
gallery-on-server = { $server }에 있음
gallery-other-computers = 다른 컴퓨터에서
gallery-other-computers-hint = 이름, 링크 및 사진은 거기에서만 알 수 있습니다.
gallery-share-dates = { $created }에 만듦, { $ends }에 종료
gallery-question-end-title = "{ $name }"을(를) 종료할까요?
gallery-question-end-body = 방문자가 더 이상 갤러리를 열 수 없습니다. 실행 취소할 수 없지만 새 링크로 사진을 다시 게시할 수 있습니다.
gallery-question-end-accept = 종료
gallery-question-end-share-title = 이 링크를 종료할까요?
gallery-question-end-share-body = 방문자가 더 이상 갤러리를 열 수 없습니다. 실행 취소할 수 없습니다.
gallery-question-end-share-accept = 링크 종료
gallery-question-take-out-title = 이 사진을 갤러리에서 뺄까요?
gallery-question-take-out-body = 방문자가 더 이상 볼 수 없습니다. 사진은 라이브러리에 유지됩니다.
gallery-question-take-out-accept = 빼기
gallery-change-title = 갤러리 변경

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = "{ $name }"이(가) 게시됨
publishing-notice-not-finished = "{ $name }"이(가) 완료되지 않음
error-galleries-read = 갤러리를 읽지 못했습니다: { $technical-details }
error-gallery-read = 갤러리를 읽지 못했습니다: { $technical-details }
error-publishing-failed = 게시 실패: { $technical-details }
error-publishing-stop = 게시를 중지하지 못했습니다: { $technical-details }
error-publishing-pause-backup = 백업의 갤러리를 일시 중지하지 못했습니다: { $technical-details }
publishing-stop-hint = 나중에 메뉴의 "갤러리"에서 계속할 수 있습니다
publishing-progress = { $done } / { $total }
publishing-continues-in = { $seconds }초 후 계속
publishing-publishing = 게시 중
publishing-hide-message = 이 메시지 숨기기

# Shared shell controls and Settings child pages in this increment.
action-reset = 초기화
action-export = 내보내기…
action-import = 가져오기…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name }의 변경 사항 실행 취소
settings-name-label = 이름

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = 테마
theme-save-as = 다른 이름으로 저장…
theme-save-as-hint = 현재 모양을 이름으로 저장
# { $name } is the raw built-in or user theme name.
theme-reset-hint = "{ $name }"(으)로 돌아가기
theme-update = 업데이트
# { $name } is the raw built-in or user theme name.
theme-update-hint = 현재 모양을 "{ $name }"에 저장
theme-rename = 이름 바꾸기…
theme-delete-hint = 현재 모양은 유지됩니다
theme-export-hint = 현재 모양을 다른 컴퓨터용 파일로 저장
theme-import-hint = 파일에서 테마를 추가하고 사용
theme-name-hint = 이름
theme-save-anyway = 그래도 저장
theme-name-disabled-hint = 다른 테마가 사용하지 않는 이름을 선택하세요
theme-faint-warning = ⚠ 일부 텍스트가 너무 흐려 읽기 어렵습니다. 아래 목록을 보세요.
# { $name } is the raw built-in or user theme name.
status-theme-saved = 테마 "{ $name }"을(를) 저장했습니다
# { $name } is the raw new theme name.
status-theme-renamed = 테마 이름을 "{ $name }"(으)로 변경했습니다
# { $name } is the raw deleted theme name.
status-theme-deleted = 테마 "{ $name }"을(를) 삭제했습니다
error-themes-save = 테마를 저장하지 못했습니다: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path }(으)로 내보냈습니다
error-theme-export = 테마를 내보내지 못했습니다: { $technical-details }
error-theme-import = 테마를 가져오지 못했습니다: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = 테마 "{ $name }"을(를) 가져왔습니다
theme-file-filter = 테마
theme-accent-color = 강조 색상
theme-choose-color-hint = 아무 색상이나 선택
theme-other-color = 기타
theme-around-photo = 사진 주변
theme-around-photo-hint = 회색만 가능합니다. 색조가 있으면 색상을 보는 방식이 바뀌기 때문입니다
theme-spacing = 간격
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] 편안하게
   *[compact] 컴팩트
}
theme-text-size = 텍스트 크기
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = 또는 { $key } + +, −, 또는 0 누르기
theme-legibility = 가독성
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } 대 1
theme-contrast-good = 좋음
theme-contrast-too-faint = ⚠ 너무 흐림
theme-contrast-minimum = 대비는 최소 4.5 대 1이어야 합니다.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] 주황
    [yellow] 노랑
    [green] 초록
    [teal] 청록
    [blue] 파랑
    [violet] 보라
   *[pink] 분홍
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] 검정
    [near-black] 거의 검정
    [dark-gray] 어두운 회색
    [middle-gray] 중간 회색
    [light-gray] 밝은 회색
   *[white] 흰색
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] 패널의 텍스트
    [secondary-text-on-panels] 패널의 보조 텍스트
    [accent-on-panels] 패널의 강조 색상
   *[text-on-accent] 강조 색상의 텍스트
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = 고객 또는 작업 번호처럼 다른 곳이 없는 정보를 위한 필드입니다. 라이브러리에서 사진 옆에 입력하세요. XMP 사이드카와 모든 메타데이터를 포함한 내보내기에도 포함됩니다.
custom-fields-library-unavailable = 라이브러리를 사용할 수 없습니다.
custom-field-new-name-hint = 새 필드 이름
custom-field-delete-hint = 이 필드 삭제
custom-field-delete-disabled-hint = 사진 또는 템플릿이 이 필드를 사용 중이거나 사용한 적이 있습니다. 이름만 바꿀 수 있습니다.
custom-field-not-used = 사용되지 않음
# { $source } is the raw field namespace.
custom-field-not-used-from-source = 사용되지 않음, { $source }에서
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = 사진 { $count }장, { $source }에서
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = 카탈로그에서 사용자 정의 필드를 찾지 못했습니다: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = 사용자 정의 필드가 아직 값 또는 템플릿에서 사용 중입니다: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = 카탈로그에서 사용자 정의 메타데이터 템플릿을 찾지 못했습니다: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = 사용자 정의 메타데이터 이름 { $name }이(가) 이미 여기에서 사용 중입니다
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = 잘못된 사용자 정의 메타데이터: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = 한 고객용처럼 자주 같은 텍스트입니다. 라이브러리에서 사진 옆에 또는 사진을 가져올 때 템플릿을 사용하세요. 값을 절대 바꾸지 않습니다.
custom-templates-add-field-first = 먼저 사용자 정의 필드를 추가하세요.
custom-template-name-hint = 고객 X
custom-template-value-hint = 입력되지 않음
custom-template-save = 템플릿 저장
custom-template-save-disabled-hint = 이름과 최소 한 필드의 텍스트를 입력하세요
custom-template-edit = 편집…
custom-template-edit-hint = 이 템플릿 변경. 사진은 값을 유지합니다
custom-template-delete-hint = 이 템플릿 삭제. 사진은 값을 유지합니다
custom-template-new = 새 템플릿…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = 새 댓글에 서명하는 표시 이름입니다. 변경해도 기존 댓글은 바뀌지 않습니다. 이름은 이 사용자와 컴퓨터에만 로컬이며, 설정 프로필과 내보낸 프로필 파일에는 포함되지 않습니다. Lumenark Hub에 연결하면 다른 사람이 거기에서 이 이름을 봅니다.
collaboration-name-title = 새 댓글용 이름
collaboration-save-name = 이름 저장
collaboration-reset-os-name = OS 이름으로 초기화
collaboration-reset-os-name-hint = 이 컴퓨터의 사용자 계정 이름을 다시 사용
status-collaboration-name-os = 이름이 다시 OS 계정 이름입니다
status-collaboration-name-saved = 협업 이름이 저장되었습니다
collaboration-name-error-empty = 잘못된 댓글: 댓글 작성자는 비어 있을 수 없습니다
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = 잘못된 댓글: 댓글 작성자는 { $max }자를 초과할 수 없습니다
collaboration-name-error-control = 잘못된 댓글: 댓글 작성자에 지원되지 않는 제어 문자가 있습니다

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] 실행 취소
    [redo] 다시 실행
    [copy-adjustments] 조정 복사
    [paste-adjustments] 조정 붙여넣기
    [new-layer] 새 레이어
    [group-layers] 레이어 그룹화
    [ungroup-layers] 레이어 그룹 해제
    [duplicate-layer] 레이어 복제
    [toggle-layer] 레이어 표시 또는 숨기기
    [brush-size-down] 브러시 크기 줄이기
    [brush-size-up] 브러시 크기 늘리기
    [previous-photo] 이전 사진
    [next-photo] 다음 사진
    [show-before] 이전 모습 보기
    [toggle-compare] 전후 비교
    [toggle-filmstrip] 필름스트립
    [toggle-mask-overlay] 마스크 오버레이
    [toggle-focus-points] 초점 포인트
    [show-camera-jpeg] 카메라 JPEG
    [toggle-focus-mode] 집중 모드
    [toggle-second-window] 두 번째 창
    [tool-cursor] 커서 도구
    [tool-crop] 자르기 도구
    [tool-brush] 브러시 도구
    [tool-dodge-burn] 닷지 앤 번
    [tool-repair] 복원 도구
    [tool-grey] 중립 회색 선택
    [show-grid] 그리드
    [show-loupe] 루페
    [compare-photos] 두 사진 비교
    [select-all] 모든 사진 선택
    [open-photo] 사진 열기
    [rating-0] 평가: 별 없음
    [rating-1] 평가: 별 1개
    [rating-2] 평가: 별 2개
    [rating-3] 평가: 별 3개
    [rating-4] 평가: 별 4개
    [rating-5] 평가: 별 5개
    [flag-pick] 플래그: 선택
    [flag-reject] 플래그: 제외
    [flag-none] 플래그: 없음
    [label-red] 레이블: 빨강
    [label-orange] 레이블: 주황
    [label-yellow] 레이블: 노랑
    [label-green] 레이블: 초록
    [label-blue] 레이블: 파랑
    [label-purple] 레이블: 보라
    [label-magenta] 레이블: 자홍
    [capture] 카메라로 사진 찍기
    [delete] 삭제 (레이어, 복원 또는 사진)
    [cancel] 취소 또는 닫기
    [import] 사진 가져오기
    [export] 사진 내보내기
   *[settings] 설정
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] 일반
    [library] 라이브러리
    [rating-flags-labels] 평가, 플래그 및 레이블
    [edit] 편집
    [tools] 도구
    [layers] 레이어
   *[view] 보기
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] 라이브러리에서
    [develop] 현상에서
   *[everywhere] { "" }
}
shortcut-search = 검색
shortcut-reset-all = 모두 초기화
shortcut-export-hint = 단축키를 다른 컴퓨터용 파일로 저장
shortcut-same-key-hint = 같은 키가 라이브러리와 현상에서 다른 일을 할 수 있습니다.
shortcut-nothing-found = 찾은 것 없음
shortcut-press-key = 키를 누르세요…
shortcut-no-key = 키 없음
shortcut-no-binding = 없음
shortcut-choose-key-hint = 클릭하여 다른 키 선택
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = { $names }에도 사용됨
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding }은(는) 이미 { $names }에 사용되었습니다.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = 그러면 { $names }에 키가 없습니다
# { $action } is the freshly rendered action label.
shortcut-conflict-take = "{ $action }"에 사용
shortcut-choose-another-key = 다른 키 선택
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = "{ $name }"
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = "{ $first }" 및 "{ $second }"
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = "{ $first }" 및 { $rest }
shortcut-file-filter = 키보드 단축키
# { $path } is the raw export destination.
status-shortcuts-exported = { $path }(으)로 내보냈습니다
error-shortcuts-export = 단축키를 내보내지 못했습니다: { $technical-details }
status-shortcuts-imported = 단축키를 가져왔습니다
error-shortcuts-import = 단축키를 가져오지 못했습니다: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = 자동
settings-screen-colors-hint = 화면이 표시할 수 있는 색상
settings-screen-colors-profile-button = 프로필…
settings-screen-colors-profile-hint = 보정된 화면의 프로필 사용 (ICC 파일)
settings-screen-colors-each-screen = 각 화면에 자체 선택이 있습니다. 다른 것을 선택하려면 먼저 Lumenark 창을 그곳으로 이동하세요.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS는 각 화면의 색상을 변환하므로 선택할 것이 없습니다. sRGB보다 더 많은 색상을 포함하는 Display P3로 가져옵니다.
    [from-srgb-macos] macOS는 각 화면의 색상을 변환하므로 선택할 것이 없습니다.
    [from-srgb] 이 화면에서 HDR 또는 자동 색상 관리가 켜져 있어 Windows가 색상을 변환합니다. 둘 다 꺼지면 사용자 선택이 다시 사용됩니다.
    [own-choice] 시스템에 무엇이 설정되어 있든 이것은 사용자 선택입니다.
    [probably-from-srgb] 데스크톱이 화면의 색상을 변환하고 sRGB를 예상합니다. 그렇지 않다는 것을 알 때만 다른 것을 선택하세요.
    [no-profile] 시스템에 이 화면의 색상 프로필이 설정되어 있지 않아 sRGB가 사용됩니다.
    [unusable] 시스템에 설정된 색상 프로필을 사용할 수 없어 sRGB가 사용됩니다.
   *[system-profile] 시스템에 이 화면에 설정된 색상 프로필이 사용됩니다.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = 흰색보다 밝은 하이라이트 표시
screens-hdr-problem = { $kind ->
    [no-brighter] 이 화면은 흰색보다 밝은 것을 표시하지 않습니다.
    [off-windows] 이 화면에는 HDR이 없거나 Windows 설정의 시스템 > 디스플레이에서 꺼져 있습니다.
    [needs-wayland] Linux에서는 Wayland 데스크톱이 필요합니다. 예: GNOME 48 또는 KDE Plasma 6.3 이상.
    [desktop-unsupported] 데스크톱이 이것을 지원하지 않습니다. GNOME 48 또는 KDE Plasma 6.3 이상이 필요합니다.
    [driver-too-old] 이 화면에서 HDR이 꺼져 있거나 그래픽 카드 드라이버가 너무 오래되었습니다. Mesa 25.1 이상 또는 NVIDIA의 최근 드라이버가 필요합니다.
   *[off-system] 시스템 설정의 디스플레이에서 HDR이 꺼져 있거나 화면에 HDR이 없습니다.
}
screens-hdr-peak-label = 화면의 가장 밝은 하이라이트
screens-hdr-peak-unknown = 알 수 없음
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = 데스크톱이 이것을 알려주지 않습니다. 화면의 기술 데이터에 있습니다. 예: DisplayHDR 600의 경우 600.
screens-hdr-headroom-note = 하이라이트는 흰색보다 최대 { $headroom }배 밝습니다. 소프트 프루프, 미리보기 이미지 및 일반 화면용 파일에는 더 밝은 하이라이트가 없습니다.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = 화면의 색상 프로필을 사용할 수 없습니다: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = 데스크톱이 배치하는 곳
screens-second-screen-missing = { $screen }, 연결되지 않음
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = 열릴 때 이 화면을 채웁니다
status-second-screen-disconnected = 두 번째 창의 화면 연결이 끊어졌습니다

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = 다른 화면용 창에 사진 표시
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = 두 번째 창 – Lumenark
error-second-window-update = 두 번째 창을 업데이트하지 못했습니다: { $technical-details }
screens-second-window-full-screen-hint = 프레임 없이
screens-second-window-full-screen = 전체 화면
screens-second-window-leave-full-screen = 전체 화면 종료

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] 없음
    [size] 크기
    [strength] 강도
   *[both] 크기 및 강도
}
pen-pressure-use-hint = 펜을 세게 누를 때 바뀌는 것. 완료된 스트로크는 그대로 유지됩니다.
pen-settings-brush-title = 브러시
pen-settings-pressure-changes = 압력이 바꾸는 것
pen-settings-feel = 느낌
pen-settings-feel-soft = 부드럽게
pen-settings-feel-firm = 단단하게
pen-settings-feel-hint = 얼마나 세게 눌러야 하는지. 가운데는 두 번 클릭하세요.
pen-settings-smallest-size = 가장 작은 크기
pen-settings-smallest-size-hint = 매우 가벼운 압력에서의 브러시 크기
pen-settings-smallest-size-disabled = 압력이 크기를 바꾸지 않음
pen-settings-smallest-strength = 가장 작은 강도
pen-settings-smallest-strength-hint = 매우 가벼운 압력에서의 브러시 강도
pen-settings-smallest-strength-disabled = 압력이 강도를 바꾸지 않음
pen-settings-smooth-strokes = 스트로크 부드럽게
pen-settings-smooth-strokes-hint = 떨리는 손을 고르게 합니다. 선이 나중에 펜을 따릅니다.
pen-settings-try-title = 펜 테스트
pen-settings-second-window-title = 두 번째 창
pen-settings-touch-title = 터치
pen-settings-fingers-move = 손가락으로 사진 이동 및 확대/축소
pen-settings-fingers-move-hint = 그렇지 않으면 그립니다. 펜을 사용하는 동안 손바닥은 무시됩니다.
pen-settings-found-tablets-title = 찾은 태블릿
pen-settings-tablet-keys-title = 태블릿의 키 및 다이얼

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] 태블릿을 찾지 못했습니다. Windows에서 펜은 마우스처럼 작동합니다. 압력에는 태블릿 드라이버의 "Windows Ink"가 필요합니다.
    [macos] 태블릿을 찾지 못했습니다. macOS에서 Lumenark은(는) 아직 펜을 읽을 수 없습니다. 마우스처럼 작동합니다.
   *[other] 태블릿을 찾지 못했습니다. Wayland에서는 데스크톱이 태블릿 프로토콜을 지원해야 합니다. X11에서는 펜이 마우스처럼 작동합니다. 데스크톱 설정에 태블릿이 표시되지 않으면 드라이버가 펜을 마우스로 표시할 수 있습니다.
}
pen-device-capabilities = { $capabilities ->
    [none] 보고된 기능 없음
    [pressure] 압력
    [tilt] 기울기
    [eraser] 지우개
    [pressure-tilt] 압력, 기울기
    [pressure-eraser] 압력, 지우개
    [tilt-eraser] 기울기, 지우개
   *[pressure-tilt-eraser] 압력, 기울기, 지우개
}
pen-now-label = 현재 펜:
pen-now-away = 떨어짐
pen-now-tip = 팁
pen-now-eraser = 지우개
pen-button-name = { $button ->
    [tip] 팁
    [lower] 아래 버튼
   *[upper] 위 버튼
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = 여기에 그리세요. 사진은 바뀌지 않습니다.
pen-trial-clear = 지우기
pen-trial-pressure = 압력 { $percent } %
pen-trial-no-pressure = 압력을 찾지 못함
pen-no-pressure-help = { $platform ->
    [windows] 마우스였거나 압력이 없는 펜이었습니다. 펜의 경우 태블릿 드라이버 설정에서 "Windows Ink"를 켜세요.
    [macos] macOS에서 Lumenark은(는) 아직 펜의 압력을 읽을 수 없습니다.
   *[other] 마우스였거나 압력이 없는 펜이었습니다. Lumenark은(는) Wayland에서 압력을 읽습니다. 아직 X11에서는 읽지 못합니다. 데스크톱 설정에 태블릿이 표시되지 않으면 드라이버가 펜을 마우스로 표시할 수 있습니다.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] 거기서 펜을 사용할 때
    [always] 항상
   *[never] 안 함
}
pen-tablet-move-photo-hint = 사진 이동
pen-tablet-brush-hint = 레이어의 마스크 그리기
pen-tablet-erase-hint = 마스크에서 지우기
pen-tablet-slider-size = 크기
pen-tablet-slider-strength = 강도
pen-tablet-mask-hint = 선택한 레이어의 마스크를 빨간색으로 칠하기

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = 같은 사진을 표시합니다. 화면이 있는 태블릿 또는 다른 것용입니다. 데스크톱은 주 화면을 미러링이 아닌 확장해야 합니다.
pen-second-window-screen = 화면
pen-second-window-tools = 도구
pen-second-window-tools-hint = 두 번째 창의 브러시, 지우개 및 복원
pen-second-window-side-label = 도구 위치
pen-second-window-side-left = 왼쪽
pen-second-window-side-right = 오른쪽
pen-second-window-open-with-app = 화면이 연결되어 있으면 앱으로 열기
pen-second-window-open-with-app-disabled = 먼저 화면을 선택하세요
pen-second-window-show-pen = 주 창에도 펜 표시
pen-second-window-main-follows = 주 창에 사진의 같은 부분 표시
pen-second-window-main-follows-hint = 두 번째 창에서 확대/축소하고 이동하면 주 창에서도 동일하게 합니다
pen-second-window-close = 두 번째 창 닫기
pen-second-window-open = 두 번째 창 열기

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] 없음
    [brush-size] 브러시 크기
    [brush-strength] 브러시 강도
    [zoom] 확대/축소
    [photos] 다음 및 이전 사진
   *[history] 다시 실행 및 실행 취소
}
pen-no-keys-help = { $platform ->
    [linux] 데스크톱이 키 또는 다이얼을 보고하지 않습니다. 설정에서 다른 용도가 없는 한, 아는 태블릿에 대해 Wayland에서 그렇게 합니다. 드라이버가 키보드 단축키를 보내면 드라이버에서 이것을 선택하고 여기에서 찾거나 변경하세요:
   *[other] 이 시스템에서 태블릿 드라이버가 키와 다이얼에 키보드 단축키를 보냅니다. 드라이버에서 이것을 선택하고 여기에서 찾거나 변경하세요:
}
pen-tablet-keys-shortcuts-button = 단축키…
pen-tablet-keys-hint = 키를 누르거나 다이얼을 돌려 여기서 찾으세요. 그 동안 다른 일은 하지 않습니다.
pen-tablet-fallback-name = 태블릿
pen-dial-kind-name = { $kind ->
    [dial] 다이얼
    [ring] 링
   *[strip] 스트립
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] 다이얼 { $number }
    [ring] 링 { $number }
   *[strip] 스트립 { $number }
}
pen-key-name = 키 { $number }
pen-key-action-nothing = 없음

# Generic action labels shared by several dialogs.
action-use = 사용
action-show-again = 다시 표시
action-hide = 숨기기
action-try-again = 다시 시도
action-refresh = 새로고침
action-share = 공유
action-leave = 나가기
action-keep = 유지
action-move-to-trash = 휴지통으로 이동
action-overwrite = 덮어쓰기
action-reimport = 다시 가져오기

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] 기본 제공
    [installed] 설치됨
    [fallback] 호환성 폴백
    [not-offered] 제공되지 않음
   *[missing] 누락됨
}
codec-operation = { $operation ->
    [opening] 여는 중
   *[exporting] 내보내는 중
}
codec-provider-built-in = 기본 제공
codec-provider-original-file-copy = 원본 파일 복사
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = 번들 { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC 사진에는 HEVC 디코더가 있는 libheif가 필요합니다. Fedora에서는 RPM Fusion에서 libheif-freeworld를 설치하고, Ubuntu 및 Debian에서는 libheif1 및 libheif-plugin-libde265를 설치하세요. 그런 다음 앱을 다시 시작하세요
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] 항상 사용 가능
    [installed] 설치됨
    [jxl-installed] 설치됨. 애니메이션, CMYK 및 스팟 색상은 지원되지 않음
    [avif-installed] 설치됨. 10비트 HDR 내보내기는 번들 인코더 사용
    [avif-fallback] 호환성 폴백: 시스템 AV1 인코더를 찾지 못했습니다. 10비트 HDR 내보내기는 항상 번들 인코더 사용
    [dng-copy] DNG 내보내기는 원본 파일을 복사합니다
    [not-offered] 이 작업은 제공되지 않습니다
    [jxl-export-not-offered] JPEG XL 내보내기는 제공되지 않습니다
    [heic-export-not-offered] HEIC 내보내기는 제공되지 않습니다
    [raw-export-not-offered] RAW 내보내기는 제공되지 않습니다. JPEG, PNG, TIFF, WebP 또는 AVIF로 내보내세요
    [video-opening-not-offered] 동영상은 사진 옆에 보관되며, 다른 프로그램이 재생합니다
   *[video-export-not-offered] 동영상 내보내기는 제공되지 않습니다
}
codec-format-video = 동영상
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF 및 RAW 사진은 기본 제공됩니다. HEIC, AVIF, WebP 및 JPEG XL은 이 컴퓨터에 설치된 코덱 라이브러리를 사용하므로, 열리는 항목은 설치된 항목에 따라 달라집니다. Apple ProRAW는 Lumenark 내부에 자체 JPEG XL 디코더가 있어 libjxl이 필요하지 않습니다. 코덱을 설치한 후 다시 검색을 누르세요.
codec-settings-rescan = 다시 검색
codec-settings-rescan-hint = 코덱 라이브러리를 다시 로드합니다. 예를 들어 하나를 설치한 후
codec-settings-rescan-status = 코덱 라이브러리를 다시 검색했습니다
codec-settings-format-header = 형식
codec-settings-operation-header = 작업
codec-settings-status-header = 상태
codec-settings-provider-header = 공급자 및 안내

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] 노이즈 제거
    [sharpen] 선명하게
    [super-resolution] 초해상도
    [subject-masking] 피사체 마스킹
    [sky-masking] 하늘 마스킹
    [background-masking] 배경 마스킹
    [auto-tagging] 자동 태깅
    [culling-assist] 컬링 어시스트
    [content-aware-remove] 콘텐츠 인식 제거
    [natural-language-edit] 자연어 편집
   *[other] { $capability }
}
ai-feature-suggest-keywords = 키워드 제안
ai-provider-choice = { $provider ->
    [ollama-local] Ollama 사용
    [mistral-cloud] Mistral AI 사용 ☁
    [claude-cloud] Anthropic Claude 사용 ☁
    [openai-compatible] 다른 서버 사용(OpenAI 호환) ☁
   *[other] { $provider }
}
ai-provider-off = 꺼짐
ai-settings-empty-hint = 제안된 키워드는 라이브러리에서 "키워드 제안"으로 추가됩니다.
ai-introduction-ollama = Ollama는 컴퓨터에서 AI 모델을 실행하는 무료 앱입니다. ollama.com에서 설치한 다음, llava처럼 사진을 볼 수 있는 모델을 설치하세요.
ai-introduction-mistral = 프랑스 회사인 Mistral AI의 계정과 console.mistral.ai의 API 키가 필요합니다. Mistral AI는 사진마다 요금을 청구할 수 있습니다.
ai-introduction-anthropic = 미국 회사인 Anthropic의 계정과 platform.claude.com의 API 키가 필요합니다. Anthropic은 사진마다 요금을 청구합니다. claude-haiku-5-5 모델은 기본값보다 훨씬 저렴합니다.
ai-introduction-openai-compatible = OpenAI 및 많은 다른 공급자와 LM Studio 같은 자체 컴퓨터용 프로그램도 있습니다. 대부분의 공급자는 API 키가 필요하며 사진마다 요금을 청구합니다.
ai-settings-address = 주소
ai-settings-model = 모델
ai-settings-endpoint-hint = 예: https://api.openai.com/v1
ai-settings-model-hint = 사진을 볼 수 있는 모델
ai-permission-local = 사진은 이 컴퓨터에 유지됩니다.
ai-permission-remote = ☁ 사진이 { $server }(으)로 전송됩니다
ai-permission-explanation = 키워드를 요청하거나 아래에서 허용한 어시스턴트가 있을 때만 전송됩니다. 위치 및 다른 메타데이터가 없는 축소된 사본입니다. 공급자가 보관 기간을 결정합니다.
ai-permission-allow = 사진을 وہاں로 보내기 허용
ai-permission-assistants = 어시스턴트도 사진을 وہاں로 보낼 수 있습니다
ai-permission-assistants-hint = 어시스턴트 아래에서 연결한 어시스턴트용입니다. 사진을 선택하며, 공급자가 각 사진에 요금을 청구할 수 있습니다
ai-api-key-label = API 키
ai-api-key-temporary = ✔ Lumenark을(를) 닫을 때까지 보관됨
ai-api-key-keychain = ✔ 이 컴퓨터의 키체인에 있음
ai-api-key-remove = 키 제거
ai-api-key-save = 키 저장
ai-check-connection = 연결 확인
ai-check-no-photo-hint = 사진을 보내지 않음
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] 모델 { $model }을(를) 사용할 준비됨
    [reachable-unknown] { $provider }에 연결할 수 있지만 { $model }이(가) 있는지 알 수 없음
    [model-missing] { $provider }에 모델 { $model }이(가) 없음
    [model-cannot-see] 모델 { $model }은(는) 사진을 볼 수 없음
    [ollama-status] Ollama가 상태 { $status }을(를) 반환함
    [ollama-missing] Ollama에 모델 { $model }이(가) 없습니다. 다음으로 설치하세요: ollama pull { $model }{"\u000A"}설치된 모델: { $installed-kind ->
        [none] 없음
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = 먼저 설정에서 키워드를 제안하는 방법을 선택하세요
ai-allow-photos-first = 먼저 설정에서 공급자에게 사진 보내기를 허용하세요
ai-no-catalog-open = 열린 카탈로그 없음
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = 키워드를 제안할 수 없습니다: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = 키체인에서 API 키를 삭제하지 못했습니다: { $kind ->
    [missing] API 키가 이 컴퓨터에 없습니다. 설정에서 다시 입력하세요
    [locked] 이 컴퓨터의 키체인이 잠겨 있거나 사용할 수 없습니다
    [not-working] 이 컴퓨터의 키체인이 작동하지 않습니다
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = 먼저 주소를 입력하세요
ai-config-invalid-address = 주소가 아닙니다
ai-config-invalid-endpoint = { $endpoint }은(는) 주소가 아닙니다
ai-config-enter-model = 사진을 볼 수 있는 모델 이름을 입력하세요
ai-config-invalid-model = 모델 이름이 아닙니다
ai-config-enter-api-key = 먼저 API 키를 입력하세요
ai-config-insecure-api-key-address = 다른 사람이 API 키를 읽을 수 있으므로 주소는 https://로 시작해야 합니다
ai-config-invalid-api-key-characters = API 키에 잘못된 문자가 있습니다
ai-config-provider-not-set-up = 공급자 { $provider }이(가) 설정되지 않았습니다
ai-keychain-missing = API 키가 이 컴퓨터에 없습니다. 설정에서 다시 입력하세요
ai-keychain-locked = 이 컴퓨터의 키체인이 잠겨 있거나 사용할 수 없습니다
ai-keychain-not-working = 이 컴퓨터의 키체인이 작동하지 않습니다
ai-keychain-raw = { $technical-details }
ai-error-no-photo = 사진이 없습니다
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server }이(가) 시간 내에 응답하지 않았습니다
    [unreachable] { $server }에 연결할 수 없습니다. 주소와 인터넷 연결을 확인하세요
    [too-much-data] { $server }이(가) 너무 많은 데이터를 보냈습니다
    [no-usable-answer] { $provider }이(가) 사용 가능한 답변을 보내지 않았습니다
    [declined] { $provider }이(가) 이 사진을 거부했습니다
    [key-required] { $provider }에 API 키가 필요합니다. 설정에서 입력하세요
    [key-rejected] { $provider }이(가) API 키를 허용하지 않습니다. 설정에서 확인하세요
    [no-credit] { $provider }의 계정에 크레딧이 없습니다{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider }이(가) API 키로 이 작업을 허용하지 않습니다{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider }에 모델 { $model }이(가) 없거나 주소가 잘못되었습니다{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider }에 요청이 너무 많거나 크레딧이 소진되었습니다{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider }이(가) 이동했습니다. 설정에서 새 주소를 입력하세요
    [server-problem] { $provider }에 현재 문제가 있습니다 ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider }이(가) 사진을 거부했습니다 ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint }의 Ollama에 연결할 수 없습니다. ollama.com에서 설치하고 시작하세요
    [ollama-health-invalid-response] Ollama의 응답이 잘못되었습니다: { $technical-details }
    [ollama-generate-unreachable] { $endpoint }의 Ollama에 연결하지 못했습니다: { $technical-details }. `ollama serve`가 실행 중인지 확인하세요
    [ollama-model-missing] Ollama 오류 { $status }: { $technical-details }
    [ollama-provider-status] Ollama 오류 { $status }: { $technical-details }
    [ollama-invalid-json] Ollama의 JSON이 잘못되었습니다: { $technical-details }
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
ai-error-unsupported-capability = 공급자 '{ $provider }'은(는) 기능 { $capability ->
    [denoise] 노이즈 제거
    [sharpen] 선명하게
    [super-resolution] 초해상도
    [subject-masking] 피사체 마스킹
    [sky-masking] 하늘 마스킹
    [background-masking] 배경 마스킹
    [auto-tagging] 자동 태깅
    [culling-assist] 컬링 어시스트
    [content-aware-remove] 콘텐츠 인식 제거
    [natural-language-edit] 자연어 편집
   *[other] { $capability }
}을(를) 지원하지 않습니다
ai-error-no-keywords = 답변에 키워드가 없습니다
ai-error-cancelled = 작업이 취소됨
ai-error-no-provider = 기능 { $capability ->
    [denoise] 노이즈 제거
    [sharpen] 선명하게
    [super-resolution] 초해상도
    [subject-masking] 피사체 마스킹
    [sky-masking] 하늘 마스킹
    [background-masking] 배경 마스킹
    [auto-tagging] 자동 태깅
    [culling-assist] 컬링 어시스트
    [content-aware-remove] 콘텐츠 인식 제거
    [natural-language-edit] 자연어 편집
   *[other] { $capability }
}에 할당된 공급자 없음

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = 다른 사진을 기다리거나 키워드 찾기를 중지하세요
ai-keyword-start = { $provider }(으)로 사진 { $count }장의 키워드 찾는 중…
ai-tag-summary = { $tagged-kind ->
    [zero] 키워드가 추가되지 않았습니다
   *[nonzero] 사진 { $tagged }장에 키워드 추가됨
}{ $stopped-kind ->
    [stopped] , 전체 { $total }장 전에 중지됨
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . 사진 { $failed }장 실패: { $problem }
}
ai-keyword-progress-hint = { $provider }(으)로 키워드 찾는 중
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = 사진이 { $server }(으)로 전송됩니다

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = 어시스턴트 변경 사항
assistant-log-description = 이 라이브러리에서 어시스턴트가 한 작업, 최신순. 사진의 편집 내용은 현상에서 실행 취소할 수 있습니다.
assistant-log-read-error = 변경 사항을 읽지 못했습니다: { $technical-details }
assistant-log-empty = 어시스턴트가 아직 아무것도 변경하지 않았습니다
assistant-log-only-last = 마지막 { $count }개만 표시됩니다.
assistant-log-title = { $tool ->
    [rating] 평가
    [color-label] 색상 레이블
    [flag] 플래그
    [keywords] 키워드
    [new-folder] 새 폴더
    [custom-fields] 사용자 정의 필드
    [preset] 프리셋
    [new-layer] 새 레이어
    [layer] 레이어
    [import-started] 가져오기 시작됨
    [import-stopped] 가져오기 중지됨
    [import-ended] 가져오기 종료됨
    [asked-for-keywords] 키워드 요청함
    [ai-keywords] AI 키워드
    [ai-denoise] AI 노이즈 제거
    [server-settings] 서버 설정
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] 평가: { $value }
    [color-label] 색상 레이블: { $value }
    [flag] 플래그: { $value }
    [keywords] 키워드: { $value }
    [new-folder] 새 폴더: { $value }
    [preset] 프리셋: { $value }
    [new-layer] 새 레이어: { $value }
    [layer] 레이어: { $value }
    [import-started] 가져오기 시작됨: { $value }
    [import-ended] 가져오기 종료됨: { $value }
    [asked-for-keywords] 키워드 요청함: { $value }
    [ai-keywords] AI 키워드: { $value }
    [ai-denoise] AI 노이즈 제거: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] 아직 완료되지 않음
    [partial] 일부만 작동함
    [error] 실패함
    [rejected] 거부됨, 변경 사항 없음
    [unknown] 중단됨, 무언가 변경되었을 수 있음
   *[other] { $outcome }
}
assistant-log-photos-more = 사진 { $count }장 이상
assistant-log-show = 보기
assistant-log-show-hint = 라이브러리에서 이 사진 선택
assistant-log-disabled-import = 먼저 가져오기 또는 비교를 완료하세요
assistant-log-disabled-missing = 라이브러리에 이 사진이 더 이상 없습니다
assistant-log-no-photos = 사진 없음
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = 갤러리 및 공유 프로젝트용으로 사용자 또는 아는 사람이 실행하는 서버입니다. Lumenark은(는) 없이도 완전히 작동합니다.
hub-settings-toggle = Lumenark Hub 사용
hub-status-waiting = Hub 기다리는 중…
hub-field-server = 서버
hub-field-port = 포트
hub-address-https-hint = Lumenark은(는) HTTPS로 연결합니다. 포트를 모르면 비워 두세요.
hub-button-connect = 연결
hub-setup-found = ✔ Hub { $version }을(를) 찾았습니다. 이 컴퓨터를 어떻게 연결할까요?
hub-setup-kind-first = Hub가 새 것임
hub-setup-kind-add = 다른 컴퓨터가 있음
hub-setup-kind-join = 초대받음
hub-setup-kind-recover = 컴퓨터를 잃어버림
hub-setup-desc-first = 이 컴퓨터가 Hub의 첫 컴퓨터가 됩니다. 안전한 곳에 보관해야 하는 복구 코드가 제공됩니다.
hub-setup-desc-add = 이미 연결된 컴퓨터에서 이 페이지를 열고 "컴퓨터 추가"를 선택한 다음 여기에 코드를 입력하세요. 그러면 이 컴퓨터가 모든 권한을 얻습니다.
hub-setup-desc-join = 다른 사람이 프로젝트용으로 준 코드를 입력하세요. 코드는 한 번만, 15분 동안 작동합니다.
hub-setup-desc-recover = 복구 코드를 입력하세요. 다른 모든 컴퓨터의 접근 권한이 사라집니다. 코드는 한 번만 작동하며 새 코드가 제공됩니다.
hub-field-recovery-code = 복구 코드
hub-field-code = 코드
hub-field-computer-name = 이 컴퓨터의 이름
hub-field-your-name = 이름
hub-field-your-name-hint = 다른 사람이 볼 수 있음
hub-button-set-up = Hub 설정
hub-button-connect-computer = 이 컴퓨터 연결
hub-button-join-project = 프로젝트 참여
hub-button-recover = 접근 복구
hub-connected-server = 서버: { $server }
hub-button-change-server = 변경…
hub-status-connected = ✔ 연결됨, 버전 { $version }
hub-guest-description = 이 Hub는 다른 사람의 것입니다. 해당 프로젝트에 참여할 수 있지만 자신의 프로젝트를 공유하거나 갤러리를 게시할 수 없습니다.
hub-computers-guest = 접근 권한이 있는 컴퓨터:
hub-computers-owner = 접근 권한이 있는 컴퓨터:
hub-computer-since = { $date }부터
hub-computer-this = 이 컴퓨터
hub-warning-lost-code = 작동하는 복구 코드가 없습니다. Hub의 응답이 손실되었기 때문입니다. 접근 권한을 잃지 않도록 새 코드를 만드세요.
hub-button-add-computer = 컴퓨터 추가
hub-button-add-computer-hint = 다른 사람용: 프로젝트를 공유하고 그곳에서 초대하세요
hub-button-new-recovery-code = 새 복구 코드…
hub-button-new-recovery-code-hint = 자신의 코드를 찾지 못하거나 다른 사람이 본 경우
hub-button-disconnect = 이 컴퓨터 연결 해제
hub-button-disconnect-local = Hub에 알리지 않고 연결 해제
hub-button-disconnect-local-hint = 이 컴퓨터에서 키를 삭제합니다. 다른 컴퓨터에서 제거할 때까지 Hub에 컴퓨터가 나열됩니다
hub-pairing-code-label = 다른 컴퓨터에 이 코드를 입력하세요:
hub-pairing-code-expiry = 한 번만, { $minutes }분 동안 더 작동합니다.
hub-pairing-code-warning = 자신의 컴퓨터용으로만: 이 코드를 가진 사람이 모든 권한을 얻습니다.
hub-question-remove-title = "{ $name }"을(를) 제거할까요?
hub-question-remove-text = Hub 접근 권한이 즉시 사라집니다. 사진과 편집 내용은 그대로 유지됩니다.
hub-question-disconnect-title = 이 컴퓨터의 연결을 해제할까요?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = 이 컴퓨터의 Hub 접근 권한이 사라집니다. 사진과 편집 내용은 여기에 유지됩니다.{ $only-kind ->
    [only] { " " }접근 권한이 있는 유일한 컴퓨터이므로 복구 코드로만 돌아올 수 있습니다.
   *[other] { "" }
}
hub-question-change-server-title = 서버를 변경할까요?
hub-question-change-server-text = 다른 서버는 자체 설정이 필요하며 공유 프로젝트 동기화가 중지됩니다. 이 컴퓨터는 현재 서버의 접근 권한을 유지합니다. 원하지 않으면 먼저 연결을 해제하세요.
hub-question-new-recovery-code-title = 새 복구 코드를 만들까요?
hub-question-new-recovery-code-text = 현재 코드가 즉시 작동을 중지합니다. 모든 컴퓨터는 접근 권한을 유지합니다.
hub-button-disconnect-confirm = 연결 해제
hub-button-create-confirm = 만들기
hub-recovery-code-title = 복구 코드 저장
hub-recovery-code-description = 모든 컴퓨터를 잃어버린 경우 이 코드가 Hub로 돌아오는 유일한 방법입니다. 이전 코드는 더 이상 작동하지 않습니다. 다시 표시되지 않으며 Lumenark은(는) 저장하지 않습니다.
hub-recovery-code-saved-toggle = 안전한 곳에 코드를 저장했습니다
hub-button-done = 완료
hub-status-disconnected = 이 컴퓨터가 Hub에서 연결 해제됨
hub-status-disconnected-removal = 연결 해제됨. 다른 컴퓨터의 목록에서도 이 컴퓨터를 제거하세요
hub-status-connected-success = 이 컴퓨터가 Hub에 연결됨
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. 그래도 작동했을 수 있으므로 다시 시도하세요
hub-problem-name-not-saved = Hub가 이름을 받지 못했습니다. 다시 저장하세요. { $problem }
hub-problem-key-refused-access-lost = Hub가 이 컴퓨터의 키를 더 이상 허용하지 않습니다. 다시 연결하세요. 사진과 편집 내용은 여전히 여기에 있습니다

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] 서버 주소를 입력하세요
    [invalid] "{ $server }"은(는) 서버 주소가 아닙니다
    [has-credentials] 주소에 사용자 이름 또는 비밀번호가 포함되면 안 됩니다
    [has-extra] { $host }처럼 서버만 입력하세요. 그 뒤의 것은 제외하고
    [needs-https] Lumenark은(는) HTTPS로만 연결합니다. 그렇지 않으면 네트워크의 다른 사람이 키를 읽을 수 있습니다. Hub에는 인증서가 필요합니다
    [invalid-port] 포트는 1~65535여야 합니다
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server }이(가) 연결을 종료했습니다
    [certificate] 이 컴퓨터가 { $server }의 인증서를 신뢰하지 않습니다. 운영 체제에 인증서를 설치하거나 주소를 확인하세요
    [timeout] { $server }이(가) 시간 내에 응답하지 않았습니다
    [unreachable] { $server }에 연결할 수 없습니다. 주소와 연결을 확인하세요
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server }에 Lumenark Hub가 없습니다. 주소와 포트를 확인하세요
hub-error-hub-is-newer = 이 Hub는 이 Lumenark 버전에 비해 너무 최신입니다. Lumenark을(를) 업데이트하세요 (Hub { $version })
hub-error-hub-is-older = 이 Hub는 이 Lumenark 버전에 비해 너무 오래되었습니다. Hub를 업데이트하세요 (Hub { $version })
hub-error-key-refused = Hub가 이 컴퓨터의 키를 더 이상 허용하지 않습니다. 다시 연결하세요
hub-error-already-set-up = 이 Hub는 이미 설정되었습니다. 연결된 컴퓨터의 코드로 이 컴퓨터를 추가하세요
hub-error-invalid-code = 코드가 잘못되었거나 사용되었거나 만료되었습니다. 새 코드를 요청하세요
hub-error-not-allowed = 이 작업을 할 권한이 없습니다. Hub 소유자에게 문의하세요
hub-error-needs-https = Hub가 HTTPS 없이 연결을 허용하지 않습니다
hub-error-busy = Hub가 너무 많은 요청을 받았습니다. { $seconds }초 후에 다시 시도하세요
hub-error-not-found = Hub에 이것이 더 이상 없습니다
hub-error-access-ended = 이 프로젝트에 더 이상 접근할 수 없습니다
hub-error-not-ready = 파일이 아직 Hub에 없습니다
hub-error-too-large = Hub가 이 크기의 파일을 허용하지 않습니다
hub-error-refused = Hub가 이 작업을 수행하지 못했습니다: { $technical-details }
hub-error-hub = Hub에 문제가 있습니다: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = 플러그인은 레이어로 사용하는 효과를 추가합니다. 파일을 읽거나 네트워크를 사용할 수 없습니다.
plugin-install = 설치…
plugin-install-hint = .wasm 파일 선택
plugin-none-installed = 설치된 플러그인이 없습니다.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = 플러그인 "{ $name }" 설치됨
plugin-status-updated = 플러그인 "{ $name }" 업데이트됨
plugin-effect-menu = 효과
plugin-effect-menu-empty = 효과는 플러그인에서 제공됩니다
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = 이 효과가 작동하지 않습니다: { $technical-details }. 사진이 효과 없이 표시됩니다. 사진을 내보내려면 이 레이어를 숨기세요.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = 효과를 변경하지 못했습니다: { $technical-details }
plugin-enabled-hint = 플러그인을 사용할 수 있는지 여부
plugin-remove-confirmation = 이 효과가 있는 사진은 효과 없이 표시됩니다. 레이어가 숨겨진 경우에만 내보낼 수 있습니다.
plugin-remove-confirm = 플러그인 제거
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
plugin-file-filter = 플러그인
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = 플러그인을 사용할 수 없습니다: Lumenark용 플러그인이 아닙니다
plugin-error-manifest = 플러그인을 사용할 수 없습니다: 플러그인 설명이 잘못되었습니다: { $technical-details }
plugin-error-too-new = 플러그인을 사용할 수 없습니다: 플러그인에 더 최신 버전의 Lumenark이(가) 필요합니다
plugin-error-access = 플러그인을 사용할 수 없습니다: 플러그인이 Lumenark이(가) 허용하지 않는 항목에 접근하려고 합니다: { $technical-details }
plugin-error-incomplete = 플러그인을 사용할 수 없습니다: 플러그인이 불완전합니다: { $technical-details }
plugin-error-damaged = 플러그인을 사용할 수 없습니다: 플러그인이 손상되었습니다: { $technical-details }
plugin-error-too-slow = 플러그인을 사용할 수 없습니다: 플러그인이 너무 오래 걸렸습니다
plugin-error-stopped = 플러그인을 사용할 수 없습니다: 플러그인이 오류와 함께 중지되었습니다: { $technical-details }

# --- Final gap-filling translations ---

develop-error-chart-profile = { $kind ->
    [not-found] 프로필을 만들지 못했습니다: 차트가 이 위치에 없습니다. 모서리를 24개 색상 패치의 모서리로 이동하세요
    [too-bright] 프로필을 만들지 못했습니다: 흰색 패치가 너무 밝아 측정할 수 없습니다. 노출을 낮춰 사진을 촬영하세요
    [too-dark] 프로필을 만들지 못했습니다: 차트가 너무 어둡습니다. 노출을 높여 사진을 촬영하세요
    [unusable] 프로필을 만들지 못했습니다: 이 색상에 맞는 프로필이 없습니다. 반사 없이 고른 조명에서 사진을 촬영하세요
   *[other] 프로필을 만들지 못했습니다: { $technical-details }
}
develop-error-chart-profile-fallback = 프로필을 만들지 못했습니다: { $technical-details }
develop-error-chart-search = 색상 차트를 찾지 못했습니다: { $technical-details }
develop-error-denoise = 노이즈를 제거하지 못했습니다: { $technical-details }
develop-error-histogram = 히스토그램을 계산하지 못했습니다: { $technical-details }
develop-error-hue-pick = 색상을 선택하지 못했습니다: { $technical-details }
develop-error-lens-correction = 이 렌즈 보정을 사용할 수 없습니다: { $technical-details }
develop-error-lens-profiles-import = 렌즈 프로필을 가져오지 못했습니다: { $technical-details }
develop-error-look-import = 룩을 가져오지 못했습니다: { $technical-details }
develop-error-look-list-store = 룩 목록을 저장하지 못했습니다: { $technical-details }
develop-error-look-previews = 룩을 표시하지 못했습니다: { $technical-details }
develop-no-photo-open = 열린 사진이 없습니다
develop-paste-repairs = 복원 붙여넣기
develop-status-crop-line-too-strong = 이 선은 너무 강한 보정이 필요합니다
develop-status-denoise-fallback = 그래픽 카드 없이 노이즈를 제거했습니다. 더 느립니다 ({ $technical-details })
develop-status-hue-gray = 회색입니다. 색상이 있는 것을 클릭하세요
develop-status-layers-added = 레이어 { $added }개 추가됨{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }일치하는 영역이 없어 레이어 { $missing }개가 숨겨짐
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }⚠로 표시된 마스크를 확인하세요
}
develop-status-lens-profile-already-imported = 이 렌즈 프로필 파일은 이미 가져왔습니다
develop-status-lens-profiles-imported = 렌즈 프로필 항목 { $added }개 가져옴{ $renamed-shape ->
    [none] { "" }
    [one] { "; 이름 변경: " }"{ $old-1 }" → "{ $new-1 }"
    [two] { "; 이름 변경: " }"{ $old-1 }" → "{ $new-1 }", "{ $old-2 }" → "{ $new-2 }"
    [three] { "; 이름 변경: " }"{ $old-1 }" → "{ $new-1 }", "{ $old-2 }" → "{ $new-2 }", "{ $old-3 }" → "{ $new-3 }"
   *[more] { "; 이름 변경: " }"{ $old-1 }" → "{ $new-1 }", "{ $old-2 }" → "{ $new-2 }", "{ $old-3 }" → "{ $new-3 }" 외 { $more }개
}
develop-status-lens-profile-unusable = 이 렌즈 프로필은 이 사진에 사용할 수 없습니다
develop-status-look-imported = { $kind ->
    [look] 룩 "{ $name }" 가져옴
    [profile-camera] { $camera }용 프로필 "{ $name }" 가져옴
   *[profile] 프로필 "{ $name }" 가져옴
}
develop-status-looking-for-lines = 선 찾는 중…
develop-status-photo-straightened = 사진 수평 맞춤
develop-status-repairs-deleted = 복원 { $count }개 삭제됨
error-import-history = 가져오기 기록을 업데이트하지 못했습니다: { $technical-details }
error-import-history-read = 마지막 가져오기를 읽지 못했습니다: { $technical-details }
error-import-not-finished = 가져오기가 완료되지 않았습니다: { $technical-details }
status-importing-photos = 사진 가져오는 중…
status-import-stopping = 중지 중…

library-error-add-project = 프로젝트를 추가하지 못했습니다: { $technical-details }
library-error-bring-edits-back = 편집 내용을 되돌리지 못했습니다: { $technical-details }
library-error-delete-received-files = 받은 파일을 삭제하지 못했습니다: { $technical-details }
library-error-feedback-ask = 갤러리 피드백을 요청하지 못했습니다: { $technical-details }
library-error-feedback-change-visible = 방문자 표시 내용을 변경하지 못했습니다: { $technical-details }
library-error-feedback-change-visible-not-found = 방문자 표시 내용을 변경하지 못했습니다: Hub가 이 작업을 수행할 수 없습니다: Hub가 알 수 없습니다
library-error-feedback-read = 갤러리 피드백을 읽지 못했습니다: { $technical-details }
library-error-feedback-store = 변경 사항을 저장하지 못했습니다: { $technical-details }
library-error-feedback-store-gallery = 갤러리 피드백을 저장하지 못했습니다: { $technical-details }
library-error-feedback-store-seen = 본 내용을 저장하지 못했습니다: { $technical-details }
library-error-files-not-moved-busy = 파일을 이동하지 않았습니다: 가져오기, 감시 폴더, 내보내기, 사이드카 쓰기 및 사진 로드가 끝날 때까지 기다린 다음 다시 시도하세요
library-error-find-sidecar-changes = 사이드카 변경 사항을 찾지 못했습니다: { $technical-details }
library-error-leave-project = 프로젝트를 나가지 못했습니다: { $technical-details }
library-error-overwrite-sidecars = 사이드카를 덮어쓰지 못했습니다: { $technical-details }
library-error-preview-reimport = 다시 가져오기 미리 보기에 실패했습니다: { $technical-details }
library-error-read-conflicts = 결정할 내용을 읽지 못했습니다: { $technical-details }
library-error-read-shared-projects = 공유 프로젝트를 읽지 못했습니다: { $technical-details }
library-error-received-not-deleted = 사진 { $count }장을(를) 삭제할 수 없어 라이브러리에 남아 있습니다: { $problem-kind ->
    [refresh-failed] 파일은 이동되었지만 라이브러리 새로 고침에 실패했습니다: { $technical-details }
    [recheck-photo-failed] 처리 전에 사진을 다시 확인할 수 없었습니다: { $technical-details }
    [changed-before-processing] 처리 전에 카탈로그 또는 파일이 변경되었습니다. 항목은 유지되었습니다. 휴지통 작업을 다시 시도하세요
    [catalog-changed-during-move] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 항목은 유지되었습니다. 더 이상 파일을 이동하지 않았습니다
    [recheck-catalog-failed] 파일을 이동하는 동안 카탈로그를 다시 확인할 수 없었습니다: { $technical-details }. 항목은 유지되었습니다. 더 이상 파일을 이동하지 않았습니다
    [move-failed] { $problem-path }을(를) 휴지통으로 이동할 수 없었습니다: { $technical-details }
    [catalog-changed-retry] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 항목은 유지되었습니다. 휴지통 작업을 다시 시도하세요
    [catalog-remove-failed] 파일은 휴지통으로 이동되었지만 카탈로그 항목 제거에 실패했습니다: { $technical-details }
    [same-file-as-companion] 원본과 동반 파일이 같은 파일입니다
    [compare-companion-failed] 원본과 동반 파일을 비교할 수 없었습니다: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }의 사이드카를 검사할 수 없었습니다: { $technical-details }
    [sidecar-cataloged-as-photo] 사이드카 { $problem-path }이(가) 사진 { $problem-other }(으)로도 카탈로그에 있습니다
    [check-sidecar-cataloged-failed] 사이드카 { $problem-path }이(가) 카탈로그에 있는지 확인할 수 없었습니다: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }의 사이드카 소유권을 확인할 수 없었습니다: { $technical-details }
    [sidecar-shared] 사이드카 { $problem-path }이(가) { $problem-other }에서도 사용됩니다. 공유하는 모든 사진을 선택하세요
    [file-shared] { $problem-path }이(가) { $problem-other }(카탈로그 ID { $problem-catalog-id })에서도 사용됩니다. 휴지통으로 이동하기 전에 모든 가상 사본 및 참조를 선택하세요
    [not-regular-file] { $problem-path }은(는) 일반 파일이 아닙니다
    [file-missing] { $problem-path }이(가) 없습니다
    [file-inaccessible] { $problem-path }에 접근할 수 없습니다: { $technical-details }
    [check-shared-failed] { $problem-path }이(가) 공유되는지 확인할 수 없었습니다: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }에 삭제 계획에 두 개 이상의 경로가 있습니다. 영향을 받은 단위에 대해 파일이 이동되지 않았습니다
    [same-file-check-failed] { $problem-path }과(와) { $problem-other }이(가) 같은 파일인지 확인할 수 없었습니다: { $technical-details }. 영향을 받은 단위에 대해 파일이 이동되지 않았습니다
   *[raw] { $technical-details }
}
library-error-reimport = 메타데이터를 다시 가져오지 못했습니다: { $technical-details }
library-error-retry-sync = 다시 시도하지 못했습니다: { $technical-details }
library-error-save-edits = 편집 내용을 저장하지 못했습니다: { $technical-details }
library-error-save-sidecars = 사이드카를 저장하지 못했습니다: { $technical-details }
library-error-shared-not-synced = 공유 프로젝트가 동기화되지 않았습니다: { $technical-details }
library-error-share-project = 프로젝트를 공유하지 못했습니다: { $technical-details }
library-error-sidecars-save-edits = 편집 내용 저장에 실패했으므로 사이드카를 저장하지 않았습니다: { $technical-details }
library-error-stop-sharing = 공유를 중지하지 못했습니다: { $technical-details }
library-error-store-decision = 결정을 저장하지 못했습니다: { $technical-details }
library-error-trash-save-edits = 편집 내용 저장에 실패했으므로 파일을 이동하지 않았습니다: { $technical-details }
library-error-write-sidecars = 사이드카를 쓰지 못했습니다: { $technical-details }
library-note-for-others-delete =  공유 프로젝트의 다른 사람에게 알리며, 그들이 받은 파일은 휴지통으로 이동합니다.
library-note-for-others-keep =  공유 프로젝트의 다른 사람에게 알리며, 그들의 파일도 유지됩니다.
library-overwrite-question = 사진 { $count }장의 사이드카를 덮어쓸까요?
library-overwrite-sidecars-question = 사이드카를 덮어쓸까요?
library-overwrite-sidecars-text = 이 파일에만 있는 평가, 키워드, 제목 및 기타 표준 값이 손실될 수 있습니다. 다른 애플리케이션의 편집 내용은 파일에 유지됩니다. 알 수 없거나 최신 댓글은 여전히 덮어쓰기를 차단하며 스레드를 병합하려면 명시적인 다시 가져오기가 필요합니다.
library-overwrite-text = 이 파일에는 라이브러리에 없는 평가, 키워드, 제목 또는 편집 내용이 있습니다. 파일을 덮어쓰면 이러한 표준 값이 손실될 수 있습니다. 유지하려면 취소하고 먼저 메타데이터를 다시 가져오세요. 다른 애플리케이션의 편집 내용은 파일에 유지됩니다. 알 수 없거나 최신 댓글은 여전히 덮어쓰기를 차단합니다. 스레드를 병합하려면 명시적으로 다시 가져오세요.
library-save-sidecars = 편집 내용 및 메타데이터를 사이드카에 저장
library-status-edits-back = 편집 내용이 돌아왔습니다. 기록에서 실행 취소할 수 있습니다
library-status-feedback-busy = Lumenark이(가) Hub에 요청 중입니다. 잠시 후 다시 시도하세요
library-status-feedback-connect-hub = 먼저 설정의 협업 페이지에서 Hub에 연결하세요
library-status-feedback-hidden = 방문자가 더 이상 보지 않습니다
library-status-feedback-new = 갤러리에 새 댓글 또는 평가 { $count }개
library-status-feedback-one-new = 갤러리에 새 댓글 또는 평가 하나
library-status-feedback-shown = 방문자가 다시 봅니다
library-status-received-changes = "{ $name }"에서 사진 { $count }장의 변경 사항을 받음
library-status-reimport = 메타데이터: { $replaced }개 다시 가져옴{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }사이드카 없음 { $without }개
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }제거된 사본에 속한 편집 내용 없음 { $orphaned }개
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }외부 현상 매핑 { $developed }개
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }댓글을 가져오지 않음 { $comments }개
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }실패 { $failed }개
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-removed-for-everyone = 누군가 모두를 위해 사진 { $count }장을(를) 제거했습니다. 파일은 휴지통에 있습니다
library-status-removed-from-library = 라이브러리에서 사진 { $count }장 제거됨
library-status-saving-sidecars = 사이드카 저장 중…
library-status-sidecars-not-written = 사이드카 { $count }개 쓰지 않음, 설정 확인{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-saved = 사이드카: { $saved }개 저장됨{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }저장할 것 없음 { $empty }개
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }가상 사본에는 사이드카가 없어 저장하지 않음 { $copies }개
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }다른 메타데이터를 덮어쓰지 않음 { $unread }개
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }실패 { $failed }개
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = 다른 메타데이터가 있어 덮어쓰지 않은 사이드카 { $count }개, 설정 확인
library-status-trash = { $removed-kind ->
    [zero] 라이브러리에서 제거된 사진 없음
   *[nonzero] 사진 { $removed }장을(를) 휴지통으로 이동함
}{ $failed-kind ->
    [zero] { " (" }파일 { $files }개{ ")" }
   *[nonzero] { "; " }사진 { $failed }장 실패
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] 파일은 이동되었지만 라이브러리 새로 고침에 실패했습니다: { $technical-details }
        [recheck-photo-failed] 처리 전에 사진을 다시 확인할 수 없었습니다: { $technical-details }
        [changed-before-processing] 처리 전에 카탈로그 또는 파일이 변경되었습니다. 항목은 유지되었습니다. 휴지통 작업을 다시 시도하세요
        [catalog-changed-during-move] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 항목은 유지되었습니다. 더 이상 파일을 이동하지 않았습니다
        [recheck-catalog-failed] 파일을 이동하는 동안 카탈로그를 다시 확인할 수 없었습니다: { $technical-details }. 항목은 유지되었습니다. 더 이상 파일을 이동하지 않았습니다
        [move-failed] { $problem-path }을(를) 휴지통으로 이동할 수 없었습니다: { $technical-details }
        [catalog-changed-retry] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 항목은 유지되었습니다. 휴지통 작업을 다시 시도하세요
        [catalog-remove-failed] 파일은 휴지통으로 이동되었지만 카탈로그 항목 제거에 실패했습니다: { $technical-details }
        [same-file-as-companion] 원본과 동반 파일이 같은 파일입니다
        [compare-companion-failed] 원본과 동반 파일을 비교할 수 없었습니다: { $technical-details }
        [inspect-sidecars-failed] { $problem-path }의 사이드카를 검사할 수 없었습니다: { $technical-details }
        [sidecar-cataloged-as-photo] 사이드카 { $problem-path }이(가) 사진 { $problem-other }(으)로도 카탈로그에 있습니다
        [check-sidecar-cataloged-failed] 사이드카 { $problem-path }이(가) 카탈로그에 있는지 확인할 수 없었습니다: { $technical-details }
        [check-sidecar-ownership-failed] { $problem-path }의 사이드카 소유권을 확인할 수 없었습니다: { $technical-details }
        [sidecar-shared] 사이드카 { $problem-path }이(가) { $problem-other }에서도 사용됩니다. 공유하는 모든 사진을 선택하세요
        [file-shared] { $problem-path }이(가) { $problem-other }(카탈로그 ID { $problem-catalog-id })에서도 사용됩니다. 휴지통으로 이동하기 전에 모든 가상 사본 및 참조를 선택하세요
        [not-regular-file] { $problem-path }은(는) 일반 파일이 아닙니다
        [file-missing] { $problem-path }이(가) 없습니다
        [file-inaccessible] { $problem-path }에 접근할 수 없습니다: { $technical-details }
        [check-shared-failed] { $problem-path }이(가) 공유되는지 확인할 수 없었습니다: { $technical-details }
        [duplicate-path-in-plan] { $problem-path }에 삭제 계획에 두 개 이상의 경로가 있습니다. 영향을 받은 단위에 대해 파일이 이동되지 않았습니다
        [same-file-check-failed] { $problem-path }과(와) { $problem-other }이(가) 같은 파일인지 확인할 수 없었습니다: { $technical-details }. 영향을 받은 단위에 대해 파일이 이동되지 않았습니다
       *[raw] { $technical-details }
    }
}
library-stop-for-everybody = 모두를 위해
library-stop-for-everybody-hint = 다른 사람은 가진 것을 유지하지만 더 이상 변경 사항을 받지 않습니다.

trash-problem-text = 기술 세부 정보: { $problem-kind ->
    [refresh-failed] 파일은 이동되었지만 라이브러리 새로 고침에 실패했습니다: { $technical-details }
    [recheck-photo-failed] 처리 전에 사진을 다시 확인할 수 없었습니다: { $technical-details }
    [changed-before-processing] 처리 전에 카탈로그 또는 파일이 변경되었습니다. 항목은 유지되었습니다. 휴지통 작업을 다시 시도하세요
    [catalog-changed-during-move] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 항목은 유지되었습니다. 더 이상 파일을 이동하지 않았습니다
    [recheck-catalog-failed] 파일을 이동하는 동안 카탈로그를 다시 확인할 수 없었습니다: { $technical-details }. 항목은 유지되었습니다. 더 이상 파일을 이동하지 않았습니다
    [move-failed] { $problem-path }을(를) 휴지통으로 이동할 수 없었습니다: { $technical-details }
    [catalog-changed-retry] 파일을 이동하는 동안 카탈로그가 변경되었습니다. 항목은 유지되었습니다. 휴지통 작업을 다시 시도하세요
    [catalog-remove-failed] 파일은 휴지통으로 이동되었지만 카탈로그 항목 제거에 실패했습니다: { $technical-details }
    [same-file-as-companion] 원본과 동반 파일이 같은 파일입니다
    [compare-companion-failed] 원본과 동반 파일을 비교할 수 없었습니다: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }의 사이드카를 검사할 수 없었습니다: { $technical-details }
    [sidecar-cataloged-as-photo] 사이드카 { $problem-path }이(가) 사진 { $problem-other }(으)로도 카탈로그에 있습니다
    [check-sidecar-cataloged-failed] 사이드카 { $problem-path }이(가) 카탈로그에 있는지 확인할 수 없었습니다: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }의 사이드카 소유권을 확인할 수 없었습니다: { $technical-details }
    [sidecar-shared] 사이드카 { $problem-path }이(가) { $problem-other }에서도 사용됩니다. 공유하는 모든 사진을 선택하세요
    [file-shared] { $problem-path }이(가) { $problem-other }(카탈로그 ID { $problem-catalog-id })에서도 사용됩니다. 휴지통으로 이동하기 전에 모든 가상 사본 및 참조를 선택하세요
    [not-regular-file] { $problem-path }은(는) 일반 파일이 아닙니다
    [file-missing] { $problem-path }이(가) 없습니다
    [file-inaccessible] { $problem-path }에 접근할 수 없습니다: { $technical-details }
    [check-shared-failed] { $problem-path }이(가) 공유되는지 확인할 수 없었습니다: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }에 삭제 계획에 두 개 이상의 경로가 있습니다. 영향을 받은 단위에 대해 파일이 이동되지 않았습니다
    [same-file-check-failed] { $problem-path }과(와) { $problem-other }이(가) 같은 파일인지 확인할 수 없었습니다: { $technical-details }. 영향을 받은 단위에 대해 파일이 이동되지 않았습니다
   *[raw] { $technical-details }
}
