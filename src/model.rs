use crate::i18n::{tr, LanguagePref};
use crate::zip_vfs::{ZipIndex, ZipLocation};
use rayon::prelude::*;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Attributes bitflags matching Win32 FILE_ATTRIBUTE_*.
pub const ATTR_HIDDEN: u32 = 0x0000_0002;
pub const ATTR_SYSTEM: u32 = 0x0000_0004;
pub const ATTR_DIRECTORY: u32 = 0x0000_0010;

/// Compact directory entry with minimal heap allocations:
/// - `stem()` and `ext()` are zero-copy slices derived from `dot_pos`.
/// - `ext_lower()` is a zero-copy slice of `name_lower` derived from `dot_pos_lower`.
/// - `full_path_override` is `None` in flat disk mode (zero allocation per file!)
///   and `Some(...)` only in Tree View or ZIP mode.
#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub name_lower: String,
    /// Byte offset of the '.' separating stem & ext in `name` (u16::MAX = no extension).
    pub dot_pos: u16,
    /// Byte offset of the '.' separating stem & ext in `name_lower` (u16::MAX = no extension).
    pub dot_pos_lower: u16,
    /// Only populated in Tree Mode or ZIP Mode; `None` in flat mode to eliminate PathBuf allocations.
    pub full_path_override: Option<PathBuf>,
    /// Tree nesting depth (0 in flat mode and top-level tree items).
    pub depth: u16,
    /// Whether this directory node is expanded in tree mode.
    pub is_expanded: bool,
    pub size: u64,
    /// For directories: Some(bytes) once calculated via Space / Calc Size button / Alt+Shift+Enter.
    pub dir_size: Option<u64>,
    pub modified: u64,
    pub attributes: u32,
    pub is_dir: bool,
    pub is_parent: bool,
    pub marked: bool,
    /// Cached system image list index (-1 = not yet resolved).
    pub icon_index: i32,
}

#[inline]
pub fn find_ext_dot(name: &str, is_dir: bool) -> u16 {
    if is_dir {
        return u16::MAX;
    }
    let bytes = name.as_bytes();
    let len = bytes.len();
    if len <= 2 || len >= u16::MAX as usize {
        return u16::MAX;
    }
    let mut i = len - 1;
    while i > 0 {
        if bytes[i] == b'.' {
            return if i + 1 < len { i as u16 } else { u16::MAX };
        }
        i -= 1;
    }
    u16::MAX
}

impl FileEntry {
    #[inline]
    pub fn new(
        name: String,
        name_lower: String,
        full_path_override: Option<PathBuf>,
        depth: u16,
        is_expanded: bool,
        size: u64,
        dir_size: Option<u64>,
        modified: u64,
        attributes: u32,
        is_dir: bool,
    ) -> Self {
        let dot_pos = find_ext_dot(&name, is_dir);
        let dot_pos_lower = if name.len() == name_lower.len() {
            dot_pos
        } else {
            find_ext_dot(&name_lower, is_dir)
        };
        Self {
            name,
            name_lower,
            dot_pos,
            dot_pos_lower,
            full_path_override,
            depth,
            is_expanded,
            size,
            dir_size,
            modified,
            attributes,
            is_dir,
            is_parent: false,
            marked: false,
            icon_index: -1,
        }
    }

    pub fn parent_entry(parent_path: PathBuf) -> Self {
        Self {
            name: "..".to_string(),
            name_lower: "..".to_string(),
            dot_pos: u16::MAX,
            dot_pos_lower: u16::MAX,
            full_path_override: Some(parent_path),
            depth: 0,
            is_expanded: false,
            size: 0,
            dir_size: None,
            modified: 0,
            attributes: ATTR_DIRECTORY,
            is_dir: true,
            is_parent: true,
            marked: false,
            icon_index: -1,
        }
    }

    #[inline]
    pub fn stem(&self) -> &str {
        if self.dot_pos == u16::MAX {
            &self.name
        } else {
            &self.name[..self.dot_pos as usize]
        }
    }

    #[inline]
    pub fn ext(&self) -> &str {
        if self.dot_pos == u16::MAX {
            ""
        } else {
            &self.name[self.dot_pos as usize + 1..]
        }
    }

    #[inline]
    pub fn ext_lower(&self) -> &str {
        if self.dot_pos_lower == u16::MAX {
            ""
        } else {
            &self.name_lower[self.dot_pos_lower as usize + 1..]
        }
    }

