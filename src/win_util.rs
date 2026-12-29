use std::ffi::OsStr;
use std::fmt::Write as _;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{FILETIME, HWND};
use windows_sys::Win32::Storage::FileSystem::FileTimeToLocalFileTime;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteExW, ShellExecuteW, SEE_MASK_INVOKEIDLIST, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO,
    SW_SHOWNORMAL,
};

pub const CF_UNICODETEXT_VAL: u32 = 13;

/// Cached local timezone offset in 100-nanosecond FILETIME ticks (computed once at startup -> 0 syscalls during rendering).
static LOCAL_FT_OFFSET: OnceLock<i64> = OnceLock::new();

#[inline]
fn local_ft_offset() -> i64 {
    *LOCAL_FT_OFFSET.get_or_init(|| {
        // Reference timestamp: 2026-01-01 00:00:00 UTC in Windows FILETIME ticks
        const REF_UTC: u64 = 134_117_088_000_000_000;
        let utc_ft = FILETIME {
            dwLowDateTime: (REF_UTC & 0xFFFF_FFFF) as u32,
            dwHighDateTime: (REF_UTC >> 32) as u32,
        };
        let mut local_ft = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        unsafe {
            if FileTimeToLocalFileTime(&utc_ft, &mut local_ft) != 0 {
                let loc = ((local_ft.dwHighDateTime as u64) << 32) | (local_ft.dwLowDateTime as u64);
                return (loc as i128 - REF_UTC as i128) as i64;
            }
        }
        0
    })
}

/// Convert a Rust &str into a null-terminated UTF-16 Vec<u16>.
#[inline]
pub fn to_wide(s: &str) -> Vec<u16> {
    let mut v = Vec::with_capacity(s.len() + 1);
    to_wide_into(s, &mut v);
    v
}

/// Zero-allocation conversion of `&str` into a reusable null-terminated UTF-16 buffer.
#[inline]
pub fn to_wide_into(s: &str, out: &mut Vec<u16>) {
    out.clear();
    if s.is_ascii() {
        out.reserve(s.len() + 1);
        for &b in s.as_bytes() {
            out.push(b as u16);
        }
    } else {
        out.extend(s.encode_utf16());
    }
    out.push(0);
}

/// Convert a Path / OsStr into a null-terminated UTF-16 Vec<u16>.
#[inline]
pub fn path_to_wide(p: &Path) -> Vec<u16> {
    let mut v: Vec<u16> = p.as_os_str().encode_wide().collect();
    v.push(0);
    v
}

/// Fast UTF-16 null-terminated slice decoder with ASCII fast path.
#[inline]
pub fn from_wide_null(buf: &[u16]) -> String {
    let mut len = 0usize;
    let mut ascii = true;
    while len < buf.len() {
        let c = buf[len];
        if c == 0 {
            break;
        }
        if c >= 0x80 {
            ascii = false;
        }
        len += 1;
    }
    if ascii {
        let mut bytes = Vec::with_capacity(len);
        for &c in &buf[..len] {
            bytes.push(c as u8);
        }
        // SAFETY: Every element was verified < 0x80 (valid ASCII / UTF-8).
        unsafe { String::from_utf8_unchecked(bytes) }
    } else {
        String::from_utf16_lossy(&buf[..len])
    }
}

/// Decode UTF-16 filename and simultaneously produce its lowercased form with ASCII fast path.
#[inline]
pub fn decode_filename_and_lower(buf: &[u16]) -> (String, String) {
    let mut len = 0usize;
    let mut ascii = true;
    while len < buf.len() {
        let c = buf[len];
        if c == 0 {
            break;
        }
        if c >= 0x80 {
            ascii = false;
        }
        len += 1;
    }
    if ascii {
        let mut orig = Vec::with_capacity(len);
        let mut lower = Vec::with_capacity(len);
        for &c in &buf[..len] {
            let b = c as u8;
            orig.push(b);
            lower.push(b.to_ascii_lowercase());
        }
        // SAFETY: All bytes are ASCII (< 0x80).
        unsafe {
            (
                String::from_utf8_unchecked(orig),
                String::from_utf8_unchecked(lower),
            )
        }
    } else {
        let orig = String::from_utf16_lossy(&buf[..len]);
        let lower = orig.to_lowercase();
        (orig, lower)
    }
}

