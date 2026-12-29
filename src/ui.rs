use crate::config::{ini_path, load_session, save_session};
use crate::dialogs::{
    handle_modeless_key, run_file_op_with_progress, show_bookmark_manager, show_file_viewer,
    show_file_viewer_bytes, show_input_dialog, show_search_dialog, show_settings_dialog,
    WM_APP_NAVIGATE_TO,
};
use crate::fs_engine::{
    create_directory, get_disk_space, list_drives, read_directory_fast, read_directory_tree,
    rename_entry, DiskSpaceInfo, DriveInfo,
};
use crate::i18n::{apply_language_pref, tr, LanguagePref};
use crate::icons::IconCache;
use crate::model::{
    wildcard_match, AppSession, Bookmark, ContextMenuMode, DriveBarMode, PaneSide, SortColumn,
    TabState, UserSettings, ViewMode,
};
use crate::shell_menu::show_windows_context_menu;
use crate::thumb::{
    is_image_ext, spawn_thumbnail_loader, ThumbReadyItem, ThumbnailStore, WM_APP_THUMB_READY,
};
use crate::win_util::{
    copy_text_to_clipboard, format_attributes_into, format_filetime_into, format_size,
    format_size_into, from_wide_null, msg_confirm, msg_error, msg_info, normalize_path,
    open_in_explorer, open_terminal, shell_edit, shell_open, shell_properties, to_wide,
    to_wide_into,
};
use crate::worker::{
    spawn_dir_size_calc, DirSizeResult, FileOpKind, WM_APP_DIR_SIZE_RESULT,
};
use crate::zip_vfs::{
    extract_zip_entries, extract_zip_entry_to_temp, inner_path_from_full, is_zip_file,
    read_zip_entry_bytes, ZipIndex, ZipLocation,
};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::{
    COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
    CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, FrameRect,
    InvalidateRect, LineTo, MoveToEx, ScreenToClient, SelectObject, SetBkMode, SetTextColor,
    DEFAULT_CHARSET, DEFAULT_PITCH, DEFAULT_QUALITY, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_BOLD, FW_NORMAL, HFONT,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    CDDS_ITEMPREPAINT, CDDS_PREPAINT, CDRF_DODEFAULT, CDRF_NEWFONT, CDRF_NOTIFYITEMDRAW,
    EM_SETSEL, HDI_TEXT, HDITEMW, HDM_SETITEMW, LVCF_FMT, LVCF_TEXT, LVCF_WIDTH, LVCFMT_LEFT,
    LVCFMT_RIGHT, LVCOLUMNW, LVIF_IMAGE, LVIF_STATE, LVIF_TEXT, LVIS_FOCUSED, LVIS_SELECTED,
    LVM_ENSUREVISIBLE, LVM_GETHEADER, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_REDRAWITEMS,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETICONSPACING, LVM_SETIMAGELIST, LVM_SETITEMCOUNT,
    LVM_SETITEMSTATE, LVM_SETVIEW, LVN_COLUMNCLICK, LVN_GETDISPINFOW, LVNI_FOCUSED, LVNI_SELECTED,
    LVS_AUTOARRANGE, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_OWNERDATA, LVS_REPORT,
    LVS_SHAREIMAGELISTS, LVS_SHOWSELALWAYS, LVS_SINGLESEL, LVSIL_NORMAL, LVSIL_SMALL,
    LV_VIEW_DETAILS, LV_VIEW_ICON, LV_VIEW_LIST, NMCUSTOMDRAW, NMHDR, NMLISTVIEW, NMLVCUSTOMDRAW,
    NMLVDISPINFOW, NM_DBLCLK, NM_RCLICK, NM_SETFOCUS, WC_LISTVIEWW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, VK_ADD, VK_BACK, VK_CONTROL, VK_DELETE,
    VK_ESCAPE, VK_F1, VK_F2, VK_F3, VK_F4, VK_F5, VK_F6, VK_F7, VK_F8, VK_INSERT, VK_LEFT,
    VK_MENU, VK_MULTIPLY, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_SUBTRACT, VK_TAB,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuItem, CreateMenu, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, DrawMenuBar, GetAncestor, GetClientRect,
    GetCursorPos, GetMessageW, GetWindowLongPtrW, GetWindowPlacement, GetWindowTextLengthW,
    GetWindowTextW, LoadCursorW, LoadImageW, PostMessageW, PostQuitMessage, RegisterClassW,
    SendMessageW, SetCursor, SetMenu, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    TrackPopupMenu, TranslateMessage, BS_PUSHBUTTON, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, EN_CHANGE,
    ES_AUTOHSCROLL, GA_ROOT, GWLP_USERDATA, HICON, HMENU, ICON_BIG, ICON_SMALL, IDC_ARROW,
    IDC_HAND, IDC_SIZEWE, IMAGE_ICON, LR_DEFAULTSIZE, MF_BYCOMMAND, MF_CHECKED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, SW_MAXIMIZE, SW_SHOW, SW_SHOWMAXIMIZED,
    SWP_NOZORDER, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN, WINDOWPLACEMENT, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_NOTIFY, WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR,
    WM_SETFONT, WM_SETICON, WM_SIZE, WM_SYSKEYDOWN, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN,
    WS_EX_CLIENTEDGE, WS_OVERLAPPEDWINDOW, WS_TABSTOP, WS_VISIBLE,
};

// Layout constants (in pixels)
const TOP_BAR_H: i32 = 32;
const PANE_DRIVE_H: i32 = 28;
const TAB_BAR_H: i32 = 28;
const ADDR_BAR_H: i32 = 28;
const FILTER_BAR_H: i32 = 24;
const STATUS_BAR_H: i32 = 22;
const FKEY_BAR_H: i32 = 30;
const SPLITTER_W: i32 = 6;

// Control IDs
const ID_LEFT_LIST: usize = 101;
const ID_RIGHT_LIST: usize = 102;
const ID_LEFT_ADDR: usize = 103;
const ID_RIGHT_ADDR: usize = 104;
const ID_LEFT_FILTER: usize = 105;
const ID_RIGHT_FILTER: usize = 106;
const ID_LEFT_BACK: usize = 111;
const ID_LEFT_FWD: usize = 112;
const ID_LEFT_UP: usize = 113;
const ID_LEFT_BM: usize = 114;
const ID_LEFT_FCLR: usize = 115;
const ID_RIGHT_BACK: usize = 121;
const ID_RIGHT_FWD: usize = 122;
const ID_RIGHT_UP: usize = 123;
const ID_RIGHT_BM: usize = 124;
const ID_RIGHT_FCLR: usize = 125;

// Main Menu Command IDs
const IDM_FILE_VIEW: usize = 2001;
const IDM_FILE_EDIT: usize = 2002;
const IDM_FILE_COPY: usize = 2003;
const IDM_FILE_MOVE: usize = 2004;
const IDM_FILE_RENAME: usize = 2005;
const IDM_FILE_MKDIR: usize = 2006;
const IDM_FILE_DEL_RECYCLE: usize = 2007;
const IDM_FILE_DEL_PERM: usize = 2008;
const IDM_FILE_SEARCH: usize = 2009;
const IDM_FILE_EXIT: usize = 2010;

const IDM_TAB_NEW: usize = 2101;
const IDM_TAB_CLOSE: usize = 2102;
const IDM_TAB_LOCK: usize = 2103;
const IDM_TAB_CLOSE_OTHERS: usize = 2104;

const IDM_VIEW_MODE_LIST: usize = 2210;
const IDM_VIEW_MODE_DETAILS: usize = 2211;
const IDM_VIEW_MODE_THUMBS: usize = 2212;
const IDM_VIEW_TREE: usize = 2201;
const IDM_VIEW_CALC_SIZE: usize = 2202;
const IDM_VIEW_HIDDEN: usize = 2203;
const IDM_VIEW_SWAP: usize = 2204;
const IDM_VIEW_SYNC: usize = 2205;
const IDM_VIEW_REFRESH: usize = 2206;

const IDM_BM_ADD: usize = 2301;
const IDM_BM_MANAGE: usize = 2302;
const IDM_BM_ITEM_BASE: usize = 2600; // 2600..2800 for dynamic bookmark items

const IDM_SET_DIALOG: usize = 2401;
const IDM_SET_DRIVE_SINGLE: usize = 2402;
const IDM_SET_DRIVE_BOTH: usize = 2403;
const IDM_SET_CTX_APP: usize = 2404;
const IDM_SET_CTX_WIN: usize = 2405;
const IDM_SET_OPEN_INI: usize = 2406;
const IDM_SET_LANG_AUTO: usize = 2410;
const IDM_SET_LANG_KO: usize = 2411;
const IDM_SET_LANG_EN: usize = 2412;
const IDM_SET_LANG_JA: usize = 2413;
const IDM_SET_LANG_ZH: usize = 2414;

const IDM_HELP_KEYS: usize = 2501;
const IDM_HELP_ABOUT: usize = 2502;

// Colors (COLORREF is 0x00BBGGRR)
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const CLR_BG_TOOLBAR: COLORREF = rgb(243, 246, 250);
const CLR_BG_TABBAR: COLORREF = rgb(232, 237, 243);
const CLR_TAB_ACTIVE: COLORREF = rgb(255, 255, 255);
const CLR_TAB_INACTIVE: COLORREF = rgb(222, 228, 236);
const CLR_ACCENT_ACTIVE: COLORREF = rgb(25, 118, 210);
const CLR_ACCENT_INACTIVE: COLORREF = rgb(148, 163, 184);
const CLR_BORDER: COLORREF = rgb(203, 213, 225);
const CLR_TEXT_DARK: COLORREF = rgb(30, 41, 59);
const CLR_TEXT_MUTED: COLORREF = rgb(100, 116, 139);
const CLR_TEXT_DIR: COLORREF = rgb(15, 61, 117);
const CLR_TEXT_MARKED: COLORREF = rgb(198, 40, 40);
const CLR_BG_MARKED: COLORREF = rgb(255, 243, 224);
const CLR_BG_ROW_ALT: COLORREF = rgb(248, 250, 252);
const CLR_BG_ROW_NORM: COLORREF = rgb(255, 255, 255);
const CLR_TEXT_HIDDEN: COLORREF = rgb(130, 142, 158);
const CLR_FKEY_BG: COLORREF = rgb(241, 245, 249);
const CLR_FKEY_KEY: COLORREF = rgb(25, 118, 210);
const CLR_SPLITTER: COLORREF = rgb(216, 222, 230);
const CLR_LOCK_BADGE: COLORREF = rgb(217, 119, 6);
const CLR_ACTIVE_BTN_BG: COLORREF = rgb(219, 234, 254);
const CLR_ACTIVE_GREEN_BG: COLORREF = rgb(220, 252, 231);
const CLR_ACTIVE_GREEN_TXT: COLORREF = rgb(21, 128, 61);

#[derive(Clone)]
enum HitAction {
    Drive(Option<PaneSide>, char),
    PaneTreeToggle(Option<PaneSide>),
    PaneCalcSizeToggle(Option<PaneSide>),
    PaneViewMode(Option<PaneSide>, ViewMode),
    TabSelect(PaneSide, usize),
    TabClose(PaneSide, usize),
    TabNew(PaneSide),
    TabBarEmpty(PaneSide),
    FKey(usize),
}

#[derive(Clone)]
struct HitRect {
    rect: RECT,
    action: HitAction,
}

struct PaneControls {
    list: HWND,
    addr: HWND,
    filter: HWND,
    btn_back: HWND,
    btn_fwd: HWND,
    btn_up: HWND,
    btn_bm: HWND,
    btn_fclr: HWND,
    tabs: Vec<TabState>,
    active_tab: usize,
    disk_space: Option<DiskSpaceInfo>,
    thumbs: ThumbnailStore,
    thumb_cancel: Arc<AtomicBool>,
    drive_bar_rect: RECT,
    tab_bar_rect: RECT,
    status_rect: RECT,
    pane_rect: RECT,
    suppress_filter_event: bool,
}

impl PaneControls {
    fn cur_tab(&self) -> &TabState {
        &self.tabs[self.active_tab.min(self.tabs.len().saturating_sub(1))]
    }

    fn cur_tab_mut(&mut self) -> &mut TabState {
        let idx = self.active_tab.min(self.tabs.len().saturating_sub(1));
        self.active_tab = idx;
        &mut self.tabs[idx]
    }
}

pub struct AppState {
    hwnd: HWND,
    hmenu: HMENU,
    left: PaneControls,
    right: PaneControls,
    active_side: PaneSide,
    settings: UserSettings,
    split_ratio: f32,
    dragging_splitter: bool,
    splitter_rect: RECT,
    drives: Vec<DriveInfo>,
    bookmarks: Vec<Bookmark>,
    icons: IconCache,
    font_ui: HFONT,
    font_bold: HFONT,
    font_small: HFONT,
    hit_rects: Vec<HitRect>,
    disp_str: String,
    disp_buf: Vec<u16>,
    dir_size_queue: Arc<Mutex<Vec<DirSizeResult>>>,
    dir_size_cancel: Arc<AtomicBool>,
    thumb_queue: Arc<Mutex<Vec<ThumbReadyItem>>>,
}

impl AppState {
    fn pane(&self, side: PaneSide) -> &PaneControls {
        match side {
            PaneSide::Left => &self.left,
            PaneSide::Right => &self.right,
        }
    }

    fn pane_mut(&mut self, side: PaneSide) -> &mut PaneControls {
        match side {
            PaneSide::Left => &mut self.left,
            PaneSide::Right => &mut self.right,
        }
    }

    fn active_pane(&self) -> &PaneControls {
        self.pane(self.active_side)
    }

    fn focused_row(&self, side: PaneSide) -> Option<usize> {
        let lv = self.pane(side).list;
        unsafe {
            let idx = SendMessageW(lv, LVM_GETNEXTITEM, usize::MAX, LVNI_FOCUSED as LPARAM);
            if idx >= 0 {
                return Some(idx as usize);
            }
            let idx2 = SendMessageW(lv, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as LPARAM);
            if idx2 >= 0 {
                return Some(idx2 as usize);
            }
        }
        None
    }

    fn set_list_cursor(&self, side: PaneSide, row: usize) {
        let pane = self.pane(side);
        let len = pane.cur_tab().visible_len();
        if len == 0 {
            return;
        }
        let row = row.min(len - 1);
        unsafe {
            let mut clear_item: windows_sys::Win32::UI::Controls::LVITEMW = std::mem::zeroed();
            clear_item.mask = LVIF_STATE;
            clear_item.state = 0;
            clear_item.stateMask = LVIS_SELECTED | LVIS_FOCUSED;
            SendMessageW(
                pane.list,
                LVM_SETITEMSTATE,
                usize::MAX,
                &clear_item as *const _ as LPARAM,
            );

            let mut item: windows_sys::Win32::UI::Controls::LVITEMW = std::mem::zeroed();
            item.mask = LVIF_STATE;
            item.state = LVIS_FOCUSED | LVIS_SELECTED;
            item.stateMask = LVIS_FOCUSED | LVIS_SELECTED;
            SendMessageW(pane.list, LVM_SETITEMSTATE, row, &item as *const _ as LPARAM);
            SendMessageW(pane.list, LVM_ENSUREVISIBLE, row, 0);
        }
    }

    fn set_active_side(&mut self, side: PaneSide, focus_list: bool) {
        self.active_side = side;
        let path = self.pane(side).cur_tab().path.clone();
        self.pane_mut(side).disk_space = get_disk_space(&path);
        if focus_list {
            let lv = self.pane(side).list;
            unsafe {
                SetFocus(lv);
            }
        }
        self.sync_menu_checks();
        self.invalidate_chrome();
    }

    fn invalidate_chrome(&self) {
        unsafe {
            InvalidateRect(self.hwnd, ptr::null(), 0);
        }
    }

    /// Rebuild top menu bar (for language switch or bookmark list update) and refresh all UI text.
    fn rebuild_menu_and_labels(&mut self) {
        let new_menu = build_main_menu(&self.bookmarks);
        let old_menu = self.hmenu;
        self.hmenu = new_menu;
        unsafe {
            SetMenu(self.hwnd, new_menu);
            DrawMenuBar(self.hwnd);
            if !old_menu.is_null() {
                DestroyMenu(old_menu);
            }
            SetWindowTextW(self.hwnd, to_wide(tr().app_title).as_ptr());
        }
        self.update_column_headers(PaneSide::Left);
        self.update_column_headers(PaneSide::Right);
        self.sync_menu_checks();
        self.invalidate_chrome();
    }

    fn sync_menu_checks(&self) {
        let cur_tab = self.active_pane().cur_tab();
        let tree_on = cur_tab.tree_mode;
        let calc_on = cur_tab.calc_dir_size;
        let vmode = cur_tab.view_mode;
        let chk = |cond: bool| MF_BYCOMMAND | if cond { MF_CHECKED } else { MF_UNCHECKED };
        unsafe {
            CheckMenuItem(
                self.hmenu,
                IDM_VIEW_MODE_LIST as u32,
                chk(vmode == ViewMode::List),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_VIEW_MODE_DETAILS as u32,
                chk(vmode == ViewMode::Details),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_VIEW_MODE_THUMBS as u32,
                chk(vmode == ViewMode::Thumbnails),
            );
            CheckMenuItem(self.hmenu, IDM_VIEW_TREE as u32, chk(tree_on));
            CheckMenuItem(self.hmenu, IDM_VIEW_CALC_SIZE as u32, chk(calc_on));
            CheckMenuItem(
                self.hmenu,
                IDM_VIEW_HIDDEN as u32,
                chk(self.settings.show_hidden),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_DRIVE_SINGLE as u32,
                chk(self.settings.drive_bar_mode == DriveBarMode::Single),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_DRIVE_BOTH as u32,
                chk(self.settings.drive_bar_mode == DriveBarMode::Both),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_CTX_APP as u32,
                chk(self.settings.context_menu_mode == ContextMenuMode::App),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_CTX_WIN as u32,
                chk(self.settings.context_menu_mode == ContextMenuMode::Windows),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_LANG_AUTO as u32,
                chk(self.settings.language == LanguagePref::Auto),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_LANG_KO as u32,
                chk(self.settings.language == LanguagePref::Ko),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_LANG_EN as u32,
                chk(self.settings.language == LanguagePref::En),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_LANG_JA as u32,
                chk(self.settings.language == LanguagePref::Ja),
            );
            CheckMenuItem(
                self.hmenu,
                IDM_SET_LANG_ZH as u32,
                chk(self.settings.language == LanguagePref::Zh),
            );
        }
    }

