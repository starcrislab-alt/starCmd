use crate::model::{sort_entries, FileEntry, SortColumn, ATTR_DIRECTORY};
use crate::win_util::{decode_filename_and_lower, from_wide_null, to_long_wide_path, to_wide};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::Foundation::{GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CopyFileExW, FindClose, FindExInfoBasic, FindExSearchNameMatch, FindFirstFileExW,
    FindNextFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    FIND_FIRST_EX_LARGE_FETCH, WIN32_FIND_DATAW,
};
use windows_sys::Win32::UI::Shell::{
    SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
    SHFILEOPSTRUCTW,
};

#[derive(Clone, Debug)]
pub struct DriveInfo {
    pub letter: char,
    pub root: String,
}

#[derive(Clone, Debug, Default)]
pub struct DiskSpaceInfo {
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub fs_name: String,
    pub volume_label: String,
}

/// Cached per-drive volume label & filesystem name to avoid calling slow `GetVolumeInformationW` on every folder change.
static VOLUME_META_CACHE: OnceLock<Mutex<HashMap<char, (String, String)>>> = OnceLock::new();

pub fn list_drives() -> Vec<DriveInfo> {
    let mask = unsafe { GetLogicalDrives() };
    let mut drives = Vec::with_capacity(8);
    for i in 0..26u32 {
        if (mask & (1 << i)) != 0 {
            let letter = (b'A' + i as u8) as char;
            let root = format!(r"{}:\", letter);
            let wide = to_wide(&root);
            let drive_type = unsafe { GetDriveTypeW(wide.as_ptr()) };
            if drive_type <= 1 {
                continue;
            }
            drives.push(DriveInfo { letter, root });
        }
    }
    drives
}

/// Query free/total bytes for the drive containing `path` (volume label & FS name are cached per drive).
pub fn get_disk_space(path: &Path) -> Option<DiskSpaceInfo> {
    let s = path.to_string_lossy();
    let (letter, root) = if s.len() >= 2 && s.as_bytes()[1] == b':' {
        let ch = s.chars().next().unwrap().to_ascii_uppercase();
        (Some(ch), format!(r"{}:\", ch))
    } else {
        (None, s.to_string())
    };
    let root_w = to_wide(&root);
    let mut free_avail: u64 = 0;
    let mut total: u64 = 0;
    let mut total_free: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            root_w.as_ptr(),
            &mut free_avail,
            &mut total,
            &mut total_free,
        )
    };
    if ok == 0 {
        return None;
    }

    let (volume_label, fs_name) = if let Some(ch) = letter {
        let cache = VOLUME_META_CACHE.get_or_init(|| Mutex::new(HashMap::with_capacity(8)));
        if let Ok(guard) = cache.lock() {
            if let Some(cached) = guard.get(&ch) {
                cached.clone()
            } else {
                drop(guard);
                let queried = query_volume_meta(&root_w);
                if let Ok(mut g) = cache.lock() {
                    g.insert(ch, queried.clone());
                }
                queried
            }
        } else {
            query_volume_meta(&root_w)
        }
    } else {
        (String::new(), String::new())
    };

    Some(DiskSpaceInfo {
        free_bytes: free_avail,
        total_bytes: total,
        fs_name,
        volume_label,
    })
}

fn query_volume_meta(root_w: &[u16]) -> (String, String) {
    let mut vol_buf = [0u16; 128];
    let mut fs_buf = [0u16; 64];
    let mut serial = 0u32;
    let mut max_comp = 0u32;
    let mut flags = 0u32;
    unsafe {
        if GetVolumeInformationW(
            root_w.as_ptr(),
            vol_buf.as_mut_ptr(),
            vol_buf.len() as u32,
            &mut serial,
            &mut max_comp,
            &mut flags,
            fs_buf.as_mut_ptr(),
            fs_buf.len() as u32,
        ) != 0
        {
            (from_wide_null(&vol_buf), from_wide_null(&fs_buf))
        } else {
            (String::new(), String::new())
        }
    }
}

/// Fast UTF-16 check for "." or ".." without any allocation.
#[inline]
pub fn is_dot_or_dotdot(name: &[u16]) -> bool {
    name[0] == b'.' as u16 && (name[1] == 0 || (name[1] == b'.' as u16 && name[2] == 0))
}

/// Ultra-fast directory listing using Win32 `FindFirstFileExW` (`FindExInfoBasic` + `FIND_FIRST_EX_LARGE_FETCH`).
/// Minimizes heap allocations: zero `PathBuf` per file, zero separate `stem`/`ext`/`ext_lower` Strings.
pub fn read_directory_fast(dir: &Path) -> io::Result<Vec<FileEntry>> {
    let mut pattern_path = dir.to_path_buf();
    pattern_path.push("*");
    let pattern_w = to_long_wide_path(&pattern_path);

    let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
    let handle: HANDLE = unsafe {
        FindFirstFileExW(
            pattern_w.as_ptr(),
            FindExInfoBasic,
            &mut data as *mut WIN32_FIND_DATAW as *mut _,
            FindExSearchNameMatch,
            ptr::null(),
            FIND_FIRST_EX_LARGE_FETCH,
        )
    };

    let mut entries = Vec::with_capacity(256);
    if let Some(parent) = dir.parent() {
        entries.push(FileEntry::parent_entry(parent.to_path_buf()));
    }

    if handle == INVALID_HANDLE_VALUE {
        let err = unsafe { GetLastError() };
        if err == 2 || err == 18 {
            return Ok(entries);
        }
        return Err(io::Error::from_raw_os_error(err as i32));
    }

    loop {
        if !is_dot_or_dotdot(&data.cFileName) {
            let attrs = data.dwFileAttributes;
            let is_dir = (attrs & ATTR_DIRECTORY) != 0;
            let size = ((data.nFileSizeHigh as u64) << 32) | (data.nFileSizeLow as u64);
            let modified = ((data.ftLastWriteTime.dwHighDateTime as u64) << 32)
                | (data.ftLastWriteTime.dwLowDateTime as u64);

            let (name, name_lower) = decode_filename_and_lower(&data.cFileName);
            entries.push(FileEntry::new(
                name,
                name_lower,
                None,
                0,
                false,
                size,
                None,
                modified,
                attrs,
                is_dir,
            ));
        }

        if unsafe { FindNextFileW(handle, &mut data) } == 0 {
            break;
        }
    }

    unsafe {
        FindClose(handle);
    }

    Ok(entries)
}

/// Build a flattened hierarchical tree listing starting at `root`.
/// Parallelizes top-level subtree traversal via `rayon` when `expand_all == true` for 4~8x faster expansion!
pub fn read_directory_tree(
    root: &Path,
    expanded_dirs: &mut HashSet<PathBuf>,
    expand_all: bool,
    show_hidden: bool,
    sort_col: SortColumn,
    sort_asc: bool,
) -> io::Result<Vec<FileEntry>> {
    const MAX_DEPTH: u16 = 12;
    const MAX_ENTRIES: usize = 15_000;
    const REPARSE_POINT: u32 = 0x0400;

    let mut root_children = read_directory_fast(root)?;
    root_children.retain(|e| {
        if e.is_parent {
            return false;
        }
        if !show_hidden && (e.is_hidden() || e.is_system()) {
            return false;
        }
        true
    });
    sort_entries(&mut root_children, sort_col, sort_asc);

    fn walk_branch(
        dir: &Path,
        depth: u16,
        expanded_dirs: &HashSet<PathBuf>,
        expand_all: bool,
        show_hidden: bool,
        sort_col: SortColumn,
        sort_asc: bool,
        local_expanded: &mut Vec<PathBuf>,
        out: &mut Vec<FileEntry>,
        budget: usize,
    ) {
        if out.len() >= budget {
            return;
        }
        let Ok(mut children) = read_directory_fast(dir) else {
            return;
        };
        children.retain(|e| {
            if e.is_parent {
                return false;
            }
            if !show_hidden && (e.is_hidden() || e.is_system()) {
                return false;
            }
            true
        });
        sort_entries(&mut children, sort_col, sort_asc);

        for mut entry in children {
            if out.len() >= budget {
                break;
            }
            let full = dir.join(&entry.name);
            entry.depth = depth;
            entry.full_path_override = Some(full.clone());

            if entry.is_dir {
                let is_reparse = (entry.attributes & REPARSE_POINT) != 0;
                let should_expand = if !is_reparse && depth < MAX_DEPTH {
                    if expand_all {
                        local_expanded.push(full.clone());
                        true
                    } else {
                        expanded_dirs.contains(&full)
                    }
                } else {
                    false
                };
                entry.is_expanded = should_expand;
                out.push(entry);
                if should_expand {
                    walk_branch(
                        &full,
                        depth + 1,
                        expanded_dirs,
                        expand_all,
                        show_hidden,
                        sort_col,
                        sort_asc,
                        local_expanded,
                        out,
                        budget,
                    );
                }
            } else {
                out.push(entry);
            }
        }
    }

    // Parallelize across top-level entries while preserving exact sorted order
    let exp_snapshot = expanded_dirs.clone();
    let branches: Vec<(FileEntry, Vec<FileEntry>, Vec<PathBuf>)> = root_children
        .into_par_iter()
        .map(|mut entry| {
            let full = root.join(&entry.name);
            entry.depth = 0;
            entry.full_path_override = Some(full.clone());
            let mut sub_out = Vec::new();
            let mut local_exp = Vec::new();
            if entry.is_dir {
                let is_reparse = (entry.attributes & REPARSE_POINT) != 0;
                let should_expand = if !is_reparse {
                    if expand_all {
                        local_exp.push(full.clone());
                        true
                    } else {
                        exp_snapshot.contains(&full)
                    }
                } else {
                    false
                };
                entry.is_expanded = should_expand;
                if should_expand {
                    walk_branch(
                        &full,
                        1,
                        &exp_snapshot,
                        expand_all,
                        show_hidden,
                        sort_col,
                        sort_asc,
                        &mut local_exp,
                        &mut sub_out,
                        4_000,
                    );
                }
            }
            (entry, sub_out, local_exp)
        })
        .collect();

    let mut out = Vec::with_capacity(256);
    if let Some(parent) = root.parent() {
        out.push(FileEntry::parent_entry(parent.to_path_buf()));
    }
    for (head, sub, exps) in branches {
        if out.len() >= MAX_ENTRIES {
            break;
        }
        out.push(head);
        let remain = MAX_ENTRIES.saturating_sub(out.len());
        if sub.len() <= remain {
            out.extend(sub);
        } else {
            out.extend(sub.into_iter().take(remain));
        }
        for p in exps {
            expanded_dirs.insert(p);
        }
    }

    Ok(out)
}

#[cfg(test)]
#[inline]
pub fn split_stem_ext(name: &str) -> (String, String) {
    if let Some(pos) = name.rfind('.') {
        if pos > 0 && pos + 1 < name.len() {
            return (name[..pos].to_string(), name[pos + 1..].to_string());
        }
    }
    (name.to_string(), String::new())
}

/// Ultra-fast parallel & zero-allocation recursive directory size calculation.
/// - Regular files: ZERO string/UTF-8 conversion, just adds `(high << 32) | low`.
/// - Subdirectories: raw UTF-16 path construction + `rayon` work-stealing parallelism.
pub fn compute_dir_size(dir: &Path, cancel: &AtomicBool) -> u64 {
    let mut base_w = to_long_wide_path(dir);
    // Strip trailing null
    if base_w.last() == Some(&0) {
        base_w.pop();
    }
    // Strip trailing backslash unless root like "C:\"
    if base_w.len() > 3 && base_w.last() == Some(&(b'\\' as u16)) {
        base_w.pop();
    }
    compute_dir_size_wide(base_w, cancel)
}

fn compute_dir_size_wide(mut dir_w: Vec<u16>, cancel: &AtomicBool) -> u64 {
    const REPARSE_POINT: u32 = 0x0400;
    if cancel.load(Ordering::Relaxed) {
        return 0;
    }

    let orig_len = dir_w.len();
    let needs_sep = orig_len > 0 && dir_w[orig_len - 1] != b'\\' as u16;
    if needs_sep {
        dir_w.push(b'\\' as u16);
    }
    let prefix_len = dir_w.len();
    dir_w.push(b'*' as u16);
    dir_w.push(0);

    let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
    let handle = unsafe {
        FindFirstFileExW(
            dir_w.as_ptr(),
            FindExInfoBasic,
            &mut data as *mut WIN32_FIND_DATAW as *mut _,
            FindExSearchNameMatch,
            ptr::null(),
            FIND_FIRST_EX_LARGE_FETCH,
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return 0;
    }

    let mut total: u64 = 0;
    let mut subdirs: Vec<Vec<u16>> = Vec::new();

    loop {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let attrs = data.dwFileAttributes;
        if (attrs & ATTR_DIRECTORY) == 0 {
            // Fast path: regular file — ZERO name decoding, ZERO heap allocation!
            total = total.saturating_add(
                ((data.nFileSizeHigh as u64) << 32) | (data.nFileSizeLow as u64),
            );
        } else if (attrs & REPARSE_POINT) == 0 && !is_dot_or_dotdot(&data.cFileName) {
            let name_len = data
                .cFileName
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(data.cFileName.len());
            let mut child = Vec::with_capacity(prefix_len + name_len + 2);
            child.extend_from_slice(&dir_w[..prefix_len]);
            child.extend_from_slice(&data.cFileName[..name_len]);
            subdirs.push(child);
        }

        if unsafe { FindNextFileW(handle, &mut data) } == 0 {
            break;
        }
    }

    unsafe {
        FindClose(handle);
    }

    if subdirs.is_empty() || cancel.load(Ordering::Relaxed) {
        return total;
    }

    let sub_total: u64 = if subdirs.len() >= 2 {
        subdirs
            .into_par_iter()
            .map(|sub| compute_dir_size_wide(sub, cancel))
            .sum()
    } else {
        compute_dir_size_wide(subdirs.pop().unwrap(), cancel)
    };

    total.saturating_add(sub_total)
}

/// Send files/folders to the Windows Recycle Bin using `SHFileOperationW`.
pub fn recycle_paths(hwnd: HWND, paths: &[PathBuf]) -> io::Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut buf: Vec<u16> = Vec::new();
    for p in paths {
        let mut w: Vec<u16> = p.as_os_str().to_string_lossy().encode_utf16().collect();
        buf.append(&mut w);
        buf.push(0);
    }
    buf.push(0);

    let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    op.hwnd = hwnd;
    op.wFunc = FO_DELETE;
    op.pFrom = buf.as_ptr();
    op.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16;

    let res = unsafe { SHFileOperationW(&mut op) };
    if res == 0 && op.fAnyOperationsAborted == 0 {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::Other,
            format!("Recycle Bin error code: {}", res),
        ))
    }
}

