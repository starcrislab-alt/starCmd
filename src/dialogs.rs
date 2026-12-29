use crate::config::ini_path;
use crate::i18n::{tr, LanguagePref};
use crate::model::{Bookmark, ContextMenuMode, DriveBarMode, UserSettings};
use crate::win_util::{format_filetime, format_size, from_wide_null, to_wide};
use crate::worker::{
    spawn_file_op, spawn_parallel_search, FileOpHandle, FileOpKind, SearchHit, SearchQuery,
    SearchSession, WM_APP_FILE_OP_DONE, WM_APP_FILE_OP_PROGRESS, WM_APP_SEARCH_DONE,
    WM_APP_SEARCH_UPDATE,
};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, DeleteObject, GetSysColorBrush, COLOR_BTNFACE, DEFAULT_CHARSET, DEFAULT_PITCH,
    DEFAULT_QUALITY, FF_DONTCARE, FW_NORMAL, HFONT, OUT_DEFAULT_PRECIS,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    EM_SETSEL, LVCF_FMT, LVCF_TEXT, LVCF_WIDTH, LVCFMT_LEFT, LVCFMT_RIGHT, LVCOLUMNW, LVIF_TEXT,
    LVITEMW, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETITEMCOUNT,
    LVN_GETDISPINFOW, LVNI_SELECTED, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_OWNERDATA,
    LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR, NMLVDISPINFOW, NM_DBLCLK, PBM_SETPOS,
    PBM_SETRANGE32, PROGRESS_CLASSW, WC_LISTVIEWW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, SetFocus, VK_ESCAPE, VK_RETURN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClassNameW, GetClientRect,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    LoadCursorW, PostMessageW, RegisterClassW, SendMessageW, SetWindowLongPtrW, SetWindowPos,
    SetWindowTextW, ShowWindow, TranslateMessage, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX,
    BS_AUTORADIOBUTTON, BS_DEFPUSHBUTTON, BS_GROUPBOX, BS_PUSHBUTTON, CB_ADDSTRING, CB_GETCURSEL,
    CB_SETCURSEL, CBS_DROPDOWNLIST, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, ES_AUTOHSCROLL,
    ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY, GWLP_USERDATA, IDC_ARROW, LB_ADDSTRING,
    LB_DELETESTRING, LB_GETCURSEL, LB_RESETCONTENT, LB_SETCURSEL, LBN_DBLCLK, LBS_NOTIFY, MSG,
    SW_SHOW, SWP_NOZORDER, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_KEYDOWN, WM_NOTIFY, WM_SETFONT,
    WM_SIZE, WNDCLASSW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_EX_CLIENTEDGE,
    WS_GROUP, WS_HSCROLL, WS_OVERLAPPED, WS_OVERLAPPEDWINDOW, WS_SYSMENU, WS_TABSTOP,
    WS_THICKFRAME, WS_VISIBLE, WS_VSCROLL,
};

pub const WM_APP_NAVIGATE_TO: u32 = 0x8000 + 120;

/// Handle keyboard shortcuts inside modeless dialogs (F3 Viewer, Alt+F7 Search).
pub fn handle_modeless_key(root_hwnd: HWND, target_hwnd: HWND, vk: u16) -> bool {
    let mut cls_buf = [0u16; 64];
    let len = unsafe { GetClassNameW(root_hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32) };
    if len <= 0 {
        return false;
    }
    let cls = from_wide_null(&cls_buf[..len as usize]);
    if cls == "StarCmdViewerWnd" {
        if vk == VK_ESCAPE {
            unsafe {
                DestroyWindow(root_hwnd);
            }
            return true;
        }
        if vk == 0x48 /* 'H' */ {
            unsafe {
                SendMessageW(root_hwnd, WM_COMMAND, ID_VIEWER_TOGGLE_HEX, 0);
            }
            return true;
        }
    } else if cls == "StarCmdSearchWnd" {
        if vk == VK_ESCAPE {
            unsafe {
                DestroyWindow(root_hwnd);
            }
            return true;
        }
        if vk == VK_RETURN {
            let ptr =
                unsafe { GetWindowLongPtrW(root_hwnd, GWLP_USERDATA) as *mut SearchDialogState };
            if !ptr.is_null() {
                let st = unsafe { &*ptr };
                if target_hwnd == st.list_hwnd {
                    unsafe {
                        SendMessageW(root_hwnd, WM_COMMAND, ID_SRCH_GOTO, 0);
                    }
                } else {
                    unsafe {
                        SendMessageW(root_hwnd, WM_COMMAND, ID_SRCH_START, 0);
                    }
                }
                return true;
            }
        }
    }
    false
}

fn create_ui_font(height: i32, mono: bool) -> HFONT {
    let face = if mono {
        to_wide("Consolas")
    } else {
        to_wide("Malgun Gothic")
    };
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            FW_NORMAL as i32,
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

fn center_on_parent(parent: HWND, width: i32, height: i32) -> (i32, i32) {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        if !parent.is_null() && GetWindowRect(parent, &mut rc) != 0 {
            let x = rc.left + ((rc.right - rc.left) - width) / 2;
            let y = rc.top + ((rc.bottom - rc.top) - height) / 2;
            return (x.max(20), y.max(20));
        }
    }
    (CW_USEDEFAULT, CW_USEDEFAULT)
}

// ============================================================================
// 1. Generic Modal Input Dialog
// ============================================================================

struct InputDialogState {
    edit_hwnd: HWND,
    confirmed: bool,
    result: String,
    done: bool,
}

const ID_INPUT_EDIT: usize = 1001;
const ID_INPUT_OK: usize = 1002;
const ID_INPUT_CANCEL: usize = 1003;
static INPUT_CLASS_REG: OnceLock<()> = OnceLock::new();

