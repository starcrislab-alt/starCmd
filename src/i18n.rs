//! Zero-overhead static multi-language localization (KO / EN / JA / ZH)
//! with automatic Windows OS UI language detection (`GetUserDefaultUILanguage`).

use std::sync::atomic::{AtomicU8, Ordering};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LanguagePref {
    Auto,
    Ko,
    En,
    Ja,
    Zh,
}

impl Default for LanguagePref {
    fn default() -> Self {
        Self::Auto
    }
}

impl LanguagePref {
    pub fn as_str(self) -> &'static str {
        match self {
            LanguagePref::Auto => "auto",
            LanguagePref::Ko => "ko",
            LanguagePref::En => "en",
            LanguagePref::Ja => "ja",
            LanguagePref::Zh => "zh",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "ko" | "kr" | "korean" => LanguagePref::Ko,
            "en" | "english" => LanguagePref::En,
            "ja" | "jp" | "japanese" => LanguagePref::Ja,
            "zh" | "cn" | "chinese" => LanguagePref::Zh,
            _ => LanguagePref::Auto,
        }
    }

    pub fn resolve(self) -> Lang {
        match self {
            LanguagePref::Auto => detect_system_lang(),
            LanguagePref::Ko => Lang::Ko,
            LanguagePref::En => Lang::En,
            LanguagePref::Ja => Lang::Ja,
            LanguagePref::Zh => Lang::Zh,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    Ko = 0,
    En = 1,
    Ja = 2,
    Zh = 3,
}

static ACTIVE_LANG: AtomicU8 = AtomicU8::new(Lang::En as u8);

/// Detect active Windows OS UI language via `GetUserDefaultUILanguage`.
pub fn detect_system_lang() -> Lang {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x03FF;
    match primary {
        0x12 => Lang::Ko, // LANG_KOREAN
        0x11 => Lang::Ja, // LANG_JAPANESE
        0x04 => Lang::Zh, // LANG_CHINESE
        _ => Lang::En,
    }
}

pub fn apply_language_pref(pref: LanguagePref) -> Lang {
    let resolved = pref.resolve();
    ACTIVE_LANG.store(resolved as u8, Ordering::Relaxed);
    resolved
}

pub fn current_lang() -> Lang {
    match ACTIVE_LANG.load(Ordering::Relaxed) {
        0 => Lang::Ko,
        2 => Lang::Ja,
        3 => Lang::Zh,
        _ => Lang::En,
    }
}

pub fn tr() -> &'static Strings {
    match current_lang() {
        Lang::Ko => &KO,
        Lang::En => &EN,
        Lang::Ja => &JA,
        Lang::Zh => &ZH,
    }
}

pub struct Strings {
    pub app_title: &'static str,

    // Top menu bar
    pub menu_file: &'static str,
    pub menu_tab: &'static str,
    pub menu_view: &'static str,
    pub menu_bookmarks: &'static str,
    pub menu_settings: &'static str,
    pub menu_help: &'static str,

    // File menu
    pub mi_view: &'static str,
    pub mi_edit: &'static str,
    pub mi_copy: &'static str,
    pub mi_move: &'static str,
    pub mi_rename: &'static str,
    pub mi_mkdir: &'static str,
    pub mi_del_recycle: &'static str,
    pub mi_del_perm: &'static str,
    pub mi_search: &'static str,
    pub mi_exit: &'static str,

    // Tab menu
    pub mi_tab_new: &'static str,
    pub mi_tab_close: &'static str,
    pub mi_tab_lock: &'static str,
    pub mi_tab_close_others: &'static str,

    // View menu
    pub mi_view_mode_list: &'static str,
    pub mi_view_mode_details: &'static str,
    pub mi_view_mode_thumbs: &'static str,
    pub mi_view_tree: &'static str,
    pub mi_view_calc_size: &'static str,
    pub mi_view_hidden: &'static str,
    pub mi_view_swap: &'static str,
    pub mi_view_sync: &'static str,
    pub mi_view_refresh: &'static str,

    // Bookmarks menu
    pub mi_bm_add: &'static str,
    pub mi_bm_manage: &'static str,

    // Settings menu
    pub mi_set_dialog: &'static str,
    pub mi_set_drive_single: &'static str,
    pub mi_set_drive_both: &'static str,
    pub mi_set_ctx_app: &'static str,
    pub mi_set_ctx_win: &'static str,
    pub mi_set_lang: &'static str,
    pub mi_lang_auto: &'static str,
    pub mi_set_open_ini: &'static str,

    // Help menu
    pub mi_help_keys: &'static str,
    pub mi_help_about: &'static str,

    // Toolbar / pane header buttons
    pub btn_view_list: &'static str,
    pub btn_view_details: &'static str,
    pub btn_view_thumbs: &'static str,
    pub btn_tree_on: &'static str,
    pub btn_tree_off: &'static str,
    pub btn_calc_on: &'static str,
    pub btn_calc_off: &'static str,
    pub lbl_free: &'static str,
    pub lbl_filter: &'static str,

    // Columns
    pub col_name: &'static str,
    pub col_ext: &'static str,
    pub col_size: &'static str,
    pub col_date: &'static str,
    pub col_attr: &'static str,
    pub tag_tree: &'static str,
    pub tag_zip: &'static str,

    // Status bar
    pub st_selected: &'static str,
    pub st_files: &'static str,
    pub st_folders: &'static str,
    pub st_total: &'static str,
    pub st_items_unit: &'static str,

    // F-Key bar
    pub fkey_view: &'static str,
    pub fkey_edit: &'static str,
    pub fkey_copy: &'static str,
    pub fkey_move: &'static str,
    pub fkey_mkdir: &'static str,
    pub fkey_delete: &'static str,
    pub fkey_search: &'static str,
    pub fkey_newtab: &'static str,

    // Tab context menu
    pub tcm_new: &'static str,
    pub tcm_dup: &'static str,
    pub tcm_lock: &'static str,
    pub tcm_go_home: &'static str,
    pub tcm_rename: &'static str,
    pub tcm_open_opp: &'static str,
    pub tcm_close: &'static str,
    pub tcm_close_others: &'static str,

    // File list context menu
    pub lcm_open: &'static str,
    pub lcm_go_folder: &'static str,
    pub lcm_open_new_tab: &'static str,
    pub lcm_open_opp: &'static str,
    pub lcm_view: &'static str,
    pub lcm_edit: &'static str,
    pub lcm_copy: &'static str,
    pub lcm_extract: &'static str,
    pub lcm_move: &'static str,
    pub lcm_rename: &'static str,
    pub lcm_del_recycle: &'static str,
    pub lcm_del_perm: &'static str,
    pub lcm_copy_path: &'static str,
    pub lcm_copy_name: &'static str,
    pub lcm_props: &'static str,
    pub lcm_mkdir: &'static str,
    pub lcm_calc_all: &'static str,
    pub lcm_explorer: &'static str,
    pub lcm_terminal: &'static str,

