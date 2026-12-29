//! Native Windows Explorer Shell Context Menu (IContextMenu / IContextMenu2 / IContextMenu3).
//! Displays the real OS right-click menu (Open With, Send To, 7-Zip, Git, VS Code, Cut/Copy/Delete/Properties, etc.).

use crate::win_util::path_to_wide;
use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr;
use std::sync::OnceLock;
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};
use windows_sys::Win32::UI::Shell::Common::ITEMIDLIST;
use windows_sys::Win32::UI::Shell::{ILFindLastID, SHBindToParent, SHParseDisplayName};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetWindowLongPtrW, RegisterClassW, SetWindowLongPtrW, TrackPopupMenuEx, GWLP_USERDATA, HMENU,
    SW_SHOWNORMAL, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TPM_TOPALIGN, WM_DRAWITEM,
    WM_INITMENUPOPUP, WM_MEASUREITEM, WM_MENUCHAR, WNDCLASSW,
};

const IID_ISHELLFOLDER: GUID = GUID {
    data1: 0x000214E6,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_ICONTEXTMENU: GUID = GUID {
    data1: 0x000214E4,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_ICONTEXTMENU2: GUID = GUID {
    data1: 0x000214F4,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_ICONTEXTMENU3: GUID = GUID {
    data1: 0xBCFCE0A0,
    data2: 0xEC17,
    data3: 0x11D0,
    data4: [0x8D, 0x10, 0x00, 0xA0, 0xC9, 0x0F, 0x27, 0x19],
};

const CMF_NORMAL: u32 = 0x0000_0000;
const CMF_EXPLORE: u32 = 0x0000_0004;
const CMF_EXTENDEDVERBS: u32 = 0x0000_0100;
const CMIC_MASK_UNICODE: u32 = 0x0000_4000;
const CMIC_MASK_PTINVOKE: u32 = 0x2000_0000;

#[repr(C)]
struct IUnknownVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
struct IShellFolderVtbl {
    base: IUnknownVtbl,
    parse_display_name: *const c_void,
    enum_objects: *const c_void,
    bind_to_object: *const c_void,
    bind_to_storage: *const c_void,
    compare_ids: *const c_void,
    create_view_object: *const c_void,
    get_attributes_of: *const c_void,
    get_ui_object_of: unsafe extern "system" fn(
        this: *mut c_void,
        hwnd_owner: HWND,
        cidl: u32,
        apidl: *const *const ITEMIDLIST,
        riid: *const GUID,
        rgf_reserved: *mut u32,
        ppv: *mut *mut c_void,
    ) -> i32,
}

#[repr(C)]
struct CMINVOKECOMMANDINFOEX {
    cb_size: u32,
    f_mask: u32,
    hwnd: HWND,
    lp_verb: *const i8,
    lp_parameters: *const i8,
    lp_directory: *const i8,
    n_show: i32,
    dw_hot_key: u32,
    h_icon: *mut c_void,
    lp_title: *const i8,
    lp_verb_w: *const u16,
    lp_parameters_w: *const u16,
    lp_directory_w: *const u16,
    lp_title_w: *const u16,
    pt_invoke: POINT,
}

#[repr(C)]
struct IContextMenuVtbl {
    base: IUnknownVtbl,
    query_context_menu: unsafe extern "system" fn(
        this: *mut c_void,
        hmenu: HMENU,
        index_menu: u32,
        id_cmd_first: u32,
        id_cmd_last: u32,
        u_flags: u32,
    ) -> i32,
    invoke_command: unsafe extern "system" fn(
        this: *mut c_void,
        pici: *const CMINVOKECOMMANDINFOEX,
    ) -> i32,
    get_command_string: *const c_void,
}

#[repr(C)]
struct IContextMenu2Vtbl {
    base: IContextMenuVtbl,
    handle_menu_msg: unsafe extern "system" fn(
        this: *mut c_void,
        u_msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> i32,
}

#[repr(C)]
struct IContextMenu3Vtbl {
    base: IContextMenu2Vtbl,
    handle_menu_msg2: unsafe extern "system" fn(
        this: *mut c_void,
        u_msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        plresult: *mut LRESULT,
    ) -> i32,
}

unsafe fn com_release(ptr: *mut c_void) {
    if !ptr.is_null() {
        let vtbl = unsafe { *(ptr as *const *const IUnknownVtbl) };
        unsafe { ((*vtbl).release)(ptr) };
    }
}

unsafe fn com_qi(ptr: *mut c_void, iid: &GUID) -> *mut c_void {
    if ptr.is_null() {
        return ptr::null_mut();
    }
    let vtbl = unsafe { *(ptr as *const *const IUnknownVtbl) };
    let mut out: *mut c_void = ptr::null_mut();
    let hr = unsafe { ((*vtbl).query_interface)(ptr, iid, &mut out) };
    if hr >= 0 {
        out
    } else {
        ptr::null_mut()
    }
}

struct MenuProxyData {
    cm2: *mut c_void,
    cm3: *mut c_void,
}

static PROXY_CLASS_REG: OnceLock<()> = OnceLock::new();

unsafe extern "system" fn proxy_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut MenuProxyData };
    if !ptr.is_null() {
        let data = unsafe { &*ptr };
        match msg {
            WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM | WM_MENUCHAR => {
                if !data.cm3.is_null() {
                    let vtbl = unsafe { *(data.cm3 as *const *const IContextMenu3Vtbl) };
                    let mut lres: LRESULT = 0;
                    if unsafe { ((*vtbl).handle_menu_msg2)(data.cm3, msg, wparam, lparam, &mut lres) } >= 0 {
                        if msg == WM_MENUCHAR {
                            return lres;
                        }
                        return 0;
                    }
                } else if !data.cm2.is_null() && msg != WM_MENUCHAR {
                    let vtbl = unsafe { *(data.cm2 as *const *const IContextMenu2Vtbl) };
                    if unsafe { ((*vtbl).handle_menu_msg)(data.cm2, msg, wparam, lparam) } >= 0 {
                        return 0;
                    }
                }
            }
            _ => {}
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Show the native Windows Explorer right-click shell context menu for one or more paths
/// residing in the same parent folder. Returns `true` if a command was invoked.
pub fn show_windows_context_menu(hwnd: HWND, paths: &[PathBuf], pt: POINT) -> bool {
    if paths.is_empty() {
        return false;
    }

    // Parse full PIDLs for all target paths
    let mut full_pidls: Vec<*mut ITEMIDLIST> = Vec::with_capacity(paths.len());
    for p in paths {
        let w = path_to_wide(p);
        let mut pidl: *mut ITEMIDLIST = ptr::null_mut();
        let hr = unsafe { SHParseDisplayName(w.as_ptr(), ptr::null_mut(), &mut pidl, 0, ptr::null_mut()) };
        if hr >= 0 && !pidl.is_null() {
            full_pidls.push(pidl);
        }
    }
    if full_pidls.is_empty() {
        return false;
    }

    let mut invoked = false;

    unsafe {
        // Bind to parent IShellFolder using the first item
        let mut parent_folder: *mut c_void = ptr::null_mut();
        let mut first_child: *mut ITEMIDLIST = ptr::null_mut();
        let hr = SHBindToParent(
            full_pidls[0],
            &IID_ISHELLFOLDER,
            &mut parent_folder,
            &mut first_child,
        );

        if hr >= 0 && !parent_folder.is_null() {
            // Collect child PIDLs for all items (they share the same parent folder)
            let mut child_pidls: Vec<*const ITEMIDLIST> = Vec::with_capacity(full_pidls.len());
            for &fp in &full_pidls {
                let last = ILFindLastID(fp);
                if !last.is_null() {
                    child_pidls.push(last as *const ITEMIDLIST);
                }
            }

            let sf_vtbl = *(parent_folder as *const *const IShellFolderVtbl);
            let mut cm_ptr: *mut c_void = ptr::null_mut();
            let hr_cm = ((*sf_vtbl).get_ui_object_of)(
                parent_folder,
                hwnd,
                child_pidls.len() as u32,
                child_pidls.as_ptr(),
                &IID_ICONTEXTMENU,
                ptr::null_mut(),
                &mut cm_ptr,
            );

            if hr_cm >= 0 && !cm_ptr.is_null() {
                let cm3 = com_qi(cm_ptr, &IID_ICONTEXTMENU3);
                let cm2 = if cm3.is_null() {
                    com_qi(cm_ptr, &IID_ICONTEXTMENU2)
                } else {
                    ptr::null_mut()
                };

                let hmenu = CreatePopupMenu();
                let mut flags = CMF_NORMAL | CMF_EXPLORE;
                if (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0 {
                    flags |= CMF_EXTENDEDVERBS;
                }

                let cm_vtbl = *(cm_ptr as *const *const IContextMenuVtbl);
                let hr_q = ((*cm_vtbl).query_context_menu)(cm_ptr, hmenu, 0, 1, 0x7FFF, flags);

                if hr_q >= 0 {
                    // Create a lightweight hidden owner proxy window to forward IContextMenu2/3 submenu messages
                    let hinst = GetModuleHandleW(ptr::null());
                    let cls = crate::win_util::to_wide("StarCmdShellMenuProxy");
                    PROXY_CLASS_REG.get_or_init(|| {
                        let wc = WNDCLASSW {
                            style: 0,
                            lpfnWndProc: Some(proxy_wnd_proc),
                            cbClsExtra: 0,
                            cbWndExtra: 0,
                            hInstance: hinst,
                            hIcon: ptr::null_mut(),
                            hCursor: ptr::null_mut(),
                            hbrBackground: ptr::null_mut(),
                            lpszMenuName: ptr::null(),
                            lpszClassName: cls.as_ptr(),
                        };
                        RegisterClassW(&wc);
                    });

                    let mut proxy_data = MenuProxyData { cm2, cm3 };
                    let proxy_hwnd = CreateWindowExW(
                        0,
                        cls.as_ptr(),
                        ptr::null(),
                        0,
                        0,
                        0,
                        0,
                        0,
                        hwnd,
                        ptr::null_mut(),
                        hinst,
                        ptr::null(),
                    );
                    SetWindowLongPtrW(
                        proxy_hwnd,
                        GWLP_USERDATA,
                        &mut proxy_data as *mut MenuProxyData as isize,
                    );

                    let cmd = TrackPopupMenuEx(
                        hmenu,
                        TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RIGHTBUTTON,
                        pt.x,
                        pt.y,
                        proxy_hwnd,
                        ptr::null(),
                    );

                    DestroyWindow(proxy_hwnd);

                    if cmd >= 1 {
                        let id_offset = (cmd - 1) as usize;
                        let ici = CMINVOKECOMMANDINFOEX {
                            cb_size: std::mem::size_of::<CMINVOKECOMMANDINFOEX>() as u32,
                            f_mask: CMIC_MASK_UNICODE | CMIC_MASK_PTINVOKE,
                            hwnd,
                            lp_verb: id_offset as *const i8,
                            lp_parameters: ptr::null(),
                            lp_directory: ptr::null(),
                            n_show: SW_SHOWNORMAL,
                            dw_hot_key: 0,
                            h_icon: ptr::null_mut(),
                            lp_title: ptr::null(),
                            lp_verb_w: id_offset as *const u16,
                            lp_parameters_w: ptr::null(),
                            lp_directory_w: ptr::null(),
                            lp_title_w: ptr::null(),
                            pt_invoke: pt,
                        };
                        let hr_inv = ((*cm_vtbl).invoke_command)(cm_ptr, &ici);
                        invoked = hr_inv >= 0;
                    }
                }

                DestroyMenu(hmenu);
                com_release(cm3);
                com_release(cm2);
                com_release(cm_ptr);
            }
            com_release(parent_folder);
        }

        for pidl in full_pidls {
            CoTaskMemFree(pidl as *const c_void);
        }
    }

    invoked
}
