use crate::i18n::LanguagePref;
use crate::model::{
    AppSession, Bookmark, ContextMenuMode, DriveBarMode, SortColumn, TabConfig, ViewMode,
};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Returns the INI file path located in the same directory as `starCmd.exe`.
pub fn ini_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            return parent.join("starCmd.ini");
        }
    }
    PathBuf::from("starCmd.ini")
}

/// Parse an INI document into `section -> (key -> value)`.
fn parse_ini(text: &str) -> HashMap<String, HashMap<String, String>> {
    let mut map: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut section = String::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim().to_string();
            let val = line[eq + 1..].trim().to_string();
            map.entry(section.clone()).or_default().insert(key, val);
        }
    }
    map
}

fn get_str<'a>(
    ini: &'a HashMap<String, HashMap<String, String>>,
    sec: &str,
    key: &str,
) -> Option<&'a str> {
    ini.get(sec).and_then(|m| m.get(key)).map(String::as_str)
}

fn get_bool(
    ini: &HashMap<String, HashMap<String, String>>,
    sec: &str,
    key: &str,
    default: bool,
) -> bool {
    match get_str(ini, sec, key).map(|s| s.to_ascii_lowercase()) {
        Some(ref s) if s == "true" || s == "1" || s == "yes" => true,
        Some(ref s) if s == "false" || s == "0" || s == "no" => false,
        _ => default,
    }
}

fn get_i32(
    ini: &HashMap<String, HashMap<String, String>>,
    sec: &str,
    key: &str,
    default: i32,
) -> i32 {
    get_str(ini, sec, key)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(default)
}

fn get_usize(
    ini: &HashMap<String, HashMap<String, String>>,
    sec: &str,
    key: &str,
    default: usize,
) -> usize {
    get_str(ini, sec, key)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(default)
}

fn read_tabs(ini: &HashMap<String, HashMap<String, String>>, sec: &str) -> Vec<TabConfig> {
    let count = get_usize(ini, sec, "count", 0);
    let mut tabs = Vec::with_capacity(count);
    for i in 0..count {
        let Some(path) = get_str(ini, sec, &format!("tab{}_path", i)) else {
            continue;
        };
        if path.is_empty() {
            continue;
        }
        let locked = get_bool(ini, sec, &format!("tab{}_locked", i), false);
        let lock_root = get_str(ini, sec, &format!("tab{}_lock_root", i))
            .filter(|s| !s.is_empty())
            .map(String::from);
        let custom_title = get_str(ini, sec, &format!("tab{}_title", i))
            .filter(|s| !s.is_empty())
            .map(String::from);
        let sort_col = get_str(ini, sec, &format!("tab{}_sort", i))
            .map(SortColumn::from_str)
            .unwrap_or_default();
        let sort_asc = get_bool(ini, sec, &format!("tab{}_asc", i), true);
        let view_mode = get_str(ini, sec, &format!("tab{}_view", i))
            .map(ViewMode::from_str)
            .unwrap_or_default();
        let calc_dir_size = get_bool(ini, sec, &format!("tab{}_calc_size", i), false);
        tabs.push(TabConfig {
            path: path.to_string(),
            locked,
            lock_root,
            custom_title,
            sort_col,
            sort_asc,
            view_mode,
            calc_dir_size,
        });
    }
    tabs
}

fn sanitize_ini_value(s: &str) -> String {
    s.replace(['\r', '\n'], " ")
}

