//! High-speed Virtual File System (VFS) for browsing ZIP archives inside a starCmd pane.
//! Uses an in-memory `ZipIndex` cache parsed ONCE per archive for 0ms folder navigation,
//! instant tree expansion, instant directory size lookup, and zero redundant disk I/O!

use crate::model::{sort_entries, FileEntry, SortColumn, ATTR_DIRECTORY};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::Globalization::{MultiByteToWideChar, CP_ACP};
use windows_sys::Win32::Storage::FileSystem::LocalFileTimeToFileTime;
use windows_sys::Win32::System::Time::SystemTimeToFileTime;
use zip::ZipArchive;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipLocation {
    pub archive: PathBuf,
    pub inner: String,
}

impl ZipLocation {
    pub fn display_path(&self) -> String {
        if self.inner.is_empty() {
            format!("{}\\", self.archive.display())
        } else {
            format!(
                "{}\\{}",
                self.archive.display(),
                self.inner.replace('/', "\\")
            )
        }
    }

    pub fn parent_inner(&self) -> Option<String> {
        if self.inner.is_empty() {
            return None;
        }
        match self.inner.rfind('/') {
            Some(pos) => Some(self.inner[..pos].to_string()),
            None => Some(String::new()),
        }
    }
}

#[derive(Clone, Debug)]
struct ZipMeta {
    inner_path: String,
    name: String,
    name_lower: String,
    is_dir: bool,
    size: u64,
    modified: u64,
}

/// Pre-indexed central directory of a `.zip` archive held in memory for O(1) folder lookups.
#[derive(Debug)]
pub struct ZipIndex {
    pub archive: PathBuf,
    /// parent_inner_dir ("" for root) -> direct children
    children: HashMap<String, Vec<ZipMeta>>,
    /// precomputed cumulative uncompressed size of every directory inside the ZIP
    dir_sizes: HashMap<String, u64>,
}

impl ZipIndex {
    /// Parse the ZIP central directory ONCE and build fast O(1) directory & size maps.
    pub fn load(archive_path: &Path) -> io::Result<Arc<Self>> {
        let f = File::open(archive_path)?;
        let mut zip =
            ZipArchive::new(f).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let mut dirs_seen: BTreeMap<String, u64> = BTreeMap::new();
        let mut children: HashMap<String, Vec<ZipMeta>> = HashMap::with_capacity(64);
        let mut dir_sizes: HashMap<String, u64> = HashMap::with_capacity(64);

        for i in 0..zip.len() {
            let Ok(entry) = zip.by_index_raw(i) else {
                continue;
            };
            let decoded = decode_zip_name(entry.name_raw());
            let trimmed = decoded.trim_matches('/');
            if trimmed.is_empty() {
                continue;
            }
            let is_dir = decoded.ends_with('/') || entry.is_dir();
            let mtime = dos_datetime_to_filetime(entry.last_modified());

            let parts: Vec<&str> = trimmed.split('/').filter(|p| !p.is_empty()).collect();
            if parts.is_empty() {
                continue;
            }

            let dir_depth = if is_dir { parts.len() } else { parts.len() - 1 };
            let mut prefix = String::new();
            for p in &parts[..dir_depth] {
                if !prefix.is_empty() {
                    prefix.push('/');
                }
                prefix.push_str(p);
                dirs_seen.entry(prefix.clone()).or_insert(mtime);
            }

            if !is_dir {
                let norm = parts.join("/");
                let size = entry.size();
                // Accumulate file size into all ancestor directories in one pass
                let mut cur = norm.as_str();
                while let Some(pos) = cur.rfind('/') {
                    let parent = &cur[..pos];
                    *dir_sizes.entry(parent.to_string()).or_insert(0) += size;
                    cur = parent;
                }
                let parent_key = match norm.rfind('/') {
                    Some(pos) => norm[..pos].to_string(),
                    None => String::new(),
                };
                let name = parts.last().unwrap().to_string();
                let name_lower = name.to_lowercase();
                children.entry(parent_key).or_default().push(ZipMeta {
                    inner_path: norm,
                    name,
                    name_lower,
                    is_dir: false,
                    size,
                    modified: mtime,
                });
            }
        }

        for (d, mtime) in dirs_seen {
            let (parent_key, name) = match d.rfind('/') {
                Some(pos) => (d[..pos].to_string(), d[pos + 1..].to_string()),
                None => (String::new(), d.clone()),
            };
            let name_lower = name.to_lowercase();
            children.entry(parent_key).or_default().push(ZipMeta {
                inner_path: d,
                name,
                name_lower,
                is_dir: true,
                size: 0,
                modified: mtime,
            });
        }

        Ok(Arc::new(Self {
            archive: archive_path.to_path_buf(),
            children,
            dir_sizes,
        }))
    }