/// Convert a Path into a `\\?\`-prefixed extended-length UTF-16 path when needed (>240 chars).
pub fn to_long_wide_path(path: &Path) -> Vec<u16> {
    let s = path.as_os_str();
    let raw: Vec<u16> = s.encode_wide().collect();
    if raw.len() > 240 && !(raw.len() >= 4 && raw[0] == b'\\' as u16 && raw[1] == b'\\' as u16) {
        let prefix = OsStr::new(r"\\?\");
        let mut out: Vec<u16> = prefix.encode_wide().collect();
        out.extend_from_slice(&raw);
        out.push(0);
        out
    } else {
        let mut out = raw;
        out.push(0);
        out
    }
}

/// Format byte size into reusable buffer (Zero Allocation).
#[inline]
pub fn format_size_into(bytes: u64, out: &mut String) {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    out.clear();
    if bytes < 1024 {
        let _ = write!(out, "{} B", bytes);
    } else if (bytes as f64) < MB {
        let _ = write!(out, "{:.1} KB", bytes as f64 / KB);
    } else if (bytes as f64) < GB {
        let _ = write!(out, "{:.2} MB", bytes as f64 / MB);
    } else if (bytes as f64) < TB {
        let _ = write!(out, "{:.2} GB", bytes as f64 / GB);
    } else {
        let _ = write!(out, "{:.2} TB", bytes as f64 / TB);
    }
}

/// Format byte size into human-readable string.
pub fn format_size(bytes: u64) -> String {
    let mut s = String::with_capacity(16);
    format_size_into(bytes, &mut s);
    s
}

/// Ultra-fast syscall-free Windows FILETIME -> "YYYY-MM-DD HH:MM" formatter using Howard Hinnant's civil calendar math.
#[inline]
pub fn format_filetime_into(ft_u64: u64, out: &mut String) {
    out.clear();
    if ft_u64 == 0 {
        return;
    }
    let local_ticks = (ft_u64 as i128 + local_ft_offset() as i128).max(0) as u64;
    // Windows FILETIME epoch = 1601-01-01; Unix epoch = 1970-01-01 (11644473600 seconds later)
    let total_secs = local_ticks / 10_000_000;
    const SECS_1601_TO_1970: i64 = 11_644_473_600;
    let unix_secs = total_secs as i64 - SECS_1601_TO_1970;
    let days = unix_secs.div_euclid(86_400);
    let rem = unix_secs.rem_euclid(86_400) as u32;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;

    // Civil date from days since 1970-01-01
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let mut y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }

    let _ = write!(out, "{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, hour, minute);
}

/// Format Windows FILETIME (u64) into "YYYY-MM-DD HH:MM".
pub fn format_filetime(ft_u64: u64) -> String {
    let mut s = String::with_capacity(16);
    format_filetime_into(ft_u64, &mut s);
    s
}

/// Format Windows file attributes into reusable buffer (Zero Allocation).
#[inline]
pub fn format_attributes_into(attrs: u32, out: &mut String) {
    const READONLY: u32 = 0x1;
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    const DIRECTORY: u32 = 0x10;
    const ARCHIVE: u32 = 0x20;
    const REPARSE: u32 = 0x400;

    out.clear();
    out.push(if attrs & DIRECTORY != 0 { 'd' } else { '-' });
    out.push(if attrs & READONLY != 0 { 'r' } else { '-' });
    out.push(if attrs & HIDDEN != 0 { 'h' } else { '-' });
    out.push(if attrs & SYSTEM != 0 { 's' } else { '-' });
    out.push(if attrs & ARCHIVE != 0 { 'a' } else { '-' });
    if attrs & REPARSE != 0 {
        out.push('l');
    }
}

/// Normalize a user-typed path string into a clean PathBuf.
pub fn normalize_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.is_empty() {
        return PathBuf::from(r"C:\");
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() == 2 && bytes[1] == b':' {
        return PathBuf::from(format!(r"{}\", trimmed));
    }
    let replaced = trimmed.replace('/', "\\");
    PathBuf::from(replaced)
}

/// Open file or execute with default Windows shell association.
pub fn shell_open(hwnd: HWND, path: &Path, working_dir: Option<&Path>) {
    let verb = to_wide("open");
    let file = path_to_wide(path);
    let dir = working_dir.map(path_to_wide);
    let dir_ptr = dir.as_ref().map_or(ptr::null(), |v| v.as_ptr());
    unsafe {
        ShellExecuteW(
            hwnd,
            verb.as_ptr(),
            file.as_ptr(),
            ptr::null(),
            dir_ptr,
            SW_SHOWNORMAL,
        );
    }
}

/// Open a file with an explicit editor executable (e.g., notepad.exe).
pub fn shell_edit(hwnd: HWND, editor: &str, file_path: &Path) {
    let verb = to_wide("open");
    let ed = to_wide(editor);
    let params = to_wide(&format!("\"{}\"", file_path.display()));
    let dir = file_path.parent().map(path_to_wide);
    let dir_ptr = dir.as_ref().map_or(ptr::null(), |v| v.as_ptr());
    unsafe {
        ShellExecuteW(
            hwnd,
            verb.as_ptr(),
            ed.as_ptr(),
            params.as_ptr(),
            dir_ptr,
            SW_SHOWNORMAL,
        );
    }
}

/// Show native Windows file/folder Properties dialog.
pub fn shell_properties(hwnd: HWND, path: &Path) {
    let verb = to_wide("properties");
    let file = path_to_wide(path);
    let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_INVOKEIDLIST;
    sei.hwnd = hwnd;
    sei.lpVerb = verb.as_ptr();
    sei.lpFile = file.as_ptr();
    sei.nShow = SW_SHOWNORMAL;
    unsafe {
        ShellExecuteExW(&mut sei);
    }
}

/// Open Windows Explorer at the specified folder.
pub fn open_in_explorer(hwnd: HWND, path: &Path) {
    let verb = to_wide("open");
    let exe = to_wide("explorer.exe");
    let params = to_wide(&format!("\"{}\"", path.display()));
    unsafe {
        ShellExecuteW(
            hwnd,
            verb.as_ptr(),
            exe.as_ptr(),
            params.as_ptr(),
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Open Command Prompt / PowerShell at the specified folder.
pub fn open_terminal(hwnd: HWND, dir: &Path) {
    let verb = to_wide("open");
    let exe = to_wide("powershell.exe");
    let dir_w = path_to_wide(dir);
    unsafe {
        ShellExecuteW(
            hwnd,
            verb.as_ptr(),
            exe.as_ptr(),
            ptr::null(),
            dir_w.as_ptr(),
            SW_SHOWNORMAL,
        );
    }
}

/// Copy Unicode text to Windows clipboard.
pub fn copy_text_to_clipboard(hwnd: HWND, text: &str) -> bool {
    let wide = to_wide(text);
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return false;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if hmem.is_null() {
            CloseClipboard();
            return false;
        }
        let dst = GlobalLock(hmem) as *mut u16;
        if !dst.is_null() {
            ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            GlobalUnlock(hmem);
            SetClipboardData(CF_UNICODETEXT_VAL, hmem);
        }
        CloseClipboard();
    }
    true
}

pub fn msg_error(hwnd: HWND, title: &str, msg: &str) {
    let t = to_wide(title);
    let m = to_wide(msg);
    unsafe {
        MessageBoxW(hwnd, m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR);
    }
}

pub fn msg_info(hwnd: HWND, title: &str, msg: &str) {
    let t = to_wide(title);
    let m = to_wide(msg);
    unsafe {
        MessageBoxW(hwnd, m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}

pub fn msg_confirm(hwnd: HWND, title: &str, msg: &str) -> bool {
    let t = to_wide(title);
    let m = to_wide(msg);
    unsafe { MessageBoxW(hwnd, m.as_ptr(), t.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES }
}