    // Dialog buttons & common
    pub ok: &'static str,
    pub save: &'static str,
    pub cancel: &'static str,
    pub close: &'static str,
    pub delete: &'static str,
    pub go: &'static str,
    pub add_cur_folder: &'static str,
    pub preparing: &'static str,
    pub err_folder_open: &'static str,
    pub err_path_not_found: &'static str,
    pub err_zip_readonly: &'static str,

    // Operations dialogs
    pub dlg_copy_title: &'static str,
    pub dlg_extract_title: &'static str,
    pub dlg_move_title: &'static str,
    pub dlg_rename_title: &'static str,
    pub dlg_mkdir_title: &'static str,
    pub dlg_del_recycle_title: &'static str,
    pub dlg_del_perm_title: &'static str,
    pub dlg_locked_tab_title: &'static str,
    pub dlg_locked_tab_msg: &'static str,
    pub dlg_tab_rename_title: &'static str,
    pub dlg_tab_rename_prompt: &'static str,
    pub dlg_bm_add_title: &'static str,
    pub dlg_bm_mgr_title: &'static str,
    pub dlg_pat_sel_title: &'static str,
    pub dlg_pat_unsel_title: &'static str,
    pub dlg_pat_prompt: &'static str,
    pub dlg_mkdir_prompt: &'static str,
    pub dlg_rename_prompt_prefix: &'static str,
    pub dlg_copy_single: &'static str,
    pub dlg_copy_multi: &'static str,
    pub dlg_move_single: &'static str,
    pub dlg_move_multi: &'static str,
    pub dlg_extract_single: &'static str,
    pub dlg_extract_multi: &'static str,
    pub dlg_del_recycle_confirm: &'static str,
    pub dlg_del_perm_confirm: &'static str,
    pub prog_copy: &'static str,
    pub prog_move: &'static str,
    pub prog_recycle: &'static str,
    pub prog_perm: &'static str,
    pub prog_items: &'static str,

    // Viewer
    pub viewer_prefix: &'static str,
    pub viewer_toggle_hex: &'static str,
    pub viewer_close: &'static str,
    pub viewer_mode_hex: &'static str,
    pub viewer_mode_text: &'static str,
    pub viewer_size: &'static str,

    // Search dialog
    pub srch_title: &'static str,
    pub srch_folder: &'static str,
    pub srch_pattern: &'static str,
    pub srch_content: &'static str,
    pub srch_subdirs: &'static str,
    pub srch_start: &'static str,
    pub srch_stop: &'static str,
    pub srch_goto: &'static str,
    pub srch_hint: &'static str,
    pub srch_running: &'static str,
    pub srch_done_fmt: &'static str,
    pub srch_col_name: &'static str,
    pub srch_col_path: &'static str,

    // Settings dialog
    pub set_title: &'static str,
    pub set_grp_drive: &'static str,
    pub set_drive_single: &'static str,
    pub set_drive_both: &'static str,
    pub set_grp_ctx: &'static str,
    pub set_ctx_app: &'static str,
    pub set_ctx_win: &'static str,
    pub set_grp_opts: &'static str,
    pub set_opt_hidden: &'static str,
    pub set_opt_calc: &'static str,
    pub set_opt_save_exit: &'static str,
    pub set_grp_lang: &'static str,
    pub set_grp_editor: &'static str,
    pub set_ini_label: &'static str,

    // Help text
    pub help_keys_title: &'static str,
    pub help_keys_body: &'static str,
    pub help_about_title: &'static str,
    pub help_about_desc: &'static str,

    // Default bookmark names
    pub bm_c_drive: &'static str,
    pub bm_user_home: &'static str,
}