    #[inline]
    pub fn resolve_path(&self, tab_root: &Path) -> PathBuf {
        if let Some(ref p) = self.full_path_override {
            p.clone()
        } else {
            tab_root.join(&self.name)
        }
    }

    #[inline]
    pub fn matches_path(&self, tab_root: &Path, target: &Path) -> bool {
        if let Some(ref p) = self.full_path_override {
            p == target
        } else if let Some(fname) = target.file_name() {
            target.parent() == Some(tab_root) && fname == std::ffi::OsStr::new(&self.name)
        } else {
            false
        }
    }

    #[inline]
    pub fn is_hidden(&self) -> bool {
        (self.attributes & ATTR_HIDDEN) != 0
    }

    #[inline]
    pub fn is_system(&self) -> bool {
        (self.attributes & ATTR_SYSTEM) != 0
    }

    #[inline]
    pub fn effective_size(&self) -> u64 {
        if self.is_dir {
            self.dir_size.unwrap_or(0)
        } else {
            self.size
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Ext,
    Size,
    Date,
}

impl Default for SortColumn {
    fn default() -> Self {
        Self::Name
    }
}

impl SortColumn {
    pub fn as_str(self) -> &'static str {
        match self {
            SortColumn::Name => "name",
            SortColumn::Ext => "ext",
            SortColumn::Size => "size",
            SortColumn::Date => "date",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "ext" => SortColumn::Ext,
            "size" => SortColumn::Size,
            "date" => SortColumn::Date,
            _ => SortColumn::Name,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    /// Names only in multi-column cells (`LV_VIEW_LIST`).
    List,
    /// Detailed 5-column list (`LV_VIEW_DETAILS`, default).
    Details,
    /// Image thumbnails + large icon grid (`LV_VIEW_ICON`).
    Thumbnails,
}

impl Default for ViewMode {
    fn default() -> Self {
        Self::Details
    }
}

impl ViewMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ViewMode::List => "list",
            ViewMode::Details => "details",
            ViewMode::Thumbnails => "thumbnails",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "list" | "brief" | "names" => ViewMode::List,
            "thumbnails" | "thumb" | "icons" => ViewMode::Thumbnails,
            _ => ViewMode::Details,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveBarMode {
    Single,
    Both,
}

impl DriveBarMode {
    pub fn as_str(self) -> &'static str {
        match self {
            DriveBarMode::Single => "single",
            DriveBarMode::Both => "both",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "both" => DriveBarMode::Both,
            _ => DriveBarMode::Single,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextMenuMode {
    App,
    Windows,
}

impl ContextMenuMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ContextMenuMode::App => "app",
            ContextMenuMode::Windows => "windows",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "windows" | "shell" => ContextMenuMode::Windows,
            _ => ContextMenuMode::App,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneSide {
    Left,
    Right,
}

impl PaneSide {
    pub fn opposite(self) -> Self {
        match self {
            PaneSide::Left => PaneSide::Right,
            PaneSide::Right => PaneSide::Left,
        }
    }
}

#[derive(Clone, Debug)]
pub struct UserSettings {
    pub language: LanguagePref,
    pub drive_bar_mode: DriveBarMode,
    pub context_menu_mode: ContextMenuMode,
    pub show_hidden: bool,
    pub save_session_on_exit: bool,
    pub calc_dir_size: bool,
    pub editor: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            language: LanguagePref::Auto,
            drive_bar_mode: DriveBarMode::Both,
            context_menu_mode: ContextMenuMode::App,
            show_hidden: false,
            save_session_on_exit: true,
            calc_dir_size: false,
            editor: "notepad.exe".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TabConfig {
    pub path: String,
    pub locked: bool,
    pub lock_root: Option<String>,
    pub custom_title: Option<String>,
    pub sort_col: SortColumn,
    pub sort_asc: bool,
    pub view_mode: ViewMode,
    pub calc_dir_size: bool,
}

#[derive(Clone, Debug)]
pub struct TabState {
    pub path: PathBuf,
    pub locked: bool,
    pub lock_root: Option<PathBuf>,
    pub custom_title: Option<String>,
    pub sort_col: SortColumn,
    pub sort_asc: bool,
    pub view_mode: ViewMode,
    pub calc_dir_size: bool,
    pub filter: String,
    pub history: Vec<PathBuf>,
    pub history_pos: usize,
    pub cursor_name: Option<String>,
    pub tree_mode: bool,
    pub expanded_dirs: HashSet<PathBuf>,
    pub zip_loc: Option<ZipLocation>,
    /// In-memory cached ZIP central directory index for 0ms navigation inside ZIP archives!
    pub zip_index: Option<Arc<ZipIndex>>,
    pub all_entries: Vec<FileEntry>,
    pub visible_indices: Vec<usize>,
    pub loaded: bool,
}

impl TabState {
    pub fn new(path: PathBuf) -> Self {
        let history = vec![path.clone()];
        Self {
            path,
            locked: false,
            lock_root: None,
            custom_title: None,
            sort_col: SortColumn::Name,
            sort_asc: true,
            view_mode: ViewMode::Details,
            calc_dir_size: false,
            filter: String::new(),
            history,
            history_pos: 0,
            cursor_name: None,
            tree_mode: false,
            expanded_dirs: HashSet::new(),
            zip_loc: None,
            zip_index: None,
            all_entries: Vec::new(),
            visible_indices: Vec::new(),
            loaded: false,
        }
    }

    pub fn from_config(cfg: &TabConfig) -> Self {
        let p = PathBuf::from(&cfg.path);
        let mut t = Self::new(p.clone());
        t.locked = cfg.locked;
        t.lock_root = cfg.lock_root.as_ref().map(PathBuf::from);
        if t.locked && t.lock_root.is_none() {
            t.lock_root = Some(p);
        }
        t.custom_title = cfg.custom_title.clone();
        t.sort_col = cfg.sort_col;
        t.sort_asc = cfg.sort_asc;
        t.view_mode = cfg.view_mode;
        t.calc_dir_size = cfg.calc_dir_size;
        t
    }

    pub fn to_config(&self) -> TabConfig {
        TabConfig {
            path: self.path.to_string_lossy().to_string(),
            locked: self.locked,
            lock_root: self
                .lock_root
                .as_ref()
                .map(|p| p.to_string_lossy().to_string()),
            custom_title: self.custom_title.clone(),
            sort_col: self.sort_col,
            sort_asc: self.sort_asc,
            view_mode: self.view_mode,
            calc_dir_size: self.calc_dir_size,
        }
    }

    pub fn display_title(&self) -> String {
        let base = if let Some(ref custom) = self.custom_title {
            custom.clone()
        } else if let Some(ref z) = self.zip_loc {
            z.archive
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "ZIP".to_string())
        } else {
            self.path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| self.path.to_string_lossy().to_string())
        };
        if self.locked {
            format!("* {}", base)
        } else {
            base
        }
    }

    pub fn display_address(&self) -> String {
        if let Some(ref z) = self.zip_loc {
            z.display_path()
        } else {
            self.path.to_string_lossy().to_string()
        }
    }

    pub fn apply_sort_and_filter(&mut self, show_hidden: bool) {
        if !self.tree_mode {
            sort_entries(&mut self.all_entries, self.sort_col, self.sort_asc);
        }
        self.rebuild_visible(show_hidden);
    }

    pub fn rebuild_visible(&mut self, show_hidden: bool) {
        let filter_lower = self.filter.trim().to_lowercase();
        let has_filter = !filter_lower.is_empty();
        let has_wildcard = filter_lower.contains('*') || filter_lower.contains('?');

        self.visible_indices.clear();
        self.visible_indices.reserve(self.all_entries.len());

        for (i, entry) in self.all_entries.iter().enumerate() {
            if entry.is_parent {
                self.visible_indices.push(i);
                continue;
            }
            if !show_hidden && (entry.is_hidden() || entry.is_system()) {
                continue;
            }
            if has_filter {
                let matched = if has_wildcard {
                    wildcard_match(&filter_lower, &entry.name_lower)
                } else {
                    entry.name_lower.contains(&filter_lower)
                };
                if !matched {
                    continue;
                }
            }
            self.visible_indices.push(i);
        }
    }

    #[inline]
    pub fn visible_len(&self) -> usize {
        self.visible_indices.len()
    }

    #[inline]
    pub fn visible_entry(&self, row: usize) -> Option<&FileEntry> {
        let idx = *self.visible_indices.get(row)?;
        self.all_entries.get(idx)
    }

    #[inline]
    pub fn visible_entry_mut(&mut self, row: usize) -> Option<&mut FileEntry> {
        let idx = *self.visible_indices.get(row)?;
        self.all_entries.get_mut(idx)
    }

    pub fn marked_paths(&self) -> Vec<PathBuf> {
        self.visible_indices
            .iter()
            .filter_map(|&idx| {
                let e = &self.all_entries[idx];
                if e.marked && !e.is_parent {
                    Some(e.resolve_path(&self.path))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn stats(&self) -> PaneStats {
        let mut s = PaneStats::default();
        for &idx in &self.visible_indices {
            let e = &self.all_entries[idx];
            if e.is_parent {
                continue;
            }
            if e.is_dir {
                s.total_dirs += 1;
                if !self.tree_mode {
                    if let Some(ds) = e.dir_size {
                        s.total_bytes += ds;
                    }
                }
            } else {
                s.total_files += 1;
                s.total_bytes += e.size;
            }
            if e.marked {
                s.marked_count += 1;
                s.marked_bytes += e.effective_size();
            }
        }
        s
    }

    pub fn push_history(&mut self, new_path: PathBuf) {
        if self.history.get(self.history_pos) == Some(&new_path) {
            return;
        }
        self.history.truncate(self.history_pos + 1);
        self.history.push(new_path);
        if self.history.len() > 100 {
            self.history.remove(0);
        }
        self.history_pos = self.history.len().saturating_sub(1);
    }

    pub fn can_go_back(&self) -> bool {
        self.history_pos > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_pos + 1 < self.history.len()
    }
}

/// Automatically switches to parallel multi-core sorting (`rayon`) for large directories (>= 2048 entries).
pub fn sort_entries(entries: &mut [FileEntry], sort_col: SortColumn, sort_asc: bool) {
    let cmp = |a: &FileEntry, b: &FileEntry| -> Ordering {
        if a.is_parent != b.is_parent {
            return if a.is_parent {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if a.is_dir != b.is_dir {
            return if a.is_dir {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let ord = match sort_col {
            SortColumn::Name => natural_cmp(&a.name_lower, &b.name_lower),
            SortColumn::Ext => a
                .ext_lower()
                .cmp(b.ext_lower())
                .then_with(|| natural_cmp(&a.name_lower, &b.name_lower)),
            SortColumn::Size => a
                .effective_size()
                .cmp(&b.effective_size())
                .then_with(|| natural_cmp(&a.name_lower, &b.name_lower)),
            SortColumn::Date => a
                .modified
                .cmp(&b.modified)
                .then_with(|| natural_cmp(&a.name_lower, &b.name_lower)),
        };
        if sort_asc {
            ord
        } else {
            ord.reverse()
        }
    };

    if entries.len() >= 2048 {
        entries.par_sort_unstable_by(cmp);
    } else {
        entries.sort_unstable_by(cmp);
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct PaneStats {
    pub total_files: usize,
    pub total_dirs: usize,
    pub total_bytes: u64,
    pub marked_count: usize,
    pub marked_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct Bookmark {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug)]
pub struct AppSession {
    pub settings: UserSettings,
    pub left_tabs: Vec<TabConfig>,
    pub left_active: usize,
    pub right_tabs: Vec<TabConfig>,
    pub right_active: usize,
    pub active_side_right: bool,
    pub split_ratio: f32,
    pub win_x: i32,
    pub win_y: i32,
    pub win_w: i32,
    pub win_h: i32,
    pub maximized: bool,
    pub bookmarks: Vec<Bookmark>,
}

impl Default for AppSession {
    fn default() -> Self {
        let cwd = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from(r"C:\"))
            .to_string_lossy()
            .to_string();
        let right_default = if PathBuf::from(r"D:\").exists() {
            r"D:\".to_string()
        } else {
            r"C:\".to_string()
        };
        Self {
            settings: UserSettings::default(),
            left_tabs: vec![TabConfig {
                path: cwd,
                locked: false,
                lock_root: None,
                custom_title: None,
                sort_col: SortColumn::Name,
                sort_asc: true,
                view_mode: ViewMode::Details,
                calc_dir_size: false,
            }],
            left_active: 0,
            right_tabs: vec![TabConfig {
                path: right_default,
                locked: false,
                lock_root: None,
                custom_title: None,
                sort_col: SortColumn::Name,
                sort_asc: true,
                view_mode: ViewMode::Details,
                calc_dir_size: false,
            }],
            right_active: 0,
            active_side_right: false,
            split_ratio: 0.5,
            win_x: 100,
            win_y: 80,
            win_w: 1280,
            win_h: 820,
            maximized: false,
            bookmarks: vec![
                Bookmark {
                    name: tr().bm_c_drive.to_string(),
                    path: r"C:\".to_string(),
                },
                Bookmark {
                    name: tr().bm_user_home.to_string(),
                    path: std::env::var("USERPROFILE").unwrap_or_else(|_| r"C:\".to_string()),
                },
            ],
        }
    }
}

/// Ultra-fast raw-byte natural sort comparison (zero iterator/peekable overhead).
#[inline]
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let (mut i, mut j) = (0usize, 0usize);

    while i < ab.len() && j < bb.len() {
        let ac = ab[i];
        let bc = bb[j];
        if ac.is_ascii_digit() && bc.is_ascii_digit() {
            let i0 = i;
            let mut a_num = 0u64;
            while i < ab.len() && ab[i].is_ascii_digit() {
                a_num = a_num.saturating_mul(10).saturating_add((ab[i] - b'0') as u64);
                i += 1;
            }
            let j0 = j;
            let mut b_num = 0u64;
            while j < bb.len() && bb[j].is_ascii_digit() {
                b_num = b_num.saturating_mul(10).saturating_add((bb[j] - b'0') as u64);
                j += 1;
            }
            let ord = a_num.cmp(&b_num).then_with(|| (i - i0).cmp(&(j - j0)));
            if ord != Ordering::Equal {
                return ord;
            }
        } else {
            if ac != bc {
                return ac.cmp(&bc);
            }
            i += 1;
            j += 1;
        }
    }
    ab.len().cmp(&bb.len())
}

/// Fast wildcard matcher supporting `*` and `?` with zero-allocation ASCII fast path.
#[inline]
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    if pattern.is_ascii() && text.is_ascii() {
        return wildcard_match_bytes(pattern.as_bytes(), text.as_bytes());
    }
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_idx: Option<usize> = None;
    let mut match_idx = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[inline]
fn wildcard_match_bytes(p: &[u8], t: &[u8]) -> bool {
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_idx = usize::MAX;
    let mut match_idx = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star_idx = pi;
            match_idx = ti;
            pi += 1;
        } else if star_idx != usize::MAX {
            pi = star_idx + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_natural_cmp() {
        assert_eq!(natural_cmp("file2.txt", "file10.txt"), Ordering::Less);
        assert_eq!(natural_cmp("file10.txt", "file2.txt"), Ordering::Greater);
        assert_eq!(natural_cmp("abc", "abc"), Ordering::Equal);
    }

    #[test]
    fn test_wildcard_match() {
        assert!(wildcard_match("*.rs", "main.rs"));
        assert!(wildcard_match("test_?.txt", "test_1.txt"));
        assert!(!wildcard_match("test_?.txt", "test_12.txt"));
        assert!(wildcard_match("*cmd*", "starcmd.exe"));
        assert!(!wildcard_match("*.rs", "main.txt"));
    }

    #[test]
    fn test_tab_sort_filter_and_stats() {
        let mut tab = TabState::new(PathBuf::from(r"D:\project"));
        let mut e1 = FileEntry::new(
            "b.rs".into(),
            "b.rs".into(),
            None,
            0,
            false,
            200,
            None,
            20,
            0,
            false,
        );
        e1.marked = true;
        assert_eq!(e1.stem(), "b");
        assert_eq!(e1.ext(), "rs");
        assert_eq!(e1.ext_lower(), "rs");

        let e2 = FileEntry::new(
            "a_dir".into(),
            "a_dir".into(),
            None,
            0,
            false,
            0,
            Some(1024),
            10,
            ATTR_DIRECTORY,
            true,
        );
        let e3 = FileEntry::new(
            ".secret".into(),
            ".secret".into(),
            None,
            0,
            false,
            50,
            None,
            5,
            ATTR_HIDDEN,
            false,
        );

        tab.all_entries = vec![FileEntry::parent_entry(PathBuf::from(r"D:\")), e1, e2, e3];

        tab.apply_sort_and_filter(false);
        assert_eq!(tab.visible_len(), 3);
        assert_eq!(tab.visible_entry(0).unwrap().name, "..");
        assert_eq!(tab.visible_entry(1).unwrap().name, "a_dir");
        assert_eq!(tab.visible_entry(2).unwrap().name, "b.rs");

        tab.filter = "*.rs".into();
        tab.rebuild_visible(true);
        assert_eq!(tab.visible_len(), 2);
        assert_eq!(tab.visible_entry(1).unwrap().name, "b.rs");

        let stats = tab.stats();
        assert_eq!(stats.marked_count, 1);
        assert_eq!(stats.marked_bytes, 200);
    }
}