pub fn show_input_dialog(
    parent: HWND,
    title: &str,
    prompt: &str,
    initial: &str,
) -> Option<String> {
    let s = tr();
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdInputDlg");
    INPUT_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(input_dlg_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let width = 510;
    let height = 168;
    let (x, y) = center_on_parent(parent, width, height);
    let title_w = to_wide(title);

    let mut state = Box::new(InputDialogState {
        edit_hwnd: ptr::null_mut(),
        confirmed: false,
        result: String::new(),
        done: false,
    });
    let state_ptr = state.as_mut() as *mut InputDialogState;
    let font = create_ui_font(-14, false);

    unsafe {
        if !parent.is_null() {
            EnableWindow(parent, 0);
        }

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title_w.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        let static_cls = to_wide("STATIC");
        let lbl = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            to_wide(prompt).as_ptr(),
            WS_CHILD | WS_VISIBLE,
            16,
            12,
            462,
            28,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(lbl, WM_SETFONT, font as WPARAM, 1);

        let edit_cls = to_wide("EDIT");
        let edit = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide(initial).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            16,
            44,
            462,
            28,
            hwnd,
            ID_INPUT_EDIT as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(edit, WM_SETFONT, font as WPARAM, 1);
        SendMessageW(edit, EM_SETSEL, 0, -1);
        state.edit_hwnd = edit;

        let btn_cls = to_wide("BUTTON");
        let ok_btn = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.ok).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            294,
            86,
            88,
            30,
            hwnd,
            ID_INPUT_OK as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(ok_btn, WM_SETFONT, font as WPARAM, 1);

        let cancel_btn = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.cancel).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            390,
            86,
            88,
            30,
            hwnd,
            ID_INPUT_CANCEL as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(cancel_btn, WM_SETFONT, font as WPARAM, 1);

        SetFocus(edit);

        let mut msg: MSG = std::mem::zeroed();
        while !state.done && GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN {
                if msg.wParam == VK_RETURN as usize {
                    SendMessageW(hwnd, WM_COMMAND, ID_INPUT_OK, 0);
                    continue;
                } else if msg.wParam == VK_ESCAPE as usize {
                    SendMessageW(hwnd, WM_COMMAND, ID_INPUT_CANCEL, 0);
                    continue;
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !parent.is_null() {
            EnableWindow(parent, 1);
            SetFocus(parent);
        }
        DeleteObject(font as _);
    }

    if state.confirmed {
        Some(state.result)
    } else {
        None
    }
}

unsafe extern "system" fn input_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut InputDialogState };
    match msg {
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                if id == ID_INPUT_OK {
                    st.result = get_edit_text(st.edit_hwnd);
                    st.confirmed = true;
                    st.done = true;
                    unsafe {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                } else if id == ID_INPUT_CANCEL {
                    st.confirmed = false;
                    st.done = true;
                    unsafe {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                }
            }
        }
        WM_CLOSE => {
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                st.done = true;
            }
            unsafe {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

// ============================================================================
// 2. Async File Operation Progress Dialog
// ============================================================================

struct ProgressDialogState {
    handle: Arc<FileOpHandle>,
    lbl_item: HWND,
    lbl_stats: HWND,
    bar: HWND,
    done: bool,
    error: Option<String>,
}

const ID_PROG_CANCEL: usize = 2001;
static PROG_CLASS_REG: OnceLock<()> = OnceLock::new();

pub fn run_file_op_with_progress(
    parent: HWND,
    kind: FileOpKind,
    sources: Vec<PathBuf>,
    dest_dir: PathBuf,
) -> Result<(), String> {
    let s = tr();
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdProgressDlg");
    PROG_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(progress_dlg_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let title = match kind {
        FileOpKind::Copy => s.prog_copy,
        FileOpKind::Move => s.prog_move,
        FileOpKind::DeleteRecycle => s.prog_recycle,
        FileOpKind::DeletePermanent => s.prog_perm,
    };

    let width = 520;
    let height = 185;
    let (x, y) = center_on_parent(parent, width, height);
    let font = create_ui_font(-14, false);

    let hwnd = unsafe {
        if !parent.is_null() {
            EnableWindow(parent, 0);
        }
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide(title).as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        )
    };

    let handle = spawn_file_op(hwnd, kind, sources, dest_dir);

    let mut state = Box::new(ProgressDialogState {
        handle,
        lbl_item: ptr::null_mut(),
        lbl_stats: ptr::null_mut(),
        bar: ptr::null_mut(),
        done: false,
        error: None,
    });

    unsafe {
        let static_cls = to_wide("STATIC");
        let init_lbl = to_wide(s.preparing);
        let lbl_item = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            init_lbl.as_ptr(),
            WS_CHILD | WS_VISIBLE,
            16,
            14,
            472,
            22,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(lbl_item, WM_SETFONT, font as WPARAM, 1);

        let bar = CreateWindowExW(
            0,
            PROGRESS_CLASSW,
            ptr::null(),
            WS_CHILD | WS_VISIBLE,
            16,
            44,
            472,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(bar, PBM_SETRANGE32, 0, 1000);

        let lbl_stats = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            init_lbl.as_ptr(),
            WS_CHILD | WS_VISIBLE,
            16,
            76,
            472,
            22,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(lbl_stats, WM_SETFONT, font as WPARAM, 1);

        let btn_cls = to_wide("BUTTON");
        let btn = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.cancel).as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
            400,
            106,
            88,
            30,
            hwnd,
            ID_PROG_CANCEL as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(btn, WM_SETFONT, font as WPARAM, 1);

        state.lbl_item = lbl_item;
        state.lbl_stats = lbl_stats;
        state.bar = bar;

        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            state.as_mut() as *mut ProgressDialogState as isize,
        );

        let mut msg: MSG = std::mem::zeroed();
        while !state.done && GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !parent.is_null() {
            EnableWindow(parent, 1);
            SetFocus(parent);
        }
        DeleteObject(font as _);
    }

    match state.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

unsafe extern "system" fn progress_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ProgressDialogState };
    match msg {
        WM_APP_FILE_OP_PROGRESS => {
            if !ptr.is_null() {
                let s = tr();
                let st = unsafe { &mut *ptr };
                if let Ok(p) = st.handle.progress.lock() {
                    let item_w = to_wide(&p.current_item);
                    unsafe {
                        SetWindowTextW(st.lbl_item, item_w.as_ptr());
                    }
                    let permille = if p.total_bytes > 0 {
                        ((p.done_bytes as f64 / p.total_bytes as f64) * 1000.0).min(1000.0) as usize
                    } else if p.total_items > 0 {
                        ((p.done_items as f64 / p.total_items as f64) * 1000.0).min(1000.0) as usize
                    } else {
                        0
                    };
                    let stats = if p.total_bytes > 0 {
                        format!(
                            "{} / {} ({:.1}%) - {} {}/{}",
                            format_size(p.done_bytes),
                            format_size(p.total_bytes),
                            permille as f64 / 10.0,
                            s.prog_items,
                            p.done_items,
                            p.total_items
                        )
                    } else {
                        format!("{} {} / {}", s.prog_items, p.done_items, p.total_items)
                    };
                    let stats_w = to_wide(&stats);
                    unsafe {
                        SendMessageW(st.bar, PBM_SETPOS, permille, 0);
                        SetWindowTextW(st.lbl_stats, stats_w.as_ptr());
                    }
                }
            }
            return 0;
        }
        WM_APP_FILE_OP_DONE => {
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                if let Ok(p) = st.handle.progress.lock() {
                    st.error = p.error.clone();
                }
                st.done = true;
                unsafe {
                    DestroyWindow(hwnd);
                }
            }
            return 0;
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id == ID_PROG_CANCEL && !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                st.handle.cancel.store(true, Ordering::Relaxed);
                return 0;
            }
        }
        WM_CLOSE => {
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                st.handle.cancel.store(true, Ordering::Relaxed);
            }
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

