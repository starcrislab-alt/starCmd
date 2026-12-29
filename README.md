<div align="center">

<img src="starCmd.png" alt="starCmd logo" width="128" height="128" />

# starCmd

**Ultra-Fast, Lightweight Native Dual-Pane File Manager for Windows 10 & 11**

*Written in pure Rust + Native Win32 API — Single ~1.0 MB `.exe`, Zero External DLL Dependencies, Total Commander-Style Productivity*

[![Latest Release](https://img.shields.io/github/v/release/starcrislab-alt/starCmd?label=Release&color=brightgreen)](https://github.com/starcrislab-alt/starCmd/releases/latest)
[![Language](https://img.shields.io/badge/Language-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?logo=windows)](https://www.microsoft.com/windows)
[![Layout](https://img.shields.io/badge/UI-Dual--Pane%20%7C%20Tabs%20%7C%20Tree%20%7C%20ZIP-22C55E)](#features)
[![UI Languages](https://img.shields.io/badge/UI-KO%20%7C%20EN%20%7C%20JA%20%7C%20ZH-60A5FA)](#multi-language-ui)
[![Config](https://img.shields.io/badge/Config-Portable%20starCmd.ini-38BDF8)](#quick-start--portable-configuration)
[![Size](https://img.shields.io/badge/Binary-~1.0%20MB%20Single%20EXE-blue)](#performance)
[![License](https://img.shields.io/badge/License-MIT-yellow)](LICENSE)

<br />

**English** | [한국어](README.ko.md)

<br />

[![Download Latest starCmd.exe](https://img.shields.io/badge/Download_Latest-starCmd.exe_%28Windows_x64%29-2563EB?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/starcrislab-alt/starCmd/releases/latest/download/starCmd.exe)

**[Download Latest Build (`starCmd.exe`)](https://github.com/starcrislab-alt/starCmd/releases/latest/download/starCmd.exe)** · **[View All Releases](https://github.com/starcrislab-alt/starCmd/releases/latest)**

</div>

---

## Download

Download the standalone `starCmd.exe` binary and run it immediately — no installer required.

| Item | Details |
| --- | --- |
| **Latest Build** | **[Direct Download `starCmd.exe` (Latest Release)](https://github.com/starcrislab-alt/starCmd/releases/latest/download/starCmd.exe)** |
| **Releases Page** | [GitHub Releases (`v0.1.0`)](https://github.com/starcrislab-alt/starCmd/releases/latest) |
| **Supported OS** | Windows 10 / 11 (64-bit, `x86_64`) |
| **Distribution / Size** | Single portable executable (`~1.03 MB` / `1,076,224 bytes`) |
| **Runtime Requirements** | None (no extra DLLs, WebView2, .NET, or VC++ Redistributable required) |
| **SHA-256 (`v0.1.0`)** | `031cf3777ec89239e5825a8acb7e086b3634fc3f217174c0345524ffcb94f9f6` |

> **Notes**
> - **Instant Launch & Portable Config**: Place `starCmd.exe` in any folder and double-click to launch. All settings, tabs, window geometry, and bookmarks are automatically saved to `starCmd.ini` in the same folder.
> - **Verify Checksum (PowerShell)**: `Get-FileHash .\starCmd.exe -Algorithm SHA256`
> - **Windows SmartScreen**: If Windows shows a warning on first run, see [`More info` → `Run anyway`](#security--windows-smartscreen-note).

---

## Overview

**starCmd** is a standalone, Total Commander-inspired dual-pane file manager for Windows 10 & 11 built with pure Rust and the native Win32 API.  
With **no Electron, no WebView2, no Qt/GTK, and no external DLLs**, it launches instantaneously from a **single ~1.00 MB `.exe`** with embedded multi-resolution icon, PE version metadata, and Per-Monitor V2 DPI / ComCtl32 v6 manifest.

---

## Features

### Dual-Pane & Multi-Tab Management
- **Side-by-Side Dual Panes**: Independent left and right file panes with a draggable center splitter (double-click splitter to reset to 50:50), clear active-pane accent indicators, and one-click pane swap (`Ctrl+U`) / path sync
- **Advanced Tab System**:
  - Open (`Ctrl+T` / `+` / double-click empty tab bar), close (`Ctrl+W` / `×` / middle-click), cycle (`Ctrl+Tab` / `Ctrl+Shift+Tab`), duplicate, rename, and close other tabs
  - **Tab Locking (Lock)**: Lock important workspace tabs to prevent accidental closing and double-click a locked tab (or use the context menu) to jump straight back to its root folder
  - **Lazy Tab Loading**: Only the active left and right tabs are scanned at startup for sub-20 ms launch times; background tabs load on demand
- **3 File List View Modes (`Ctrl+1` / `Ctrl+2` / `Ctrl+3` or per-pane buttons)**:
  - **Names Only (`Ctrl+1`)**: Compact multi-column cell view (`LV_VIEW_LIST`) showing filenames & icons side-by-side
  - **Details List (`Ctrl+2`, Default)**: Full 5-column report view (`Name`, `Ext`, `Size`, `Modified`, `Attr`)
  - **Thumbnails (`Ctrl+3`)**: High-quality 96×96 image preview grid (PNG, JPG, BMP, GIF, ICO, TIFF via native GDI+, loaded in parallel in the background) + large system icons for folders & non-image files
- **Per-Pane Drive & Selected-Tab Controls (Default: Both Panes)**:
  - Both left and right panes display their own drive bar, free-space readout, Tree View, Calc Size, and View Mode controls right beneath the tab strip, scoped independently to each pane's **currently selected tab**

### Tree View & Selective Subdirectory Size Calculation
- **On-Demand Hierarchical Tree View (`Tree View` toggle)**:
  - Switches the selected tab to tree mode with all subfolders **initially collapsed** (`▸`) for instant 0 ms display — subfolders are never pre-expanded automatically
  - Expand or collapse only the folders you want with `Enter`, double-click, `→`, or `←`, while keeping every column and file operation (`F3`–`F8`) intact
- **Per-Tab Folder Size Calculation (`Calc Size` toggle)**:
  - Scoped independently to the **selected tab** (toggling in one tab does not affect other tabs or the opposite pane)
  - **OFF (Default)**: Displays `<DIR>` immediately with zero extra disk traversal
  - **ON**: Computes sizes for visible folders (including expanded subfolders in Tree View) in parallel using `rayon` and updates the `Size` column in real time

### High-Speed Engine & Built-In Tools
- **Native Win32 Directory Enumeration**: Uses `FindFirstFileExW` with `FindExInfoBasic` (skips legacy 8.3 short names) and `FIND_FIRST_EX_LARGE_FETCH`, plus `\\?\` extended-length path support
- **Zero-Lag Virtual Rendering**: `LVS_OWNERDATA` virtual ListView + `LVS_EX_DOUBLEBUFFER` + off-screen double-buffered chrome + Zero-I/O system icon cache (`SHGetFileInfoW` with `SHGFI_USEFILEATTRIBUTES`)
- **Async File Operations**: Hardware-accelerated Win32 `CopyFileExW` copy, O(1) instant same-volume move, Recycle Bin (`SHFileOperationW`) or permanent delete, all backed by a responsive progress dialog with cancellation
- **Built-In ZIP Virtual Folder Browsing**:
  - Press `Enter` or double-click any `.zip` file to browse its contents directly inside the same pane like a regular folder (including nested folders, Tree View, Quick Filter, and CP949/UTF-8 filename decoding)
  - Preview files inside a ZIP in memory with `F3` (Text / Hex), extract selected files/folders with `F5`, or open files directly via temporary extraction
- **Built-In Fast Viewer (`F3`)**: Modeless viewer with instant 1 MiB preview, automatic binary detection, and one-key Text ↔ Hex dump toggle (`H`)
- **Multi-Threaded Parallel Search (`Alt+F7`)**: `rayon`-powered subdirectory search supporting wildcards (`*.rs`, `*report*`) and case-insensitive file content search, with live results and double-click jump to location
- **Instant Quick Filter (`Ctrl+S`)**: Real-time 0 ms substring and wildcard filtering per pane (`Esc` to clear)

### Multi-Language UI
- **4 Built-In Languages**: Korean (`KO`), English (`EN`), Japanese (`JA`), Simplified Chinese (`ZH`)
- **System Language Auto-Detection**: Automatically matches your Windows OS UI language (`GetUserDefaultUILanguage`) on first launch (`language=auto`), with instant live switching from **`Settings` → `Language`** or the Preferences dialog

### Customization & Native Shell Integration
- **Top Menu Bar & Settings Dialog**: Configure drive bar layout (`Single` / `Both`), right-click menu behavior (`Program Menu` / `Windows Shell Menu`), default editor (`F4`), hidden/system files, folder size calculation, and auto-save on exit
- **Selectable Right-Click Context Menu**:
  - **Program Menu**: Lightweight starCmd context menu tailored for keyboard/dual-pane workflows
  - **Windows Context Menu**: True native Windows Explorer shell menu via COM (`IShellFolder` + `IContextMenu` / `IContextMenu2` / `IContextMenu3`) supporting all installed shell extensions (7-Zip, Git, VS Code, Open With, Send To, Properties, etc.)
- **Bookmarks (`Ctrl+D`)**: Quick-jump popup menu and dedicated Bookmark Manager persisted in `starCmd.ini`

---

## Complete Feature Guide

### 1. Window Layout & Interface
```text
┌──────────────────────────────────────────────────────────────────────┐
│ Menu Bar: File | Tabs | View | Bookmarks | Settings | Help           │
├──────────────────────────────────────────────────────────────────────┤
│ Toolbar : [C:] [D:] ... | [Tree View] [Calc Size] | Drive Free Space │
├──────────────────────────────────┬───────────────────────────────────┤
│ (Both mode) Left Drive Bar       │ (Both mode) Right Drive Bar       │
│ Left Tabs [Tab1] [Tab2] [+]      │ Right Tabs [Tab1] [+]             │
│ [◀][▶][▲][★] Address Bar         │ [◀][▶][▲][★] Address Bar          │
│ Virtual File List (Name/Ext/Size │ Virtual File List (Name/Ext/Size  │
│  /Modified/Attr)                 │  /Modified/Attr)                  │
│ Filter: [_________________] [×]  │ Filter: [_________________] [×]   │
│ Left Status Bar (Selected/Total) │ Right Status Bar (Selected/Total) │
├──────────────────────────────────┴───────────────────────────────────┤
│ F-Key Bar: [F3 View] [F4 Edit] [F5 Copy] [F6 Move] [F7 MkDir] ...    │
└──────────────────────────────────────────────────────────────────────┘
```
- **Active Pane Indicator**: The active pane is highlighted with a blue accent line above its address bar and active tab; press `Tab` or click any pane to switch.
- **Draggable Splitter**: Drag the center divider to resize panes freely, or **double-click the splitter** to reset to an exact 50:50 split.
- **Clickable F-Key Bar**: All 8 bottom buttons (`F3 View`, `F4 Edit`, `F5 Copy`, `F6 Move`, `F7 MkDir`, `F8 Delete`, `Alt+F7 Search`, `Ctrl+T NewTab`) work via both keyboard shortcuts and mouse clicks.

### 2. Menu Bar Reference
| Menu | Included Actions |
| --- | --- |
| **File (`&F`)** | View File (`F3`), Edit (`F4`), Copy / Extract (`F5`), Move (`F6`), Rename (`Shift+F6`), New Folder (`F7`), Delete to Recycle Bin (`F8`), Permanent Delete (`Shift+F8`), Parallel Subfolder Search (`Alt+F7`), Exit (`Alt+F4`) |
| **Tabs (`&T`)** | New Tab (`Ctrl+T`), Close Current Tab (`Ctrl+W`), Lock / Unlock Current Tab, Close Other Tabs |
| **View (`&V`)** | Names Only (`Ctrl+1`), Details List (`Ctrl+2`), Thumbnails (`Ctrl+3`), Tree View (Hierarchy), Calculate Folder Sizes (Selected Tab), Show Hidden & System Files (`Ctrl+H`), Swap Left / Right Panes (`Ctrl+U`), Sync Opposite Pane to Current Path, Refresh (`F2`) |
| **Bookmarks (`&B`)** | Add Current Folder to Bookmarks, Manage Bookmarks (`Ctrl+D`), plus direct one-click shortcuts to every saved bookmark (auto-updated) |
| **Settings (`&S`)** | Preferences Dialog, Drive Bar (`Single` / `Both`), Right-Click Menu (`Program Menu` / `Windows Shell Menu`), Language (`System Auto` / `KO` / `EN` / `JA` / `ZH`), Open `starCmd.ini` |
| **Help (`&H`)** | Keyboard Shortcuts reference, About `starCmd` (displays active `starCmd.ini` path) |

### 3. Detailed Feature Walkthrough

#### Multi-Tab & Tab Locking
- **Create / Close**: Press `Ctrl+T`, click `+`, or double-click the empty area of a tab bar to open a new tab at the current folder. Close with `Ctrl+W`, clicking `×`, or middle-clicking a tab.
- **Tab Context Menu (Right-Click Tab)**: New Tab, Duplicate Tab, **Lock Tab**, Return to Locked Root, Rename Tab (custom display label), Open in Opposite Pane, Close Tab, Close Other Tabs.
- **Locked Tab Behavior**: Locked tabs show an orange `* ` prefix and `L` badge, prompt for confirmation before closing, survive "Close Other Tabs", and return instantly to their locked root folder when double-clicked.
- **Session Persistence**: When enabled in Settings, all left/right tabs, locked roots, custom titles, sort columns, splitter ratio, and window bounds are saved to `starCmd.ini` on exit and restored on launch (background tabs load lazily).

#### Tree View & Selective Folder Size Calculation
- **Toggle Tree View**: Click **`Tree View`** on the toolbar (or `View → Tree View`) to expand the current folder and its subdirectories hierarchically (`▾` / `▸` with depth indentation) inside the same list view.
- **Expand / Collapse**: Use `Enter`, double-click, `→` (expand), or `←` (collapse) on any folder node. Right-click a folder in Tree View and select **"Navigate into Folder"** to rebase the view on that subfolder.
- **Selective Subdirectory Size Calculation**:
  - When **`Calc Size`** is **OFF**, folders show `<DIR>` instantly with zero extra disk scanning.
  - When **`Calc Size`** is **ON**, all visible folders — including nested subfolders expanded in Tree View — have their sizes computed in parallel (`rayon`) and displayed live in the `Size` column. Toggling it OFF cancels any in-flight calculation and restores `<DIR>`.

#### In-Pane ZIP Archive Browsing
- **Open Like a Folder**: Press `Enter` or double-click any `.zip` file (or type its path in the address bar) to browse inside the archive in the same pane (`[ZIP]` badge shown in the header and status bar).
- **In-Memory Speed**: The central directory and folder sizes are indexed once into memory (`ZipIndex`), making subsequent folder navigation, sorting, quick filtering, and Tree View inside the ZIP instantaneous.
- **Encoding Support**: Automatically decodes both UTF-8 and Windows local ANSI (CP949 / Shift-JIS / GBK) ZIP filenames without garbled characters.
- **Operations Inside ZIP**:
  - `F3` opens files directly from the archive into the built-in Text/Hex viewer without extracting to disk.
  - `F5` extracts marked or focused files/folders (preserving directory structure, protected against Zip Slip) to the opposite pane or any chosen destination.
  - `Enter` / double-click on a file extracts it to `%TEMP%\starCmd_zip\` and opens it with the default Windows application.
  - `Backspace` or `[..]` navigates up inside the ZIP and exits back to the host folder from the ZIP root.

#### File Operations, Marking & Sorting
- **Total Commander Marking**: Press `Space` (also calculates folder size) or `Insert` to mark items in red highlight and advance the cursor. Use `Ctrl+A` (select all), `Num +` (select by wildcard), `Num -` (deselect by wildcard), and `Num *` (invert selection).
- **Copy / Move / Delete**: `F5` copies via Win32 `CopyFileExW` (preserving metadata/timestamps with live progress & cancel), `F6` performs instant O(1) rename on the same drive or cross-volume copy+delete, `F8`/`Delete` moves to Recycle Bin, and `Shift+F8`/`Shift+Delete` permanently deletes after confirmation.
- **Rename & Nested MkDir**: `Shift+F6` renames in place; `F7` creates single or nested folders (e.g., `docs\2026\specs`).
- **Sorting**: Click any column header (`Name`, `Ext`, `Size`, `Modified`) to sort ascending/descending (`▲`/`▼`) with directories first and natural numeric ordering (`file2` < `file10`). Folders with 2,048+ entries sort in parallel across CPU cores.

#### Built-In Fast Viewer (`F3`), Quick Filter (`Ctrl+S`) & Parallel Search (`Alt+F7`)
- **F3 Fast Viewer**: Opens a modeless window instantly (up to 1 MiB preview, multiple viewer windows supported), auto-detects binary vs. text (UTF-8 / UTF-16LE BOM), and toggles **Text ↔ Hex dump** via `H` or the button (`Esc` closes).
- **Quick Filter (`Ctrl+S`)**: Type any substring or wildcard (`*.rs`, `*test*`) in the bottom filter box to filter the current pane in real time; press `Esc` or click `×` to clear.
- **Parallel Subfolder Search (`Alt+F7`)**: Multi-threaded directory walker supporting wildcard filename matching and zero-allocation streaming content search (case-insensitive ASCII & UTF-8). Double-click any result or press `Enter` to jump the active pane directly to that file.

#### Context Menu Modes, Drive Bars & Multi-Language Settings
- **Drive Bar Position**: Switch live between **Single** (shared top bar) and **Both** (independent drive bars + free-space readout on Left and Right panes).
- **Right-Click Menu Mode**: Switch live between **Program Menu** (fast built-in starCmd menu with Open, View, Edit, Copy, Move, Rename, Delete, New Tab, Opposite Pane, Copy Path, Open in Explorer, PowerShell Here, Folder Sizes, Properties) and **Windows Context Menu** (full native Explorer `IContextMenu` shell extensions).
- **Languages**: Automatically detects Windows OS language on first run (`language=auto`), with live switching among **Korean, English, Japanese, and Simplified Chinese** via `Settings → Language` or Preferences.

---

## Performance

Measured on a release build (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`):

| Metric | Result |
| --- | --- |
| **Binary Size** (`starCmd.exe`, 7-size Icon + Manifest + VersionInfo) | **~1.03 MB** (`1,076,224 bytes`) |
| **20,000-File Parallel Natural Sort** | **6.27 ms** (`rayon` multi-core + raw-byte natural sort) |
| **100,000-Cell Virtual Formatting** (Date + Size, Zero-Alloc / 0 syscalls) | **25.79 ms** (~0.05 ms per visible viewport frame) |
| **Parallel Folder Size Calculation** (`598 MB` workspace tree) | **25.17 ms** (Zero-alloc UTF-16 `FindFirstFileExW` + `rayon`) |
| **Working Set Memory** | **~17 MB** |
| **External Runtime Dependencies** | **None** (Windows system DLLs only) |
| **Idle CPU Usage** | **~0%** (Pure Win32 event loop, no polling) |

---

## Quick Start & Portable Configuration

### Launch
Double-click `starCmd.exe` to start immediately. On first launch, `starCmd.ini` is created automatically in the same directory as `starCmd.exe`.

### `starCmd.ini` Overview
You can configure options via **`Settings` → `Preferences...`** or edit `starCmd.ini` directly (UTF-8):

```ini
[General]
language=auto                ; auto | ko | en | ja | zh
drive_bar_mode=both          ; both | single
context_menu_mode=app        ; app | windows
show_hidden=false            ; true | false
save_session_on_exit=true    ; true | false
calc_dir_size=false          ; true | false
editor=notepad.exe           ; Editor executable for F4
active_side=left             ; left | right
split_ratio=0.5000
```

Sections `[Window]`, `[LeftTabs]`, `[RightTabs]`, and `[Bookmarks]` store your window layout, open/locked tabs, sort order, and bookmarks automatically.

---

## Keyboard Shortcuts & Mouse

| Shortcut / Mouse | Action |
| --- | --- |
| `Tab` | Switch active pane (Left ↔ Right) |
| `Enter` / Double-Click | Open folder / launch file (Tree Mode: expand or collapse folder) |
| `→` / `←` | Expand / collapse focused folder in Tree Mode |
| `Backspace` | Navigate to parent directory |
| `Alt + Left` / `Alt + Right` | Navigate Back / Forward in tab history |
| `Ctrl + 1` / `2` / `3` | Switch view mode: Names Only (multi-column) / Details List / Thumbnails |
| `Ctrl + L` | Focus address bar (type path + `Enter`) |
| `Alt + F1` / `Alt + F2` | Drive selection popup for Left / Right pane |
| `Space` / `Insert` | Toggle mark on item (`Space` also calculates folder size) |
| `Ctrl + A` | Select / deselect all items |
| `Num +` / `Num -` / `Num *` | Select by wildcard / deselect by wildcard / invert selection |
| `F2` / `Ctrl + R` | Refresh current pane |
| `F3` | Built-in fast File Viewer (`H` toggles Text/Hex, `Esc` closes) |
| `F4` | Open focused file in configured editor |
| `F5` / `F6` | Copy / Move marked or focused items to opposite pane |
| `Shift + F6` | Rename focused item |
| `F7` | Create new directory (supports nested paths like `a\b\c`) |
| `F8` / `Delete` | Move to Recycle Bin (`Shift + F8` / `Shift + Delete`: permanent delete) |
| `Ctrl + T` / `Ctrl + W` | New tab / Close current tab (Middle-click tab also closes) |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Switch to next / previous tab |
| `Ctrl + S` | Focus instant Quick Filter (`Esc` clears filter) |
| `Alt + F7` | Open parallel subdirectory Search dialog |
| `Alt + Shift + Enter` | Calculate sizes of all directories in current pane |
| `Ctrl + D` | Open Bookmarks menu / manager |
| `Ctrl + H` | Toggle hidden & system files |
| `Ctrl + U` | Swap Left and Right pane paths |
| `Ctrl + C` | Copy full path(s) of selected items to clipboard |
| `Alt + Enter` | Open Windows Properties dialog |

---

## Project Structure

```text
starCmd/
├── Cargo.toml                  # Crate dependencies & release profile (opt-level=3, fat LTO, strip)
├── build.rs                    # Pure-Rust COFF .rsrc builder (Icon, VersionInfo, UAC Manifest — no windres needed)
├── starCmd.exe.manifest        # UAC asInvoker, Win10/11 compatibility, ComCtl32 v6, PerMonitorV2 DPI, longPathAware
├── starCmd.png                 # README logo image
├── starCmd_icon.png            # Source transparent PNG icon
├── assets/
│   └── starCmd.ico             # Multi-resolution RGBA icon (16~256px) embedded into starCmd.exe
└── src/
    ├── main.rs                 # Entry point, Per-Monitor V2 DPI, COM & Common Controls init
    ├── ui.rs                   # Main Win32 window, menu bar, dual panes, drive/tab/F-key bars, virtual ListView
    ├── dialogs.rs              # Settings, Input, Progress, F3 Viewer, Alt+F7 Search & Bookmark dialogs
    ├── i18n.rs                 # Static zero-overhead localization (KO / EN / JA / ZH + OS auto-detect)
    ├── zip_vfs.rs              # Virtual ZIP browsing (flat & tree), CP949/UTF-8 decoding, F3 preview & F5 extract
    ├── shell_menu.rs           # Native Windows Explorer right-click menu (IContextMenu / 2 / 3)
    ├── thumb.rs                # Dynamic GDI+ 96x96 parallel image thumbnail engine & large icon tiles
    ├── fs_engine.rs            # FindFirstFileExW fast listing, tree listing, drive info, chunked copy/move/delete
    ├── worker.rs               # Rayon parallel folder size calc, parallel search & async file operations
    ├── icons.rs                # System Small ImageList & Zero-I/O extension icon cache
    ├── model.rs                # FileEntry, TabState, UserSettings, natural sort & wildcard matcher
    ├── config.rs               # Portable UTF-8 INI reader/writer (starCmd.ini next to executable)
    └── win_util.rs             # UTF-16, long paths, ShellExecute, clipboard & time/size formatters
```

---

## Build from Source

### Prerequisites
- **Windows 10 / 11 (x64)**
- **Rust 1.89+** (`x86_64-pc-windows-gnu` or `x86_64-pc-windows-msvc`)
- No external resource compiler (`windres` / `rc.exe`) is required — `build.rs` generates the Win32 `.rsrc` COFF object directly in pure Rust.

### Build & Test

```powershell
# Add Cargo to PATH if not already set
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# Run unit and filesystem pipeline tests
cargo test

# Build optimized single-file release executable
cargo build --release
```

After building, the release binary is located at `target\release\starCmd.exe`.

---

## Security & Windows SmartScreen Note

- **Embedded PE Metadata & UAC Manifest**: `starCmd.exe` includes an embedded `VS_VERSION_INFO` block and an `asInvoker` UAC manifest so it runs strictly with standard user privileges and never requests unnecessary elevation.
- **Windows SmartScreen Notice**: Unsigned open-source or self-built executables may trigger a *"Windows protected your PC"* SmartScreen prompt on first launch in Windows 11. If you built from source or downloaded from the official releases page, click **`More info` → `Run anyway`** to proceed. For public distribution, Authenticode code signing (`signtool`) is recommended.

---

## License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.
