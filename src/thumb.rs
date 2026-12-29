//! Zero-dependency native Windows GDI+ Thumbnail Engine (96x96 RGBA thumbnails)
//! + System large icon fallback tiles for non-image files and directories.
//! Loads `gdiplus.dll` dynamically via `LoadLibraryW` / `GetProcAddress` (zero link-time dependencies).

use crate::model::PaneSide;
use crate::win_util::{path_to_wide, to_wide};
use rayon::prelude::*;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateSolidBrush, DeleteDC, DeleteObject,
    FillRect, FrameRect, GetDC, ReleaseDC, SelectObject, HBITMAP, SRCCOPY,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::Controls::{
    HIMAGELIST, ILC_COLOR32, ImageList_Add, ImageList_Create, ImageList_Destroy,
    ImageList_Remove,
};
use windows_sys::Win32::UI::Shell::{
    SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DI_NORMAL, DestroyIcon, DrawIconEx, HICON, PostMessageW,
};

pub const THUMB_SIZE: i32 = 96;
pub const WM_APP_THUMB_READY: u32 = 0x8000 + 130;

// ---- Dynamic GDI+ flat C API bindings ----

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *const c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

type FnGdiplusStartup =
    unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32;
type FnGdipCreateBitmapFromFile = unsafe extern "system" fn(*const u16, *mut *mut c_void) -> i32;
type FnGdipGetImageWidth = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type FnGdipGetImageHeight = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type FnGdipGetImageThumbnail = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    *mut *mut c_void,
    *const c_void,
    *mut c_void,
) -> i32;
type FnGdipCreateHBITMAPFromBitmap =
    unsafe extern "system" fn(*mut c_void, *mut HBITMAP, u32) -> i32;
type FnGdipDisposeImage = unsafe extern "system" fn(*mut c_void) -> i32;

struct GdiplusApi {
    create_bitmap_from_file: FnGdipCreateBitmapFromFile,
    get_width: FnGdipGetImageWidth,
    get_height: FnGdipGetImageHeight,
    get_thumbnail: FnGdipGetImageThumbnail,
    create_hbitmap: FnGdipCreateHBITMAPFromBitmap,
    dispose_image: FnGdipDisposeImage,
}

unsafe impl Send for GdiplusApi {}
unsafe impl Sync for GdiplusApi {}

static GDIPLUS_API: OnceLock<Option<GdiplusApi>> = OnceLock::new();

fn gdiplus() -> Option<&'static GdiplusApi> {
    GDIPLUS_API
        .get_or_init(|| unsafe {
            let dll = to_wide("gdiplus.dll");
            let hmod = LoadLibraryW(dll.as_ptr());
            if hmod.is_null() {
                return None;
            }
            let get = |name: &[u8]| GetProcAddress(hmod, name.as_ptr());
            let startup: FnGdiplusStartup = std::mem::transmute(get(b"GdiplusStartup\0")?);
            let create_bitmap_from_file: FnGdipCreateBitmapFromFile =
                std::mem::transmute(get(b"GdipCreateBitmapFromFile\0")?);
            let get_width: FnGdipGetImageWidth =
                std::mem::transmute(get(b"GdipGetImageWidth\0")?);
            let get_height: FnGdipGetImageHeight =
                std::mem::transmute(get(b"GdipGetImageHeight\0")?);
            let get_thumbnail: FnGdipGetImageThumbnail =
                std::mem::transmute(get(b"GdipGetImageThumbnail\0")?);
            let create_hbitmap: FnGdipCreateHBITMAPFromBitmap =
                std::mem::transmute(get(b"GdipCreateHBITMAPFromBitmap\0")?);
            let dispose_image: FnGdipDisposeImage =
                std::mem::transmute(get(b"GdipDisposeImage\0")?);

            let input = GdiplusStartupInput {
                gdiplus_version: 1,
                debug_event_callback: ptr::null(),
                suppress_background_thread: 0,
                suppress_external_codecs: 0,
            };
            let mut token: usize = 0;
            if startup(&mut token, &input, ptr::null_mut()) != 0 {
                return None;
            }

            Some(GdiplusApi {
                create_bitmap_from_file,
                get_width,
                get_height,
                get_thumbnail,
                create_hbitmap,
                dispose_image,
            })
        })
        .as_ref()
}

/// Returns true if the lowercase extension is supported by Windows GDI+ for thumbnail rendering.
#[inline]
pub fn is_image_ext(ext_lower: &str) -> bool {
    matches!(
        ext_lower,
        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "ico" | "tif" | "tiff"
    )
}