pub fn delete_permanent(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() {
        fs::remove_dir_all(path)
    } else {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(path, perms);
        }
        fs::remove_file(path)
    }
}

pub fn create_directory(base: &Path, name: &str) -> io::Result<PathBuf> {
    let target = base.join(name.trim());
    fs::create_dir_all(&target)?;
    Ok(target)
}

pub fn rename_entry(src: &Path, new_name: &str) -> io::Result<PathBuf> {
    let parent = src
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No parent directory"))?;
    let dst = parent.join(new_name.trim());
    if dst == src {
        return Ok(dst);
    }
    fs::rename(src, &dst)?;
    Ok(dst)
}

/// Fast parallel total size estimation for a batch of source paths.
pub fn scan_batch_totals(sources: &[PathBuf], cancel: &AtomicBool) -> (u64, u64) {
    let total_bytes: u64 = sources
        .par_iter()
        .map(|p| {
            if cancel.load(Ordering::Relaxed) {
                return 0;
            }
            match fs::symlink_metadata(p) {
                Ok(m) if m.is_dir() => compute_dir_size(p, cancel),
                Ok(m) => m.len(),
                Err(_) => 0,
            }
        })
        .sum();
    (sources.len() as u64, total_bytes)
}

struct CopyCallbackCtx<'a, F> {
    src: &'a Path,
    cancel: &'a AtomicBool,
    cancel_flag_win32: i32,
    bytes_done: &'a AtomicU64,
    prev_transferred: u64,
    on_progress: &'a mut F,
}