    /// O(1) directory listing from memory cache (0 disk I/O!).
    pub fn list_directory(&self, inner: &str, include_dir_sizes: bool) -> Vec<FileEntry> {
        let direct = self.children.get(inner);
        let cap = direct.map_or(1, |v| v.len() + 1);
        let mut out = Vec::with_capacity(cap);
        out.push(FileEntry::parent_entry(self.archive.clone()));

        if let Some(items) = direct {
            for item in items {
                let dsz = if item.is_dir && include_dir_sizes {
                    Some(self.dir_sizes.get(&item.inner_path).copied().unwrap_or(0))
                } else {
                    None
                };
                out.push(self.make_entry(item, dsz, 0, false));
            }
        }
        out
    }

    /// Instant in-memory hierarchical tree listing (0 disk I/O!).
    pub fn list_tree(
        &self,
        inner: &str,
        expanded_dirs: &mut HashSet<PathBuf>,
        expand_all: bool,
        include_dir_sizes: bool,
        sort_col: SortColumn,
        sort_asc: bool,
    ) -> Vec<FileEntry> {
        let mut out = Vec::with_capacity(256);
        out.push(FileEntry::parent_entry(self.archive.clone()));

        self.walk_tree(
            inner,
            0,
            expanded_dirs,
            expand_all,
            include_dir_sizes,
            sort_col,
            sort_asc,
            &mut out,
        );
        out
    }

    fn walk_tree(
        &self,
        parent_inner: &str,
        depth: u16,
        expanded_dirs: &mut HashSet<PathBuf>,
        expand_all: bool,
        include_dir_sizes: bool,
        sort_col: SortColumn,
        sort_asc: bool,
        out: &mut Vec<FileEntry>,
    ) {
        if depth > 12 || out.len() >= 15_000 {
            return;
        }
        let Some(items) = self.children.get(parent_inner) else {
            return;
        };

        let mut entries: Vec<FileEntry> = items
            .iter()
            .map(|item| {
                let dsz = if item.is_dir && include_dir_sizes {
                    Some(self.dir_sizes.get(&item.inner_path).copied().unwrap_or(0))
                } else {
                    None
                };
                self.make_entry(item, dsz, depth, false)
            })
            .collect();

        sort_entries(&mut entries, sort_col, sort_asc);

        for mut ch in entries {
            if out.len() >= 15_000 {
                break;
            }
            if ch.is_dir {
                let full = ch.resolve_path(&self.archive);
                let should_expand = if expand_all {
                    expanded_dirs.insert(full.clone());
                    true
                } else {
                    expanded_dirs.contains(&full)
                };
                ch.is_expanded = should_expand;
                let child_inner = inner_path_from_full(&self.archive, &full);
                out.push(ch);
                if should_expand {
                    self.walk_tree(
                        &child_inner,
                        depth + 1,
                        expanded_dirs,
                        expand_all,
                        include_dir_sizes,
                        sort_col,
                        sort_asc,
                        out,
                    );
                }
            } else {
                out.push(ch);
            }
        }
    }

    #[inline]
    fn make_entry(
        &self,
        item: &ZipMeta,
        dir_size: Option<u64>,
        depth: u16,
        is_expanded: bool,
    ) -> FileEntry {
        let full_path = self.archive.join(item.inner_path.replace('/', "\\"));
        FileEntry::new(
            item.name.clone(),
            item.name_lower.clone(),
            Some(full_path),
            depth,
            is_expanded,
            item.size,
            dir_size,
            item.modified,
            if item.is_dir { ATTR_DIRECTORY } else { 0 },
            item.is_dir,
        )
    }
}

pub fn is_zip_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("zip"))
            .unwrap_or(false)
}

fn decode_zip_name(raw: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(raw) {
        return s.replace('\\', "/");
    }
    if raw.is_empty() {
        return String::new();
    }
    unsafe {
        let len = MultiByteToWideChar(
            CP_ACP,
            0,
            raw.as_ptr(),
            raw.len() as i32,
            std::ptr::null_mut(),
            0,
        );
        if len > 0 {
            let mut wbuf = vec![0u16; len as usize];
            MultiByteToWideChar(
                CP_ACP,
                0,
                raw.as_ptr(),
                raw.len() as i32,
                wbuf.as_mut_ptr(),
                len,
            );
            return String::from_utf16_lossy(&wbuf).replace('\\', "/");
        }
    }
    String::from_utf8_lossy(raw).replace('\\', "/")
}

fn dos_datetime_to_filetime(dt: Option<zip::DateTime>) -> u64 {
    let Some(dt) = dt else {
        return 0;
    };
    let st = SYSTEMTIME {
        wYear: dt.year(),
        wMonth: dt.month() as u16,
        wDayOfWeek: 0,
        wDay: dt.day() as u16,
        wHour: dt.hour() as u16,
        wMinute: dt.minute() as u16,
        wSecond: dt.second() as u16,
        wMilliseconds: 0,
    };
    let mut local_ft = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut utc_ft = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    unsafe {
        if SystemTimeToFileTime(&st, &mut local_ft) != 0
            && LocalFileTimeToFileTime(&local_ft, &mut utc_ft) != 0
        {
            return ((utc_ft.dwHighDateTime as u64) << 32) | (utc_ft.dwLowDateTime as u64);
        }
    }
    0
}

pub fn inner_path_from_full(archive: &Path, full_path: &Path) -> String {
    full_path
        .strip_prefix(archive)
        .map(|rel| {
            rel.to_string_lossy()
                .replace('\\', "/")
                .trim_matches('/')
                .to_string()
        })
        .unwrap_or_default()
}