/// Render an aspect-ratio-preserved 96x96 thumbnail card HBITMAP for an image file using GDI+.
pub fn render_image_thumbnail_hbmp(path: &Path) -> Option<HBITMAP> {
    let api = gdiplus()?;
    let wide = path_to_wide(path);
    let mut img: *mut c_void = ptr::null_mut();
    if unsafe { (api.create_bitmap_from_file)(wide.as_ptr(), &mut img) } != 0 || img.is_null() {
        return None;
    }

    let mut w = 0u32;
    let mut h = 0u32;
    unsafe {
        (api.get_width)(img, &mut w);
        (api.get_height)(img, &mut h);
    }
    if w == 0 || h == 0 {
        unsafe {
            (api.dispose_image)(img);
        }
        return None;
    }

    let max_inner = (THUMB_SIZE - 8) as f64;
    let scale = (max_inner / w as f64).min(max_inner / h as f64).min(1.0);
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);

    let mut thumb: *mut c_void = ptr::null_mut();
    let status = unsafe {
        (api.get_thumbnail)(img, tw, th, &mut thumb, ptr::null(), ptr::null_mut())
    };
    unsafe {
        (api.dispose_image)(img);
    }
    if status != 0 || thumb.is_null() {
        return None;
    }

    let mut raw_hbmp: HBITMAP = ptr::null_mut();
    let st2 = unsafe { (api.create_hbitmap)(thumb, &mut raw_hbmp, 0xFFFF_FFFF) };
    unsafe {
        (api.dispose_image)(thumb);
    }
    if st2 != 0 || raw_hbmp.is_null() {
        return None;
    }

    // Center the scaled thumbnail inside a clean 96x96 card with subtle border
    let card = unsafe { compose_card_from_hbmp(raw_hbmp, tw as i32, th as i32) };
    unsafe {
        DeleteObject(raw_hbmp as _);
    }
    Some(card)
}

unsafe fn compose_card_from_hbmp(src_bmp: HBITMAP, tw: i32, th: i32) -> HBITMAP {
    let screen_dc = unsafe { GetDC(ptr::null_mut()) };
    let dst_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let src_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let dst_bmp = unsafe { CreateCompatibleBitmap(screen_dc, THUMB_SIZE, THUMB_SIZE) };
    let old_dst = unsafe { SelectObject(dst_dc, dst_bmp as _) };
    let old_src = unsafe { SelectObject(src_dc, src_bmp as _) };

    let rc = RECT {
        left: 0,
        top: 0,
        right: THUMB_SIZE,
        bottom: THUMB_SIZE,
    };
    let bg = unsafe { CreateSolidBrush(0x00F8_FAFC) };
    let bdr = unsafe { CreateSolidBrush(0x00E1_D5CB) };
    unsafe {
        FillRect(dst_dc, &rc, bg);
        let dx = (THUMB_SIZE - tw) / 2;
        let dy = (THUMB_SIZE - th) / 2;
        BitBlt(dst_dc, dx, dy, tw, th, src_dc, 0, 0, SRCCOPY);
        FrameRect(dst_dc, &rc, bdr);
        DeleteObject(bg as _);
        DeleteObject(bdr as _);
        SelectObject(dst_dc, old_dst);
        SelectObject(src_dc, old_src);
        DeleteDC(dst_dc);
        DeleteDC(src_dc);
        ReleaseDC(ptr::null_mut(), screen_dc);
    }
    dst_bmp
}

/// Create a 96x96 card HBITMAP with a centered large Windows system icon (for folders & non-image files).
unsafe fn compose_card_from_icon(hicon: HICON) -> HBITMAP {
    let screen_dc = unsafe { GetDC(ptr::null_mut()) };
    let dst_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let dst_bmp = unsafe { CreateCompatibleBitmap(screen_dc, THUMB_SIZE, THUMB_SIZE) };
    let old_dst = unsafe { SelectObject(dst_dc, dst_bmp as _) };

    let rc = RECT {
        left: 0,
        top: 0,
        right: THUMB_SIZE,
        bottom: THUMB_SIZE,
    };
    let bg = unsafe { CreateSolidBrush(0x00FF_FFFF) };
    unsafe {
        FillRect(dst_dc, &rc, bg);
        let icon_sz = 48;
        let dx = (THUMB_SIZE - icon_sz) / 2;
        let dy = (THUMB_SIZE - icon_sz) / 2;
        DrawIconEx(
            dst_dc,
            dx,
            dy,
            hicon,
            icon_sz,
            icon_sz,
            0,
            ptr::null_mut(),
            DI_NORMAL,
        );
        DeleteObject(bg as _);
        SelectObject(dst_dc, old_dst);
        DeleteDC(dst_dc);
        ReleaseDC(ptr::null_mut(), screen_dc);
    }
    dst_bmp
}

/// Per-pane 96x96 Thumbnail ImageList manager with cached folder/extension fallback tiles.
pub struct ThumbnailStore {
    pub iml: HIMAGELIST,
    pub folder_idx: i32,
    pub default_file_idx: i32,
    ext_indices: HashMap<String, i32>,
    image_indices: HashMap<PathBuf, i32>,
}

impl ThumbnailStore {
    pub fn new() -> Self {
        let iml = unsafe { ImageList_Create(THUMB_SIZE, THUMB_SIZE, ILC_COLOR32, 32, 64) };
        let mut store = Self {
            iml,
            folder_idx: 0,
            default_file_idx: 0,
            ext_indices: HashMap::with_capacity(64),
            image_indices: HashMap::with_capacity(128),
        };
        store.init_base_icons();
        store
    }