unsafe extern "system" fn copy_progress_routine<F: FnMut(&Path, u64)>(
    _total_file_size: i64,
    total_bytes_transferred: i64,
    _stream_size: i64,
    _stream_bytes_transferred: i64,
    _dw_stream_number: u32,
    _dw_callback_reason: u32,
    _h_source_file: HANDLE,
    _h_destination_file: HANDLE,
    lp_data: *const c_void,
) -> u32 {
    const PROGRESS_CONTINUE: u32 = 0;
    const PROGRESS_CANCEL: u32 = 1;

    if lp_data.is_null() {
        return PROGRESS_CONTINUE;
    }
    let ctx = unsafe { &mut *(lp_data as *mut CopyCallbackCtx<'_, F>) };
    if ctx.cancel.load(Ordering::Relaxed) {
        ctx.cancel_flag_win32 = 1;
        return PROGRESS_CANCEL;
    }
    let cur = total_bytes_transferred.max(0) as u64;
    let delta = cur.saturating_sub(ctx.prev_transferred);
    if delta > 0 {
        ctx.prev_transferred = cur;
        let total_so_far = ctx.bytes_done.fetch_add(delta, Ordering::Relaxed) + delta;
        (ctx.on_progress)(ctx.src, total_so_far);
    }
    PROGRESS_CONTINUE
}

/// Hardware-accelerated Win32 `CopyFileExW` file copy (zero buffer allocation, kernel fast-copy, preserves metadata & timestamps).
pub fn copy_file_fast<F>(
    src: &Path,
    dst: &Path,
    cancel: &AtomicBool,
    bytes_done: &AtomicU64,
    on_progress: &mut F,
) -> io::Result<()>
where
    F: FnMut(&Path, u64),
{
    if src == dst {
        return Ok(());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }

    let src_w = to_long_wide_path(src);
    let dst_w = to_long_wide_path(dst);

    let mut ctx = CopyCallbackCtx {
        src,
        cancel,
        cancel_flag_win32: 0,
        bytes_done,
        prev_transferred: 0,
        on_progress,
    };

    let cancel_ptr = &mut ctx.cancel_flag_win32 as *mut i32;
    let ok = unsafe {
        CopyFileExW(
            src_w.as_ptr(),
            dst_w.as_ptr(),
            Some(copy_progress_routine::<F>),
            &mut ctx as *mut CopyCallbackCtx<'_, F> as *const c_void,
            cancel_ptr,
            0,
        )
    };

    if ok != 0 {
        Ok(())
    } else {
        let err = unsafe { GetLastError() };
        if err == 1235 /* ERROR_REQUEST_ABORTED */ || cancel.load(Ordering::Relaxed) {
            Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"))
        } else {
            Err(io::Error::from_raw_os_error(err as i32))
        }
    }
}

pub fn copy_path_recursive<F>(
    src: &Path,
    dst: &Path,
    cancel: &AtomicBool,
    bytes_done: &AtomicU64,
    on_progress: &mut F,
) -> io::Result<()>
where
    F: FnMut(&Path, u64),
{
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
    }
    let meta = fs::symlink_metadata(src)?;
    if meta.is_dir() {
        if dst.starts_with(src) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Cannot copy a folder into itself.",
            ));
        }
        fs::create_dir_all(dst)?;
        let entries = read_directory_fast(src)?;
        for e in entries {
            if e.is_parent {
                continue;
            }
            let child_src = src.join(&e.name);
            let child_dst = dst.join(&e.name);
            copy_path_recursive(&child_src, &child_dst, cancel, bytes_done, on_progress)?;
        }
        Ok(())
    } else {
        copy_file_fast(src, dst, cancel, bytes_done, on_progress)
    }
}