    fn set_language_pref(&mut self, pref: LanguagePref) {
        self.settings.language = pref;
        apply_language_pref(pref);
        self.rebuild_menu_and_labels();
        self.save_current_session(true);
    }

    /// Apply the active tab's `ViewMode` (Names-only multi-column, Details list, or Thumbnails grid)
    /// to the pane's Win32 ListView control and kick off background thumbnail loading when needed.
    fn apply_pane_view_mode(&mut self, side: PaneSide) {
        let mode = self.pane(side).cur_tab().view_mode;
        let lv = self.pane(side).list;
        unsafe {
            match mode {
                ViewMode::List => {
                    SendMessageW(lv, LVM_SETVIEW, LV_VIEW_LIST as WPARAM, 0);
                }
                ViewMode::Details => {
                    SendMessageW(lv, LVM_SETVIEW, LV_VIEW_DETAILS as WPARAM, 0);
                }
                ViewMode::Thumbnails => {
                    let iml = self.pane(side).thumbs.iml;
                    if iml != 0 {
                        SendMessageW(lv, LVM_SETIMAGELIST, LVSIL_NORMAL as WPARAM, iml as LPARAM);
                    }
                    SendMessageW(lv, LVM_SETVIEW, LV_VIEW_ICON as WPARAM, 0);
                    let spacing = ((124isize) << 16) | 114isize;
                    SendMessageW(lv, LVM_SETICONSPACING, 0, spacing as LPARAM);
                }
            }
            InvalidateRect(lv, ptr::null(), 1);
        }

        if mode == ViewMode::Thumbnails {
            self.trigger_thumbnails(side);
        } else {
            self.pane(side).thumb_cancel.store(true, Ordering::Relaxed);
        }
        self.sync_menu_checks();
        self.invalidate_chrome();
    }

    fn set_pane_view_mode(&mut self, side: PaneSide, mode: ViewMode) {
        self.pane_mut(side).cur_tab_mut().view_mode = mode;
        self.apply_pane_view_mode(side);
    }

    fn trigger_thumbnails(&mut self, side: PaneSide) {
        let pane = self.pane_mut(side);
        pane.thumb_cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        pane.thumb_cancel = cancel.clone();
        pane.thumbs.reset_for_directory();

        let tab = pane.cur_tab();
        if tab.zip_loc.is_some() {
            return;
        }
        let tab_path = tab.path.clone();
        let images: Vec<PathBuf> = tab
            .visible_indices
            .iter()
            .filter_map(|&idx| {
                let e = &tab.all_entries[idx];
                if !e.is_dir && !e.is_parent && is_image_ext(e.ext_lower()) {
                    Some(e.resolve_path(&tab_path))
                } else {
                    None
                }
            })
            .take(500)
            .collect();

        if !images.is_empty() {
            spawn_thumbnail_loader(
                self.hwnd,
                side,
                tab_path,
                images,
                self.thumb_queue.clone(),
                cancel,
            );
        }
    }

    /// Load directory (flat, tree, or ZIP archive) for the active tab of `side`.
    fn load_pane_directory(
        &mut self,
        side: PaneSide,
        select_path_or_name: Option<&str>,
        expand_all_tree: bool,
    ) {
        let show_hidden = self.settings.show_hidden;
        let calc_size = self.pane(side).cur_tab().calc_dir_size;
        let target_path = self.pane(side).cur_tab().path.clone();
        let zip_loc = self.pane(side).cur_tab().zip_loc.clone();
        let tree_mode = self.pane(side).cur_tab().tree_mode;
        let sort_col = self.pane(side).cur_tab().sort_col;
        let sort_asc = self.pane(side).cur_tab().sort_asc;

        let entries = if let Some(ref zloc) = zip_loc {
            // Use cached in-memory ZipIndex (0 disk I/O after first open!)
            let zindex = if let Some(existing) = self
                .pane(side)
                .cur_tab()
                .zip_index
                .as_ref()
                .filter(|zi| zi.archive == zloc.archive)
                .cloned()
            {
                existing
            } else {
                match ZipIndex::load(&zloc.archive) {
                    Ok(loaded) => {
                        self.pane_mut(side).cur_tab_mut().zip_index = Some(loaded.clone());
                        loaded
                    }
                    Err(err) => {
                        msg_error(
                            self.hwnd,
                            tr().err_folder_open,
                            &format!("{}\n\n{}", zloc.display_path(), err),
                        );
                        return;
                    }
                }
            };

            if tree_mode {
                let mut exp = self.pane(side).cur_tab().expanded_dirs.clone();
                if expand_all_tree {
                    exp.clear();
                }
                let e = zindex.list_tree(
                    &zloc.inner,
                    &mut exp,
                    expand_all_tree,
                    calc_size,
                    sort_col,
                    sort_asc,
                );
                self.pane_mut(side).cur_tab_mut().expanded_dirs = exp;
                e
            } else {
                zindex.list_directory(&zloc.inner, calc_size)
            }
        } else if tree_mode {
            let mut exp = self.pane(side).cur_tab().expanded_dirs.clone();
            if expand_all_tree {
                exp.clear();
            }
            match read_directory_tree(
                &target_path,
                &mut exp,
                expand_all_tree,
                show_hidden,
                sort_col,
                sort_asc,
            ) {
                Ok(e) => {
                    self.pane_mut(side).cur_tab_mut().expanded_dirs = exp;
                    e
                }
                Err(err) => {
                    msg_error(
                        self.hwnd,
                        tr().err_folder_open,
                        &format!("{}\n\n{}", target_path.display(), err),
                    );
                    return;
                }
            }
        } else {
            match read_directory_fast(&target_path) {
                Ok(e) => e,
                Err(err) => {
                    if !target_path.exists() {
                        let fallback = target_path
                            .parent()
                            .filter(|p| p.exists())
                            .map(Path::to_path_buf)
                            .unwrap_or_else(|| PathBuf::from(r"C:\"));
                        self.pane_mut(side).cur_tab_mut().path = fallback.clone();
                        read_directory_fast(&fallback).unwrap_or_default()
                    } else {
                        msg_error(
                            self.hwnd,
                            tr().err_folder_open,
                            &format!("{}\n\n{}", target_path.display(), err),
                        );
                        return;
                    }
                }
            }
        };

        let cur_path = self.pane(side).cur_tab().path.clone();
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            tab.all_entries = entries;
            tab.loaded = true;
            tab.apply_sort_and_filter(show_hidden);
        }

        let pane = self.pane_mut(side);
        let addr_str = pane.cur_tab().display_address();
        let addr_w = to_wide(&addr_str);
        let filter_w = to_wide(&pane.cur_tab().filter);
        pane.suppress_filter_event = true;
        unsafe {
            SetWindowTextW(pane.addr, addr_w.as_ptr());
            SetWindowTextW(pane.filter, filter_w.as_ptr());
        }
        pane.suppress_filter_event = false;

        let count = pane.cur_tab().visible_len();
        unsafe {
            SendMessageW(pane.list, LVM_SETITEMCOUNT, count, 0);
            InvalidateRect(pane.list, ptr::null(), 0);
        }

        self.update_column_headers(side);

        let target_row = select_path_or_name
            .and_then(|key| {
                let lower = key.to_lowercase();
                let tab = self.pane(side).cur_tab();
                tab.visible_indices.iter().position(|&idx| {
                    let e = &tab.all_entries[idx];
                    e.name_lower == lower
                        || e.resolve_path(&tab.path)
                            .to_string_lossy()
                            .to_lowercase()
                            == lower
                })
            })
            .unwrap_or(0);
        self.set_list_cursor(side, target_row);

        self.pane_mut(side).disk_space = get_disk_space(&cur_path);

        if calc_size && zip_loc.is_none() {
            self.calc_all_dir_sizes(side);
        }

        self.apply_pane_view_mode(side);
    }

    fn update_column_headers(&self, side: PaneSide) {
        let s = tr();
        let pane = self.pane(side);
        let tab = pane.cur_tab();
        let hdr = unsafe { SendMessageW(pane.list, LVM_GETHEADER, 0, 0) as HWND };
        if hdr.is_null() {
            return;
        }
        let arrow = if tab.sort_asc { " ▲" } else { " ▼" };
        let zip_tag = if tab.zip_loc.is_some() { s.tag_zip } else { "" };
        let tree_tag = if tab.tree_mode { s.tag_tree } else { "" };
        let labels = [
            format!(
                "{}{}{}{}",
                s.col_name,
                zip_tag,
                tree_tag,
                if tab.sort_col == SortColumn::Name {
                    arrow
                } else {
                    ""
                }
            ),
            format!(
                "{}{}",
                s.col_ext,
                if tab.sort_col == SortColumn::Ext {
                    arrow
                } else {
                    ""
                }
            ),
            format!(
                "{}{}",
                s.col_size,
                if tab.sort_col == SortColumn::Size {
                    arrow
                } else {
                    ""
                }
            ),
            format!(
                "{}{}",
                s.col_date,
                if tab.sort_col == SortColumn::Date {
                    arrow
                } else {
                    ""
                }
            ),
            s.col_attr.to_string(),
        ];
        for (i, lbl) in labels.iter().enumerate() {
            let mut w = to_wide(lbl);
            let mut hdi: HDITEMW = unsafe { std::mem::zeroed() };
            hdi.mask = HDI_TEXT;
            hdi.pszText = w.as_mut_ptr();
            unsafe {
                SendMessageW(hdr, HDM_SETITEMW, i, &hdi as *const HDITEMW as LPARAM);
            }
        }
    }

    fn navigate(&mut self, side: PaneSide, new_path: PathBuf, select_name: Option<&str>) {
        // Support navigating directly into a `.zip` file typed in the address bar
        if is_zip_file(&new_path) {
            self.enter_zip_archive(side, new_path);
            return;
        }
        if !new_path.is_dir() {
            msg_error(
                self.hwnd,
                tr().err_folder_open,
                &format!("{}:\n{}", tr().err_path_not_found, new_path.display()),
            );
            return;
        }
        if let Some(r) = self.focused_row(side) {
            if let Some(e) = self.pane(side).cur_tab().visible_entry(r) {
                let n = e.name.clone();
                self.pane_mut(side).cur_tab_mut().cursor_name = Some(n);
            }
        }
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            tab.zip_loc = None;
            tab.zip_index = None;
            tab.path = new_path.clone();
            tab.filter.clear();
            tab.expanded_dirs.clear();
            tab.push_history(new_path);
        }
        // In Tree View, do NOT pre-expand subdirectories on navigation.
        self.load_pane_directory(side, select_name, false);
    }