// ============================================================================
// 3. F3 Fast Built-in File Viewer (Supports Disk Files & In-Memory ZIP Entries)
// ============================================================================

struct ViewerState {
    display_name: String,
    raw_bytes: Vec<u8>,
    file_size: u64,
    hex_mode: bool,
    edit_hwnd: HWND,
    btn_mode: HWND,
    lbl_info: HWND,
    font_mono: HFONT,
    font_ui: HFONT,
}

const ID_VIEWER_TOGGLE_HEX: usize = 3001;
const ID_VIEWER_CLOSE: usize = 3002;
static VIEWER_CLASS_REG: OnceLock<()> = OnceLock::new();

pub fn show_file_viewer(parent: HWND, path: &Path) {
    const MAX_PREVIEW: usize = 1024 * 1024;
    let mut raw_bytes = Vec::new();
    let mut file_size = 0u64;
    if let Ok(mut f) = File::open(path) {
        if let Ok(m) = f.metadata() {
            file_size = m.len();
        }
        let to_read = (file_size as usize).min(MAX_PREVIEW);
        raw_bytes.resize(to_read, 0);
        if let Ok(n) = f.read(&mut raw_bytes) {
            raw_bytes.truncate(n);
        }
    }
    let display = path.display().to_string();
    let short_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    show_file_viewer_bytes(parent, &display, &short_name, raw_bytes, file_size);
}

pub fn show_file_viewer_bytes(
    parent: HWND,
    title_path: &str,
    short_name: &str,
    raw_bytes: Vec<u8>,
    file_size: u64,
) {
    let s = tr();
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdViewerWnd");
    VIEWER_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(viewer_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let is_binary = raw_bytes.iter().take(4096).filter(|&&b| b == 0).count() > 8;
    let title = format!("{} - {}", s.viewer_prefix, title_path);
    let (x, y) = center_on_parent(parent, 860, 620);

    let font_mono = create_ui_font(-14, true);
    let font_ui = create_ui_font(-13, false);

    let mut state = Box::new(ViewerState {
        display_name: short_name.to_string(),
        raw_bytes,
        file_size,
        hex_mode: is_binary,
        edit_hwnd: ptr::null_mut(),
        btn_mode: ptr::null_mut(),
        lbl_info: ptr::null_mut(),
        font_mono,
        font_ui,
    });

    unsafe {
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide(&title).as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE,
            x,
            y,
            860,
            620,
            parent,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );

        let btn_cls = to_wide("BUTTON");
        let static_cls = to_wide("STATIC");
        let edit_cls = to_wide("EDIT");

        let btn_mode = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.viewer_toggle_hex).as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
            8,
            6,
            150,
            26,
            hwnd,
            ID_VIEWER_TOGGLE_HEX as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(btn_mode, WM_SETFONT, font_ui as WPARAM, 1);

        let btn_close = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.viewer_close).as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
            166,
            6,
            96,
            26,
            hwnd,
            ID_VIEWER_CLOSE as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(btn_close, WM_SETFONT, font_ui as WPARAM, 1);

        let lbl_info = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            to_wide("").as_ptr(),
            WS_CHILD | WS_VISIBLE,
            274,
            10,
            560,
            20,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(lbl_info, WM_SETFONT, font_ui as WPARAM, 1);

        let edit = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide("").as_ptr(),
            WS_CHILD
                | WS_VISIBLE
                | WS_VSCROLL
                | WS_HSCROLL
                | ES_MULTILINE as u32
                | ES_READONLY as u32
                | ES_AUTOVSCROLL as u32
                | ES_AUTOHSCROLL as u32,
            8,
            38,
            828,
            536,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(edit, WM_SETFONT, font_mono as WPARAM, 1);

        state.edit_hwnd = edit;
        state.btn_mode = btn_mode;
        state.lbl_info = lbl_info;
        viewer_render_content(&state);

        let boxed_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, boxed_ptr as isize);

        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut rc);
        SetWindowPos(
            edit,
            ptr::null_mut(),
            8,
            38,
            (rc.right - 16).max(100),
            (rc.bottom - 46).max(100),
            SWP_NOZORDER,
        );
        ShowWindow(hwnd, SW_SHOW);
        SetFocus(edit);
    }
}

fn viewer_render_content(st: &ViewerState) {
    let s = tr();
    let text = if st.hex_mode {
        format_hex_dump(&st.raw_bytes, 64 * 1024)
    } else {
        decode_text_preview(&st.raw_bytes)
    };
    let mode_name = if st.hex_mode {
        s.viewer_mode_hex
    } else {
        s.viewer_mode_text
    };
    let truncated_note = if st.file_size > st.raw_bytes.len() as u64 {
        format!(" ({})", format_size(st.raw_bytes.len() as u64))
    } else {
        String::new()
    };
    let info = format!(
        "{} | {}: {}{} | {}",
        mode_name,
        s.viewer_size,
        format_size(st.file_size),
        truncated_note,
        st.display_name
    );
    unsafe {
        SetWindowTextW(st.lbl_info, to_wide(&info).as_ptr());
        SetWindowTextW(st.edit_hwnd, to_wide(&text).as_ptr());
    }
}