static KO: Strings = Strings {
    app_title: "starCmd — 초고속 듀얼 패널 파일 관리자",

    menu_file: "파일(&F)",
    menu_tab: "탭(&T)",
    menu_view: "보기(&V)",
    menu_bookmarks: "즐겨찾기(&B)",
    menu_settings: "설정(&S)",
    menu_help: "도움말(&H)",

    mi_view: "파일 보기 (&V)\tF3",
    mi_edit: "편집 (&E)\tF4",
    mi_copy: "복사 / 압축 풀기 (&C)\tF5",
    mi_move: "이동 (&M)\tF6",
    mi_rename: "이름 변경 (&R)\tShift+F6",
    mi_mkdir: "새 폴더 (&N)\tF7",
    mi_del_recycle: "휴지통으로 삭제 (&D)\tF8",
    mi_del_perm: "영구 삭제\tShift+F8",
    mi_search: "하위 폴더 병렬 검색 (&S)\tAlt+F7",
    mi_exit: "종료 (&X)\tAlt+F4",

    mi_tab_new: "새 탭 열기\tCtrl+T",
    mi_tab_close: "현재 탭 닫기\tCtrl+W",
    mi_tab_lock: "현재 탭 잠금 / 해제",
    mi_tab_close_others: "다른 탭 모두 닫기",

    mi_view_mode_list: "이름만 보기 (여러 셀)\tCtrl+1",
    mi_view_mode_details: "리스트 표시 (자세히)\tCtrl+2",
    mi_view_mode_thumbs: "썸네일 보기 (이미지)\tCtrl+3",
    mi_view_tree: "트리 보기 (폴더 계층)",
    mi_view_calc_size: "용량 계산 (트리 하위 폴더 용량 포함)",
    mi_view_hidden: "숨김/시스템 파일 표시\tCtrl+H",
    mi_view_swap: "좌/우 패널 교환\tCtrl+U",
    mi_view_sync: "반대편 패널 동일 경로로",
    mi_view_refresh: "새로고침\tF2",

    mi_bm_add: "★ 현재 폴더 즐겨찾기 추가",
    mi_bm_manage: "⚙ 즐겨찾기 관리...\tCtrl+D",

    mi_set_dialog: "⚙ 환경 설정... (&O)",
    mi_set_drive_single: "드라이브 버튼: 한쪽 (상단 공용)",
    mi_set_drive_both: "드라이브 버튼: 양쪽 (좌/우 각각)",
    mi_set_ctx_app: "우클릭 메뉴: 프로그램 메뉴",
    mi_set_ctx_win: "우클릭 메뉴: Windows 기본 메뉴",
    mi_set_lang: "언어 (Language)",
    mi_lang_auto: "시스템 언어 (자동)",
    mi_set_open_ini: "starCmd.ini 설정 파일 열기",

    mi_help_keys: "단축키 안내",
    mi_help_about: "starCmd 정보...",

    btn_view_list: "이름",
    btn_view_details: "목록",
    btn_view_thumbs: "썸네일",
    btn_tree_on: "트리:ON",
    btn_tree_off: "트리",
    btn_calc_on: "용량:ON",
    btn_calc_off: "용량",
    lbl_free: "여유",
    lbl_filter: "필터:",

    col_name: "이름",
    col_ext: "확장자",
    col_size: "크기",
    col_date: "수정일시",
    col_attr: "속성",
    tag_tree: " [트리]",
    tag_zip: " [ZIP]",

    st_selected: "선택",
    st_files: "파일",
    st_folders: "폴더",
    st_total: "총",
    st_items_unit: "개",

    fkey_view: "보기",
    fkey_edit: "편집",
    fkey_copy: "복사",
    fkey_move: "이동",
    fkey_mkdir: "새폴더",
    fkey_delete: "삭제",
    fkey_search: "검색",
    fkey_newtab: "새탭",

    tcm_new: "새 탭 열기 (Ctrl+T)",
    tcm_dup: "현재 탭 복제",
    tcm_lock: "탭 잠금 (Lock)",
    tcm_go_home: "잠긴 탭 홈 폴더로 복귀",
    tcm_rename: "탭 이름 변경...",
    tcm_open_opp: "반대편 패널에 이 폴더 열기",
    tcm_close: "이 탭 닫기 (Ctrl+W)",
    tcm_close_others: "다른 탭 모두 닫기",

    lcm_open: "열기 / 실행 (Enter)",
    lcm_go_folder: "이 폴더로 이동 (트리 기준 변경)",
    lcm_open_new_tab: "새 탭에서 열기",
    lcm_open_opp: "반대편 패널에서 열기",
    lcm_view: "보기 (F3)",
    lcm_edit: "편집 (F4)",
    lcm_copy: "복사 (F5)",
    lcm_extract: "압축 풀기 (F5)",
    lcm_move: "이동 (F6)",
    lcm_rename: "이름 변경 (Shift+F6)",
    lcm_del_recycle: "휴지통으로 삭제 (F8)",
    lcm_del_perm: "영구 삭제 (Shift+F8)",
    lcm_copy_path: "전체 경로 복사 (Ctrl+C)",
    lcm_copy_name: "파일/폴더명 복사",
    lcm_props: "속성 (Alt+Enter)",
    lcm_mkdir: "새 폴더 만들기 (F7)",
    lcm_calc_all: "모든 폴더 용량 계산 (Alt+Shift+Enter)",
    lcm_explorer: "Windows 탐색기에서 열기",
    lcm_terminal: "여기서 PowerShell 열기",

    ok: "확인",
    save: "저장",
    cancel: "취소",
    close: "닫기",
    delete: "삭제",
    go: "이동",
    add_cur_folder: "현재 폴더 추가",
    preparing: "준비 중...",
    err_folder_open: "폴더 열기 오류",
    err_path_not_found: "폴더를 찾을 수 없습니다",
    err_zip_readonly: "ZIP 압축 파일 내부는 읽기 전용입니다.\nF5(복사)로 원하는 폴더에 압축을 풀 수 있습니다.",

    dlg_copy_title: "복사 (F5)",
    dlg_extract_title: "ZIP 압축 풀기 (F5)",
    dlg_move_title: "이동 (F6)",
    dlg_rename_title: "이름 변경 (Shift+F6)",
    dlg_mkdir_title: "새 폴더 만들기 (F7)",
    dlg_del_recycle_title: "휴지통으로 삭제 (F8)",
    dlg_del_perm_title: "영구 삭제 (Shift+F8)",
    dlg_locked_tab_title: "잠긴 탭 닫기",
    dlg_locked_tab_msg: "이 탭은 잠겨 있습니다. 정말로 닫으시겠습니까?",
    dlg_tab_rename_title: "탭 이름 변경",
    dlg_tab_rename_prompt: "사용자 지정 탭 이름 (비우면 폴더명으로 복원):",
    dlg_bm_add_title: "즐겨찾기 추가",
    dlg_bm_mgr_title: "즐겨찾기 관리 (Ctrl+D)",
    dlg_pat_sel_title: "패턴 선택 (Num +)",
    dlg_pat_unsel_title: "패턴 선택 해제 (Num -)",
    dlg_pat_prompt: "와일드카드 패턴을 입력하세요 (예: *.rs, *.txt, *test*):",
    dlg_mkdir_prompt: "만들 폴더 이름을 입력하세요 (예: 새폴더 또는 a\\b):",
    dlg_rename_prompt_prefix: "새 이름을 입력하세요:",
    dlg_copy_single: "항목을 다음 경로로 복사:",
    dlg_copy_multi: "선택한 항목을 다음 경로로 복사:",
    dlg_move_single: "항목을 다음 경로로 이동:",
    dlg_move_multi: "선택한 항목을 다음 경로로 이동:",
    dlg_extract_single: "항목을 다음 경로로 압축 풀기:",
    dlg_extract_multi: "선택한 항목을 다음 경로로 압축 풀기:",
    dlg_del_recycle_confirm: "휴지통으로 이동하시겠습니까?",
    dlg_del_perm_confirm: "영구적으로 삭제하시겠습니까?\n(휴지통으로 이동되지 않으며 복구할 수 없습니다!)",
    prog_copy: "파일 복사 중...",
    prog_move: "파일 이동 중...",
    prog_recycle: "휴지통으로 삭제 중...",
    prog_perm: "영구 삭제 중...",
    prog_items: "항목",

    viewer_prefix: "F3 보기",
    viewer_toggle_hex: "Hex / 텍스트 전환",
    viewer_close: "닫기 (Esc)",
    viewer_mode_hex: "HEX 모드",
    viewer_mode_text: "텍스트 모드",
    viewer_size: "크기",

    srch_title: "하위 폴더 고속 병렬 검색 (Alt+F7)",
    srch_folder: "검색 폴더:",
    srch_pattern: "파일명 패턴:",
    srch_content: "내용 검색:",
    srch_subdirs: "하위 폴더 포함",
    srch_start: "검색 시작",
    srch_stop: "중지",
    srch_goto: "해당 폴더로 이동",
    srch_hint: "패턴 예: *.rs, *report*, config (멀티스레드 병렬 검색)",
    srch_running: "병렬 검색 중...",
    srch_done_fmt: "검색 완료",
    srch_col_name: "파일명",
    srch_col_path: "경로",

    set_title: "starCmd 환경 설정",
    set_grp_drive: "드라이브 버튼 표시 위치",
    set_drive_single: "한쪽 표시 (상단 공용 드라이브 바 — 활성 패널 전환)",
    set_drive_both: "양쪽 표시 (좌/우 패널 상단에 각각 독립 드라이브 바 표시)",
    set_grp_ctx: "마우스 우클릭 메뉴 방식",
    set_ctx_app: "프로그램 메뉴 (starCmd 전용 빠른 컨텍스트 메뉴)",
    set_ctx_win: "Windows 기본 우클릭 메뉴 (탐색기 쉘 확장 메뉴)",
    set_grp_opts: "표시 및 동작 옵션",
    set_opt_hidden: "숨김 및 시스템 파일 표시 (Ctrl+H)",
    set_opt_calc: "용량 계산 활성화 (트리 보기 시 하위 폴더 용량 함께 표시)",
    set_opt_save_exit: "종료 시 현재 탭·경로·창 크기 자동 저장",
    set_grp_lang: "표시 언어 (Language)",
    set_grp_editor: "기본 편집기 (F4)",
    set_ini_label: "설정 저장 파일:",

    help_keys_title: "starCmd 주요 단축키",
    help_keys_body: "Tab: 좌/우 패널 전환\n\
Enter: 열기/실행 (ZIP 파일 내부 탐색, 트리 모드 펼치기/접기)\n\
→ / ←: 트리 모드 폴더 펼치기 / 접기\n\
Backspace: 상위 폴더 (ZIP 루트에서 나가기)\n\
Space / Insert: 항목 선택 (Space 시 폴더 용량 계산)\n\
F3 보기 | F4 편집 | F5 복사·압축풀기 | F6 이동 | Shift+F6 이름변경\n\
F7 새 폴더 | F8 삭제 | Shift+F8 영구 삭제\n\
Ctrl+T 새 탭 | Ctrl+W 탭 닫기 | Ctrl+Tab 탭 전환\n\
Ctrl+L 주소창 | Ctrl+S 빠른 필터 | Ctrl+D 즐겨찾기\n\
Ctrl+H 숨김 파일 | Ctrl+U 좌우 교환 | Alt+F7 병렬 검색\n\
Alt+Shift+Enter 모든 폴더 용량 계산",
    help_about_title: "starCmd 정보",
    help_about_desc: "starCmd v1.0.0\n초고속 Rust + Win32 네이티브 듀얼 패널 파일 관리자",

    bm_c_drive: "C: 드라이브",
    bm_user_home: "사용자 홈",
};