    fn enter_zip_archive(&mut self, side: PaneSide, archive_path: PathBuf) {
        let parent_dir = archive_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.pane(side).cur_tab().path.clone());
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            tab.path = parent_dir;
            tab.zip_index = None;
            tab.zip_loc = Some(ZipLocation {
                archive: archive_path,
                inner: String::new(),
            });
            tab.filter.clear();
            tab.expanded_dirs.clear();
        }
        self.load_pane_directory(side, None, false);
    }

    fn navigate_zip_inner(&mut self, side: PaneSide, new_inner: String, select_name: Option<&str>) {
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            if let Some(ref mut z) = tab.zip_loc {
                z.inner = new_inner;
            }
            tab.filter.clear();
            tab.expanded_dirs.clear();
        }
        self.load_pane_directory(side, select_name, false);
    }

    fn navigate_up(&mut self, side: PaneSide) {
        // Inside ZIP: go up one level inside ZIP, or exit ZIP back to host folder
        if let Some(zloc) = self.pane(side).cur_tab().zip_loc.clone() {
            if let Some(parent_inner) = zloc.parent_inner() {
                let child_name = zloc.inner.rsplit('/').next().map(String::from);
                self.navigate_zip_inner(side, parent_inner, child_name.as_deref());
            } else {
                let zip_name = zloc
                    .archive
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string());
                let host_dir = zloc
                    .archive
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| self.pane(side).cur_tab().path.clone());
                self.pane_mut(side).cur_tab_mut().zip_loc = None;
                self.pane_mut(side).cur_tab_mut().zip_index = None;
                self.navigate(side, host_dir, zip_name.as_deref());
            }
            return;
        }

        let cur = self.pane(side).cur_tab().path.clone();
        if let Some(parent) = cur.parent() {
            let child_name = cur.file_name().map(|n| n.to_string_lossy().to_string());
            let parent_buf = parent.to_path_buf();
            self.navigate(side, parent_buf, child_name.as_deref());
        }
    }

    fn navigate_back(&mut self, side: PaneSide) {
        if self.pane(side).cur_tab().zip_loc.is_some() {
            self.navigate_up(side);
            return;
        }
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            if !tab.can_go_back() {
                return;
            }
            tab.history_pos -= 1;
            tab.path = tab.history[tab.history_pos].clone();
            tab.filter.clear();
            tab.expanded_dirs.clear();
        }
        self.load_pane_directory(side, None, false);
    }

    fn navigate_forward(&mut self, side: PaneSide) {
        if self.pane(side).cur_tab().zip_loc.is_some() {
            return;
        }
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            if !tab.can_go_forward() {
                return;
            }
            tab.history_pos += 1;
            tab.path = tab.history[tab.history_pos].clone();
            tab.filter.clear();
            tab.expanded_dirs.clear();
        }
        self.load_pane_directory(side, None, false);
    }

    fn toggle_tree_mode(&mut self, side: PaneSide) {
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            tab.tree_mode = !tab.tree_mode;
            tab.expanded_dirs.clear();
        }
        // Never pre-expand subdirectories when entering Tree View; users expand folders on demand!
        self.load_pane_directory(side, None, false);
    }

    fn toggle_tree_node(&mut self, side: PaneSide, row: usize, force_expand: Option<bool>) {
        let (entry_is_dir, entry_is_parent, full_path) = {
            let tab = self.pane(side).cur_tab();
            let Some(entry) = tab.visible_entry(row) else {
                return;
            };
            (entry.is_dir, entry.is_parent, entry.resolve_path(&tab.path))
        };
        if !entry_is_dir || entry_is_parent {
            return;
        }
        let target_key = full_path.to_string_lossy().to_string();
        let tab = self.pane_mut(side).cur_tab_mut();
        let currently = tab.expanded_dirs.contains(&full_path);
        let want = force_expand.unwrap_or(!currently);
        if want == currently {
            return;
        }
        if want {
            tab.expanded_dirs.insert(full_path);
        } else {
            let prefix = full_path;
            tab.expanded_dirs.retain(|p| !p.starts_with(&prefix));
        }
        self.load_pane_directory(side, Some(&target_key), false);
    }

    /// Toggle folder size calculation ONLY for the selected tab of `side`.
    fn toggle_calc_dir_size(&mut self, side: PaneSide) {
        let new_val = {
            let tab = self.pane_mut(side).cur_tab_mut();
            tab.calc_dir_size = !tab.calc_dir_size;
            tab.calc_dir_size
        };
        if new_val {
            if self.pane(side).cur_tab().zip_loc.is_some() {
                self.load_pane_directory(side, None, false);
            } else {
                self.calc_all_dir_sizes(side);
            }
        } else {
            let p = self.pane_mut(side);
            for e in &mut p.cur_tab_mut().all_entries {
                if e.is_dir {
                    e.dir_size = None;
                }
            }
            unsafe {
                InvalidateRect(p.list, ptr::null(), 0);
            }
        }
        self.save_current_session(true);
        self.sync_menu_checks();
        self.invalidate_chrome();
    }

    fn activate_focused_item(&mut self, side: PaneSide) {
        let Some(row) = self.focused_row(side) else {
            return;
        };
        let Some(entry) = self.pane(side).cur_tab().visible_entry(row).cloned() else {
            return;
        };
        if entry.is_parent {
            self.navigate_up(side);
            return;
        }

        let full_path = {
            let tab = self.pane(side).cur_tab();
            entry.resolve_path(&tab.path)
        };

        // Handling inside ZIP archive
        if let Some(zloc) = self.pane(side).cur_tab().zip_loc.clone() {
            if entry.is_dir {
                if self.pane(side).cur_tab().tree_mode {
                    self.toggle_tree_node(side, row, None);
                } else {
                    let inner = inner_path_from_full(&zloc.archive, &full_path);
                    self.navigate_zip_inner(side, inner, None);
                }
            } else {
                let inner = inner_path_from_full(&zloc.archive, &full_path);
                match extract_zip_entry_to_temp(&zloc.archive, &inner) {
                    Ok(temp_file) => {
                        shell_open(self.hwnd, &temp_file, temp_file.parent());
                    }
                    Err(err) => {
                        msg_error(self.hwnd, "ZIP", &err.to_string());
                    }
                }
            }
            return;
        }

        // Normal filesystem handling
        if entry.is_dir {
            if self.pane(side).cur_tab().tree_mode {
                self.toggle_tree_node(side, row, None);
            } else {
                self.navigate(side, full_path, None);
            }
        } else if is_zip_file(&full_path) {
            self.enter_zip_archive(side, full_path);
        } else {
            let dir = full_path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| self.pane(side).cur_tab().path.clone());
            shell_open(self.hwnd, &full_path, Some(&dir));
        }
    }

    fn target_paths(&self, side: PaneSide) -> Vec<PathBuf> {
        let tab = self.pane(side).cur_tab();
        let marked = tab.marked_paths();
        if !marked.is_empty() {
            return marked;
        }
        if let Some(row) = self.focused_row(side) {
            if let Some(e) = tab.visible_entry(row) {
                if !e.is_parent {
                    return vec![e.resolve_path(&tab.path)];
                }
            }
        }
        Vec::new()
    }

    fn toggle_mark_current(&mut self, side: PaneSide, calc_dir_size: bool) {
        let Some(row) = self.focused_row(side) else {
            return;
        };
        let in_zip = self.pane(side).cur_tab().zip_loc.is_some();
        let mut dir_to_calc: Option<(PathBuf, PathBuf)> = None;
        let len;
        {
            let tab = self.pane_mut(side).cur_tab_mut();
            len = tab.visible_len();
            let base = tab.path.clone();
            if let Some(entry) = tab.visible_entry_mut(row) {
                if !entry.is_parent {
                    entry.marked = !entry.marked;
                    if calc_dir_size && !in_zip && entry.is_dir && entry.dir_size.is_none() {
                        dir_to_calc = Some((base.clone(), entry.resolve_path(&base)));
                    }
                }
            }
        }
        unsafe {
            SendMessageW(self.pane(side).list, LVM_REDRAWITEMS, row, row as LPARAM);
        }
        if row + 1 < len {
            self.set_list_cursor(side, row + 1);
        }
        if let Some((tab_path, dir_path)) = dir_to_calc {
            spawn_dir_size_calc(
                self.hwnd,
                side,
                tab_path,
                vec![dir_path],
                self.dir_size_queue.clone(),
                self.dir_size_cancel.clone(),
            );
        }
        self.invalidate_chrome();
    }

    fn calc_all_dir_sizes(&mut self, side: PaneSide) {
        if self.pane(side).cur_tab().zip_loc.is_some() {
            self.load_pane_directory(side, None, false);
            return;
        }
        let (tab_path, dirs) = {
            let tab = self.pane(side).cur_tab();
            let list: Vec<PathBuf> = tab
                .visible_indices
                .iter()
                .filter_map(|&idx| {
                    let e = &tab.all_entries[idx];
                    if e.is_dir && !e.is_parent && e.dir_size.is_none() {
                        Some(e.resolve_path(&tab.path))
                    } else {
                        None
                    }
                })
                .collect();
            (tab.path.clone(), list)
        };
        if dirs.is_empty() {
            return;
        }
        spawn_dir_size_calc(
            self.hwnd,
            side,
            tab_path,
            dirs,
            self.dir_size_queue.clone(),
            self.dir_size_cancel.clone(),
        );
    }

    fn toggle_select_all(&mut self, side: PaneSide) {
        let pane = self.pane_mut(side);
        let tab = pane.cur_tab_mut();
        let any_unmarked = tab.visible_indices.iter().any(|&idx| {
            let e = &tab.all_entries[idx];
            !e.is_parent && !e.marked
        });
        for &idx in &tab.visible_indices {
            let e = &mut tab.all_entries[idx];
            if !e.is_parent {
                e.marked = any_unmarked;
            }
        }
        unsafe {
            InvalidateRect(pane.list, ptr::null(), 0);
        }
        self.invalidate_chrome();
    }

    fn invert_selection(&mut self, side: PaneSide) {
        let pane = self.pane_mut(side);
        let tab = pane.cur_tab_mut();
        for &idx in &tab.visible_indices {
            let e = &mut tab.all_entries[idx];
            if !e.is_parent {
                e.marked = !e.marked;
            }
        }
        unsafe {
            InvalidateRect(pane.list, ptr::null(), 0);
        }
        self.invalidate_chrome();
    }

    fn select_by_pattern(&mut self, side: PaneSide, mark: bool) {
        let s = tr();
        let title = if mark {
            s.dlg_pat_sel_title
        } else {
            s.dlg_pat_unsel_title
        };
        let Some(pat) = show_input_dialog(self.hwnd, title, s.dlg_pat_prompt, "*.*") else {
            return;
        };
        let pat_l = pat.trim().to_lowercase();
        if pat_l.is_empty() {
            return;
        }
        let pane = self.pane_mut(side);
        let tab = pane.cur_tab_mut();
        for &idx in &tab.visible_indices {
            let e = &mut tab.all_entries[idx];
            if !e.is_parent && wildcard_match(&pat_l, &e.name_lower) {
                e.marked = mark;
            }
        }
        unsafe {
            InvalidateRect(pane.list, ptr::null(), 0);
        }
        self.invalidate_chrome();
    }

    // --- Tab Management ---

    fn add_tab(&mut self, side: PaneSide, path: PathBuf, switch_to: bool) {
        let default_calc = self.settings.calc_dir_size;
        let cur_view = self.pane(side).cur_tab().view_mode;
        let new_idx = {
            let pane = self.pane_mut(side);
            let mut t = TabState::new(path);
            t.calc_dir_size = default_calc;
            t.view_mode = cur_view;
            pane.tabs.push(t);
            pane.tabs.len() - 1
        };
        if switch_to {
            self.switch_tab(side, new_idx);
        } else {
            self.invalidate_chrome();
        }
    }

    fn switch_tab(&mut self, side: PaneSide, index: usize) {
        let show_hidden = self.settings.show_hidden;
        let pane = self.pane_mut(side);
        if index >= pane.tabs.len() {
            return;
        }
        pane.active_tab = index;
        let need_load = !pane.cur_tab().loaded;

        if need_load {
            self.load_pane_directory(side, None, false);
        } else {
            let cur_path = pane.cur_tab().path.clone();
            let addr_str = pane.cur_tab().display_address();
            let filter_str = pane.cur_tab().filter.clone();
            let cursor_name = pane.cur_tab().cursor_name.clone();
            pane.cur_tab_mut().rebuild_visible(show_hidden);
            let count = pane.cur_tab().visible_len();
            pane.suppress_filter_event = true;
            unsafe {
                SetWindowTextW(pane.addr, to_wide(&addr_str).as_ptr());
                SetWindowTextW(pane.filter, to_wide(&filter_str).as_ptr());
                SendMessageW(pane.list, LVM_SETITEMCOUNT, count, 0);
                InvalidateRect(pane.list, ptr::null(), 0);
            }
            pane.suppress_filter_event = false;
            self.update_column_headers(side);
            let row = cursor_name
                .and_then(|cn| {
                    let lower = cn.to_lowercase();
                    let t = self.pane(side).cur_tab();
                    t.visible_indices
                        .iter()
                        .position(|&i| t.all_entries[i].name_lower == lower)
                })
                .unwrap_or(0);
            self.set_list_cursor(side, row);
            self.pane_mut(side).disk_space = get_disk_space(&cur_path);
            self.apply_pane_view_mode(side);
        }
    }

    fn close_tab(&mut self, side: PaneSide, index: usize) {
        let s = tr();
        let pane = self.pane(side);
        if pane.tabs.len() <= 1 || index >= pane.tabs.len() {
            return;
        }
        if pane.tabs[index].locked {
            if !msg_confirm(self.hwnd, s.dlg_locked_tab_title, s.dlg_locked_tab_msg) {
                return;
            }
        }
        let next_active = {
            let p = self.pane_mut(side);
            p.tabs.remove(index);
            if p.active_tab >= p.tabs.len() {
                p.tabs.len() - 1
            } else if index < p.active_tab {
                p.active_tab - 1
            } else {
                p.active_tab
            }
        };
        self.switch_tab(side, next_active);
    }

    fn close_other_tabs(&mut self, side: PaneSide, keep_index: usize) {
        let p = self.pane_mut(side);
        if keep_index >= p.tabs.len() {
            return;
        }
        let mut kept = Vec::new();
        let mut new_active = 0usize;
        for (i, t) in p.tabs.drain(..).enumerate() {
            if i == keep_index || t.locked {
                if i == keep_index {
                    new_active = kept.len();
                }
                kept.push(t);
            }
        }
        p.tabs = kept;
        self.switch_tab(side, new_active);
    }

    fn toggle_tab_lock(&mut self, side: PaneSide, index: usize) {
        if let Some(tab) = self.pane_mut(side).tabs.get_mut(index) {
            tab.locked = !tab.locked;
            if tab.locked {
                tab.lock_root = Some(tab.path.clone());
            } else {
                tab.lock_root = None;
            }
        }
        self.invalidate_chrome();
    }

    fn cycle_tab(&mut self, side: PaneSide, delta: isize) {
        let len = self.pane(side).tabs.len();
        if len <= 1 {
            return;
        }
        let cur = self.pane(side).active_tab as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        self.switch_tab(side, next);
    }

    // --- File Operations (F3 ~ F8) ---

    fn cmd_view_f3(&mut self) {
        let side = self.active_side;
        let Some(row) = self.focused_row(side) else {
            return;
        };
        let Some(e) = self.pane(side).cur_tab().visible_entry(row).cloned() else {
            return;
        };
        if e.is_dir || e.is_parent {
            return;
        }
        let full = {
            let tab = self.pane(side).cur_tab();
            e.resolve_path(&tab.path)
        };
        if let Some(zloc) = self.pane(side).cur_tab().zip_loc.clone() {
            let inner = inner_path_from_full(&zloc.archive, &full);
            match read_zip_entry_bytes(&zloc.archive, &inner, 1024 * 1024) {
                Ok((bytes, total_size)) => {
                    let title = format!("{}!/{}", zloc.archive.display(), inner);
                    show_file_viewer_bytes(self.hwnd, &title, &e.name, bytes, total_size);
                }
                Err(err) => {
                    msg_error(self.hwnd, tr().viewer_prefix, &err.to_string());
                }
            }
        } else {
            show_file_viewer(self.hwnd, &full);
        }
    }

    fn cmd_edit_f4(&mut self) {
        let side = self.active_side;
        if self.pane(side).cur_tab().zip_loc.is_some() {
            msg_info(self.hwnd, "ZIP", tr().err_zip_readonly);
            return;
        }
        let Some(row) = self.focused_row(side) else {
            return;
        };
        let Some(e) = self.pane(side).cur_tab().visible_entry(row).cloned() else {
            return;
        };
        if e.is_dir || e.is_parent {
            return;
        }
        let full = {
            let tab = self.pane(side).cur_tab();
            e.resolve_path(&tab.path)
        };
        shell_edit(self.hwnd, &self.settings.editor, &full);
    }

    fn cmd_copy_or_move(&mut self, is_move: bool) {
        let s = tr();
        let side = self.active_side;

        // Inside ZIP: F5 extracts selected entries; F6 move is read-only
        if let Some(zloc) = self.pane(side).cur_tab().zip_loc.clone() {
            if is_move {
                msg_info(self.hwnd, "ZIP", s.err_zip_readonly);
                return;
            }
            let sources = self.target_paths(side);
            if sources.is_empty() {
                return;
            }
            let inners: Vec<String> = sources
                .iter()
                .map(|p| inner_path_from_full(&zloc.archive, p))
                .filter(|x| !x.is_empty())
                .collect();
            if inners.is_empty() {
                return;
            }
            let opp_path = self.pane(side.opposite()).cur_tab().path.clone();
            let prompt = if inners.len() == 1 {
                format!("'{}' {}", inners[0], s.dlg_extract_single)
            } else {
                format!("({}) {}", inners.len(), s.dlg_extract_multi)
            };
            let Some(dst_str) = show_input_dialog(
                self.hwnd,
                s.dlg_extract_title,
                &prompt,
                &opp_path.to_string_lossy(),
            ) else {
                return;
            };
            let dst_dir = normalize_path(&dst_str);
            if let Err(err) = extract_zip_entries(&zloc.archive, &zloc.inner, &inners, &dst_dir) {
                msg_error(self.hwnd, s.dlg_extract_title, &err.to_string());
            } else {
                self.load_pane_directory(side.opposite(), None, false);
            }
            return;
        }

        if self.pane(side.opposite()).cur_tab().zip_loc.is_some() {
            msg_info(self.hwnd, "ZIP", s.err_zip_readonly);
            return;
        }

        let sources = self.target_paths(side);
        if sources.is_empty() {
            return;
        }
        let opp_path = self.pane(side.opposite()).cur_tab().path.clone();
        let title = if is_move {
            s.dlg_move_title
        } else {
            s.dlg_copy_title
        };
        let prompt = if sources.len() == 1 {
            format!(
                "'{}' {}",
                sources[0].file_name().unwrap_or_default().to_string_lossy(),
                if is_move {
                    s.dlg_move_single
                } else {
                    s.dlg_copy_single
                }
            )
        } else {
            format!(
                "({}) {}",
                sources.len(),
                if is_move {
                    s.dlg_move_multi
                } else {
                    s.dlg_copy_multi
                }
            )
        };
        let default_dst = opp_path.to_string_lossy().to_string();
        let Some(dst_str) = show_input_dialog(self.hwnd, title, &prompt, &default_dst) else {
            return;
        };
        let dst_path = normalize_path(&dst_str);
        let kind = if is_move {
            FileOpKind::Move
        } else {
            FileOpKind::Copy
        };
        if let Err(err) = run_file_op_with_progress(self.hwnd, kind, sources, dst_path) {
            msg_error(self.hwnd, title, &err);
        }
        self.refresh_both();
    }

    fn cmd_rename_shift_f6(&mut self) {
        let s = tr();
        let side = self.active_side;
        if self.pane(side).cur_tab().zip_loc.is_some() {
            msg_info(self.hwnd, "ZIP", s.err_zip_readonly);
            return;
        }
        let Some(row) = self.focused_row(side) else {
            return;
        };
        let Some(e) = self.pane(side).cur_tab().visible_entry(row).cloned() else {
            return;
        };
        if e.is_parent {
            return;
        }
        let Some(new_name) = show_input_dialog(
            self.hwnd,
            s.dlg_rename_title,
            &format!("'{}' — {}", e.name, s.dlg_rename_prompt_prefix),
            &e.name,
        ) else {
            return;
        };
        let new_name = new_name.trim().to_string();
        if new_name.is_empty() || new_name == e.name {
            return;
        }
        let src_full = {
            let tab = self.pane(side).cur_tab();
            e.resolve_path(&tab.path)
        };
        match rename_entry(&src_full, &new_name) {
            Ok(dst) => {
                let key = dst.to_string_lossy().to_string();
                self.load_pane_directory(side, Some(&key), false);
                if self.pane(side).cur_tab().path == self.pane(side.opposite()).cur_tab().path {
                    self.load_pane_directory(side.opposite(), None, false);
                }
            }
            Err(err) => {
                msg_error(self.hwnd, s.dlg_rename_title, &err.to_string());
            }
        }
    }

    fn cmd_mkdir_f7(&mut self) {
        let s = tr();
        let side = self.active_side;
        if self.pane(side).cur_tab().zip_loc.is_some() {
            msg_info(self.hwnd, "ZIP", s.err_zip_readonly);
            return;
        }
        let Some(name) = show_input_dialog(self.hwnd, s.dlg_mkdir_title, s.dlg_mkdir_prompt, "")
        else {
            return;
        };
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let base = self.pane(side).cur_tab().path.clone();
        match create_directory(&base, &name) {
            Ok(_) => {
                let first_part = name.split(['\\', '/']).next().unwrap_or(&name);
                self.load_pane_directory(side, Some(first_part), false);
                if self.pane(side).cur_tab().path == self.pane(side.opposite()).cur_tab().path {
                    self.load_pane_directory(side.opposite(), None, false);
                }
            }
            Err(err) => {
                msg_error(self.hwnd, s.dlg_mkdir_title, &err.to_string());
            }
        }
    }

    fn cmd_delete_f8(&mut self, permanent: bool) {
        let s = tr();
        let side = self.active_side;
        if self.pane(side).cur_tab().zip_loc.is_some() {
            msg_info(self.hwnd, "ZIP", s.err_zip_readonly);
            return;
        }
        let sources = self.target_paths(side);
        if sources.is_empty() {
            return;
        }
        let title = if permanent {
            s.dlg_del_perm_title
        } else {
            s.dlg_del_recycle_title
        };
        let preview = if sources.len() == 1 {
            format!(
                "'{}'",
                sources[0].file_name().unwrap_or_default().to_string_lossy()
            )
        } else {
            format!("{} {}", sources.len(), s.prog_items)
        };
        let msg = format!(
            "{}\n\n{}",
            preview,
            if permanent {
                s.dlg_del_perm_confirm
            } else {
                s.dlg_del_recycle_confirm
            }
        );
        if !msg_confirm(self.hwnd, title, &msg) {
            return;
        }
        let kind = if permanent {
            FileOpKind::DeletePermanent
        } else {
            FileOpKind::DeleteRecycle
        };
        if let Err(err) = run_file_op_with_progress(self.hwnd, kind, sources, PathBuf::new()) {
            msg_error(self.hwnd, title, &err);
        }
        self.refresh_both();
    }

    fn refresh_both(&mut self) {
        self.drives = list_drives();
        let left_sel = self
            .focused_row(PaneSide::Left)
            .and_then(|r| {
                let t = self.left.cur_tab();
                t.visible_entry(r).map(|e| e.resolve_path(&t.path).to_string_lossy().to_string())
            });
        let right_sel = self
            .focused_row(PaneSide::Right)
            .and_then(|r| {
                let t = self.right.cur_tab();
                t.visible_entry(r).map(|e| e.resolve_path(&t.path).to_string_lossy().to_string())
            });
        self.load_pane_directory(PaneSide::Left, left_sel.as_deref(), false);
        self.load_pane_directory(PaneSide::Right, right_sel.as_deref(), false);
    }

    fn swap_panes(&mut self) {
        let lp = self.left.cur_tab().path.clone();
        let rp = self.right.cur_tab().path.clone();
        let lz = self.left.cur_tab().zip_loc.clone();
        let rz = self.right.cur_tab().zip_loc.clone();
        let li = self.left.cur_tab().zip_index.clone();
        let ri = self.right.cur_tab().zip_index.clone();
        self.left.cur_tab_mut().zip_loc = rz;
        self.left.cur_tab_mut().zip_index = ri;
        self.left.cur_tab_mut().path = rp;
        self.right.cur_tab_mut().zip_loc = lz;
        self.right.cur_tab_mut().zip_index = li;
        self.right.cur_tab_mut().path = lp;
        self.load_pane_directory(PaneSide::Left, None, false);
        self.load_pane_directory(PaneSide::Right, None, false);
    }

    fn sync_opposite_to_active(&mut self) {
        let p = self.active_pane().cur_tab().path.clone();
        let z = self.active_pane().cur_tab().zip_loc.clone();
        let zi = self.active_pane().cur_tab().zip_index.clone();
        let opp = self.active_side.opposite();
        self.pane_mut(opp).cur_tab_mut().zip_loc = z;
        self.pane_mut(opp).cur_tab_mut().zip_index = zi;
        self.pane_mut(opp).cur_tab_mut().path = p;
        self.load_pane_directory(opp, None, false);
    }

    fn toggle_hidden(&mut self) {
        self.settings.show_hidden = !self.settings.show_hidden;
        self.apply_hidden_change();
        self.save_current_session(true);
    }

    fn apply_hidden_change(&mut self) {
        let show = self.settings.show_hidden;
        for side in [PaneSide::Left, PaneSide::Right] {
            if self.pane(side).cur_tab().tree_mode {
                self.load_pane_directory(side, None, false);
            } else {
                let pane = self.pane_mut(side);
                pane.cur_tab_mut().rebuild_visible(show);
                let cnt = pane.cur_tab().visible_len();
                unsafe {
                    SendMessageW(pane.list, LVM_SETITEMCOUNT, cnt, 0);
                    InvalidateRect(pane.list, ptr::null(), 0);
                }
            }
        }
        self.sync_menu_checks();
        self.invalidate_chrome();
    }

    fn open_settings_dialog(&mut self) {
        let Some(new_settings) = show_settings_dialog(self.hwnd, &self.settings) else {
            return;
        };
        let lang_changed = new_settings.language != self.settings.language;
        let drive_mode_changed = new_settings.drive_bar_mode != self.settings.drive_bar_mode;
        let hidden_changed = new_settings.show_hidden != self.settings.show_hidden;
        let calc_changed = new_settings.calc_dir_size != self.settings.calc_dir_size;

        self.settings = new_settings;

        if lang_changed {
            apply_language_pref(self.settings.language);
            self.rebuild_menu_and_labels();
        }
        if drive_mode_changed {
            self.layout_controls();
        }
        if hidden_changed {
            self.apply_hidden_change();
        }
        if calc_changed {
            let active_side = self.active_side;
            self.pane_mut(active_side).cur_tab_mut().calc_dir_size = self.settings.calc_dir_size;
            if self.settings.calc_dir_size {
                if self.pane(active_side).cur_tab().zip_loc.is_some() {
                    self.load_pane_directory(active_side, None, false);
                } else {
                    self.calc_all_dir_sizes(active_side);
                }
            } else {
                let p = self.pane_mut(active_side);
                for e in &mut p.cur_tab_mut().all_entries {
                    if e.is_dir {
                        e.dir_size = None;
                    }
                }
                unsafe {
                    InvalidateRect(p.list, ptr::null(), 0);
                }
            }
        }
        self.save_current_session(true);
        self.sync_menu_checks();
        self.invalidate_chrome();
    }

    // --- Context Menus ---

    fn show_drive_menu(&mut self, side: PaneSide) {
        let s = tr();
        self.drives = list_drives();
        let hmenu = unsafe { CreatePopupMenu() };
        for (i, d) in self.drives.iter().enumerate() {
            let info = get_disk_space(Path::new(&d.root));
            let label = match info {
                Some(ds) => format!(
                    "{}  [{}]  {} {} / {}",
                    d.root,
                    if ds.volume_label.is_empty() {
                        &ds.fs_name
                    } else {
                        &ds.volume_label
                    },
                    s.lbl_free,
                    format_size(ds.free_bytes),
                    format_size(ds.total_bytes)
                ),
                None => d.root.clone(),
            };
            unsafe {
                AppendMenuW(hmenu, MF_STRING, 1000 + i, to_wide(&label).as_ptr());
            }
        }
        let rc = self.pane(side).pane_rect;
        let mut pt = POINT {
            x: rc.left + 12,
            y: rc.top + TAB_BAR_H + ADDR_BAR_H,
        };
        unsafe {
            ClientToScreen(self.hwnd, &mut pt);
            let cmd = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(hmenu);
            if cmd >= 1000 {
                let idx = (cmd - 1000) as usize;
                if let Some(d) = self.drives.get(idx).cloned() {
                    self.set_active_side(side, true);
                    self.navigate(side, PathBuf::from(&d.root), None);
                }
            }
        }
    }

    fn show_bookmark_popup(&mut self, pt_screen: Option<POINT>) {
        let s = tr();
        let hmenu = unsafe { CreatePopupMenu() };
        unsafe {
            AppendMenuW(hmenu, MF_STRING, 9001, to_wide(s.mi_bm_add).as_ptr());
            AppendMenuW(hmenu, MF_STRING, 9002, to_wide(s.mi_bm_manage).as_ptr());
            if !self.bookmarks.is_empty() {
                AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
            }
            for (i, bm) in self.bookmarks.iter().enumerate() {
                let line = format!("{}   ({})", bm.name, bm.path);
                AppendMenuW(hmenu, MF_STRING, 10000 + i, to_wide(&line).as_ptr());
            }
        }

        let pt = pt_screen.unwrap_or_else(|| {
            let rc = self.active_pane().pane_rect;
            let mut p = POINT {
                x: rc.left + 80,
                y: rc.top + TAB_BAR_H + ADDR_BAR_H,
            };
            unsafe {
                ClientToScreen(self.hwnd, &mut p);
            }
            p
        });

        let cmd = unsafe {
            let c = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(hmenu);
            c
        };

        let side = self.active_side;
        if cmd == 9001 {
            self.cmd_add_bookmark_current();
        } else if cmd == 9002 {
            let cur = self.pane(side).cur_tab().path.clone();
            if let Some(jump) = show_bookmark_manager(self.hwnd, &mut self.bookmarks, &cur) {
                self.navigate(side, jump, None);
            }
            self.rebuild_menu_and_labels();
            self.save_current_session(true);
        } else if cmd >= 10000 {
            let idx = (cmd - 10000) as usize;
            if let Some(bm) = self.bookmarks.get(idx).cloned() {
                self.navigate(side, PathBuf::from(&bm.path), None);
            }
        }
    }

    fn cmd_add_bookmark_current(&mut self) {
        let s = tr();
        let side = self.active_side;
        let cur = self.pane(side).cur_tab().path.clone();
        let def_name = cur
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|x| !x.is_empty())
            .unwrap_or_else(|| cur.to_string_lossy().to_string());
        if let Some(name) = show_input_dialog(
            self.hwnd,
            s.dlg_bm_add_title,
            &format!("{}", cur.display()),
            &def_name,
        ) {
            let name = name.trim().to_string();
            if !name.is_empty() {
                self.bookmarks.push(Bookmark {
                    name,
                    path: cur.to_string_lossy().to_string(),
                });
                self.rebuild_menu_and_labels();
                self.save_current_session(true);
            }
        }
    }

    fn show_tab_context_menu(&mut self, side: PaneSide, tab_idx: usize, pt_screen: POINT) {
        let s = tr();
        let Some(tab) = self.pane(side).tabs.get(tab_idx) else {
            return;
        };
        let is_locked = tab.locked;
        let has_lock_root = tab.lock_root.is_some();
        let hmenu = unsafe { CreatePopupMenu() };
        unsafe {
            AppendMenuW(hmenu, MF_STRING, 1, to_wide(s.tcm_new).as_ptr());
            AppendMenuW(hmenu, MF_STRING, 2, to_wide(s.tcm_dup).as_ptr());
            AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(
                hmenu,
                MF_STRING | if is_locked { MF_CHECKED } else { 0 },
                3,
                to_wide(s.tcm_lock).as_ptr(),
            );
            if has_lock_root {
                AppendMenuW(hmenu, MF_STRING, 4, to_wide(s.tcm_go_home).as_ptr());
            }
            AppendMenuW(hmenu, MF_STRING, 5, to_wide(s.tcm_rename).as_ptr());
            AppendMenuW(hmenu, MF_STRING, 6, to_wide(s.tcm_open_opp).as_ptr());
            AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(hmenu, MF_STRING, 7, to_wide(s.tcm_close).as_ptr());
            AppendMenuW(hmenu, MF_STRING, 8, to_wide(s.tcm_close_others).as_ptr());
        }
        let cmd = unsafe {
            let c = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                pt_screen.x,
                pt_screen.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(hmenu);
            c
        };
        match cmd {
            1 | 2 => {
                let p = self.pane(side).tabs[tab_idx].path.clone();
                self.add_tab(side, p, true);
            }
            3 => self.toggle_tab_lock(side, tab_idx),
            4 => {
                if let Some(root) = self.pane(side).tabs[tab_idx].lock_root.clone() {
                    self.switch_tab(side, tab_idx);
                    self.navigate(side, root, None);
                }
            }
            5 => {
                let cur = self.pane(side).tabs[tab_idx]
                    .custom_title
                    .clone()
                    .unwrap_or_default();
                if let Some(new_t) =
                    show_input_dialog(self.hwnd, s.dlg_tab_rename_title, s.dlg_tab_rename_prompt, &cur)
                {
                    let trimmed = new_t.trim().to_string();
                    self.pane_mut(side).tabs[tab_idx].custom_title = if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed)
                    };
                    self.invalidate_chrome();
                }
            }
            6 => {
                let p = self.pane(side).tabs[tab_idx].path.clone();
                self.add_tab(side.opposite(), p, true);
            }
            7 => self.close_tab(side, tab_idx),
            8 => self.close_other_tabs(side, tab_idx),
            _ => {}
        }
    }

    fn show_list_context_menu(&mut self, side: PaneSide) {
        let s = tr();
        self.set_active_side(side, true);
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
        }

        let in_zip = self.pane(side).cur_tab().zip_loc.is_some();

        // Native Windows Shell menu (only for real disk paths, not virtual ZIP entries)
        if !in_zip && self.settings.context_menu_mode == ContextMenuMode::Windows {
            let paths = self.target_paths(side);
            let target_list = if paths.is_empty() {
                vec![self.pane(side).cur_tab().path.clone()]
            } else {
                paths
            };
            if show_windows_context_menu(self.hwnd, &target_list, pt) {
                self.refresh_both();
            }
            return;
        }

        let row = self.focused_row(side);
        let entry = row.and_then(|r| self.pane(side).cur_tab().visible_entry(r).cloned());
        let in_tree = self.pane(side).cur_tab().tree_mode;

        let hmenu = unsafe { CreatePopupMenu() };
        unsafe {
            if let Some(ref e) = entry {
                if !e.is_parent {
                    AppendMenuW(hmenu, MF_STRING, 1, to_wide(s.lcm_open).as_ptr());
                    if e.is_dir {
                        if in_tree && !in_zip {
                            AppendMenuW(hmenu, MF_STRING, 18, to_wide(s.lcm_go_folder).as_ptr());
                        }
                        if !in_zip {
                            AppendMenuW(hmenu, MF_STRING, 10, to_wide(s.lcm_open_new_tab).as_ptr());
                            AppendMenuW(hmenu, MF_STRING, 11, to_wide(s.lcm_open_opp).as_ptr());
                        }
                    } else {
                        AppendMenuW(hmenu, MF_STRING, 2, to_wide(s.lcm_view).as_ptr());
                        if !in_zip {
                            AppendMenuW(hmenu, MF_STRING, 3, to_wide(s.lcm_edit).as_ptr());
                        }
                    }
                    AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
                    AppendMenuW(
                        hmenu,
                        MF_STRING,
                        4,
                        to_wide(if in_zip { s.lcm_extract } else { s.lcm_copy }).as_ptr(),
                    );
                    if !in_zip {
                        AppendMenuW(hmenu, MF_STRING, 5, to_wide(s.lcm_move).as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 6, to_wide(s.lcm_rename).as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 8, to_wide(s.lcm_del_recycle).as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 9, to_wide(s.lcm_del_perm).as_ptr());
                        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
                        AppendMenuW(hmenu, MF_STRING, 12, to_wide(s.lcm_copy_path).as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 13, to_wide(s.lcm_copy_name).as_ptr());
                        AppendMenuW(hmenu, MF_STRING, 16, to_wide(s.lcm_props).as_ptr());
                    } else {
                        AppendMenuW(hmenu, MF_STRING, 13, to_wide(s.lcm_copy_name).as_ptr());
                    }
                    AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
                }
            }
            if !in_zip {
                AppendMenuW(hmenu, MF_STRING, 7, to_wide(s.lcm_mkdir).as_ptr());
                AppendMenuW(hmenu, MF_STRING, 14, to_wide(s.lcm_calc_all).as_ptr());
                AppendMenuW(hmenu, MF_STRING, 15, to_wide(s.lcm_explorer).as_ptr());
                AppendMenuW(hmenu, MF_STRING, 17, to_wide(s.lcm_terminal).as_ptr());
            }
        }

        let cmd = unsafe {
            let c = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(hmenu);
            c
        };

        let cur_dir = self.pane(side).cur_tab().path.clone();
        match cmd {
            1 => self.activate_focused_item(side),
            2 => self.cmd_view_f3(),
            3 => self.cmd_edit_f4(),
            4 => self.cmd_copy_or_move(false),
            5 => self.cmd_copy_or_move(true),
            6 => self.cmd_rename_shift_f6(),
            7 => self.cmd_mkdir_f7(),
            8 => self.cmd_delete_f8(false),
            9 => self.cmd_delete_f8(true),
            10 => {
                if let Some(e) = entry {
                    if e.is_dir && !e.is_parent {
                        self.add_tab(side, e.resolve_path(&cur_dir), true);
                    }
                }
            }
            11 => {
                if let Some(e) = entry {
                    if e.is_dir && !e.is_parent {
                        self.navigate(side.opposite(), e.resolve_path(&cur_dir), None);
                    }
                }
            }
            12 => {
                let paths = self.target_paths(side);
                let text = paths
                    .iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("\r\n");
                if !text.is_empty() {
                    copy_text_to_clipboard(self.hwnd, &text);
                }
            }
            13 => {
                if let Some(e) = entry {
                    copy_text_to_clipboard(self.hwnd, &e.name);
                }
            }
            14 => self.calc_all_dir_sizes(side),
            15 => open_in_explorer(self.hwnd, &cur_dir),
            16 => {
                if let Some(e) = entry {
                    if !e.is_parent {
                        shell_properties(self.hwnd, &e.resolve_path(&cur_dir));
                    }
                }
            }
            17 => open_terminal(self.hwnd, &cur_dir),
            18 => {
                if let Some(e) = entry {
                    if e.is_dir && !e.is_parent {
                        self.navigate(side, e.resolve_path(&cur_dir), None);
                    }
                }
            }
            _ => {}
        }
    }

    // --- Layout & Custom Chrome Painting ---

    fn layout_controls(&mut self) {
        let mut rc: RECT = unsafe { std::mem::zeroed() };
        unsafe {
            GetClientRect(self.hwnd, &mut rc);
        }
        let w = (rc.right - rc.left).max(400);
        let h = (rc.bottom - rc.top).max(300);

        let both_drives = self.settings.drive_bar_mode == DriveBarMode::Both;
        let body_top = if both_drives { 0 } else { TOP_BAR_H };
        let body_bottom = h - FKEY_BAR_H;
        let left_w = (((w - SPLITTER_W) as f32) * self.split_ratio)
            .round()
            .clamp(220.0, (w - SPLITTER_W - 220).max(220) as f32) as i32;
        let right_x = left_w + SPLITTER_W;
        let right_w = (w - right_x).max(200);

        self.splitter_rect = RECT {
            left: left_w,
            top: body_top,
            right: right_x,
            bottom: body_bottom,
        };

        layout_pane(
            &mut self.left,
            0,
            body_top,
            left_w,
            body_bottom - body_top,
            both_drives,
        );
        layout_pane(
            &mut self.right,
            right_x,
            body_top,
            right_w,
            body_bottom - body_top,
            both_drives,
        );

        self.invalidate_chrome();
    }

    fn paint_chrome(&mut self) {
        let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
        let hdc = unsafe { BeginPaint(self.hwnd, &mut ps) };
        let mut rc: RECT = unsafe { std::mem::zeroed() };
        unsafe {
            GetClientRect(self.hwnd, &mut rc);
        }
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);

        let mem_dc = unsafe { CreateCompatibleDC(hdc) };
        let bmp = unsafe { CreateCompatibleBitmap(hdc, w, h) };
        let old_bmp = unsafe { SelectObject(mem_dc, bmp as _) };

        self.hit_rects.clear();

        unsafe {
            SetBkMode(mem_dc, TRANSPARENT as i32);

            let bg_brush = CreateSolidBrush(CLR_BG_TOOLBAR);
            FillRect(mem_dc, &rc, bg_brush);
            DeleteObject(bg_brush as _);

            if self.settings.drive_bar_mode == DriveBarMode::Single {
                self.draw_top_bar(mem_dc, w);
            }
            self.draw_pane_chrome(mem_dc, PaneSide::Left);
            self.draw_pane_chrome(mem_dc, PaneSide::Right);

            let sp_brush = CreateSolidBrush(CLR_SPLITTER);
            FillRect(mem_dc, &self.splitter_rect, sp_brush);
            DeleteObject(sp_brush as _);

            self.draw_fkey_bar(mem_dc, w, h);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(bmp as _);
            DeleteDC(mem_dc);
            EndPaint(self.hwnd, &ps);
        }
    }

    unsafe fn draw_pill_button(
        &mut self,
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        rc: RECT,
        label: &str,
        bg_clr: COLORREF,
        txt_clr: COLORREF,
        bold: bool,
        action: HitAction,
    ) {
        let fill = unsafe { CreateSolidBrush(bg_clr) };
        let border = unsafe { CreateSolidBrush(CLR_BORDER) };
        unsafe {
            FillRect(hdc, &rc, fill);
            FrameRect(hdc, &rc, border);
            DeleteObject(fill as _);
            DeleteObject(border as _);

            SelectObject(
                hdc,
                if bold { self.font_bold } else { self.font_small } as _,
            );
            SetTextColor(hdc, txt_clr);
            let mut lw = to_wide(label);
            let mut trc = rc;
            DrawTextW(
                hdc,
                lw.as_mut_ptr(),
                -1,
                &mut trc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
        self.hit_rects.push(HitRect { rect: rc, action });
    }

    unsafe fn draw_top_bar(&mut self, hdc: windows_sys::Win32::Graphics::Gdi::HDC, w: i32) {
        let s = tr();
        let bar_rc = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: TOP_BAR_H,
        };
        let bg = unsafe { CreateSolidBrush(CLR_BG_TOOLBAR) };
        unsafe {
            FillRect(hdc, &bar_rc, bg);
            DeleteObject(bg as _);
        }

        let pen = unsafe { CreatePen(PS_SOLID as i32, 1, CLR_BORDER) };
        let old_pen = unsafe { SelectObject(hdc, pen as _) };
        unsafe {
            MoveToEx(hdc, 0, TOP_BAR_H - 1, ptr::null_mut());
            LineTo(hdc, w, TOP_BAR_H - 1);
            SelectObject(hdc, old_pen);
            DeleteObject(pen as _);
        }

        let active_path = self.active_pane().cur_tab().path.to_string_lossy().to_string();
        let active_drive = active_path
            .chars()
            .next()
            .map(|c| c.to_ascii_uppercase())
            .unwrap_or('C');

        let mut x = 8;
        if self.settings.drive_bar_mode == DriveBarMode::Single {
            let drives_clone = self.drives.clone();
            for d in drives_clone {
                let btn_rc = RECT {
                    left: x,
                    top: 5,
                    right: x + 34,
                    bottom: TOP_BAR_H - 5,
                };
                let is_cur = d.letter == active_drive;
                unsafe {
                    self.draw_pill_button(
                        hdc,
                        btn_rc,
                        &format!("{}:", d.letter),
                        if is_cur {
                            CLR_ACCENT_ACTIVE
                        } else {
                            CLR_TAB_ACTIVE
                        },
                        if is_cur {
                            rgb(255, 255, 255)
                        } else {
                            CLR_TEXT_DARK
                        },
                        is_cur,
                        HitAction::Drive(None, d.letter),
                    );
                }
                x += 38;
            }
        }

        // Tree View, Calc Size & View Mode buttons (for active pane's selected tab in Single mode)
        let active_tab = self.active_pane().cur_tab();
        let tree_on = active_tab.tree_mode;
        let calc_on = active_tab.calc_dir_size;
        let vmode = active_tab.view_mode;

        let tree_rc = RECT {
            left: x + 4,
            top: 4,
            right: x + 64,
            bottom: TOP_BAR_H - 4,
        };
        unsafe {
            self.draw_pill_button(
                hdc,
                tree_rc,
                if tree_on { s.btn_tree_on } else { s.btn_tree_off },
                if tree_on { CLR_ACTIVE_BTN_BG } else { CLR_TAB_ACTIVE },
                if tree_on { CLR_ACCENT_ACTIVE } else { CLR_TEXT_DARK },
                tree_on,
                HitAction::PaneTreeToggle(None),
            );
        }
        x += 68;

        let calc_rc = RECT {
            left: x,
            top: 4,
            right: x + 60,
            bottom: TOP_BAR_H - 4,
        };
        unsafe {
            self.draw_pill_button(
                hdc,
                calc_rc,
                if calc_on { s.btn_calc_on } else { s.btn_calc_off },
                if calc_on { CLR_ACTIVE_GREEN_BG } else { CLR_TAB_ACTIVE },
                if calc_on { CLR_ACTIVE_GREEN_TXT } else { CLR_TEXT_DARK },
                calc_on,
                HitAction::PaneCalcSizeToggle(None),
            );
        }
        x += 66;

        let view_btns = [
            (s.btn_view_list, ViewMode::List, 44),
            (s.btn_view_details, ViewMode::Details, 44),
            (s.btn_view_thumbs, ViewMode::Thumbnails, 50),
        ];
        for (lbl, mode, bw) in view_btns {
            let vrc = RECT {
                left: x,
                top: 4,
                right: x + bw,
                bottom: TOP_BAR_H - 4,
            };
            let sel = vmode == mode;
            unsafe {
                self.draw_pill_button(
                    hdc,
                    vrc,
                    lbl,
                    if sel { CLR_ACTIVE_BTN_BG } else { CLR_TAB_ACTIVE },
                    if sel { CLR_ACCENT_ACTIVE } else { CLR_TEXT_DARK },
                    sel,
                    HitAction::PaneViewMode(None, mode),
                );
            }
            x += bw + 2;
        }
        x += 6;

        // Disk space info in remaining space (when Single drive bar mode)
        if self.settings.drive_bar_mode == DriveBarMode::Single && w - x > 90 {
            if let Some(ds) = self.active_pane().disk_space.clone() {
                let vol = if ds.volume_label.is_empty() {
                    ds.fs_name.clone()
                } else {
                    format!("{} · {}", ds.volume_label, ds.fs_name)
                };
                let info = format!(
                    "{}:\\ [{}]  {} {} / {}",
                    active_drive,
                    vol,
                    s.lbl_free,
                    format_size(ds.free_bytes),
                    format_size(ds.total_bytes)
                );
                let mut info_rc = RECT {
                    left: x + 6,
                    top: 0,
                    right: w - 12,
                    bottom: TOP_BAR_H,
                };
                let mut iw = to_wide(&info);
                unsafe {
                    SelectObject(hdc, self.font_small as _);
                    SetTextColor(hdc, CLR_TEXT_MUTED);
                    DrawTextW(
                        hdc,
                        iw.as_mut_ptr(),
                        -1,
                        &mut info_rc,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );
                }
            }
        }
    }

    unsafe fn draw_pane_chrome(
        &mut self,
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        side: PaneSide,
    ) {
        let s = tr();
        let is_active_pane = self.active_side == side;
        let accent = if is_active_pane {
            CLR_ACCENT_ACTIVE
        } else {
            CLR_ACCENT_INACTIVE
        };

        let (
            drive_bar_rc,
            tab_bar_rc,
            status_rc,
            pane_rc,
            active_tab,
            tab_titles,
            stats,
            filter_active,
            pane_path,
            pane_disk,
            in_tree,
            calc_on,
            vmode,
            in_zip,
        ) = {
            let p = self.pane(side);
            let titles: Vec<(String, bool)> = p
                .tabs
                .iter()
                .map(|t| (t.display_title(), t.locked))
                .collect();
            let cur = p.cur_tab();
            let st = cur.stats();
            let fa = !cur.filter.trim().is_empty();
            (
                p.drive_bar_rect,
                p.tab_bar_rect,
                p.status_rect,
                p.pane_rect,
                p.active_tab,
                titles,
                st,
                fa,
                cur.path.to_string_lossy().to_string(),
                p.disk_space.clone(),
                cur.tree_mode,
                cur.calc_dir_size,
                cur.view_mode,
                cur.zip_loc.is_some(),
            )
        };

        // --- Per-Pane Drive + Selected-Tab Controls Bar (placed right under the Tab Strip!) ---
        if self.settings.drive_bar_mode == DriveBarMode::Both {
            let db_bg = unsafe { CreateSolidBrush(CLR_TAB_ACTIVE) };
            unsafe {
                FillRect(hdc, &drive_bar_rc, db_bg);
                DeleteObject(db_bg as _);
            }

            // Right-aligned selected-tab controls: [Names][List][Thumb] | [Tree][Size]
            let mut rx = drive_bar_rc.right - 4;
            let right_btns: [(&str, i32, bool, bool, HitAction); 5] = [
                (
                    s.btn_view_thumbs,
                    48,
                    vmode == ViewMode::Thumbnails,
                    false,
                    HitAction::PaneViewMode(Some(side), ViewMode::Thumbnails),
                ),
                (
                    s.btn_view_details,
                    40,
                    vmode == ViewMode::Details,
                    false,
                    HitAction::PaneViewMode(Some(side), ViewMode::Details),
                ),
                (
                    s.btn_view_list,
                    40,
                    vmode == ViewMode::List,
                    false,
                    HitAction::PaneViewMode(Some(side), ViewMode::List),
                ),
                (
                    if calc_on { s.btn_calc_on } else { s.btn_calc_off },
                    54,
                    calc_on,
                    true,
                    HitAction::PaneCalcSizeToggle(Some(side)),
                ),
                (
                    if in_tree { s.btn_tree_on } else { s.btn_tree_off },
                    54,
                    in_tree,
                    false,
                    HitAction::PaneTreeToggle(Some(side)),
                ),
            ];
            for (lbl, bw, active, is_green, action) in right_btns {
                if rx - bw < drive_bar_rc.left + 80 {
                    break;
                }
                let brc = RECT {
                    left: rx - bw,
                    top: drive_bar_rc.top + 3,
                    right: rx,
                    bottom: drive_bar_rc.bottom - 3,
                };
                let (bg_c, txt_c) = if active {
                    if is_green {
                        (CLR_ACTIVE_GREEN_BG, CLR_ACTIVE_GREEN_TXT)
                    } else {
                        (CLR_ACTIVE_BTN_BG, CLR_ACCENT_ACTIVE)
                    }
                } else {
                    (CLR_BG_TOOLBAR, CLR_TEXT_DARK)
                };
                unsafe {
                    self.draw_pill_button(hdc, brc, lbl, bg_c, txt_c, active, action);
                }
                rx -= bw + 3;
            }

            // Left-aligned drive buttons for this pane's selected tab
            let cur_drive = pane_path
                .chars()
                .next()
                .map(|c| c.to_ascii_uppercase())
                .unwrap_or('C');
            let mut dx = drive_bar_rc.left + 4;
            let drives_clone = self.drives.clone();
            for d in drives_clone {
                if dx + 30 > rx - 4 {
                    break;
                }
                let drc = RECT {
                    left: dx,
                    top: drive_bar_rc.top + 3,
                    right: dx + 28,
                    bottom: drive_bar_rc.bottom - 3,
                };
                let is_cur = d.letter == cur_drive;
                unsafe {
                    self.draw_pill_button(
                        hdc,
                        drc,
                        &format!("{}:", d.letter),
                        if is_cur { accent } else { CLR_BG_TOOLBAR },
                        if is_cur {
                            rgb(255, 255, 255)
                        } else {
                            CLR_TEXT_DARK
                        },
                        is_cur,
                        HitAction::Drive(Some(side), d.letter),
                    );
                }
                dx += 31;
            }
            if rx - dx > 60 {
                if let Some(ds) = pane_disk {
                    let info = format!(
                        "{} {} / {}",
                        s.lbl_free,
                        format_size(ds.free_bytes),
                        format_size(ds.total_bytes)
                    );
                    let mut irc = RECT {
                        left: dx + 4,
                        top: drive_bar_rc.top,
                        right: rx - 4,
                        bottom: drive_bar_rc.bottom,
                    };
                    let mut iw = to_wide(&info);
                    unsafe {
                        SelectObject(hdc, self.font_small as _);
                        SetTextColor(hdc, CLR_TEXT_MUTED);
                        DrawTextW(
                            hdc,
                            iw.as_mut_ptr(),
                            -1,
                            &mut irc,
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                        );
                    }
                }
            }
        }

        // --- Tab Bar ---
        let tb_bg = unsafe { CreateSolidBrush(CLR_BG_TABBAR) };
        unsafe {
            FillRect(hdc, &tab_bar_rc, tb_bg);
            DeleteObject(tb_bg as _);
        }

        let max_x = tab_bar_rc.right - 30;
        let tab_count = tab_titles.len().max(1) as i32;
        let avail_w = (max_x - tab_bar_rc.left - 4).max(60);
        let tab_w = (avail_w / tab_count).clamp(74, 175);
        let mut tx = tab_bar_rc.left + 2;

        for (i, (title, locked)) in tab_titles.iter().enumerate() {
            if tx + 40 > max_x {
                break;
            }
            let right_edge = (tx + tab_w - 2).min(max_x);
            let trc = RECT {
                left: tx,
                top: tab_bar_rc.top + 3,
                right: right_edge,
                bottom: tab_bar_rc.bottom,
            };
            let is_cur = i == active_tab;

            let fill = unsafe {
                CreateSolidBrush(if is_cur {
                    CLR_TAB_ACTIVE
                } else {
                    CLR_TAB_INACTIVE
                })
            };
            let border = unsafe { CreateSolidBrush(CLR_BORDER) };
            unsafe {
                FillRect(hdc, &trc, fill);
                FrameRect(hdc, &trc, border);
                DeleteObject(fill as _);
                DeleteObject(border as _);
            }

            if is_cur {
                let top_line = RECT {
                    left: trc.left,
                    top: trc.top,
                    right: trc.right,
                    bottom: trc.top + 3,
                };
                let acc_b = unsafe { CreateSolidBrush(accent) };
                unsafe {
                    FillRect(hdc, &top_line, acc_b);
                    DeleteObject(acc_b as _);
                }
            }

            let close_rc = RECT {
                left: trc.right - 19,
                top: trc.top + 4,
                right: trc.right - 3,
                bottom: trc.bottom - 3,
            };

            let mut text_rc = RECT {
                left: trc.left + 7,
                top: trc.top + 2,
                right: close_rc.left - 2,
                bottom: trc.bottom,
            };

            unsafe {
                SelectObject(
                    hdc,
                    if is_cur { self.font_bold } else { self.font_small } as _,
                );
                SetTextColor(
                    hdc,
                    if *locked {
                        CLR_LOCK_BADGE
                    } else if is_cur {
                        CLR_TEXT_DARK
                    } else {
                        CLR_TEXT_MUTED
                    },
                );
                let mut tw = to_wide(title);
                DrawTextW(
                    hdc,
                    tw.as_mut_ptr(),
                    -1,
                    &mut text_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );

                SelectObject(hdc, self.font_small as _);
                if *locked {
                    SetTextColor(hdc, CLR_LOCK_BADGE);
                    let mut lw = to_wide("L");
                    let mut crc = close_rc;
                    DrawTextW(
                        hdc,
                        lw.as_mut_ptr(),
                        -1,
                        &mut crc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                } else if tab_titles.len() > 1 {
                    SetTextColor(hdc, CLR_TEXT_MUTED);
                    let mut xw = to_wide("×");
                    let mut crc = close_rc;
                    DrawTextW(
                        hdc,
                        xw.as_mut_ptr(),
                        -1,
                        &mut crc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    self.hit_rects.push(HitRect {
                        rect: close_rc,
                        action: HitAction::TabClose(side, i),
                    });
                }
            }

            self.hit_rects.push(HitRect {
                rect: trc,
                action: HitAction::TabSelect(side, i),
            });
            tx += tab_w;
        }

        let plus_rc = RECT {
            left: (tx + 2).min(tab_bar_rc.right - 26),
            top: tab_bar_rc.top + 4,
            right: (tx + 24).min(tab_bar_rc.right - 4),
            bottom: tab_bar_rc.bottom - 2,
        };
        unsafe {
            self.draw_pill_button(
                hdc,
                plus_rc,
                "+",
                CLR_TAB_ACTIVE,
                CLR_ACCENT_ACTIVE,
                true,
                HitAction::TabNew(side),
            );
        }
        if plus_rc.right < tab_bar_rc.right {
            self.hit_rects.push(HitRect {
                rect: RECT {
                    left: plus_rc.right,
                    top: tab_bar_rc.top,
                    right: tab_bar_rc.right,
                    bottom: tab_bar_rc.bottom,
                },
                action: HitAction::TabBarEmpty(side),
            });
        }

        let accent_bar = RECT {
            left: pane_rc.left,
            top: tab_bar_rc.bottom,
            right: pane_rc.right,
            bottom: tab_bar_rc.bottom + 2,
        };
        let acc_brush = unsafe { CreateSolidBrush(accent) };
        unsafe {
            FillRect(hdc, &accent_bar, acc_brush);
            DeleteObject(acc_brush as _);
        }

        let filter_lbl_rc = RECT {
            left: pane_rc.left + 4,
            top: status_rc.top - FILTER_BAR_H,
            right: pane_rc.left + 48,
            bottom: status_rc.top,
        };
        unsafe {
            SelectObject(hdc, self.font_small as _);
            SetTextColor(
                hdc,
                if filter_active {
                    CLR_ACCENT_ACTIVE
                } else {
                    CLR_TEXT_MUTED
                },
            );
            let mut flw = to_wide(s.lbl_filter);
            let mut frc = filter_lbl_rc;
            DrawTextW(
                hdc,
                flw.as_mut_ptr(),
                -1,
                &mut frc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }

        // --- Panel Status Bar ---
        let st_bg = unsafe {
            CreateSolidBrush(if is_active_pane {
                rgb(235, 243, 252)
            } else {
                CLR_BG_TOOLBAR
            })
        };
        unsafe {
            FillRect(hdc, &status_rc, st_bg);
            DeleteObject(st_bg as _);
        }

        let mut prefix = String::new();
        if in_zip {
            prefix.push_str("[ZIP] ");
        }
        if in_tree {
            prefix.push_str(s.tag_tree.trim_start());
            prefix.push(' ');
        }
        let u = s.st_items_unit;
        let status_text = if stats.marked_count > 0 {
            format!(
                "{}{} {}{} ({})  |  {} {}{}, {} {}{} ({} {})",
                prefix,
                s.st_selected,
                stats.marked_count,
                u,
                format_size(stats.marked_bytes),
                s.st_files,
                stats.total_files,
                u,
                s.st_folders,
                stats.total_dirs,
                u,
                s.st_total,
                format_size(stats.total_bytes)
            )
        } else {
            format!(
                "{}{} {}{}, {} {}{}  |  {} {}",
                prefix,
                s.st_files,
                stats.total_files,
                u,
                s.st_folders,
                stats.total_dirs,
                u,
                s.st_total,
                format_size(stats.total_bytes)
            )
        };
        let mut s_rc = RECT {
            left: status_rc.left + 8,
            top: status_rc.top,
            right: status_rc.right - 8,
            bottom: status_rc.bottom,
        };
        let mut sw = to_wide(&status_text);
        unsafe {
            SelectObject(
                hdc,
                if stats.marked_count > 0 {
                    self.font_bold
                } else {
                    self.font_small
                } as _,
            );
            SetTextColor(
                hdc,
                if stats.marked_count > 0 {
                    CLR_TEXT_MARKED
                } else {
                    CLR_TEXT_DARK
                },
            );
            DrawTextW(
                hdc,
                sw.as_mut_ptr(),
                -1,
                &mut s_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }
    }

    unsafe fn draw_fkey_bar(
        &mut self,
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        w: i32,
        h: i32,
    ) {
        let s = tr();
        let top = h - FKEY_BAR_H;
        let bar_rc = RECT {
            left: 0,
            top,
            right: w,
            bottom: h,
        };
        let bg = unsafe { CreateSolidBrush(CLR_FKEY_BG) };
        unsafe {
            FillRect(hdc, &bar_rc, bg);
            DeleteObject(bg as _);
        }

        let items = [
            ("F3", s.fkey_view),
            ("F4", s.fkey_edit),
            ("F5", s.fkey_copy),
            ("F6", s.fkey_move),
            ("F7", s.fkey_mkdir),
            ("F8", s.fkey_delete),
            ("Alt+F7", s.fkey_search),
            ("Ctrl+T", s.fkey_newtab),
        ];
        let n = items.len() as i32;
        let btn_w = w / n;

        for (i, (key, lbl)) in items.iter().enumerate() {
            let left = i as i32 * btn_w + 3;
            let right = if i as i32 == n - 1 {
                w - 3
            } else {
                (i as i32 + 1) * btn_w - 2
            };
            let rc = RECT {
                left,
                top: top + 3,
                right,
                bottom: h - 3,
            };
            unsafe {
                self.draw_pill_button(
                    hdc,
                    rc,
                    &format!("{} {}", key, lbl),
                    CLR_TAB_ACTIVE,
                    CLR_FKEY_KEY,
                    false,
                    HitAction::FKey(i),
                );
            }
        }
    }

    fn save_current_session(&self, force_settings_only_if_disabled: bool) {
        if !self.settings.save_session_on_exit && !force_settings_only_if_disabled {
            return;
        }
        let mut wp: WINDOWPLACEMENT = unsafe { std::mem::zeroed() };
        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        unsafe {
            GetWindowPlacement(self.hwnd, &mut wp);
        }
        let r = wp.rcNormalPosition;
        let session = AppSession {
            settings: self.settings.clone(),
            left_tabs: self.left.tabs.iter().map(TabState::to_config).collect(),
            left_active: self.left.active_tab,
            right_tabs: self.right.tabs.iter().map(TabState::to_config).collect(),
            right_active: self.right.active_tab,
            active_side_right: self.active_side == PaneSide::Right,
            split_ratio: self.split_ratio,
            win_x: r.left,
            win_y: r.top,
            win_w: (r.right - r.left).max(640),
            win_h: (r.bottom - r.top).max(400),
            maximized: wp.showCmd == SW_SHOWMAXIMIZED as u32,
            bookmarks: self.bookmarks.clone(),
        };
        save_session(&session);
    }
}

fn build_main_menu(bookmarks: &[Bookmark]) -> HMENU {
    let s = tr();
    unsafe {
        let menu = CreateMenu();

        let m_file = CreatePopupMenu();
        AppendMenuW(m_file, MF_STRING, IDM_FILE_VIEW, to_wide(s.mi_view).as_ptr());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_EDIT, to_wide(s.mi_edit).as_ptr());
        AppendMenuW(m_file, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_COPY, to_wide(s.mi_copy).as_ptr());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_MOVE, to_wide(s.mi_move).as_ptr());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_RENAME, to_wide(s.mi_rename).as_ptr());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_MKDIR, to_wide(s.mi_mkdir).as_ptr());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_DEL_RECYCLE, to_wide(s.mi_del_recycle).as_ptr());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_DEL_PERM, to_wide(s.mi_del_perm).as_ptr());
        AppendMenuW(m_file, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_SEARCH, to_wide(s.mi_search).as_ptr());
        AppendMenuW(m_file, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_file, MF_STRING, IDM_FILE_EXIT, to_wide(s.mi_exit).as_ptr());
        AppendMenuW(menu, MF_POPUP, m_file as usize, to_wide(s.menu_file).as_ptr());

        let m_tab = CreatePopupMenu();
        AppendMenuW(m_tab, MF_STRING, IDM_TAB_NEW, to_wide(s.mi_tab_new).as_ptr());
        AppendMenuW(m_tab, MF_STRING, IDM_TAB_CLOSE, to_wide(s.mi_tab_close).as_ptr());
        AppendMenuW(m_tab, MF_STRING, IDM_TAB_LOCK, to_wide(s.mi_tab_lock).as_ptr());
        AppendMenuW(m_tab, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_tab, MF_STRING, IDM_TAB_CLOSE_OTHERS, to_wide(s.mi_tab_close_others).as_ptr());
        AppendMenuW(menu, MF_POPUP, m_tab as usize, to_wide(s.menu_tab).as_ptr());

        let m_view = CreatePopupMenu();
        AppendMenuW(
            m_view,
            MF_STRING,
            IDM_VIEW_MODE_LIST,
            to_wide(s.mi_view_mode_list).as_ptr(),
        );
        AppendMenuW(
            m_view,
            MF_STRING,
            IDM_VIEW_MODE_DETAILS,
            to_wide(s.mi_view_mode_details).as_ptr(),
        );
        AppendMenuW(
            m_view,
            MF_STRING,
            IDM_VIEW_MODE_THUMBS,
            to_wide(s.mi_view_mode_thumbs).as_ptr(),
        );
        AppendMenuW(m_view, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_view, MF_STRING, IDM_VIEW_TREE, to_wide(s.mi_view_tree).as_ptr());
        AppendMenuW(m_view, MF_STRING, IDM_VIEW_CALC_SIZE, to_wide(s.mi_view_calc_size).as_ptr());
        AppendMenuW(m_view, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_view, MF_STRING, IDM_VIEW_HIDDEN, to_wide(s.mi_view_hidden).as_ptr());
        AppendMenuW(m_view, MF_STRING, IDM_VIEW_SWAP, to_wide(s.mi_view_swap).as_ptr());
        AppendMenuW(m_view, MF_STRING, IDM_VIEW_SYNC, to_wide(s.mi_view_sync).as_ptr());
        AppendMenuW(m_view, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_view, MF_STRING, IDM_VIEW_REFRESH, to_wide(s.mi_view_refresh).as_ptr());
        AppendMenuW(menu, MF_POPUP, m_view as usize, to_wide(s.menu_view).as_ptr());

        let m_bm = CreatePopupMenu();
        AppendMenuW(m_bm, MF_STRING, IDM_BM_ADD, to_wide(s.mi_bm_add).as_ptr());
        AppendMenuW(m_bm, MF_STRING, IDM_BM_MANAGE, to_wide(s.mi_bm_manage).as_ptr());
        if !bookmarks.is_empty() {
            AppendMenuW(m_bm, MF_SEPARATOR, 0, ptr::null());
            for (i, bm) in bookmarks.iter().take(200).enumerate() {
                let line = format!("{}  ({})", bm.name, bm.path);
                AppendMenuW(
                    m_bm,
                    MF_STRING,
                    IDM_BM_ITEM_BASE + i,
                    to_wide(&line).as_ptr(),
                );
            }
        }
        AppendMenuW(menu, MF_POPUP, m_bm as usize, to_wide(s.menu_bookmarks).as_ptr());

        let m_set = CreatePopupMenu();
        AppendMenuW(m_set, MF_STRING, IDM_SET_DIALOG, to_wide(s.mi_set_dialog).as_ptr());
        AppendMenuW(m_set, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(
            m_set,
            MF_STRING,
            IDM_SET_DRIVE_SINGLE,
            to_wide(s.mi_set_drive_single).as_ptr(),
        );
        AppendMenuW(
            m_set,
            MF_STRING,
            IDM_SET_DRIVE_BOTH,
            to_wide(s.mi_set_drive_both).as_ptr(),
        );
        AppendMenuW(m_set, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_set, MF_STRING, IDM_SET_CTX_APP, to_wide(s.mi_set_ctx_app).as_ptr());
        AppendMenuW(m_set, MF_STRING, IDM_SET_CTX_WIN, to_wide(s.mi_set_ctx_win).as_ptr());
        AppendMenuW(m_set, MF_SEPARATOR, 0, ptr::null());

        let m_lang = CreatePopupMenu();
        AppendMenuW(m_lang, MF_STRING, IDM_SET_LANG_AUTO, to_wide(s.mi_lang_auto).as_ptr());
        AppendMenuW(m_lang, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_lang, MF_STRING, IDM_SET_LANG_KO, to_wide("한국어 (Korean)").as_ptr());
        AppendMenuW(m_lang, MF_STRING, IDM_SET_LANG_EN, to_wide("English").as_ptr());
        AppendMenuW(m_lang, MF_STRING, IDM_SET_LANG_JA, to_wide("日本語 (Japanese)").as_ptr());
        AppendMenuW(m_lang, MF_STRING, IDM_SET_LANG_ZH, to_wide("中文简体 (Chinese)").as_ptr());
        AppendMenuW(m_set, MF_POPUP, m_lang as usize, to_wide(s.mi_set_lang).as_ptr());

        AppendMenuW(m_set, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(m_set, MF_STRING, IDM_SET_OPEN_INI, to_wide(s.mi_set_open_ini).as_ptr());
        AppendMenuW(menu, MF_POPUP, m_set as usize, to_wide(s.menu_settings).as_ptr());

        let m_help = CreatePopupMenu();
        AppendMenuW(m_help, MF_STRING, IDM_HELP_KEYS, to_wide(s.mi_help_keys).as_ptr());
        AppendMenuW(m_help, MF_STRING, IDM_HELP_ABOUT, to_wide(s.mi_help_about).as_ptr());
        AppendMenuW(menu, MF_POPUP, m_help as usize, to_wide(s.menu_help).as_ptr());

        menu
    }
}