fn decode_text_preview(bytes: &[u8]) -> String {
    let raw = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    let mut out = String::with_capacity(raw.len() + 256);
    let mut prev_cr = false;
    for ch in raw.chars() {
        if ch == '\0' {
            out.push('.');
            prev_cr = false;
        } else if ch == '\n' && !prev_cr {
            out.push('\r');
            out.push('\n');
            prev_cr = false;
        } else {
            prev_cr = ch == '\r';
            out.push(ch);
        }
    }
    out
}

fn format_hex_dump(bytes: &[u8], max_bytes: usize) -> String {
    let slice = &bytes[..bytes.len().min(max_bytes)];
    let mut out = String::with_capacity(slice.len() * 5);
    for (row, chunk) in slice.chunks(16).enumerate() {
        let offset = row * 16;
        out.push_str(&format!("{:08X}  ", offset));
        for i in 0..16 {
            if i < chunk.len() {
                out.push_str(&format!("{:02X} ", chunk[i]));
            } else {
                out.push_str("   ");
            }
            if i == 7 {
                out.push(' ');
            }
        }
        out.push_str(" |");
        for &b in chunk {
            let c = if (0x20..=0x7E).contains(&b) {
                b as char
            } else {
                '.'
            };
            out.push(c);
        }
        out.push_str("|\r\n");
    }
    if bytes.len() > max_bytes {
        out.push_str(&format!("\r\n... ({})\r\n", format_size(max_bytes as u64)));
    }
    out
}

unsafe extern "system" fn viewer_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ViewerState };
    match msg {
        WM_SIZE => {
            if !ptr.is_null() {
                let st = unsafe { &*ptr };
                let w = (lparam & 0xFFFF) as i32;
                let h = ((lparam >> 16) & 0xFFFF) as i32;
                unsafe {
                    SetWindowPos(
                        st.edit_hwnd,
                        ptr::null_mut(),
                        8,
                        38,
                        (w - 16).max(80),
                        (h - 46).max(80),
                        SWP_NOZORDER,
                    );
                    SetWindowPos(
                        st.lbl_info,
                        ptr::null_mut(),
                        274,
                        10,
                        (w - 282).max(100),
                        20,
                        SWP_NOZORDER,
                    );
                }
            }
            return 0;
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                if id == ID_VIEWER_TOGGLE_HEX {
                    st.hex_mode = !st.hex_mode;
                    viewer_render_content(st);
                    return 0;
                } else if id == ID_VIEWER_CLOSE {
                    unsafe {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                }
            }
        }
        WM_KEYDOWN => {
            if wparam == VK_ESCAPE as usize {
                unsafe {
                    DestroyWindow(hwnd);
                }
                return 0;
            }
        }
        WM_DESTROY => {
            if !ptr.is_null() {
                let st = unsafe { Box::from_raw(ptr) };
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    DeleteObject(st.font_mono as _);
                    DeleteObject(st.font_ui as _);
                }
            }
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

// ============================================================================
// 4. Alt+F7 High-Speed Parallel Subdirectory Search Dialog
// ============================================================================

struct SearchDialogState {
    main_hwnd: HWND,
    edit_root: HWND,
    edit_pattern: HWND,
    edit_content: HWND,
    chk_subdirs: HWND,
    btn_stop: HWND,
    lbl_status: HWND,
    list_hwnd: HWND,
    font_ui: HFONT,
    session: Option<Arc<SearchSession>>,
    cached_hits: Vec<SearchHit>,
    disp_buf: Vec<u16>,
}

const ID_SRCH_START: usize = 4001;
const ID_SRCH_STOP: usize = 4002;
const ID_SRCH_GOTO: usize = 4003;
const ID_SRCH_LIST: usize = 4004;
static SEARCH_CLASS_REG: OnceLock<()> = OnceLock::new();

pub fn show_search_dialog(main_hwnd: HWND, initial_dir: &Path) {
    let s = tr();
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdSearchWnd");
    SEARCH_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(search_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let (x, y) = center_on_parent(main_hwnd, 820, 580);
    let font_ui = create_ui_font(-14, false);

    unsafe {
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide(s.srch_title).as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_VISIBLE,
            x,
            y,
            820,
            580,
            main_hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );

        let static_cls = to_wide("STATIC");
        let edit_cls = to_wide("EDIT");
        let btn_cls = to_wide("BUTTON");

        let make_lbl = |txt: &str, lx: i32, ly: i32, lw: i32| {
            let h = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(txt).as_ptr(),
                WS_CHILD | WS_VISIBLE,
                lx,
                ly,
                lw,
                22,
                hwnd,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            SendMessageW(h, WM_SETFONT, font_ui as WPARAM, 1);
            h
        };

        make_lbl(s.srch_folder, 12, 14, 82);
        let edit_root = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide(&initial_dir.to_string_lossy()).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            96,
            10,
            498,
            26,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(edit_root, WM_SETFONT, font_ui as WPARAM, 1);

        make_lbl(s.srch_pattern, 12, 46, 82);
        let edit_pattern = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide("*").as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            96,
            42,
            238,
            26,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(edit_pattern, WM_SETFONT, font_ui as WPARAM, 1);

        make_lbl(s.srch_content, 344, 46, 74);
        let edit_content = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide("").as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            420,
            42,
            174,
            26,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(edit_content, WM_SETFONT, font_ui as WPARAM, 1);

        let chk_subdirs = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.srch_subdirs).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            96,
            74,
            154,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(chk_subdirs, WM_SETFONT, font_ui as WPARAM, 1);
        SendMessageW(chk_subdirs, BM_SETCHECK, 1, 0);

        let btn_search = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.srch_start).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            606,
            10,
            90,
            28,
            hwnd,
            ID_SRCH_START as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(btn_search, WM_SETFONT, font_ui as WPARAM, 1);

        let btn_stop = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.srch_stop).as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
            704,
            10,
            84,
            28,
            hwnd,
            ID_SRCH_STOP as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(btn_stop, WM_SETFONT, font_ui as WPARAM, 1);
        EnableWindow(btn_stop, 0);

        let btn_goto = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.srch_goto).as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
            606,
            44,
            182,
            28,
            hwnd,
            ID_SRCH_GOTO as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(btn_goto, WM_SETFONT, font_ui as WPARAM, 1);

        let lbl_status = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            to_wide(s.srch_hint).as_ptr(),
            WS_CHILD | WS_VISIBLE,
            256,
            76,
            532,
            22,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(lbl_status, WM_SETFONT, font_ui as WPARAM, 1);

        let list_hwnd = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            WC_LISTVIEWW,
            ptr::null(),
            WS_CHILD
                | WS_VISIBLE
                | WS_TABSTOP
                | LVS_REPORT
                | LVS_OWNERDATA
                | LVS_SHOWSELALWAYS
                | LVS_SINGLESEL,
            12,
            104,
            780,
            425,
            hwnd,
            ID_SRCH_LIST as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(list_hwnd, WM_SETFONT, font_ui as WPARAM, 1);
        SendMessageW(
            list_hwnd,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            0,
            (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as LPARAM,
        );

        let cols = [
            (s.srch_col_name, 210, LVCFMT_LEFT),
            (s.srch_col_path, 340, LVCFMT_LEFT),
            (s.col_size, 90, LVCFMT_RIGHT),
            (s.col_date, 130, LVCFMT_LEFT),
        ];
        for (i, (name, w, fmt)) in cols.iter().enumerate() {
            let mut title_w = to_wide(name);
            let col = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH | LVCF_FMT,
                fmt: *fmt,
                cx: *w,
                pszText: title_w.as_mut_ptr(),
                cchTextMax: 0,
                iSubItem: i as i32,
                iImage: 0,
                iOrder: 0,
                cxMin: 0,
                cxDefault: 0,
                cxIdeal: 0,
            };
            SendMessageW(list_hwnd, LVM_INSERTCOLUMNW, i, &col as *const LVCOLUMNW as LPARAM);
        }

        let state = Box::new(SearchDialogState {
            main_hwnd,
            edit_root,
            edit_pattern,
            edit_content,
            chk_subdirs,
            btn_stop,
            lbl_status,
            list_hwnd,
            font_ui,
            session: None,
            cached_hits: Vec::new(),
            disp_buf: Vec::with_capacity(512),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);

        SendMessageW(edit_pattern, EM_SETSEL, 0, -1);
        SetFocus(edit_pattern);
        ShowWindow(hwnd, SW_SHOW);
    }
}