    fn init_base_icons(&mut self) {
        self.folder_idx = self.add_shell_icon_tile("C:\\", FILE_ATTRIBUTE_DIRECTORY);
        self.default_file_idx = self.add_shell_icon_tile("file", FILE_ATTRIBUTE_NORMAL);
    }

    fn add_shell_icon_tile(&self, fake_path: &str, attrs: u32) -> i32 {
        if self.iml == 0 {
            return 0;
        }
        let wide = to_wide(fake_path);
        let mut sfi: SHFILEINFOW = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            SHGetFileInfoW(
                wide.as_ptr(),
                attrs,
                &mut sfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON | SHGFI_USEFILEATTRIBUTES,
            )
        };
        if ok != 0 && !sfi.hIcon.is_null() {
            let bmp = unsafe { compose_card_from_icon(sfi.hIcon) };
            let idx = unsafe { ImageList_Add(self.iml, bmp, ptr::null_mut()) };
            unsafe {
                DeleteObject(bmp as _);
                DestroyIcon(sfi.hIcon);
            }
            idx.max(0)
        } else {
            0
        }
    }

    /// Clear image-specific thumbnails when navigating to a new directory to keep RAM minimal.
    pub fn reset_for_directory(&mut self) {
        if self.iml != 0 {
            unsafe {
                ImageList_Remove(self.iml, -1);
            }
        }
        self.ext_indices.clear();
        self.image_indices.clear();
        self.init_base_icons();
    }

    /// Instant O(1) lookup for Thumbnail view: returns rendered image thumbnail if ready,
    /// otherwise returns a cached large system icon tile for the extension/folder.
    pub fn index_for(&mut self, is_dir: bool, ext_lower: &str, full_path: Option<&Path>) -> i32 {
        if is_dir {
            return self.folder_idx;
        }
        if let Some(p) = full_path {
            if let Some(&idx) = self.image_indices.get(p) {
                return idx;
            }
        }
        if ext_lower.is_empty() {
            return self.default_file_idx;
        }
        if let Some(&idx) = self.ext_indices.get(ext_lower) {
            return idx;
        }
        let idx = self.add_shell_icon_tile(&format!("a.{}", ext_lower), FILE_ATTRIBUTE_NORMAL);
        self.ext_indices.insert(ext_lower.to_string(), idx);
        idx
    }

    /// Register a rendered HBITMAP thumbnail (takes ownership and deletes the HBITMAP).
    pub fn register_rendered(&mut self, path: PathBuf, hbmp: HBITMAP) -> i32 {
        let idx = unsafe { ImageList_Add(self.iml, hbmp, ptr::null_mut()) };
        unsafe {
            DeleteObject(hbmp as _);
        }
        if idx >= 0 {
            self.image_indices.insert(path, idx);
        }
        idx
    }
}

impl Drop for ThumbnailStore {
    fn drop(&mut self) {
        if self.iml != 0 {
            unsafe {
                ImageList_Destroy(self.iml);
            }
        }
    }
}

pub struct ThumbReadyItem {
    pub side: PaneSide,
    pub tab_path: PathBuf,
    pub file_path: PathBuf,
    /// Raw HBITMAP handle cast to usize for Send across thread boundary (deleted on UI thread).
    pub hbmp_raw: usize,
}

/// Spawn a parallel `rayon` background worker to decode & scale image thumbnails for Thumbnail view.
pub fn spawn_thumbnail_loader(
    hwnd: HWND,
    side: PaneSide,
    tab_path: PathBuf,
    image_paths: Vec<PathBuf>,
    queue: Arc<Mutex<Vec<ThumbReadyItem>>>,
    cancel: Arc<AtomicBool>,
) {
    if image_paths.is_empty() {
        return;
    }
    let hwnd_raw = hwnd as usize;
    thread::spawn(move || {
        image_paths.par_iter().for_each(|p| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            if let Some(hbmp) = render_image_thumbnail_hbmp(p) {
                if cancel.load(Ordering::Relaxed) {
                    unsafe {
                        DeleteObject(hbmp as _);
                    }
                    return;
                }
                if let Ok(mut q) = queue.lock() {
                    q.push(ThumbReadyItem {
                        side,
                        tab_path: tab_path.clone(),
                        file_path: p.clone(),
                        hbmp_raw: hbmp as usize,
                    });
                }
                unsafe {
                    PostMessageW(hwnd_raw as HWND, WM_APP_THUMB_READY, 0, 0);
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gdiplus_thumbnail_render_on_icon_png() {
        let png = PathBuf::from(r"D:\project\starCmd\starCmd_icon.png");
        if png.is_file() {
            let hbmp = render_image_thumbnail_hbmp(&png);
            assert!(hbmp.is_some());
            unsafe {
                DeleteObject(hbmp.unwrap() as _);
            }
        }
    }
}