fn layout_pane(p: &mut PaneControls, x: i32, y: i32, w: i32, h: i32, show_pane_drive_bar: bool) {
    p.pane_rect = RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    };
    // Tab bar at the very top of each pane; selected tab's drive/size/tree/view bar sits right beneath it!
    p.tab_bar_rect = RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + TAB_BAR_H,
    };
    let drive_top = y + TAB_BAR_H + 2;
    let drive_h = if show_pane_drive_bar { PANE_DRIVE_H } else { 0 };
    p.drive_bar_rect = RECT {
        left: x,
        top: drive_top,
        right: x + w,
        bottom: drive_top + drive_h,
    };
    let addr_y = drive_top + drive_h + 2;
    let btn_w = 26;
    let addr_h = ADDR_BAR_H - 4;
    let nav_total = btn_w * 4 + 4;
    let list_y = addr_y + ADDR_BAR_H - 1;
    let status_y = y + h - STATUS_BAR_H;
    let filter_y = status_y - FILTER_BAR_H;
    let list_h = (filter_y - list_y - 2).max(40);

    p.status_rect = RECT {
        left: x,
        top: status_y,
        right: x + w,
        bottom: y + h,
    };

    unsafe {
        SetWindowPos(p.btn_back, ptr::null_mut(), x + 2, addr_y, btn_w, addr_h, SWP_NOZORDER);
        SetWindowPos(
            p.btn_fwd,
            ptr::null_mut(),
            x + 2 + btn_w,
            addr_y,
            btn_w,
            addr_h,
            SWP_NOZORDER,
        );
        SetWindowPos(
            p.btn_up,
            ptr::null_mut(),
            x + 2 + btn_w * 2,
            addr_y,
            btn_w,
            addr_h,
            SWP_NOZORDER,
        );
        SetWindowPos(
            p.btn_bm,
            ptr::null_mut(),
            x + 2 + btn_w * 3,
            addr_y,
            btn_w,
            addr_h,
            SWP_NOZORDER,
        );
        SetWindowPos(
            p.addr,
            ptr::null_mut(),
            x + nav_total + 2,
            addr_y,
            (w - nav_total - 5).max(80),
            addr_h,
            SWP_NOZORDER,
        );

        SetWindowPos(p.list, ptr::null_mut(), x + 1, list_y, (w - 2).max(80), list_h, SWP_NOZORDER);

        let fclr_w = 24;
        SetWindowPos(
            p.filter,
            ptr::null_mut(),
            x + 48,
            filter_y + 1,
            (w - 48 - fclr_w - 4).max(60),
            FILTER_BAR_H - 3,
            SWP_NOZORDER,
        );
        SetWindowPos(
            p.btn_fclr,
            ptr::null_mut(),
            x + w - fclr_w - 2,
            filter_y + 1,
            fclr_w,
            FILTER_BAR_H - 3,
            SWP_NOZORDER,
        );
    }
}