fn search_navigate_selected(st: &SearchDialogState) {
    let idx =
        unsafe { SendMessageW(st.list_hwnd, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as LPARAM) };
    if idx < 0 {
        return;
    }
    if let Some(hit) = st.cached_hits.get(idx as usize) {
        let boxed = Box::new(hit.path.clone());
        unsafe {
            PostMessageW(
                st.main_hwnd,
                WM_APP_NAVIGATE_TO,
                0,
                Box::into_raw(boxed) as LPARAM,
            );
        }
    }
}

unsafe extern "system" fn search_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SearchDialogState };
    match msg {
        WM_SIZE => {
            if !ptr.is_null() {
                let st = unsafe { &*ptr };
                let w = (lparam & 0xFFFF) as i32;
                let h = ((lparam >> 16) & 0xFFFF) as i32;
                unsafe {
                    SetWindowPos(
                        st.list_hwnd,
                        ptr::null_mut(),
                        12,
                        104,
                        (w - 24).max(100),
                        (h - 116).max(100),
                        SWP_NOZORDER,
                    );
                }
            }
            return 0;
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                match id {
                    ID_SRCH_START => {
                        if let Some(prev) = st.session.take() {
                            prev.cancel.store(true, Ordering::Relaxed);
                        }
                        let root = PathBuf::from(get_edit_text(st.edit_root).trim());
                        let name_pattern = get_edit_text(st.edit_pattern);
                        let content_text = get_edit_text(st.edit_content);
                        let include_subdirs =
                            unsafe { SendMessageW(st.chk_subdirs, BM_GETCHECK, 0, 0) } != 0;
                        st.cached_hits.clear();
                        unsafe {
                            SendMessageW(st.list_hwnd, LVM_SETITEMCOUNT, 0, 0);
                            EnableWindow(st.btn_stop, 1);
                            SetWindowTextW(st.lbl_status, to_wide(tr().srch_running).as_ptr());
                        }
                        st.session = Some(spawn_parallel_search(
                            hwnd,
                            SearchQuery {
                                root,
                                name_pattern,
                                content_text,
                                include_subdirs,
                            },
                        ));
                        return 0;
                    }
                    ID_SRCH_STOP => {
                        if let Some(ref s) = st.session {
                            s.cancel.store(true, Ordering::Relaxed);
                        }
                        unsafe {
                            EnableWindow(st.btn_stop, 0);
                        }
                        return 0;
                    }
                    ID_SRCH_GOTO => {
                        search_navigate_selected(st);
                        return 0;
                    }
                    _ => {}
                }
            }
        }
        WM_APP_SEARCH_UPDATE | WM_APP_SEARCH_DONE => {
            if !ptr.is_null() {
                let s_tr = tr();
                let st = unsafe { &mut *ptr };
                if let Some(ref s) = st.session {
                    if let Ok(guard) = s.results.lock() {
                        if guard.len() != st.cached_hits.len() {
                            st.cached_hits = guard.clone();
                            unsafe {
                                SendMessageW(
                                    st.list_hwnd,
                                    LVM_SETITEMCOUNT,
                                    st.cached_hits.len(),
                                    0,
                                );
                            }
                        }
                    }
                    let dirs = s.scanned_dirs.load(Ordering::Relaxed);
                    let status = if msg == WM_APP_SEARCH_DONE {
                        unsafe {
                            EnableWindow(st.btn_stop, 0);
                        }
                        let ms = s.elapsed_ms.load(Ordering::Relaxed);
                        format!(
                            "{}: {} ({} {}, {} ms)",
                            s_tr.srch_done_fmt,
                            st.cached_hits.len(),
                            dirs,
                            s_tr.st_folders,
                            ms
                        )
                    } else {
                        format!(
                            "{} {} ({} {})",
                            s_tr.srch_running,
                            st.cached_hits.len(),
                            dirs,
                            s_tr.st_folders
                        )
                    };
                    unsafe {
                        SetWindowTextW(st.lbl_status, to_wide(&status).as_ptr());
                    }
                }
            }
            return 0;
        }
        WM_NOTIFY => {
            if !ptr.is_null() && lparam != 0 {
                let st = unsafe { &mut *ptr };
                let hdr = unsafe { &*(lparam as *const NMHDR) };
                if hdr.hwndFrom == st.list_hwnd {
                    if hdr.code == LVN_GETDISPINFOW {
                        let disp = unsafe { &mut *(lparam as *mut NMLVDISPINFOW) };
                        let item: &mut LVITEMW = &mut disp.item;
                        if (item.mask & LVIF_TEXT) != 0 {
                            if let Some(hit) = st.cached_hits.get(item.iItem as usize) {
                                let text = match item.iSubItem {
                                    0 => hit.name.clone(),
                                    1 => hit
                                        .path
                                        .parent()
                                        .map(|p| p.to_string_lossy().to_string())
                                        .unwrap_or_default(),
                                    2 => {
                                        if hit.is_dir {
                                            "<DIR>".to_string()
                                        } else {
                                            format_size(hit.size)
                                        }
                                    }
                                    3 => format_filetime(hit.modified),
                                    _ => String::new(),
                                };
                                st.disp_buf = to_wide(&text);
                                item.pszText = st.disp_buf.as_mut_ptr();
                            }
                        }
                        return 0;
                    } else if hdr.code == NM_DBLCLK {
                        search_navigate_selected(st);
                        return 0;
                    }
                }
            }
        }
        WM_DESTROY => {
            if !ptr.is_null() {
                let st = unsafe { Box::from_raw(ptr) };
                if let Some(s) = st.session {
                    s.cancel.store(true, Ordering::Relaxed);
                }
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    DeleteObject(st.font_ui as _);
                }
            }
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