static EN: Strings = Strings {
    app_title: "starCmd — Ultra-Fast Dual-Pane File Manager",

    menu_file: "&File",
    menu_tab: "&Tabs",
    menu_view: "&View",
    menu_bookmarks: "&Bookmarks",
    menu_settings: "&Settings",
    menu_help: "&Help",

    mi_view: "&View File\tF3",
    mi_edit: "&Edit\tF4",
    mi_copy: "&Copy / Extract\tF5",
    mi_move: "&Move\tF6",
    mi_rename: "&Rename\tShift+F6",
    mi_mkdir: "&New Folder\tF7",
    mi_del_recycle: "&Delete to Recycle Bin\tF8",
    mi_del_perm: "Permanent Delete\tShift+F8",
    mi_search: "&Parallel Subfolder Search\tAlt+F7",
    mi_exit: "E&xit\tAlt+F4",

    mi_tab_new: "New Tab\tCtrl+T",
    mi_tab_close: "Close Current Tab\tCtrl+W",
    mi_tab_lock: "Lock / Unlock Current Tab",
    mi_tab_close_others: "Close Other Tabs",

    mi_view_mode_list: "Names Only (Multi-Column)\tCtrl+1",
    mi_view_mode_details: "Details List\tCtrl+2",
    mi_view_mode_thumbs: "Thumbnails (Images)\tCtrl+3",
    mi_view_tree: "Tree View (Hierarchy)",
    mi_view_calc_size: "Calculate Folder Sizes (incl. Tree Subfolders)",
    mi_view_hidden: "Show Hidden & System Files\tCtrl+H",
    mi_view_swap: "Swap Left / Right Panes\tCtrl+U",
    mi_view_sync: "Sync Opposite Pane to Current Path",
    mi_view_refresh: "Refresh\tF2",

    mi_bm_add: "★ Add Current Folder to Bookmarks",
    mi_bm_manage: "⚙ Manage Bookmarks...\tCtrl+D",

    mi_set_dialog: "⚙ Preferences... (&O)",
    mi_set_drive_single: "Drive Bar: Single (Shared Top Bar)",
    mi_set_drive_both: "Drive Bar: Both (Left & Right Panes)",
    mi_set_ctx_app: "Right-Click Menu: Program Menu",
    mi_set_ctx_win: "Right-Click Menu: Windows Shell Menu",
    mi_set_lang: "Language",
    mi_lang_auto: "System Default (Auto)",
    mi_set_open_ini: "Open starCmd.ini Configuration",

    mi_help_keys: "Keyboard Shortcuts",
    mi_help_about: "About starCmd...",

    btn_view_list: "Names",
    btn_view_details: "List",
    btn_view_thumbs: "Thumb",
    btn_tree_on: "Tree:ON",
    btn_tree_off: "Tree",
    btn_calc_on: "Size:ON",
    btn_calc_off: "Size",
    lbl_free: "Free",
    lbl_filter: "Filter:",

    col_name: "Name",
    col_ext: "Ext",
    col_size: "Size",
    col_date: "Modified",
    col_attr: "Attr",
    tag_tree: " [Tree]",
    tag_zip: " [ZIP]",

    st_selected: "Selected",
    st_files: "Files",
    st_folders: "Folders",
    st_total: "Total",
    st_items_unit: "",

    fkey_view: "View",
    fkey_edit: "Edit",
    fkey_copy: "Copy",
    fkey_move: "Move",
    fkey_mkdir: "MkDir",
    fkey_delete: "Delete",
    fkey_search: "Search",
    fkey_newtab: "NewTab",

    tcm_new: "New Tab (Ctrl+T)",
    tcm_dup: "Duplicate Tab",
    tcm_lock: "Lock Tab",
    tcm_go_home: "Return to Locked Root",
    tcm_rename: "Rename Tab...",
    tcm_open_opp: "Open in Opposite Pane",
    tcm_close: "Close Tab (Ctrl+W)",
    tcm_close_others: "Close Other Tabs",

    lcm_open: "Open / Execute (Enter)",
    lcm_go_folder: "Navigate into Folder",
    lcm_open_new_tab: "Open in New Tab",
    lcm_open_opp: "Open in Opposite Pane",
    lcm_view: "View (F3)",
    lcm_edit: "Edit (F4)",
    lcm_copy: "Copy (F5)",
    lcm_extract: "Extract (F5)",
    lcm_move: "Move (F6)",
    lcm_rename: "Rename (Shift+F6)",
    lcm_del_recycle: "Delete to Recycle Bin (F8)",
    lcm_del_perm: "Permanent Delete (Shift+F8)",
    lcm_copy_path: "Copy Full Path (Ctrl+C)",
    lcm_copy_name: "Copy Name",
    lcm_props: "Properties (Alt+Enter)",
    lcm_mkdir: "New Folder (F7)",
    lcm_calc_all: "Calculate All Folder Sizes (Alt+Shift+Enter)",
    lcm_explorer: "Open in Windows Explorer",
    lcm_terminal: "Open PowerShell Here",

    ok: "OK",
    save: "Save",
    cancel: "Cancel",
    close: "Close",
    delete: "Delete",
    go: "Go",
    add_cur_folder: "Add Current Folder",
    preparing: "Preparing...",
    err_folder_open: "Folder Open Error",
    err_path_not_found: "Folder not found",
    err_zip_readonly: "ZIP archive view is read-only.\nUse F5 (Copy) to extract items to a folder.",

    dlg_copy_title: "Copy (F5)",
    dlg_extract_title: "Extract from ZIP (F5)",
    dlg_move_title: "Move (F6)",
    dlg_rename_title: "Rename (Shift+F6)",
    dlg_mkdir_title: "New Folder (F7)",
    dlg_del_recycle_title: "Delete to Recycle Bin (F8)",
    dlg_del_perm_title: "Permanent Delete (Shift+F8)",
    dlg_locked_tab_title: "Close Locked Tab",
    dlg_locked_tab_msg: "This tab is locked. Close it anyway?",
    dlg_tab_rename_title: "Rename Tab",
    dlg_tab_rename_prompt: "Custom tab label (leave blank to restore folder name):",
    dlg_bm_add_title: "Add Bookmark",
    dlg_bm_mgr_title: "Bookmark Manager (Ctrl+D)",
    dlg_pat_sel_title: "Select by Pattern (Num +)",
    dlg_pat_unsel_title: "Deselect by Pattern (Num -)",
    dlg_pat_prompt: "Enter wildcard pattern (e.g. *.rs, *.txt, *test*):",
    dlg_mkdir_prompt: "Enter folder name (supports nested a\\b):",
    dlg_rename_prompt_prefix: "Enter new name:",
    dlg_copy_single: "Copy item to:",
    dlg_copy_multi: "Copy selected items to:",
    dlg_move_single: "Move item to:",
    dlg_move_multi: "Move selected items to:",
    dlg_extract_single: "Extract item to:",
    dlg_extract_multi: "Extract selected items to:",
    dlg_del_recycle_confirm: "Move to Recycle Bin?",
    dlg_del_perm_confirm: "Permanently delete?\n(Items cannot be recovered from Recycle Bin!)",
    prog_copy: "Copying files...",
    prog_move: "Moving files...",
    prog_recycle: "Moving to Recycle Bin...",
    prog_perm: "Deleting permanently...",
    prog_items: "Items",

    viewer_prefix: "F3 Viewer",
    viewer_toggle_hex: "Toggle Hex / Text",
    viewer_close: "Close (Esc)",
    viewer_mode_hex: "HEX Mode",
    viewer_mode_text: "Text Mode",
    viewer_size: "Size",

    srch_title: "Parallel Subfolder Search (Alt+F7)",
    srch_folder: "Search In:",
    srch_pattern: "Pattern:",
    srch_content: "Contains:",
    srch_subdirs: "Include Subfolders",
    srch_start: "Search",
    srch_stop: "Stop",
    srch_goto: "Go to Item",
    srch_hint: "Examples: *.rs, *report*, config (multi-threaded search)",
    srch_running: "Searching in parallel...",
    srch_done_fmt: "Done",
    srch_col_name: "Name",
    srch_col_path: "Path",

    set_title: "starCmd Preferences",
    set_grp_drive: "Drive Bar Position",
    set_drive_single: "Single (Shared top drive bar for active pane)",
    set_drive_both: "Both (Independent drive bars on Left & Right panes)",
    set_grp_ctx: "Right-Click Context Menu",
    set_ctx_app: "Program Menu (Fast built-in starCmd menu)",
    set_ctx_win: "Windows Context Menu (Native Explorer shell menu)",
    set_grp_opts: "Display & Behavior",
    set_opt_hidden: "Show hidden and system files (Ctrl+H)",
    set_opt_calc: "Calculate folder sizes (includes expanded subfolders in Tree View)",
    set_opt_save_exit: "Auto-save tabs, paths, and window state on exit",
    set_grp_lang: "UI Language",
    set_grp_editor: "Default Editor (F4)",
    set_ini_label: "Config INI:",

    help_keys_title: "starCmd Keyboard Shortcuts",
    help_keys_body: "Tab: Switch Left / Right pane\n\
Enter: Open / Execute (Browse inside ZIP, Toggle folder in Tree View)\n\
→ / ←: Expand / Collapse folder in Tree View\n\
Backspace: Parent folder (Exit ZIP root)\n\
Space / Insert: Mark item (Space calculates folder size)\n\
F3 View | F4 Edit | F5 Copy/Extract | F6 Move | Shift+F6 Rename\n\
F7 New Folder | F8 Delete | Shift+F8 Permanent Delete\n\
Ctrl+T New Tab | Ctrl+W Close Tab | Ctrl+Tab Switch Tab\n\
Ctrl+L Address Bar | Ctrl+S Quick Filter | Ctrl+D Bookmarks\n\
Ctrl+H Hidden Files | Ctrl+U Swap Panes | Alt+F7 Parallel Search\n\
Alt+Shift+Enter Calculate All Folder Sizes",
    help_about_title: "About starCmd",
    help_about_desc: "starCmd v1.0.0\nUltra-Fast Rust + Native Win32 Dual-Pane File Manager",

    bm_c_drive: "C: Drive",
    bm_user_home: "User Home",
};