fn create_pane_controls(
    parent: HWND,
    hinst: windows_sys::Win32::Foundation::HMODULE,
    side: PaneSide,
    font: HFONT,
    icons: &IconCache,
    tabs: Vec<TabState>,
    active_tab: usize,
) -> PaneControls {
    let s = tr();
    let (id_list, id_addr, id_filter, id_back, id_fwd, id_up, id_bm, id_fclr) = match side {
        PaneSide::Left => (
            ID_LEFT_LIST,
            ID_LEFT_ADDR,
            ID_LEFT_FILTER,
            ID_LEFT_BACK,
            ID_LEFT_FWD,
            ID_LEFT_UP,
            ID_LEFT_BM,
            ID_LEFT_FCLR,
        ),
        PaneSide::Right => (
            ID_RIGHT_LIST,
            ID_RIGHT_ADDR,
            ID_RIGHT_FILTER,
            ID_RIGHT_BACK,
            ID_RIGHT_FWD,
            ID_RIGHT_UP,
            ID_RIGHT_BM,
            ID_RIGHT_FCLR,
        ),
    };

    let btn_cls = to_wide("BUTTON");
    let edit_cls = to_wide("EDIT");

    unsafe {
        let mk_btn = |txt: &str, id: usize| {
            let h = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(txt).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
                0,
                0,
                24,
                24,
                parent,
                id as _,
                hinst,
                ptr::null(),
            );
            SendMessageW(h, WM_SETFONT, font as WPARAM, 1);
            h
        };

        let btn_back = mk_btn("◀", id_back);
        let btn_fwd = mk_btn("▶", id_fwd);
        let btn_up = mk_btn("▲", id_up);
        let btn_bm = mk_btn("★", id_bm);
        let btn_fclr = mk_btn("×", id_fclr);

        let addr = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide("").as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            0,
            0,
            200,
            24,
            parent,
            id_addr as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(addr, WM_SETFONT, font as WPARAM, 1);

        let filter = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide("").as_ptr(),
            WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32,
            0,
            0,
            160,
            22,
            parent,
            id_filter as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(filter, WM_SETFONT, font as WPARAM, 1);

        let list = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            WC_LISTVIEWW,
            ptr::null(),
            WS_CHILD
                | WS_VISIBLE
                | WS_TABSTOP
                | LVS_REPORT
                | LVS_OWNERDATA
                | LVS_SHOWSELALWAYS
                | LVS_SINGLESEL
                | LVS_SHAREIMAGELISTS
                | LVS_AUTOARRANGE,
            0,
            0,
            400,
            400,
            parent,
            id_list as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(list, WM_SETFONT, font as WPARAM, 1);
        SendMessageW(
            list,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            0,
            (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as LPARAM,
        );
        if icons.small_image_list != 0 {
            SendMessageW(
                list,
                LVM_SETIMAGELIST,
                LVSIL_SMALL as WPARAM,
                icons.small_image_list as LPARAM,
            );
        }
        let thumbs = ThumbnailStore::new();
        if thumbs.iml != 0 {
            SendMessageW(
                list,
                LVM_SETIMAGELIST,
                LVSIL_NORMAL as WPARAM,
                thumbs.iml as LPARAM,
            );
        }

        let cols = [
            (s.col_name, 240, LVCFMT_LEFT),
            (s.col_ext, 68, LVCFMT_LEFT),
            (s.col_size, 92, LVCFMT_RIGHT),
            (s.col_date, 128, LVCFMT_LEFT),
            (s.col_attr, 54, LVCFMT_LEFT),
        ];
        for (i, (title, cx, fmt)) in cols.iter().enumerate() {
            let mut tw = to_wide(title);
            let col = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH | LVCF_FMT,
                fmt: *fmt,
                cx: *cx,
                pszText: tw.as_mut_ptr(),
                cchTextMax: 0,
                iSubItem: i as i32,
                iImage: 0,
                iOrder: 0,
                cxMin: 0,
                cxDefault: 0,
                cxIdeal: 0,
            };
            SendMessageW(list, LVM_INSERTCOLUMNW, i, &col as *const LVCOLUMNW as LPARAM);
        }

        PaneControls {
            list,
            addr,
            filter,
            btn_back,
            btn_fwd,
            btn_up,
            btn_bm,
            btn_fclr,
            tabs,
            active_tab,
            disk_space: None,
            thumbs,
            thumb_cancel: Arc::new(AtomicBool::new(false)),
            drive_bar_rect: std::mem::zeroed(),
            tab_bar_rect: std::mem::zeroed(),
            status_rect: std::mem::zeroed(),
            pane_rect: std::mem::zeroed(),
            suppress_filter_event: false,
        }
    }
}