// ============================================================================
// 5. Bookmark Manager Dialog
// ============================================================================

struct BookmarkDlgState {
    bookmarks: Vec<Bookmark>,
    current_dir: PathBuf,
    list_hwnd: HWND,
    selected_jump: Option<PathBuf>,
    done: bool,
}

const ID_BM_LIST: usize = 5001;
const ID_BM_ADD: usize = 5002;
const ID_BM_DEL: usize = 5003;
const ID_BM_GOTO: usize = 5004;
const ID_BM_CLOSE: usize = 5005;
static BM_CLASS_REG: OnceLock<()> = OnceLock::new();

pub fn show_bookmark_manager(
    parent: HWND,
    bookmarks: &mut Vec<Bookmark>,
    current_dir: &Path,
) -> Option<PathBuf> {
    let s = tr();
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdBookmarkDlg");
    BM_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(bm_dlg_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let width = 560;
    let height = 390;
    let (x, y) = center_on_parent(parent, width, height);
    let font = create_ui_font(-14, false);

    let mut state = Box::new(BookmarkDlgState {
        bookmarks: bookmarks.clone(),
        current_dir: current_dir.to_path_buf(),
        list_hwnd: ptr::null_mut(),
        selected_jump: None,
        done: false,
    });

    unsafe {
        if !parent.is_null() {
            EnableWindow(parent, 0);
        }
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide(s.dlg_bm_mgr_title).as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );

        let lb_cls = to_wide("LISTBOX");
        let list_hwnd = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            lb_cls.as_ptr(),
            ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_BORDER | LBS_NOTIFY as u32,
            12,
            12,
            518,
            282,
            hwnd,
            ID_BM_LIST as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(list_hwnd, WM_SETFONT, font as WPARAM, 1);

        let btn_cls = to_wide("BUTTON");
        let btns = [
            (s.add_cur_folder, ID_BM_ADD, 12, 146),
            (s.delete, ID_BM_DEL, 166, 80),
            (s.go, ID_BM_GOTO, 344, 88),
            (s.close, ID_BM_CLOSE, 442, 88),
        ];
        for (label, id, bx, bw) in btns {
            let b = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(label).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON as u32,
                bx,
                304,
                bw,
                30,
                hwnd,
                id as _,
                hinst,
                ptr::null(),
            );
            SendMessageW(b, WM_SETFONT, font as WPARAM, 1);
        }

        state.list_hwnd = list_hwnd;
        refresh_bm_listbox(&state);

        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            state.as_mut() as *mut BookmarkDlgState as isize,
        );

        let mut msg: MSG = std::mem::zeroed();
        while !state.done && GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN && msg.wParam == VK_ESCAPE as usize {
                state.done = true;
                DestroyWindow(hwnd);
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !parent.is_null() {
            EnableWindow(parent, 1);
            SetFocus(parent);
        }
        DeleteObject(font as _);
    }

    *bookmarks = state.bookmarks;
    state.selected_jump
}