/// Serialize `AppSession` into clean UTF-8 INI text.
pub fn serialize_ini(session: &AppSession) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str("; starCmd Configuration File (UTF-8)\r\n\r\n");

    out.push_str("[General]\r\n");
    out.push_str(&format!("language={}\r\n", session.settings.language.as_str()));
    out.push_str(&format!(
        "drive_bar_mode={}\r\n",
        session.settings.drive_bar_mode.as_str()
    ));
    out.push_str(&format!(
        "context_menu_mode={}\r\n",
        session.settings.context_menu_mode.as_str()
    ));
    out.push_str(&format!("show_hidden={}\r\n", session.settings.show_hidden));
    out.push_str(&format!(
        "save_session_on_exit={}\r\n",
        session.settings.save_session_on_exit
    ));
    out.push_str(&format!(
        "calc_dir_size={}\r\n",
        session.settings.calc_dir_size
    ));
    out.push_str(&format!(
        "editor={}\r\n",
        sanitize_ini_value(&session.settings.editor)
    ));
    out.push_str(&format!(
        "active_side={}\r\n",
        if session.active_side_right {
            "right"
        } else {
            "left"
        }
    ));
    out.push_str(&format!("split_ratio={:.4}\r\n\r\n", session.split_ratio));

    out.push_str("[Window]\r\n");
    out.push_str(&format!("x={}\r\n", session.win_x));
    out.push_str(&format!("y={}\r\n", session.win_y));
    out.push_str(&format!("width={}\r\n", session.win_w));
    out.push_str(&format!("height={}\r\n", session.win_h));
    out.push_str(&format!("maximized={}\r\n\r\n", session.maximized));

    let write_tabs = |out: &mut String, sec: &str, active: usize, tabs: &[TabConfig]| {
        out.push_str(&format!("[{}]\r\n", sec));
        out.push_str(&format!("active={}\r\n", active));
        out.push_str(&format!("count={}\r\n", tabs.len()));
        for (i, t) in tabs.iter().enumerate() {
            out.push_str(&format!("tab{}_path={}\r\n", i, sanitize_ini_value(&t.path)));
            out.push_str(&format!("tab{}_locked={}\r\n", i, t.locked));
            out.push_str(&format!(
                "tab{}_lock_root={}\r\n",
                i,
                sanitize_ini_value(t.lock_root.as_deref().unwrap_or(""))
            ));
            out.push_str(&format!(
                "tab{}_title={}\r\n",
                i,
                sanitize_ini_value(t.custom_title.as_deref().unwrap_or(""))
            ));
            out.push_str(&format!("tab{}_sort={}\r\n", i, t.sort_col.as_str()));
            out.push_str(&format!("tab{}_asc={}\r\n", i, t.sort_asc));
            out.push_str(&format!("tab{}_view={}\r\n", i, t.view_mode.as_str()));
            out.push_str(&format!("tab{}_calc_size={}\r\n", i, t.calc_dir_size));
        }
        out.push_str("\r\n");
    };

    write_tabs(&mut out, "LeftTabs", session.left_active, &session.left_tabs);
    write_tabs(
        &mut out,
        "RightTabs",
        session.right_active,
        &session.right_tabs,
    );

    out.push_str("[Bookmarks]\r\n");
    out.push_str(&format!("count={}\r\n", session.bookmarks.len()));
    for (i, bm) in session.bookmarks.iter().enumerate() {
        out.push_str(&format!("bm{}_name={}\r\n", i, sanitize_ini_value(&bm.name)));
        out.push_str(&format!("bm{}_path={}\r\n", i, sanitize_ini_value(&bm.path)));
    }
    out
}