static JA: Strings = Strings {
    app_title: "starCmd — 超高速デュアルペイン ファイルマネージャ",

    menu_file: "ファイル(&F)",
    menu_tab: "タブ(&T)",
    menu_view: "表示(&V)",
    menu_bookmarks: "ブックマーク(&B)",
    menu_settings: "設定(&S)",
    menu_help: "ヘルプ(&H)",

    mi_view: "ファイル表示 (&V)\tF3",
    mi_edit: "編集 (&E)\tF4",
    mi_copy: "コピー / 展開 (&C)\tF5",
    mi_move: "移動 (&M)\tF6",
    mi_rename: "名前変更 (&R)\tShift+F6",
    mi_mkdir: "新規フォルダ (&N)\tF7",
    mi_del_recycle: "ごみ箱へ削除 (&D)\tF8",
    mi_del_perm: "完全削除\tShift+F8",
    mi_search: "サブフォルダ並列検索 (&S)\tAlt+F7",
    mi_exit: "終了 (&X)\tAlt+F4",

    mi_tab_new: "新しいタブ\tCtrl+T",
    mi_tab_close: "現在のタブを閉じる\tCtrl+W",
    mi_tab_lock: "現在のタブをロック / 解除",
    mi_tab_close_others: "他のタブをすべて閉じる",

    mi_view_mode_list: "名前のみ表示 (複数列)\tCtrl+1",
    mi_view_mode_details: "詳細リスト表示\tCtrl+2",
    mi_view_mode_thumbs: "サムネイル表示 (画像)\tCtrl+3",
    mi_view_tree: "ツリー表示 (階層)",
    mi_view_calc_size: "フォルダ容量計算 (ツリー内サブフォルダ含む)",
    mi_view_hidden: "隠し・システムファイルを表示\tCtrl+H",
    mi_view_swap: "左右ペイン入替\tCtrl+U",
    mi_view_sync: "反対側ペインを同じフォルダに",
    mi_view_refresh: "更新\tF2",

    mi_bm_add: "★ 現在のフォルダをブックマーク追加",
    mi_bm_manage: "⚙ ブックマーク管理...\tCtrl+D",

    mi_set_dialog: "⚙ 環境設定... (&O)",
    mi_set_drive_single: "ドライブバー: 片側 (上部共有)",
    mi_set_drive_both: "ドライブバー: 両側 (左右個別)",
    mi_set_ctx_app: "右クリックメニュー: プログラムメニュー",
    mi_set_ctx_win: "右クリックメニュー: Windows標準メニュー",
    mi_set_lang: "言語 (Language)",
    mi_lang_auto: "システム言語 (自動)",
    mi_set_open_ini: "starCmd.ini 設定ファイルを開く",

    mi_help_keys: "ショートカット一覧",
    mi_help_about: "starCmd について...",

    btn_view_list: "名前",
    btn_view_details: "詳細",
    btn_view_thumbs: "画像",
    btn_tree_on: "ツリーON",
    btn_tree_off: "ツリー",
    btn_calc_on: "容量ON",
    btn_calc_off: "容量",
    lbl_free: "空き",
    lbl_filter: "絞込:",

    col_name: "名前",
    col_ext: "拡張子",
    col_size: "サイズ",
    col_date: "更新日時",
    col_attr: "属性",
    tag_tree: " [ツリー]",
    tag_zip: " [ZIP]",

    st_selected: "選択",
    st_files: "ファイル",
    st_folders: "フォルダ",
    st_total: "合計",
    st_items_unit: "件",

    fkey_view: "表示",
    fkey_edit: "編集",
    fkey_copy: "コピー",
    fkey_move: "移動",
    fkey_mkdir: "新規",
    fkey_delete: "削除",
    fkey_search: "検索",
    fkey_newtab: "新タブ",

    tcm_new: "新しいタブ (Ctrl+T)",
    tcm_dup: "タブを複製",
    tcm_lock: "タブをロック",
    tcm_go_home: "ロック元フォルダへ戻る",
    tcm_rename: "タブ名を変更...",
    tcm_open_opp: "反対側ペインで開く",
    tcm_close: "このタブを閉じる (Ctrl+W)",
    tcm_close_others: "他のタブをすべて閉じる",

    lcm_open: "開く / 実行 (Enter)",
    lcm_go_folder: "このフォルダへ移動",
    lcm_open_new_tab: "新しいタブで開く",
    lcm_open_opp: "反対側ペインで開く",
    lcm_view: "表示 (F3)",
    lcm_edit: "編集 (F4)",
    lcm_copy: "コピー (F5)",
    lcm_extract: "展開 (F5)",
    lcm_move: "移動 (F6)",
    lcm_rename: "名前変更 (Shift+F6)",
    lcm_del_recycle: "ごみ箱へ削除 (F8)",
    lcm_del_perm: "完全削除 (Shift+F8)",
    lcm_copy_path: "フルパスをコピー (Ctrl+C)",
    lcm_copy_name: "ファイル名をコピー",
    lcm_props: "プロパティ (Alt+Enter)",
    lcm_mkdir: "新規フォルダ (F7)",
    lcm_calc_all: "全フォルダ容量計算 (Alt+Shift+Enter)",
    lcm_explorer: "エクスプローラーで開く",
    lcm_terminal: "ここでPowerShellを開く",

    ok: "OK",
    save: "保存",
    cancel: "キャンセル",
    close: "閉じる",
    delete: "削除",
    go: "移動",
    add_cur_folder: "現在フォルダを追加",
    preparing: "準備中...",
    err_folder_open: "フォルダエラー",
    err_path_not_found: "フォルダが見つかりません",
    err_zip_readonly: "ZIPアーカイブ内は読み取り専用です。\nF5(コピー)で任意のフォルダへ展開できます。",

    dlg_copy_title: "コピー (F5)",
    dlg_extract_title: "ZIP展開 (F5)",
    dlg_move_title: "移動 (F6)",
    dlg_rename_title: "名前変更 (Shift+F6)",
    dlg_mkdir_title: "新規フォルダ (F7)",
    dlg_del_recycle_title: "ごみ箱へ削除 (F8)",
    dlg_del_perm_title: "完全削除 (Shift+F8)",
    dlg_locked_tab_title: "ロックタブを閉じる",
    dlg_locked_tab_msg: "このタブはロックされています。本当に閉じますか？",
    dlg_tab_rename_title: "タブ名変更",
    dlg_tab_rename_prompt: "カスタムタブ名 (空欄でフォルダ名に戻す):",
    dlg_bm_add_title: "ブックマーク追加",
    dlg_bm_mgr_title: "ブックマーク管理 (Ctrl+D)",
    dlg_pat_sel_title: "パターン選択 (Num +)",
    dlg_pat_unsel_title: "パターン選択解除 (Num -)",
    dlg_pat_prompt: "ワイルドカードを入力 (例: *.rs, *.txt):",
    dlg_mkdir_prompt: "フォルダ名を入力 (例: new_dir または a\\b):",
    dlg_rename_prompt_prefix: "新しい名前を入力:",
    dlg_copy_single: "コピー先:",
    dlg_copy_multi: "選択項目をコピー:",
    dlg_move_single: "移動先:",
    dlg_move_multi: "選択項目を移動:",
    dlg_extract_single: "展開先:",
    dlg_extract_multi: "選択項目を展開:",
    dlg_del_recycle_confirm: "ごみ箱へ移動しますか？",
    dlg_del_perm_confirm: "完全に削除しますか？\n(ごみ箱に移動されず復元できません！)",
    prog_copy: "コピー中...",
    prog_move: "移動中...",
    prog_recycle: "ごみ箱へ移動中...",
    prog_perm: "完全削除中...",
    prog_items: "項目",

    viewer_prefix: "F3 ビューア",
    viewer_toggle_hex: "Hex / テキスト切替",
    viewer_close: "閉じる (Esc)",
    viewer_mode_hex: "HEX モード",
    viewer_mode_text: "テキスト モード",
    viewer_size: "サイズ",

    srch_title: "サブフォルダ高速並列検索 (Alt+F7)",
    srch_folder: "検索先:",
    srch_pattern: "パターン:",
    srch_content: "内容検索:",
    srch_subdirs: "サブフォルダを含む",
    srch_start: "検索開始",
    srch_stop: "停止",
    srch_goto: "場所へ移動",
    srch_hint: "例: *.rs, *report*, config (マルチスレッド並列検索)",
    srch_running: "並列検索中...",
    srch_done_fmt: "検索完了",
    srch_col_name: "ファイル名",
    srch_col_path: "パス",

    set_title: "starCmd 環境設定",
    set_grp_drive: "ドライブボタンの表示位置",
    set_drive_single: "片側表示 (上部共有ドライブバー)",
    set_drive_both: "両側表示 (左右ペイン上部に個別表示)",
    set_grp_ctx: "マウス右クリックメニュー",
    set_ctx_app: "プログラムメニュー (starCmd 専用高速メニュー)",
    set_ctx_win: "Windows 標準右クリックメニュー (シェル拡張)",
    set_grp_opts: "表示・動作オプション",
    set_opt_hidden: "隠し・システムファイルを表示 (Ctrl+H)",
    set_opt_calc: "容量計算を有効化 (ツリー表示時にサブフォルダ容量も表示)",
    set_opt_save_exit: "終了時にタブ・パス・ウィンドウ状態を自動保存",
    set_grp_lang: "表示言語 (Language)",
    set_grp_editor: "既定のエディタ (F4)",
    set_ini_label: "設定ファイル:",

    help_keys_title: "starCmd ショートカットキー",
    help_keys_body: "Tab: 左右ペイン切替\n\
Enter: 開く/実行 (ZIP内閲覧、ツリー展開/折畳)\n\
→ / ←: ツリーフォルダ展開 / 折畳\n\
Backspace: 親フォルダへ\n\
Space / Insert: 選択 (Spaceでフォルダ容量計算)\n\
F3 表示 | F4 編集 | F5 コピー・展開 | F6 移動 | Shift+F6 名前変更\n\
F7 新規フォルダ | F8 削除 | Shift+F8 完全削除\n\
Ctrl+T 新タブ | Ctrl+W 閉じる | Ctrl+Tab タブ切替\n\
Ctrl+L アドレス欄 | Ctrl+S フィルタ | Ctrl+D ブックマーク\n\
Ctrl+H 隠しファイル | Ctrl+U 左右入替 | Alt+F7 並列検索",
    help_about_title: "starCmd について",
    help_about_desc: "starCmd v1.0.0\n超高速 Rust + Win32 ネイティブ デュアルペイン ファイルマネージャ",

    bm_c_drive: "C: ドライブ",
    bm_user_home: "ユーザーホーム",
};

