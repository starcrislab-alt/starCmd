use crate::win_util::to_wide;
use std::collections::HashMap;
use std::mem;
use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
use windows_sys::Win32::UI::Controls::HIMAGELIST;
use windows_sys::Win32::UI::Shell::{
    SHGetFileInfoW, SHFILEINFOW, SHGFI_SMALLICON, SHGFI_SYSICONINDEX, SHGFI_USEFILEATTRIBUTES,
};

/// Zero-I/O system icon index cache using `SHGFI_SYSICONINDEX | SHGFI_USEFILEATTRIBUTES`.
pub struct IconCache {
    pub small_image_list: HIMAGELIST,
    pub folder_icon: i32,
    pub default_file_icon: i32,
    ext_map: HashMap<String, i32>,
}

impl IconCache {
    pub fn new() -> Self {
        let mut sfi: SHFILEINFOW = unsafe { mem::zeroed() };
        let dummy = to_wide("C:\\");
        let small_image_list = unsafe {
            SHGetFileInfoW(
                dummy.as_ptr(),
                FILE_ATTRIBUTE_DIRECTORY,
                &mut sfi,
                mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES,
            ) as HIMAGELIST
        };
        let folder_icon = sfi.iIcon;

        let mut sfi_file: SHFILEINFOW = unsafe { mem::zeroed() };
        let dummy_file = to_wide("file");
        unsafe {
            SHGetFileInfoW(
                dummy_file.as_ptr(),
                FILE_ATTRIBUTE_NORMAL,
                &mut sfi_file,
                mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES,
            );
        }
        let default_file_icon = sfi_file.iIcon;

        Self {
            small_image_list,
            folder_icon,
            default_file_icon,
            ext_map: HashMap::with_capacity(128),
        }
    }

    /// Returns the system icon index for an item without hitting the disk.
    pub fn icon_for(&mut self, is_dir: bool, ext_lower: &str) -> i32 {
        if is_dir {
            return self.folder_icon;
        }
        if ext_lower.is_empty() {
            return self.default_file_icon;
        }
        if let Some(&idx) = self.ext_map.get(ext_lower) {
            return idx;
        }
        let fake_name = format!("a.{}", ext_lower);
        let wide = to_wide(&fake_name);
        let mut sfi: SHFILEINFOW = unsafe { mem::zeroed() };
        let ok = unsafe {
            SHGetFileInfoW(
                wide.as_ptr(),
                FILE_ATTRIBUTE_NORMAL,
                &mut sfi,
                mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES,
            )
        };
        let idx = if ok != 0 {
            sfi.iIcon
        } else {
            self.default_file_icon
        };
        self.ext_map.insert(ext_lower.to_string(), idx);
        idx
    }
}
