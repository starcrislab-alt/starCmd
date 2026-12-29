#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod dialogs;
mod fs_engine;
mod i18n;
mod icons;
mod model;
mod shell_menu;
mod thumb;
mod ui;
mod win_util;
mod worker;
mod zip_vfs;

use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_BAR_CLASSES, ICC_LISTVIEW_CLASSES, ICC_PROGRESS_CLASS,
    ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
};
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

fn main() {
    unsafe {
        // Enable crisp Per-Monitor V2 DPI scaling on Windows 10/11
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // Initialize COM for Shell operations (icons, properties, recycle bin)
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);

        // Initialize Win32 Common Controls (Virtual ListView, ProgressBar, etc.)
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES
                | ICC_BAR_CLASSES
                | ICC_PROGRESS_CLASS
                | ICC_STANDARD_CLASSES,
        };
        InitCommonControlsEx(&icc);
    }

    ui::run_app();

    unsafe {
        CoUninitialize();
    }
}