static ZH: Strings = Strings {
    app_title: "starCmd — 超高速双面板文件管理器",

    menu_file: "文件(&F)",
    menu_tab: "标签页(&T)",
    menu_view: "视图(&V)",
    menu_bookmarks: "书签(&B)",
    menu_settings: "设置(&S)",
    menu_help: "帮助(&H)",

    mi_view: "查看文件 (&V)\tF3",
    mi_edit: "编辑 (&E)\tF4",
    mi_copy: "复制 / 解压 (&C)\tF5",
    mi_move: "移动 (&M)\tF6",
    mi_rename: "重命名 (&R)\tShift+F6",
    mi_mkdir: "新建文件夹 (&N)\tF7",
    mi_del_recycle: "删除到回收站 (&D)\tF8",
    mi_del_perm: "永久删除\tShift+F8",
    mi_search: "子文件夹并行搜索 (&S)\tAlt+F7",
    mi_exit: "退出 (&X)\tAlt+F4",

    mi_tab_new: "新建标签页\tCtrl+T",
    mi_tab_close: "关闭当前标签页\tCtrl+W",
    mi_tab_lock: "锁定 / 解锁当前标签页",
    mi_tab_close_others: "关闭其他标签页",

    mi_view_mode_list: "仅显示名称 (多列)\tCtrl+1",
    mi_view_mode_details: "详细列表视图\tCtrl+2",
    mi_view_mode_thumbs: "缩略图视图 (图片)\tCtrl+3",
    mi_view_tree: "树形视图 (层级)",
    mi_view_calc_size: "计算文件夹大小 (含树形子文件夹)",
    mi_view_hidden: "显示隐藏和系统文件\tCtrl+H",
    mi_view_swap: "交换左右面板\tCtrl+U",
    mi_view_sync: "同步对面面板路径",
    mi_view_refresh: "刷新\tF2",

    mi_bm_add: "★ 添加当前文件夹到书签",
    mi_bm_manage: "⚙ 管理书签...\tCtrl+D",

    mi_set_dialog: "⚙ 首选项设置... (&O)",
    mi_set_drive_single: "驱动器栏: 单侧 (顶部共用)",
    mi_set_drive_both: "驱动器栏: 双侧 (左右面板独立)",
    mi_set_ctx_app: "右键菜单: 程序菜单",
    mi_set_ctx_win: "右键菜单: Windows 系统菜单",
    mi_set_lang: "语言 (Language)",
    mi_lang_auto: "系统默认语言 (自动)",
    mi_set_open_ini: "打开 starCmd.ini 配置文件",

    mi_help_keys: "快捷键说明",
    mi_help_about: "关于 starCmd...",

    btn_view_list: "名称",
    btn_view_details: "列表",
    btn_view_thumbs: "缩略",
    btn_tree_on: "树形开",
    btn_tree_off: "树形",
    btn_calc_on: "容量开",
    btn_calc_off: "容量",
    lbl_free: "可用",
    lbl_filter: "筛选:",

    col_name: "名称",
    col_ext: "扩展名",
    col_size: "大小",
    col_date: "修改时间",
    col_attr: "属性",
    tag_tree: " [树形]",
    tag_zip: " [ZIP]",

    st_selected: "已选",
    st_files: "文件",
    st_folders: "文件夹",
    st_total: "总计",
    st_items_unit: "项",

    fkey_view: "查看",
    fkey_edit: "编辑",
    fkey_copy: "复制",
    fkey_move: "移动",
    fkey_mkdir: "新建",
    fkey_delete: "删除",
    fkey_search: "搜索",
    fkey_newtab: "新标签",

    tcm_new: "新建标签页 (Ctrl+T)",
    tcm_dup: "复制标签页",
    tcm_lock: "锁定标签页",
    tcm_go_home: "返回锁定根目录",
    tcm_rename: "重命名标签页...",
    tcm_open_opp: "在对面面板打开",
    tcm_close: "关闭此标签页 (Ctrl+W)",
    tcm_close_others: "关闭其他标签页",

    lcm_open: "打开 / 运行 (Enter)",
    lcm_go_folder: "进入此文件夹",
    lcm_open_new_tab: "在新标签页打开",
    lcm_open_opp: "在对面面板打开",
    lcm_view: "查看 (F3)",
    lcm_edit: "编辑 (F4)",
    lcm_copy: "复制 (F5)",
    lcm_extract: "解压 (F5)",
    lcm_move: "移动 (F6)",
    lcm_rename: "重命名 (Shift+F6)",
    lcm_del_recycle: "删除到回收站 (F8)",
    lcm_del_perm: "永久删除 (Shift+F8)",
    lcm_copy_path: "复制完整路径 (Ctrl+C)",
    lcm_copy_name: "复制名称",
    lcm_props: "属性 (Alt+Enter)",
    lcm_mkdir: "新建文件夹 (F7)",
    lcm_calc_all: "计算所有文件夹大小 (Alt+Shift+Enter)",
    lcm_explorer: "在资源管理器中打开",
    lcm_terminal: "在此处打开 PowerShell",

    ok: "确定",
    save: "保存",
    cancel: "取消",
    close: "关闭",
    delete: "删除",
    go: "前往",
    add_cur_folder: "添加当前文件夹",
    preparing: "准备中...",
    err_folder_open: "打开文件夹错误",
    err_path_not_found: "找不到文件夹",
    err_zip_readonly: "ZIP 压缩包视图为只读模式。\n请按 F5 (复制) 解压到目标文件夹。",

    dlg_copy_title: "复制 (F5)",
    dlg_extract_title: "解压 ZIP (F5)",
    dlg_move_title: "移动 (F6)",
    dlg_rename_title: "重命名 (Shift+F6)",
    dlg_mkdir_title: "新建文件夹 (F7)",
    dlg_del_recycle_title: "删除到回收站 (F8)",
    dlg_del_perm_title: "永久删除 (Shift+F8)",
    dlg_locked_tab_title: "关闭锁定标签页",
    dlg_locked_tab_msg: "此标签页已锁定，确定要关闭吗？",
    dlg_tab_rename_title: "重命名标签页",
    dlg_tab_rename_prompt: "自定义标签名称 (留空则恢复文件夹名):",
    dlg_bm_add_title: "添加书签",
    dlg_bm_mgr_title: "书签管理 (Ctrl+D)",
    dlg_pat_sel_title: "按模式选择 (Num +)",
    dlg_pat_unsel_title: "按模式取消选择 (Num -)",
    dlg_pat_prompt: "输入通配符模式 (如 *.rs, *.txt):",
    dlg_mkdir_prompt: "输入文件夹名称 (支持 a\\b 嵌套):",
    dlg_rename_prompt_prefix: "输入新名称:",
    dlg_copy_single: "复制到:",
    dlg_copy_multi: "复制选中项到:",
    dlg_move_single: "移动到:",
    dlg_move_multi: "移动选中项到:",
    dlg_extract_single: "解压到:",
    dlg_extract_multi: "解压选中项到:",
    dlg_del_recycle_confirm: "确定移动到回收站吗？",
    dlg_del_perm_confirm: "确定永久删除吗？\n(删除后无法从回收站恢复！)",
    prog_copy: "正在复制...",
    prog_move: "正在移动...",
    prog_recycle: "正在移至回收站...",
    prog_perm: "正在永久删除...",
    prog_items: "项目",

    viewer_prefix: "F3 查看器",
    viewer_toggle_hex: "切换 Hex / 文本",
    viewer_close: "关闭 (Esc)",
    viewer_mode_hex: "HEX 模式",
    viewer_mode_text: "文本模式",
    viewer_size: "大小",

    srch_title: "子文件夹高速并行搜索 (Alt+F7)",
    srch_folder: "搜索路径:",
    srch_pattern: "文件名模式:",
    srch_content: "包含内容:",
    srch_subdirs: "包含子文件夹",
    srch_start: "开始搜索",
    srch_stop: "停止",
    srch_goto: "跳转到位置",
    srch_hint: "示例: *.rs, *report*, config (多线程并行搜索)",
    srch_running: "正在并行搜索...",
    srch_done_fmt: "搜索完成",
    srch_col_name: "文件名",
    srch_col_path: "路径",

    set_title: "starCmd 首选项设置",
    set_grp_drive: "驱动器按钮位置",
    set_drive_single: "单侧显示 (顶部共用驱动器栏)",
    set_drive_both: "双侧显示 (左右面板各自独立驱动器栏)",
    set_grp_ctx: "鼠标右键菜单方式",
    set_ctx_app: "程序菜单 (starCmd 专用快捷菜单)",
    set_ctx_win: "Windows 系统右键菜单 (资源管理器外壳菜单)",
    set_grp_opts: "显示与行为选项",
    set_opt_hidden: "显示隐藏和系统文件 (Ctrl+H)",
    set_opt_calc: "启用容量计算 (树形视图下同步显示子文件夹容量)",
    set_opt_save_exit: "退出时自动保存标签页、路径和窗口状态",
    set_grp_lang: "界面语言 (Language)",
    set_grp_editor: "默认编辑器 (F4)",
    set_ini_label: "配置文件:",

    help_keys_title: "starCmd 快捷键",
    help_keys_body: "Tab: 切换左右面板\n\
Enter: 打开/运行 (浏览 ZIP 内部、树形展开/折叠)\n\
→ / ←: 树形视图展开 / 折叠文件夹\n\
Backspace: 返回上级目录 (退出 ZIP)\n\
Space / Insert: 标记项目 (Space 计算文件夹大小)\n\
F3 查看 | F4 编辑 | F5 复制/解压 | F6 移动 | Shift+F6 重命名\n\
F7 新建文件夹 | F8 删除 | Shift+F8 永久删除\n\
Ctrl+T 新标签 | Ctrl+W 关闭标签 | Ctrl+Tab 切换标签\n\
Ctrl+L 地址栏 | Ctrl+S 快速筛选 | Ctrl+D 书签\n\
Ctrl+H 隐藏文件 | Ctrl+U 交换面板 | Alt+F7 并行搜索",
    help_about_title: "关于 starCmd",
    help_about_desc: "starCmd v1.0.0\n超高速 Rust + Win32 原生双面板文件管理器",

    bm_c_drive: "C: 驱动器",
    bm_user_home: "用户主目录",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i18n_switch_and_system_detect() {
        let _sys = detect_system_lang();
        apply_language_pref(LanguagePref::En);
        assert_eq!(tr().col_name, "Name");
        apply_language_pref(LanguagePref::Ko);
        assert_eq!(tr().col_name, "이름");
        apply_language_pref(LanguagePref::Ja);
        assert_eq!(tr().col_name, "名前");
        apply_language_pref(LanguagePref::Zh);
        assert_eq!(tr().col_name, "名称");
        apply_language_pref(LanguagePref::Auto);
    }
}