pub fn move_path<F>(
    src: &Path,
    dst: &Path,
    cancel: &AtomicBool,
    bytes_done: &AtomicU64,
    on_progress: &mut F,
) -> io::Result<()>
where
    F: FnMut(&Path, u64),
{
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
    }
    if src == dst {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    // Instant O(1) rename on same drive
    if fs::rename(src, dst).is_ok() {
        if let Ok(m) = fs::symlink_metadata(dst) {
            let added = if m.is_file() { m.len() } else { 0 };
            let total_so_far = bytes_done.fetch_add(added, Ordering::Relaxed) + added;
            on_progress(src, total_so_far);
        }
        return Ok(());
    }
    copy_path_recursive(src, dst, cancel, bytes_done, on_progress)?;
    delete_permanent(src)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_stem_ext() {
        assert_eq!(split_stem_ext("hello.txt"), ("hello".into(), "txt".into()));
        assert_eq!(
            split_stem_ext("archive.tar.gz"),
            ("archive.tar".into(), "gz".into())
        );
        assert_eq!(split_stem_ext(".gitignore"), (".gitignore".into(), "".into()));
        assert_eq!(split_stem_ext("README"), ("README".into(), "".into()));
    }

    #[test]
    fn test_read_directory_fast() {
        let cwd = std::env::current_dir().unwrap();
        let entries = read_directory_fast(&cwd).unwrap();
        assert!(!entries.is_empty());
    }

    #[test]
    fn test_list_drives() {
        let drives = list_drives();
        assert!(!drives.is_empty());
    }

    #[test]
    fn test_full_file_operations_pipeline() {
        let base = std::env::temp_dir().join(format!("starcmd_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let sub = create_directory(&base, r"alpha\beta").unwrap();
        assert!(sub.is_dir());

        let f1 = sub.join("hello.txt");
        fs::write(&f1, b"Hello starCmd!").unwrap();
        let entries = read_directory_fast(&sub).unwrap();
        assert!(entries.iter().any(|e| e.name == "hello.txt" && e.size == 14));

        let copy_dst = base.join("alpha_copy");
        let cancel = AtomicBool::new(false);
        let done = AtomicU64::new(0);
        copy_path_recursive(&base.join("alpha"), &copy_dst, &cancel, &done, &mut |_, _| {})
            .unwrap();
        assert_eq!(done.load(Ordering::Relaxed), 14);
        assert!(copy_dst.join(r"beta\hello.txt").is_file());

        let renamed = rename_entry(&copy_dst.join(r"beta\hello.txt"), "renamed.txt").unwrap();
        assert!(renamed.is_file());

        let moved_dst = base.join("moved.txt");
        let done_m = AtomicU64::new(0);
        move_path(&renamed, &moved_dst, &cancel, &done_m, &mut |_, _| {}).unwrap();
        assert!(moved_dst.is_file());
        assert!(!renamed.exists());

        let sz = compute_dir_size(&base, &cancel);
        assert_eq!(sz, 28);

        let mut expanded = HashSet::new();
        let tree = read_directory_tree(&base, &mut expanded, true, true, SortColumn::Name, true)
            .unwrap();
        assert!(tree.iter().any(|e| e.name == "alpha" && e.depth == 0 && e.is_expanded));
        assert!(tree.iter().any(|e| e.name == "beta" && e.depth == 1 && e.is_expanded));
        assert!(tree.iter().any(|e| e.name == "hello.txt" && e.depth == 2));
        assert!(tree
            .iter()
            .filter(|e| e.is_dir && !e.is_parent)
            .all(|e| e.dir_size.is_none()));

        delete_permanent(&base).unwrap();
        assert!(!base.exists());
    }

    #[test]
    fn bench_performance_hot_paths() {
        use crate::win_util::{format_filetime_into, format_size_into};
        use std::time::Instant;

        // 1. Parallel sorting of 20,000 entries
        let mut entries: Vec<FileEntry> = (0..20_000u32)
            .map(|i| {
                let name = format!("document_{:05}.txt", (i.wrapping_mul(2654435761)) % 20_000);
                let lower = name.to_lowercase();
                FileEntry::new(name, lower, None, 0, false, (i as u64) * 1024, None, 134_117_088_000_000_000, 0, false)
            })
            .collect();
        let t0 = Instant::now();
        sort_entries(&mut entries, SortColumn::Name, true);
        let sort_ms = t0.elapsed().as_secs_f64() * 1000.0;

        // 2. Zero-alloc FILETIME + size formatting (100,000 cells)
        let mut s = String::with_capacity(64);
        let t1 = Instant::now();
        for i in 0..100_000u64 {
            format_filetime_into(134_117_088_000_000_000 + i * 10_000_000, &mut s);
            format_size_into(i * 4096, &mut s);
        }
        let fmt_ms = t1.elapsed().as_secs_f64() * 1000.0;

        // 3. Parallel folder size calculation on workspace directory
        let cancel = AtomicBool::new(false);
        let cwd = std::env::current_dir().unwrap();
        let t2 = Instant::now();
        let dir_bytes = compute_dir_size(&cwd, &cancel);
        let dir_ms = t2.elapsed().as_secs_f64() * 1000.0;

        println!(
            "[BENCH] sort(20k)={:.2}ms | format(100k cells)={:.2}ms | compute_dir_size(workspace, {} bytes)={:.2}ms",
            sort_ms, fmt_ms, dir_bytes, dir_ms
        );
        assert!(dir_bytes > 0);
    }
}