fn refresh_bm_listbox(st: &BookmarkDlgState) {
    unsafe {
        SendMessageW(st.list_hwnd, LB_RESETCONTENT, 0, 0);
        for bm in &st.bookmarks {
            let line = format!("{}  —  {}", bm.name, bm.path);
            let w = to_wide(&line);
            SendMessageW(st.list_hwnd, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
        }
        if !st.bookmarks.is_empty() {
            SendMessageW(st.list_hwnd, LB_SETCURSEL, 0, 0);
        }
    }
}

unsafe extern "system" fn bm_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BookmarkDlgState };
    match msg {
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let notif = (wparam >> 16) & 0xFFFF;
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                if id == ID_BM_ADD {
                    let s = tr();
                    let default_name = st
                        .current_dir
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .filter(|x| !x.is_empty())
                        .unwrap_or_else(|| st.current_dir.to_string_lossy().to_string());
                    if let Some(name) = show_input_dialog(
                        hwnd,
                        s.dlg_bm_add_title,
                        &format!("{}", st.current_dir.display()),
                        &default_name,
                    ) {
                        let name = name.trim().to_string();
                        if !name.is_empty() {
                            st.bookmarks.push(Bookmark {
                                name,
                                path: st.current_dir.to_string_lossy().to_string(),
                            });
                            refresh_bm_listbox(st);
                        }
                    }
                    return 0;
                } else if id == ID_BM_DEL {
                    let sel = unsafe { SendMessageW(st.list_hwnd, LB_GETCURSEL, 0, 0) };
                    if sel >= 0 && (sel as usize) < st.bookmarks.len() {
                        st.bookmarks.remove(sel as usize);
                        unsafe {
                            SendMessageW(st.list_hwnd, LB_DELETESTRING, sel as usize, 0);
                        }
                    }
                    return 0;
                } else if id == ID_BM_GOTO || (id == ID_BM_LIST && notif == LBN_DBLCLK as usize) {
                    let sel = unsafe { SendMessageW(st.list_hwnd, LB_GETCURSEL, 0, 0) };
                    if sel >= 0 && (sel as usize) < st.bookmarks.len() {
                        st.selected_jump = Some(PathBuf::from(&st.bookmarks[sel as usize].path));
                        st.done = true;
                        unsafe {
                            DestroyWindow(hwnd);
                        }
                    }
                    return 0;
                } else if id == ID_BM_CLOSE {
                    st.done = true;
                    unsafe {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                }
            }
        }
        WM_CLOSE => {
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                st.done = true;
            }
            unsafe {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

// ============================================================================
// 6. Settings Dialog (Language, Drive Bar, Right-Click Menu, Options, Editor)
// ============================================================================

struct SettingsDlgState {
    cmb_lang: HWND,
    rad_drive_single: HWND,
    rad_drive_both: HWND,
    rad_ctx_app: HWND,
    rad_ctx_win: HWND,
    chk_hidden: HWND,
    chk_calc_size: HWND,
    chk_save_exit: HWND,
    edit_editor: HWND,
    confirmed: bool,
    result: UserSettings,
    done: bool,
}

const ID_SET_OK: usize = 6001;
const ID_SET_CANCEL: usize = 6002;
static SET_CLASS_REG: OnceLock<()> = OnceLock::new();

pub fn show_settings_dialog(parent: HWND, current: &UserSettings) -> Option<UserSettings> {
    let s = tr();
    let hinst = unsafe { GetModuleHandleW(ptr::null()) };
    let class_name = to_wide("StarCmdSettingsDlg");
    SET_CLASS_REG.get_or_init(|| unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(settings_dlg_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
    });

    let width = 530;
    let height = 540;
    let (x, y) = center_on_parent(parent, width, height);
    let font = create_ui_font(-14, false);
    let font_small = create_ui_font(-12, false);

    let mut state = Box::new(SettingsDlgState {
        cmb_lang: ptr::null_mut(),
        rad_drive_single: ptr::null_mut(),
        rad_drive_both: ptr::null_mut(),
        rad_ctx_app: ptr::null_mut(),
        rad_ctx_win: ptr::null_mut(),
        chk_hidden: ptr::null_mut(),
        chk_calc_size: ptr::null_mut(),
        chk_save_exit: ptr::null_mut(),
        edit_editor: ptr::null_mut(),
        confirmed: false,
        result: current.clone(),
        done: false,
    });

    unsafe {
        if !parent.is_null() {
            EnableWindow(parent, 0);
        }
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide(s.set_title).as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            x,
            y,
            width,
            height,
            parent,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );

        let btn_cls = to_wide("BUTTON");
        let static_cls = to_wide("STATIC");
        let edit_cls = to_wide("EDIT");
        let combo_cls = to_wide("COMBOBOX");

        let mk_group = |title: &str, gx: i32, gy: i32, gw: i32, gh: i32| {
            let h = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(title).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_GROUPBOX as u32,
                gx,
                gy,
                gw,
                gh,
                hwnd,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            SendMessageW(h, WM_SETFONT, font as WPARAM, 1);
            h
        };

        // Group 0: Language
        mk_group(s.set_grp_lang, 14, 10, 486, 60);
        let cmb_lang = CreateWindowExW(
            0,
            combo_cls.as_ptr(),
            ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
            28,
            34,
            456,
            160,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(cmb_lang, WM_SETFONT, font as WPARAM, 1);
        let lang_items = [
            s.mi_lang_auto,
            "한국어 (Korean)",
            "English",
            "日本語 (Japanese)",
            "中文简体 (Chinese)",
        ];
        for item in lang_items {
            let w = to_wide(item);
            SendMessageW(cmb_lang, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
        }
        let lang_idx = match current.language {
            LanguagePref::Auto => 0,
            LanguagePref::Ko => 1,
            LanguagePref::En => 2,
            LanguagePref::Ja => 3,
            LanguagePref::Zh => 4,
        };
        SendMessageW(cmb_lang, CB_SETCURSEL, lang_idx, 0);

        // Group 1: Drive bar mode
        mk_group(s.set_grp_drive, 14, 78, 486, 80);
        let rad_drive_single = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_drive_single).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_GROUP | WS_TABSTOP | BS_AUTORADIOBUTTON as u32,
            28,
            102,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(rad_drive_single, WM_SETFONT, font as WPARAM, 1);

        let rad_drive_both = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_drive_both).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTORADIOBUTTON as u32,
            28,
            128,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(rad_drive_both, WM_SETFONT, font as WPARAM, 1);

        match current.drive_bar_mode {
            DriveBarMode::Single => SendMessageW(rad_drive_single, BM_SETCHECK, 1, 0),
            DriveBarMode::Both => SendMessageW(rad_drive_both, BM_SETCHECK, 1, 0),
        };

        // Group 2: Right-click context menu mode
        mk_group(s.set_grp_ctx, 14, 166, 486, 80);
        let rad_ctx_app = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_ctx_app).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_GROUP | WS_TABSTOP | BS_AUTORADIOBUTTON as u32,
            28,
            190,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(rad_ctx_app, WM_SETFONT, font as WPARAM, 1);

        let rad_ctx_win = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_ctx_win).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTORADIOBUTTON as u32,
            28,
            216,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(rad_ctx_win, WM_SETFONT, font as WPARAM, 1);

        match current.context_menu_mode {
            ContextMenuMode::App => SendMessageW(rad_ctx_app, BM_SETCHECK, 1, 0),
            ContextMenuMode::Windows => SendMessageW(rad_ctx_win, BM_SETCHECK, 1, 0),
        };

        // Group 3: General Options
        mk_group(s.set_grp_opts, 14, 254, 486, 108);
        let chk_hidden = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_opt_hidden).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_GROUP | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            28,
            278,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(chk_hidden, WM_SETFONT, font as WPARAM, 1);
        if current.show_hidden {
            SendMessageW(chk_hidden, BM_SETCHECK, 1, 0);
        }

        let chk_calc_size = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_opt_calc).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            28,
            304,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(chk_calc_size, WM_SETFONT, font as WPARAM, 1);
        if current.calc_dir_size {
            SendMessageW(chk_calc_size, BM_SETCHECK, 1, 0);
        }

        let chk_save_exit = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.set_opt_save_exit).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            28,
            330,
            456,
            24,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(chk_save_exit, WM_SETFONT, font as WPARAM, 1);
        if current.save_session_on_exit {
            SendMessageW(chk_save_exit, BM_SETCHECK, 1, 0);
        }

        // Group 4: External Editor
        mk_group(s.set_grp_editor, 14, 370, 486, 62);
        let edit_editor = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            edit_cls.as_ptr(),
            to_wide(&current.editor).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            28,
            394,
            456,
            26,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(edit_editor, WM_SETFONT, font as WPARAM, 1);

        // INI path notice
        let ini_note = format!("{} {}", s.set_ini_label, ini_path().display());
        let lbl_ini = CreateWindowExW(
            0,
            static_cls.as_ptr(),
            to_wide(&ini_note).as_ptr(),
            WS_CHILD | WS_VISIBLE,
            16,
            440,
            484,
            20,
            hwnd,
            ptr::null_mut(),
            hinst,
            ptr::null(),
        );
        SendMessageW(lbl_ini, WM_SETFONT, font_small as WPARAM, 1);

        // OK / Cancel buttons
        let ok_btn = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.save).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            316,
            464,
            88,
            30,
            hwnd,
            ID_SET_OK as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(ok_btn, WM_SETFONT, font as WPARAM, 1);

        let cancel_btn = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            to_wide(s.cancel).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            412,
            464,
            88,
            30,
            hwnd,
            ID_SET_CANCEL as _,
            hinst,
            ptr::null(),
        );
        SendMessageW(cancel_btn, WM_SETFONT, font as WPARAM, 1);

        state.cmb_lang = cmb_lang;
        state.rad_drive_single = rad_drive_single;
        state.rad_drive_both = rad_drive_both;
        state.rad_ctx_app = rad_ctx_app;
        state.rad_ctx_win = rad_ctx_win;
        state.chk_hidden = chk_hidden;
        state.chk_calc_size = chk_calc_size;
        state.chk_save_exit = chk_save_exit;
        state.edit_editor = edit_editor;

        SetWindowLongPtrW(
            hwnd,
            GWLP_USERDATA,
            state.as_mut() as *mut SettingsDlgState as isize,
        );

        let mut msg: MSG = std::mem::zeroed();
        while !state.done && GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN {
                if msg.wParam == VK_ESCAPE as usize {
                    SendMessageW(hwnd, WM_COMMAND, ID_SET_CANCEL, 0);
                    continue;
                } else if msg.wParam == VK_RETURN as usize {
                    SendMessageW(hwnd, WM_COMMAND, ID_SET_OK, 0);
                    continue;
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !parent.is_null() {
            EnableWindow(parent, 1);
            SetFocus(parent);
        }
        DeleteObject(font as _);
        DeleteObject(font_small as _);
    }

    if state.confirmed {
        Some(state.result)
    } else {
        None
    }
}