fn is_key_down(vk: u16) -> bool {
    unsafe { (GetKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn get_edit_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        from_wide_null(&buf)
    }
}

fn pt_in_rect(rc: &RECT, x: i32, y: i32) -> bool {
    x >= rc.left && x < rc.right && y >= rc.top && y < rc.bottom
}

fn create_font(height: i32, bold: bool) -> HFONT {
    let face = to_wide("Malgun Gothic");
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            if bold { FW_BOLD } else { FW_NORMAL } as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            0,
            DEFAULT_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            face.as_ptr(),
        )
    }
}

/// Entry point for the main Win32 dual-pane GUI window.
pub fn run_app() {
    // Initialize system default language first (so default bookmarks/labels match OS language)
    apply_language_pref(LanguagePref::Auto);
    let session = load_session();
    apply_language_pref(session.settings.language);

    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdMainWnd");

    let app_icon_big: HICON =
        unsafe { LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE) as HICON };
    let app_icon_small: HICON =
        unsafe { LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 16, 16, 0) as HICON };

    unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(main_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: app_icon_big,
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    }

    let hmenu = build_main_menu(&session.bookmarks);
    let title = to_wide(tr().app_title);
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            session.win_x,
            session.win_y,
            session.win_w,
            session.win_h,
            ptr::null_mut(),
            hmenu,
            hinst,
            ptr::null(),
        )
    };

    unsafe {
        if !app_icon_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, app_icon_big as LPARAM);
        }
        if !app_icon_small.is_null() {
            SendMessageW(
                hwnd,
                WM_SETICON,
                ICON_SMALL as WPARAM,
                app_icon_small as LPARAM,
            );
        }
    }

    let font_ui = create_font(-14, false);
    let font_bold = create_font(-14, true);
    let font_small = create_font(-12, false);
    let icons = IconCache::new();

    // Parallel pre-scan of Left & Right active directories + disk space before displaying the window!
    let mut left_tabs: Vec<TabState> = session.left_tabs.iter().map(TabState::from_config).collect();
    let mut right_tabs: Vec<TabState> = session.right_tabs.iter().map(TabState::from_config).collect();
    let l_idx = session.left_active.min(left_tabs.len().saturating_sub(1));
    let r_idx = session.right_active.min(right_tabs.len().saturating_sub(1));
    let l_path = left_tabs[l_idx].path.clone();
    let r_path = right_tabs[r_idx].path.clone();
    let show_hidden_init = session.settings.show_hidden;

    let ((l_entries, l_disk), (r_entries, r_disk)) = std::thread::scope(|s| {
        let right_job = s.spawn(|| (read_directory_fast(&r_path).ok(), get_disk_space(&r_path)));
        let left_res = (read_directory_fast(&l_path).ok(), get_disk_space(&l_path));
        let right_res = right_job.join().unwrap_or((None, None));
        (left_res, right_res)
    });

    if let Some(entries) = l_entries {
        let tab = &mut left_tabs[l_idx];
        tab.all_entries = entries;
        tab.loaded = true;
        tab.apply_sort_and_filter(show_hidden_init);
    }
    if let Some(entries) = r_entries {
        let tab = &mut right_tabs[r_idx];
        tab.all_entries = entries;
        tab.loaded = true;
        tab.apply_sort_and_filter(show_hidden_init);
    }

    let mut left = create_pane_controls(
        hwnd,
        hinst,
        PaneSide::Left,
        font_ui,
        &icons,
        left_tabs,
        l_idx,
    );
    left.disk_space = l_disk;
    let mut right = create_pane_controls(
        hwnd,
        hinst,
        PaneSide::Right,
        font_ui,
        &icons,
        right_tabs,
        r_idx,
    );
    right.disk_space = r_disk;

    let active_side = if session.active_side_right {
        PaneSide::Right
    } else {
        PaneSide::Left
    };

    let mut state = Box::new(AppState {
        hwnd,
        hmenu,
        left,
        right,
        active_side,
        settings: session.settings,
        split_ratio: session.split_ratio,
        dragging_splitter: false,
        splitter_rect: unsafe { std::mem::zeroed() },
        drives: list_drives(),
        bookmarks: session.bookmarks,
        icons,
        font_ui,
        font_bold,
        font_small,
        hit_rects: Vec::with_capacity(80),
        disp_str: String::with_capacity(260),
        disp_buf: Vec::with_capacity(512),
        dir_size_queue: Arc::new(Mutex::new(Vec::new())),
        dir_size_cancel: Arc::new(AtomicBool::new(false)),
        thumb_queue: Arc::new(Mutex::new(Vec::new())),
    });

    state.layout_controls();
    for side in [PaneSide::Left, PaneSide::Right] {
        let loaded = state.pane(side).cur_tab().loaded;
        if loaded {
            let p = state.pane_mut(side);
            let addr_w = to_wide(&p.cur_tab().display_address());
            let cnt = p.cur_tab().visible_len();
            let calc_tab = p.cur_tab().calc_dir_size;
            unsafe {
                SetWindowTextW(p.addr, addr_w.as_ptr());
                SendMessageW(p.list, LVM_SETITEMCOUNT, cnt, 0);
            }
            state.update_column_headers(side);
            state.set_list_cursor(side, 0);
            if calc_tab {
                state.calc_all_dir_sizes(side);
            }
            state.apply_pane_view_mode(side);
        } else {
            state.load_pane_directory(side, None, false);
        }
    }
    state.sync_menu_checks();
    state.invalidate_chrome();

    let state_ptr = Box::into_raw(state);
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        ShowWindow(hwnd, if session.maximized { SW_MAXIMIZE } else { SW_SHOW });
        let focus_lv = (*state_ptr).active_pane().list;
        SetFocus(focus_lv);
    }

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
        let handled = if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
            let root = unsafe { GetAncestor(msg.hwnd, GA_ROOT) };
            if root != hwnd && !root.is_null() {
                handle_modeless_key(root, msg.hwnd, msg.wParam as u16)
            } else {
                let st = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState };
                if !st.is_null() {
                    let st_ref = unsafe { &mut *st };
                    handle_global_key(st_ref, msg.hwnd, msg.wParam as u16)
                } else {
                    false
                }
            }
        } else {
            false
        };

        if !handled {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn handle_global_key(st: &mut AppState, target_hwnd: HWND, vk: u16) -> bool {
    let is_left_lv = target_hwnd == st.left.list;
    let is_right_lv = target_hwnd == st.right.list;
    let is_left_addr = target_hwnd == st.left.addr;
    let is_right_addr = target_hwnd == st.right.addr;
    let is_left_filter = target_hwnd == st.left.filter;
    let is_right_filter = target_hwnd == st.right.filter;
    let is_main = target_hwnd == st.hwnd;

    if !(is_left_lv
        || is_right_lv
        || is_left_addr
        || is_right_addr
        || is_left_filter
        || is_right_filter
        || is_main)
    {
        return false;
    }

    let ctrl = is_key_down(VK_CONTROL);
    let shift = is_key_down(VK_SHIFT);
    let alt = is_key_down(VK_MENU);

    if is_left_addr || is_right_addr {
        let side = if is_left_addr {
            PaneSide::Left
        } else {
            PaneSide::Right
        };
        if vk == VK_RETURN {
            let raw = get_edit_text(target_hwnd);
            let p = normalize_path(&raw);
            st.set_active_side(side, true);
            st.navigate(side, p, None);
            return true;
        }
        if vk == VK_ESCAPE {
            let cur = st.pane(side).cur_tab().display_address();
            unsafe {
                SetWindowTextW(target_hwnd, to_wide(&cur).as_ptr());
                SetFocus(st.pane(side).list);
            }
            return true;
        }
        return false;
    }

    if is_left_filter || is_right_filter {
        let side = if is_left_filter {
            PaneSide::Left
        } else {
            PaneSide::Right
        };
        if vk == VK_RETURN {
            unsafe {
                SetFocus(st.pane(side).list);
            }
            return true;
        }
        if vk == VK_ESCAPE {
            st.pane_mut(side).cur_tab_mut().filter.clear();
            unsafe {
                SetWindowTextW(target_hwnd, to_wide("").as_ptr());
                SetFocus(st.pane(side).list);
            }
            let show = st.settings.show_hidden;
            let p = st.pane_mut(side);
            p.cur_tab_mut().rebuild_visible(show);
            let cnt = p.cur_tab().visible_len();
            unsafe {
                SendMessageW(p.list, LVM_SETITEMCOUNT, cnt, 0);
                InvalidateRect(p.list, ptr::null(), 0);
            }
            st.invalidate_chrome();
            return true;
        }
        return false;
    }

    let side = if is_left_lv {
        PaneSide::Left
    } else if is_right_lv {
        PaneSide::Right
    } else {
        st.active_side
    };

    if alt && !ctrl {
        match vk {
            VK_F1 => {
                st.show_drive_menu(PaneSide::Left);
                return true;
            }
            VK_F2 => {
                st.show_drive_menu(PaneSide::Right);
                return true;
            }
            VK_F7 => {
                let dir = st.pane(side).cur_tab().path.clone();
                show_search_dialog(st.hwnd, &dir);
                return true;
            }
            VK_LEFT => {
                st.navigate_back(side);
                return true;
            }
            VK_RIGHT => {
                st.navigate_forward(side);
                return true;
            }
            VK_RETURN => {
                if shift {
                    st.calc_all_dir_sizes(side);
                } else if st.pane(side).cur_tab().zip_loc.is_none() {
                    if let Some(r) = st.focused_row(side) {
                        let tab = st.pane(side).cur_tab();
                        if let Some(e) = tab.visible_entry(r) {
                            if !e.is_parent {
                                let full = e.resolve_path(&tab.path);
                                shell_properties(st.hwnd, &full);
                            }
                        }
                    }
                }
                return true;
            }
            _ => {}
        }
    }

    if ctrl && !alt {
        match vk {
            VK_TAB => {
                st.cycle_tab(side, if shift { -1 } else { 1 });
                return true;
            }
            0x31 /* 1 */ => {
                st.set_pane_view_mode(side, ViewMode::List);
                return true;
            }
            0x32 /* 2 */ => {
                st.set_pane_view_mode(side, ViewMode::Details);
                return true;
            }
            0x33 /* 3 */ => {
                st.set_pane_view_mode(side, ViewMode::Thumbnails);
                return true;
            }
            0x54 /* T */ => {
                let p = st.pane(side).cur_tab().path.clone();
                st.add_tab(side, p, true);
                return true;
            }
            0x57 /* W */ => {
                let idx = st.pane(side).active_tab;
                st.close_tab(side, idx);
                return true;
            }
            0x52 /* R */ => {
                st.load_pane_directory(side, None, false);
                return true;
            }
            0x4C /* L */ => {
                let addr = st.pane(side).addr;
                unsafe {
                    SetFocus(addr);
                    SendMessageW(addr, EM_SETSEL, 0, -1);
                }
                return true;
            }
            0x53 /* S */ => {
                let flt = st.pane(side).filter;
                unsafe {
                    SetFocus(flt);
                    SendMessageW(flt, EM_SETSEL, 0, -1);
                }
                return true;
            }
            0x44 /* D */ => {
                st.show_bookmark_popup(None);
                return true;
            }
            0x48 /* H */ => {
                st.toggle_hidden();
                return true;
            }
            0x55 /* U */ => {
                st.swap_panes();
                return true;
            }
            0x41 /* A */ => {
                st.toggle_select_all(side);
                return true;
            }
            0x43 /* C */ => {
                let paths = st.target_paths(side);
                let text = paths
                    .iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("\r\n");
                if !text.is_empty() {
                    copy_text_to_clipboard(st.hwnd, &text);
                }
                return true;
            }
            _ => {}
        }
    }

    if !ctrl && !alt {
        match vk {
            VK_TAB => {
                let next = st.active_side.opposite();
                st.set_active_side(next, true);
                return true;
            }
            VK_RETURN => {
                st.activate_focused_item(side);
                return true;
            }
            VK_BACK => {
                st.navigate_up(side);
                return true;
            }
            VK_RIGHT if st.pane(side).cur_tab().tree_mode => {
                if let Some(r) = st.focused_row(side) {
                    st.toggle_tree_node(side, r, Some(true));
                    return true;
                }
            }
            VK_LEFT if st.pane(side).cur_tab().tree_mode => {
                if let Some(r) = st.focused_row(side) {
                    st.toggle_tree_node(side, r, Some(false));
                    return true;
                }
            }
            VK_SPACE => {
                st.toggle_mark_current(side, true);
                return true;
            }
            VK_INSERT => {
                st.toggle_mark_current(side, false);
                return true;
            }
            VK_F2 => {
                st.load_pane_directory(side, None, false);
                return true;
            }
            VK_F3 => {
                st.cmd_view_f3();
                return true;
            }
            VK_F4 => {
                st.cmd_edit_f4();
                return true;
            }
            VK_F5 => {
                st.cmd_copy_or_move(false);
                return true;
            }
            VK_F6 => {
                if shift {
                    st.cmd_rename_shift_f6();
                } else {
                    st.cmd_copy_or_move(true);
                }
                return true;
            }
            VK_F7 => {
                st.cmd_mkdir_f7();
                return true;
            }
            VK_F8 | VK_DELETE => {
                st.cmd_delete_f8(shift);
                return true;
            }
            VK_MULTIPLY => {
                st.invert_selection(side);
                return true;
            }
            VK_ADD => {
                st.select_by_pattern(side, true);
                return true;
            }
            VK_SUBTRACT => {
                st.select_by_pattern(side, false);
                return true;
            }
            VK_ESCAPE => {
                if !st.pane(side).cur_tab().filter.is_empty() {
                    let show = st.settings.show_hidden;
                    let p = st.pane_mut(side);
                    p.cur_tab_mut().filter.clear();
                    p.suppress_filter_event = true;
                    unsafe {
                        SetWindowTextW(p.filter, to_wide("").as_ptr());
                    }
                    p.suppress_filter_event = false;
                    p.cur_tab_mut().rebuild_visible(show);
                    let cnt = p.cur_tab().visible_len();
                    unsafe {
                        SendMessageW(p.list, LVM_SETITEMCOUNT, cnt, 0);
                        InvalidateRect(p.list, ptr::null(), 0);
                    }
                    st.invalidate_chrome();
                    return true;
                }
            }
            _ => {}
        }
    }

    false
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState };
    if ptr.is_null() {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    let st = unsafe { &mut *ptr };

    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            st.paint_chrome();
            return 0;
        }
        WM_SIZE => {
            st.layout_controls();
            return 0;
        }
        WM_SETCURSOR => {
            let mut pt = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut pt);
                ScreenToClient(hwnd, &mut pt);
            }
            if pt_in_rect(&st.splitter_rect, pt.x, pt.y) {
                unsafe {
                    SetCursor(LoadCursorW(ptr::null_mut(), IDC_SIZEWE));
                }
                return 1;
            }
            for hr in &st.hit_rects {
                if pt_in_rect(&hr.rect, pt.x, pt.y) {
                    if !matches!(hr.action, HitAction::TabBarEmpty(_)) {
                        unsafe {
                            SetCursor(LoadCursorW(ptr::null_mut(), IDC_HAND));
                        }
                        return 1;
                    }
                }
            }
        }
        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if pt_in_rect(&st.splitter_rect, x, y) {
                st.dragging_splitter = true;
                unsafe {
                    SetCapture(hwnd);
                }
                return 0;
            }
            let hit = st
                .hit_rects
                .iter()
                .find(|hr| pt_in_rect(&hr.rect, x, y))
                .map(|hr| hr.action.clone());
            if let Some(action) = hit {
                match action {
                    HitAction::Drive(target_side, letter) => {
                        let side = target_side.unwrap_or(st.active_side);
                        st.set_active_side(side, true);
                        st.navigate(side, PathBuf::from(format!(r"{}:\", letter)), None);
                    }
                    HitAction::PaneTreeToggle(target_side) => {
                        let side = target_side.unwrap_or(st.active_side);
                        st.set_active_side(side, true);
                        st.toggle_tree_mode(side);
                    }
                    HitAction::PaneCalcSizeToggle(target_side) => {
                        let side = target_side.unwrap_or(st.active_side);
                        st.set_active_side(side, true);
                        st.toggle_calc_dir_size(side);
                    }
                    HitAction::PaneViewMode(target_side, mode) => {
                        let side = target_side.unwrap_or(st.active_side);
                        st.set_active_side(side, true);
                        st.set_pane_view_mode(side, mode);
                    }
                    HitAction::TabClose(side, idx) => {
                        st.set_active_side(side, true);
                        st.close_tab(side, idx);
                    }
                    HitAction::TabSelect(side, idx) => {
                        st.set_active_side(side, true);
                        st.switch_tab(side, idx);
                    }
                    HitAction::TabNew(side) => {
                        let p = st.pane(side).cur_tab().path.clone();
                        st.set_active_side(side, true);
                        st.add_tab(side, p, true);
                    }
                    HitAction::TabBarEmpty(side) => {
                        st.set_active_side(side, true);
                    }
                    HitAction::FKey(idx) => match idx {
                        0 => st.cmd_view_f3(),
                        1 => st.cmd_edit_f4(),
                        2 => st.cmd_copy_or_move(false),
                        3 => st.cmd_copy_or_move(true),
                        4 => st.cmd_mkdir_f7(),
                        5 => st.cmd_delete_f8(is_key_down(VK_SHIFT)),
                        6 => {
                            let dir = st.active_pane().cur_tab().path.clone();
                            show_search_dialog(hwnd, &dir);
                        }
                        7 => {
                            let side = st.active_side;
                            let p = st.pane(side).cur_tab().path.clone();
                            st.add_tab(side, p, true);
                        }
                        _ => {}
                    },
                }
                return 0;
            }
        }
        WM_LBUTTONDBLCLK => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            if pt_in_rect(&st.splitter_rect, x, y) {
                st.split_ratio = 0.5;
                st.layout_controls();
                return 0;
            }
            let hit = st
                .hit_rects
                .iter()
                .find(|hr| pt_in_rect(&hr.rect, x, y))
                .map(|hr| hr.action.clone());
            match hit {
                Some(HitAction::TabBarEmpty(side)) => {
                    let p = st.pane(side).cur_tab().path.clone();
                    st.set_active_side(side, true);
                    st.add_tab(side, p, true);
                    return 0;
                }
                Some(HitAction::TabSelect(side, idx)) => {
                    if let Some(root) =
                        st.pane(side).tabs.get(idx).and_then(|t| t.lock_root.clone())
                    {
                        st.set_active_side(side, true);
                        st.switch_tab(side, idx);
                        st.navigate(side, root, None);
                        return 0;
                    }
                }
                _ => {}
            }
        }
        WM_MBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let hit = st
                .hit_rects
                .iter()
                .find(|hr| pt_in_rect(&hr.rect, x, y))
                .map(|hr| hr.action.clone());
            if let Some(HitAction::TabSelect(side, idx)) = hit {
                st.close_tab(side, idx);
                return 0;
            }
        }
        WM_RBUTTONUP => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let hit = st
                .hit_rects
                .iter()
                .find(|hr| pt_in_rect(&hr.rect, x, y))
                .map(|hr| hr.action.clone());
            if let Some(HitAction::TabSelect(side, idx)) = hit {
                let mut pt = POINT { x, y };
                unsafe {
                    ClientToScreen(hwnd, &mut pt);
                }
                st.show_tab_context_menu(side, idx, pt);
                return 0;
            }
        }
        WM_MOUSEMOVE => {
            if st.dragging_splitter {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let mut rc: RECT = unsafe { std::mem::zeroed() };
                unsafe {
                    GetClientRect(hwnd, &mut rc);
                }
                let w = (rc.right - rc.left).max(400) as f32;
                st.split_ratio = ((x as f32) / w).clamp(0.2, 0.8);
                st.layout_controls();
                return 0;
            }
        }
        WM_LBUTTONUP => {
            if st.dragging_splitter {
                st.dragging_splitter = false;
                unsafe {
                    ReleaseCapture();
                }
                return 0;
            }
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let notif = (wparam >> 16) & 0xFFFF;

            // Dynamic Bookmark menu items
            if (IDM_BM_ITEM_BASE..IDM_BM_ITEM_BASE + 200).contains(&id) {
                let idx = id - IDM_BM_ITEM_BASE;
                if let Some(bm) = st.bookmarks.get(idx).cloned() {
                    let side = st.active_side;
                    st.navigate(side, PathBuf::from(&bm.path), None);
                }
                return 0;
            }

            match id {
                IDM_FILE_VIEW => st.cmd_view_f3(),
                IDM_FILE_EDIT => st.cmd_edit_f4(),
                IDM_FILE_COPY => st.cmd_copy_or_move(false),
                IDM_FILE_MOVE => st.cmd_copy_or_move(true),
                IDM_FILE_RENAME => st.cmd_rename_shift_f6(),
                IDM_FILE_MKDIR => st.cmd_mkdir_f7(),
                IDM_FILE_DEL_RECYCLE => st.cmd_delete_f8(false),
                IDM_FILE_DEL_PERM => st.cmd_delete_f8(true),
                IDM_FILE_SEARCH => {
                    let dir = st.active_pane().cur_tab().path.clone();
                    show_search_dialog(hwnd, &dir);
                }
                IDM_FILE_EXIT => unsafe {
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                },

                IDM_TAB_NEW => {
                    let side = st.active_side;
                    let p = st.pane(side).cur_tab().path.clone();
                    st.add_tab(side, p, true);
                }
                IDM_TAB_CLOSE => {
                    let side = st.active_side;
                    let idx = st.pane(side).active_tab;
                    st.close_tab(side, idx);
                }
                IDM_TAB_LOCK => {
                    let side = st.active_side;
                    let idx = st.pane(side).active_tab;
                    st.toggle_tab_lock(side, idx);
                }
                IDM_TAB_CLOSE_OTHERS => {
                    let side = st.active_side;
                    let idx = st.pane(side).active_tab;
                    st.close_other_tabs(side, idx);
                }

                IDM_VIEW_MODE_LIST => {
                    let side = st.active_side;
                    st.set_pane_view_mode(side, ViewMode::List);
                }
                IDM_VIEW_MODE_DETAILS => {
                    let side = st.active_side;
                    st.set_pane_view_mode(side, ViewMode::Details);
                }
                IDM_VIEW_MODE_THUMBS => {
                    let side = st.active_side;
                    st.set_pane_view_mode(side, ViewMode::Thumbnails);
                }
                IDM_VIEW_TREE => {
                    let side = st.active_side;
                    st.toggle_tree_mode(side);
                }
                IDM_VIEW_CALC_SIZE => {
                    let side = st.active_side;
                    st.toggle_calc_dir_size(side);
                }
                IDM_VIEW_HIDDEN => st.toggle_hidden(),
                IDM_VIEW_SWAP => st.swap_panes(),
                IDM_VIEW_SYNC => st.sync_opposite_to_active(),
                IDM_VIEW_REFRESH => st.refresh_both(),

                IDM_BM_ADD => st.cmd_add_bookmark_current(),
                IDM_BM_MANAGE => {
                    let side = st.active_side;
                    let cur = st.pane(side).cur_tab().path.clone();
                    if let Some(jump) = show_bookmark_manager(hwnd, &mut st.bookmarks, &cur) {
                        st.navigate(side, jump, None);
                    }
                    st.rebuild_menu_and_labels();
                    st.save_current_session(true);
                }

                IDM_SET_DIALOG => st.open_settings_dialog(),
                IDM_SET_DRIVE_SINGLE => {
                    st.settings.drive_bar_mode = DriveBarMode::Single;
                    st.layout_controls();
                    st.save_current_session(true);
                    st.sync_menu_checks();
                }
                IDM_SET_DRIVE_BOTH => {
                    st.settings.drive_bar_mode = DriveBarMode::Both;
                    st.layout_controls();
                    st.save_current_session(true);
                    st.sync_menu_checks();
                }
                IDM_SET_CTX_APP => {
                    st.settings.context_menu_mode = ContextMenuMode::App;
                    st.save_current_session(true);
                    st.sync_menu_checks();
                }
                IDM_SET_CTX_WIN => {
                    st.settings.context_menu_mode = ContextMenuMode::Windows;
                    st.save_current_session(true);
                    st.sync_menu_checks();
                }
                IDM_SET_LANG_AUTO => st.set_language_pref(LanguagePref::Auto),
                IDM_SET_LANG_KO => st.set_language_pref(LanguagePref::Ko),
                IDM_SET_LANG_EN => st.set_language_pref(LanguagePref::En),
                IDM_SET_LANG_JA => st.set_language_pref(LanguagePref::Ja),
                IDM_SET_LANG_ZH => st.set_language_pref(LanguagePref::Zh),
                IDM_SET_OPEN_INI => {
                    st.save_current_session(true);
                    let p = ini_path();
                    shell_edit(hwnd, &st.settings.editor, &p);
                }

                IDM_HELP_KEYS => {
                    let s = tr();
                    msg_info(hwnd, s.help_keys_title, s.help_keys_body);
                }
                IDM_HELP_ABOUT => {
                    let s = tr();
                    msg_info(
                        hwnd,
                        s.help_about_title,
                        &format!(
                            "{}\n\n{} {}",
                            s.help_about_desc,
                            s.set_ini_label,
                            ini_path().display()
                        ),
                    );
                }

                // Pane Buttons
                ID_LEFT_BACK => {
                    st.set_active_side(PaneSide::Left, true);
                    st.navigate_back(PaneSide::Left);
                }
                ID_LEFT_FWD => {
                    st.set_active_side(PaneSide::Left, true);
                    st.navigate_forward(PaneSide::Left);
                }
                ID_LEFT_UP => {
                    st.set_active_side(PaneSide::Left, true);
                    st.navigate_up(PaneSide::Left);
                }
                ID_LEFT_BM => {
                    st.set_active_side(PaneSide::Left, true);
                    st.show_bookmark_popup(None);
                }
                ID_RIGHT_BACK => {
                    st.set_active_side(PaneSide::Right, true);
                    st.navigate_back(PaneSide::Right);
                }
                ID_RIGHT_FWD => {
                    st.set_active_side(PaneSide::Right, true);
                    st.navigate_forward(PaneSide::Right);
                }
                ID_RIGHT_UP => {
                    st.set_active_side(PaneSide::Right, true);
                    st.navigate_up(PaneSide::Right);
                }
                ID_RIGHT_BM => {
                    st.set_active_side(PaneSide::Right, true);
                    st.show_bookmark_popup(None);
                }
                ID_LEFT_FCLR | ID_RIGHT_FCLR => {
                    let side = if id == ID_LEFT_FCLR {
                        PaneSide::Left
                    } else {
                        PaneSide::Right
                    };
                    let show = st.settings.show_hidden;
                    let p = st.pane_mut(side);
                    p.cur_tab_mut().filter.clear();
                    p.suppress_filter_event = true;
                    unsafe {
                        SetWindowTextW(p.filter, to_wide("").as_ptr());
                    }
                    p.suppress_filter_event = false;
                    p.cur_tab_mut().rebuild_visible(show);
                    let cnt = p.cur_tab().visible_len();
                    unsafe {
                        SendMessageW(p.list, LVM_SETITEMCOUNT, cnt, 0);
                        InvalidateRect(p.list, ptr::null(), 0);
                        SetFocus(p.list);
                    }
                    st.invalidate_chrome();
                }
                ID_LEFT_FILTER | ID_RIGHT_FILTER if notif == EN_CHANGE as usize => {
                    let side = if id == ID_LEFT_FILTER {
                        PaneSide::Left
                    } else {
                        PaneSide::Right
                    };
                    if !st.pane(side).suppress_filter_event {
                        let txt = get_edit_text(st.pane(side).filter);
                        let show = st.settings.show_hidden;
                        let p = st.pane_mut(side);
                        p.cur_tab_mut().filter = txt;
                        p.cur_tab_mut().rebuild_visible(show);
                        let cnt = p.cur_tab().visible_len();
                        unsafe {
                            SendMessageW(p.list, LVM_SETITEMCOUNT, cnt, 0);
                            InvalidateRect(p.list, ptr::null(), 0);
                        }
                        st.invalidate_chrome();
                    }
                }
                _ => {}
            }
            return 0;
        }
        WM_NOTIFY => {
            if lparam == 0 {
                return 0;
            }
            let hdr = unsafe { &*(lparam as *const NMHDR) };
            let side = if hdr.hwndFrom == st.left.list {
                Some(PaneSide::Left)
            } else if hdr.hwndFrom == st.right.list {
                Some(PaneSide::Right)
            } else {
                None
            };

            if let Some(side) = side {
                match hdr.code {
                    NM_SETFOCUS => {
                        if st.active_side != side {
                            st.set_active_side(side, false);
                        }
                    }
                    NM_DBLCLK => {
                        st.set_active_side(side, false);
                        st.activate_focused_item(side);
                    }
                    NM_RCLICK => {
                        st.show_list_context_menu(side);
                    }
                    LVN_COLUMNCLICK => {
                        let nmlv = unsafe { &*(lparam as *const NMLISTVIEW) };
                        let col = match nmlv.iSubItem {
                            0 => Some(SortColumn::Name),
                            1 => Some(SortColumn::Ext),
                            2 => Some(SortColumn::Size),
                            3 => Some(SortColumn::Date),
                            _ => None,
                        };
                        if let Some(c) = col {
                            let show = st.settings.show_hidden;
                            let is_tree = {
                                let p = st.pane_mut(side);
                                let tab = p.cur_tab_mut();
                                if tab.sort_col == c {
                                    tab.sort_asc = !tab.sort_asc;
                                } else {
                                    tab.sort_col = c;
                                    tab.sort_asc = true;
                                }
                                tab.tree_mode
                            };
                            if is_tree {
                                st.load_pane_directory(side, None, false);
                            } else {
                                let p = st.pane_mut(side);
                                p.cur_tab_mut().apply_sort_and_filter(show);
                                unsafe {
                                    InvalidateRect(p.list, ptr::null(), 0);
                                }
                                st.update_column_headers(side);
                            }
                        }
                    }
                    LVN_GETDISPINFOW => {
                        let disp = unsafe { &mut *(lparam as *mut NMLVDISPINFOW) };
                        let row = disp.item.iItem as usize;
                        let sub = disp.item.iSubItem;
                        let mask = disp.item.mask;

                        let icon_needed = (mask & LVIF_IMAGE) != 0 && sub == 0;
                        let text_needed = (mask & LVIF_TEXT) != 0;
                        let (in_tree, vmode) = {
                            let t = st.pane(side).cur_tab();
                            (t.tree_mode, t.view_mode)
                        };

                        // Zero-allocation cell rendering using reusable `disp_str` and `disp_buf`!
                        let icon_resolve: Option<(bool, i32)> = {
                            let pane = match side {
                                PaneSide::Left => &mut st.left,
                                PaneSide::Right => &mut st.right,
                            };
                            let tab_root = pane.cur_tab().path.clone();
                            let is_zip = pane.cur_tab().zip_loc.is_some();
                            if let Some(e) = pane.cur_tab().visible_entry(row) {
                                if text_needed {
                                    st.disp_str.clear();
                                    match sub {
                                        0 => {
                                            if e.is_parent {
                                                st.disp_str.push_str("[..]");
                                            } else if in_tree && vmode != ViewMode::Thumbnails {
                                                for _ in 0..e.depth {
                                                    st.disp_str.push_str("   ");
                                                }
                                                if e.is_dir {
                                                    st.disp_str.push_str(if e.is_expanded {
                                                        "▾ "
                                                    } else {
                                                        "▸ "
                                                    });
                                                    st.disp_str.push_str(&e.name);
                                                } else {
                                                    st.disp_str.push_str("   ");
                                                    if vmode == ViewMode::Details {
                                                        st.disp_str.push_str(e.stem());
                                                    } else {
                                                        st.disp_str.push_str(&e.name);
                                                    }
                                                }
                                            } else if e.is_dir || vmode != ViewMode::Details {
                                                st.disp_str.push_str(&e.name);
                                            } else {
                                                st.disp_str.push_str(e.stem());
                                            }
                                        }
                                        1 => st.disp_str.push_str(e.ext()),
                                        2 => {
                                            if e.is_parent {
                                                st.disp_str.push_str("<UP>");
                                            } else if e.is_dir {
                                                match e.dir_size {
                                                    Some(sz) => format_size_into(sz, &mut st.disp_str),
                                                    None => st.disp_str.push_str("<DIR>"),
                                                }
                                            } else {
                                                format_size_into(e.size, &mut st.disp_str);
                                            }
                                        }
                                        3 => format_filetime_into(e.modified, &mut st.disp_str),
                                        4 => {
                                            if !e.is_parent {
                                                format_attributes_into(e.attributes, &mut st.disp_str);
                                            }
                                        }
                                        _ => {}
                                    }
                                    to_wide_into(&st.disp_str, &mut st.disp_buf);
                                    disp.item.pszText = st.disp_buf.as_mut_ptr();
                                }

                                if icon_needed {
                                    if vmode == ViewMode::Thumbnails {
                                        let is_dir = e.is_dir;
                                        let ext_l = e.ext_lower().to_string();
                                        let full_opt = if !is_dir && !is_zip && is_image_ext(&ext_l) {
                                            Some(e.resolve_path(&tab_root))
                                        } else {
                                            None
                                        };
                                        disp.item.iImage = pane.thumbs.index_for(
                                            is_dir,
                                            &ext_l,
                                            full_opt.as_deref(),
                                        );
                                        None
                                    } else if e.icon_index >= 0 {
                                        disp.item.iImage = e.icon_index;
                                        None
                                    } else {
                                        let idx = st.icons.icon_for(e.is_dir, e.ext_lower());
                                        disp.item.iImage = idx;
                                        Some((true, idx))
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        };

                        if let Some((true, idx)) = icon_resolve {
                            if let Some(em) = st.pane_mut(side).cur_tab_mut().visible_entry_mut(row) {
                                em.icon_index = idx;
                            }
                        }
                        return 0;
                    }
                    windows_sys::Win32::UI::Controls::NM_CUSTOMDRAW => {
                        let cd = unsafe { &mut *(lparam as *mut NMLVCUSTOMDRAW) };
                        let nmcd: &NMCUSTOMDRAW = &cd.nmcd;
                        match nmcd.dwDrawStage {
                            CDDS_PREPAINT => return CDRF_NOTIFYITEMDRAW as LRESULT,
                            CDDS_ITEMPREPAINT => {
                                let row = nmcd.dwItemSpec;
                                let tab = st.pane(side).cur_tab();
                                let vmode = tab.view_mode;
                                if let Some(e) = tab.visible_entry(row) {
                                    if e.marked {
                                        cd.clrText = CLR_TEXT_MARKED;
                                        cd.clrTextBk = CLR_BG_MARKED;
                                    } else {
                                        cd.clrTextBk = if vmode == ViewMode::Details && row % 2 == 1 {
                                            CLR_BG_ROW_ALT
                                        } else {
                                            CLR_BG_ROW_NORM
                                        };
                                        if e.is_hidden() || e.is_system() {
                                            cd.clrText = CLR_TEXT_HIDDEN;
                                        } else if e.is_dir {
                                            cd.clrText = CLR_TEXT_DIR;
                                        } else {
                                            cd.clrText = CLR_TEXT_DARK;
                                        }
                                    }
                                }
                                return CDRF_NEWFONT as LRESULT;
                            }
                            _ => return CDRF_DODEFAULT as LRESULT,
                        }
                    }
                    _ => {}
                }
            }
        }
        WM_APP_THUMB_READY => {
            let drained: Vec<ThumbReadyItem> = st
                .thumb_queue
                .lock()
                .map(|mut q| q.drain(..).collect())
                .unwrap_or_default();
            for item in drained {
                let hbmp = item.hbmp_raw as windows_sys::Win32::Graphics::Gdi::HBITMAP;
                let pane = st.pane_mut(item.side);
                let tab = pane.cur_tab();
                if tab.path == item.tab_path && tab.view_mode == ViewMode::Thumbnails {
                    pane.thumbs.register_rendered(item.file_path.clone(), hbmp);
                    let tab_root = pane.cur_tab().path.clone();
                    if let Some(row) = pane.cur_tab().visible_indices.iter().position(|&idx| {
                        pane.cur_tab().all_entries[idx].matches_path(&tab_root, &item.file_path)
                    }) {
                        unsafe {
                            SendMessageW(pane.list, LVM_REDRAWITEMS, row, row as LPARAM);
                        }
                    }
                } else {
                    unsafe {
                        DeleteObject(hbmp as _);
                    }
                }
            }
            return 0;
        }
        WM_APP_DIR_SIZE_RESULT => {
            let drained: Vec<DirSizeResult> = st
                .dir_size_queue
                .lock()
                .map(|mut q| q.drain(..).collect())
                .unwrap_or_default();
            let mut need_left = false;
            let mut need_right = false;
            for res in drained {
                let p = st.pane_mut(res.side);
                let tab = p.cur_tab_mut();
                if tab.path == res.tab_path && tab.zip_loc.is_none() {
                    let tab_root = tab.path.clone();
                    if let Some(entry) = tab
                        .all_entries
                        .iter_mut()
                        .find(|e| e.matches_path(&tab_root, &res.dir_path))
                    {
                        entry.dir_size = Some(res.size);
                        if res.side == PaneSide::Left {
                            need_left = true;
                        } else {
                            need_right = true;
                        }
                    }
                }
            }
            if need_left {
                unsafe {
                    InvalidateRect(st.left.list, ptr::null(), 0);
                }
            }
            if need_right {
                unsafe {
                    InvalidateRect(st.right.list, ptr::null(), 0);
                }
            }
            if need_left || need_right {
                st.invalidate_chrome();
            }
            return 0;
        }
        WM_APP_NAVIGATE_TO => {
            if lparam != 0 {
                let target = unsafe { Box::from_raw(lparam as *mut PathBuf) };
                let side = st.active_side;
                if target.is_dir() {
                    st.navigate(side, *target, None);
                } else if let Some(parent) = target.parent() {
                    let fname = target.file_name().map(|n| n.to_string_lossy().to_string());
                    st.navigate(side, parent.to_path_buf(), fname.as_deref());
                }
                st.set_active_side(side, true);
            }
            return 0;
        }
        WM_CLOSE => {
            st.dir_size_cancel.store(true, Ordering::Relaxed);
            st.left.thumb_cancel.store(true, Ordering::Relaxed);
            st.right.thumb_cancel.store(true, Ordering::Relaxed);
            st.save_current_session(false);
            unsafe {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        WM_DESTROY => {
            st.dir_size_cancel.store(true, Ordering::Relaxed);
            unsafe {
                DeleteObject(st.font_ui as _);
                DeleteObject(st.font_bold as _);
                DeleteObject(st.font_small as _);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = Box::from_raw(ptr);
                PostQuitMessage(0);
            }
            return 0;
        }
        _ => {}
    }

    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