pub fn read_zip_entry_bytes(
    archive_path: &Path,
    target_inner: &str,
    max_bytes: usize,
) -> io::Result<(Vec<u8>, u64)> {
    let f = File::open(archive_path)?;
    let mut zip = ZipArchive::new(f).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let decoded = decode_zip_name(entry.name_raw());
        let norm = decoded.trim_matches('/');
        if norm == target_inner {
            let total_size = entry.size();
            let to_read = (total_size as usize).min(max_bytes);
            let mut buf = vec![0u8; to_read];
            let mut read_total = 0usize;
            while read_total < to_read {
                let n = entry.read(&mut buf[read_total..])?;
                if n == 0 {
                    break;
                }
                read_total += n;
            }
            buf.truncate(read_total);
            return Ok((buf, total_size));
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("ZIP entry not found: {}", target_inner),
    ))
}

pub fn extract_zip_entries(
    archive_path: &Path,
    base_inner: &str,
    selected_inners: &[String],
    dest_dir: &Path,
) -> io::Result<usize> {
    let f = File::open(archive_path)?;
    let mut zip = ZipArchive::new(f).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::create_dir_all(dest_dir)?;

    let base_prefix = if base_inner.is_empty() {
        String::new()
    } else {
        format!("{}/", base_inner)
    };

    let mut extracted = 0usize;
    let mut copy_buf = vec![0u8; 256 * 1024];

    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let decoded = decode_zip_name(entry.name_raw());
        let norm = decoded.trim_matches('/');
        if norm.is_empty() {
            continue;
        }

        let matched = selected_inners
            .iter()
            .any(|sel| norm == sel || norm.starts_with(&format!("{}/", sel)));
        if !matched {
            continue;
        }

        let rel = if !base_prefix.is_empty() {
            norm.strip_prefix(&base_prefix).unwrap_or(norm)
        } else {
            norm
        };
        let mut out_path = dest_dir.to_path_buf();
        for comp in rel.split('/') {
            if comp.is_empty() || comp == "." || comp == ".." {
                continue;
            }
            out_path.push(comp);
        }

        if decoded.ends_with('/') || entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_f = File::create(&out_path)?;
            loop {
                let n = entry.read(&mut copy_buf)?;
                if n == 0 {
                    break;
                }
                out_f.write_all(&copy_buf[..n])?;
            }
            extracted += 1;
        }
    }

    Ok(extracted)
}

pub fn extract_zip_entry_to_temp(archive_path: &Path, target_inner: &str) -> io::Result<PathBuf> {
    let temp_dir = std::env::temp_dir().join("starCmd_zip");
    fs::create_dir_all(&temp_dir)?;
    let fname = target_inner.rsplit('/').next().unwrap_or("file.bin");
    let out_path = temp_dir.join(fname);

    let f = File::open(archive_path)?;
    let mut zip = ZipArchive::new(f).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let decoded = decode_zip_name(entry.name_raw());
        if decoded.trim_matches('/') == target_inner {
            let mut out_f = File::create(&out_path)?;
            io::copy(&mut entry, &mut out_f)?;
            return Ok(out_path);
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("ZIP entry not found: {}", target_inner),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    #[test]
    fn test_zip_vfs_browse_tree_view_and_extract() {
        let base = std::env::temp_dir().join(format!("starcmd_zip_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let zip_path = base.join("sample.zip");

        {
            let file = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = SimpleFileOptions::default();
            zw.start_file("readme.txt", opts).unwrap();
            zw.write_all(b"Hello from ZIP!").unwrap();
            zw.start_file("sub/nested.rs", opts).unwrap();
            zw.write_all(b"fn main() {}").unwrap();
            zw.finish().unwrap();
        }

        assert!(is_zip_file(&zip_path));

        let idx = ZipIndex::load(&zip_path).unwrap();
        let entries = idx.list_directory("", true);
        assert!(entries.iter().any(|e| e.is_parent));
        assert!(entries.iter().any(|e| e.name == "readme.txt" && e.size == 15));
        assert!(entries
            .iter()
            .any(|e| e.name == "sub" && e.is_dir && e.dir_size == Some(12)));

        let mut exp = HashSet::new();
        let tree = idx.list_tree("", &mut exp, true, true, SortColumn::Name, true);
        assert!(tree
            .iter()
            .any(|e| e.name == "sub" && e.depth == 0 && e.is_expanded));
        assert!(tree.iter().any(|e| e.name == "nested.rs" && e.depth == 1));

        let (bytes, total) = read_zip_entry_bytes(&zip_path, "sub/nested.rs", 1024).unwrap();
        assert_eq!(total, 12);
        assert_eq!(&bytes, b"fn main() {}");

        let out_dir = base.join("extracted");
        let n = extract_zip_entries(&zip_path, "", &["sub".to_string()], &out_dir).unwrap();
        assert_eq!(n, 1);
        assert!(out_dir.join("sub").join("nested.rs").is_file());

        let _ = fs::remove_dir_all(&base);
    }
}