unsafe extern "system" fn settings_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsDlgState };
    match msg {
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                if id == ID_SET_OK {
                    let lang_sel = unsafe { SendMessageW(st.cmb_lang, CB_GETCURSEL, 0, 0) };
                    let language = match lang_sel {
                        1 => LanguagePref::Ko,
                        2 => LanguagePref::En,
                        3 => LanguagePref::Ja,
                        4 => LanguagePref::Zh,
                        _ => LanguagePref::Auto,
                    };
                    let drive_both =
                        unsafe { SendMessageW(st.rad_drive_both, BM_GETCHECK, 0, 0) } != 0;
                    let ctx_win =
                        unsafe { SendMessageW(st.rad_ctx_win, BM_GETCHECK, 0, 0) } != 0;
                    let show_hidden =
                        unsafe { SendMessageW(st.chk_hidden, BM_GETCHECK, 0, 0) } != 0;
                    let calc_dir_size =
                        unsafe { SendMessageW(st.chk_calc_size, BM_GETCHECK, 0, 0) } != 0;
                    let save_exit =
                        unsafe { SendMessageW(st.chk_save_exit, BM_GETCHECK, 0, 0) } != 0;
                    let editor_raw = get_edit_text(st.edit_editor).trim().to_string();

                    st.result = UserSettings {
                        language,
                        drive_bar_mode: if drive_both {
                            DriveBarMode::Both
                        } else {
                            DriveBarMode::Single
                        },
                        context_menu_mode: if ctx_win {
                            ContextMenuMode::Windows
                        } else {
                            ContextMenuMode::App
                        },
                        show_hidden,
                        save_session_on_exit: save_exit,
                        calc_dir_size,
                        editor: if editor_raw.is_empty() {
                            "notepad.exe".to_string()
                        } else {
                            editor_raw
                        },
                    };
                    st.confirmed = true;
                    st.done = true;
                    unsafe {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                } else if id == ID_SET_CANCEL {
                    st.confirmed = false;
                    st.done = true;
                    unsafe {
                        DestroyWindow(hwnd);
                    }
                    return 0;
                }
            }
        }
        WM_CLOSE => {
            if !ptr.is_null() {
                let st = unsafe { &mut *ptr };
                st.done = true;
            }
            unsafe {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