pub fn deserialize_ini(text: &str) -> AppSession {
    let mut session = AppSession::default();
    let ini = parse_ini(text);

    if let Some(lang) = get_str(&ini, "General", "language") {
        session.settings.language = LanguagePref::from_str(lang);
    }
    if let Some(m) = get_str(&ini, "General", "drive_bar_mode") {
        session.settings.drive_bar_mode = DriveBarMode::from_str(m);
    }
    if let Some(m) = get_str(&ini, "General", "context_menu_mode") {
        session.settings.context_menu_mode = ContextMenuMode::from_str(m);
    }
    session.settings.show_hidden = get_bool(&ini, "General", "show_hidden", false);
    session.settings.save_session_on_exit =
        get_bool(&ini, "General", "save_session_on_exit", true);
    session.settings.calc_dir_size = get_bool(&ini, "General", "calc_dir_size", false);
    if let Some(ed) = get_str(&ini, "General", "editor") {
        if !ed.is_empty() {
            session.settings.editor = ed.to_string();
        }
    }
    if let Some(side) = get_str(&ini, "General", "active_side") {
        session.active_side_right = side.eq_ignore_ascii_case("right");
    }
    if let Some(r) = get_str(&ini, "General", "split_ratio").and_then(|s| s.parse::<f32>().ok()) {
        if (0.15..=0.85).contains(&r) {
            session.split_ratio = r;
        }
    }

    session.win_x = get_i32(&ini, "Window", "x", session.win_x);
    session.win_y = get_i32(&ini, "Window", "y", session.win_y);
    session.win_w = get_i32(&ini, "Window", "width", session.win_w).max(640);
    session.win_h = get_i32(&ini, "Window", "height", session.win_h).max(400);
    session.maximized = get_bool(&ini, "Window", "maximized", false);

    let left_tabs = read_tabs(&ini, "LeftTabs");
    if !left_tabs.is_empty() {
        session.left_tabs = left_tabs;
        session.left_active =
            get_usize(&ini, "LeftTabs", "active", 0).min(session.left_tabs.len() - 1);
    }
    let right_tabs = read_tabs(&ini, "RightTabs");
    if !right_tabs.is_empty() {
        session.right_tabs = right_tabs;
        session.right_active =
            get_usize(&ini, "RightTabs", "active", 0).min(session.right_tabs.len() - 1);
    }

    if ini.contains_key("Bookmarks") {
        let bm_count = get_usize(&ini, "Bookmarks", "count", 0);
        let mut bms = Vec::with_capacity(bm_count);
        for i in 0..bm_count {
            let name = get_str(&ini, "Bookmarks", &format!("bm{}_name", i)).unwrap_or("");
            let path = get_str(&ini, "Bookmarks", &format!("bm{}_path", i)).unwrap_or("");
            if !path.is_empty() {
                bms.push(Bookmark {
                    name: if name.is_empty() {
                        path.to_string()
                    } else {
                        name.to_string()
                    },
                    path: path.to_string(),
                });
            }
        }
        session.bookmarks = bms;
    }

    session
}

pub fn load_session() -> AppSession {
    let path = ini_path();
    let Ok(text) = fs::read_to_string(&path) else {
        let def = AppSession::default();
        // Create initial starCmd.ini next to the executable on first run
        save_session(&def);
        return def;
    };
    deserialize_ini(&text)
}

pub fn save_session(session: &AppSession) {
    let path = ini_path();
    let text = serialize_ini(session);
    let _ = fs::write(&path, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ini_roundtrip() {
        let mut s = AppSession::default();
        s.settings.language = LanguagePref::Ja;
        s.settings.drive_bar_mode = DriveBarMode::Both;
        s.settings.context_menu_mode = ContextMenuMode::Windows;
        s.settings.show_hidden = true;
        s.settings.calc_dir_size = true;
        s.settings.editor = r"C:\Program Files\Notepad++\notepad++.exe".to_string();
        s.left_tabs[0].locked = true;
        s.left_tabs[0].lock_root = Some(r"D:\project".to_string());
        s.left_tabs[0].custom_title = Some("프로젝트".to_string());
        s.left_tabs[0].sort_col = SortColumn::Size;
        s.left_tabs[0].sort_asc = false;
        s.left_tabs[0].view_mode = ViewMode::Thumbnails;
        s.left_tabs[0].calc_dir_size = true;

        let text = serialize_ini(&s);
        let back = deserialize_ini(&text);

        assert_eq!(back.settings.language, LanguagePref::Ja);
        assert_eq!(back.settings.drive_bar_mode, DriveBarMode::Both);
        assert_eq!(back.settings.context_menu_mode, ContextMenuMode::Windows);
        assert!(back.settings.show_hidden);
        assert!(back.settings.calc_dir_size);
        assert_eq!(back.settings.editor, s.settings.editor);
        assert!(back.left_tabs[0].locked);
        assert_eq!(back.left_tabs[0].lock_root.as_deref(), Some(r"D:\project"));
        assert_eq!(back.left_tabs[0].custom_title.as_deref(), Some("프로젝트"));
        assert_eq!(back.left_tabs[0].sort_col, SortColumn::Size);
        assert!(!back.left_tabs[0].sort_asc);
        assert_eq!(back.left_tabs[0].view_mode, ViewMode::Thumbnails);
        assert!(back.left_tabs[0].calc_dir_size);
    }
}
