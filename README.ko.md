<div align="center">

<img src="starCmd.png" alt="starCmd logo" width="128" height="128" />

# starCmd

**Windows 10 & 11용 초고속·초경량 네이티브 듀얼 패널 파일 관리자**

*순수 Rust + 네이티브 Win32 API로 개발 — 단일 ~1.0 MB `.exe`, 외부 DLL 의존성 없음, Total Commander 스타일 생산성*

[![Latest Release](https://img.shields.io/github/v/release/starcrislab-alt/starCmd?label=Release&color=brightgreen)](https://github.com/starcrislab-alt/starCmd/releases/latest)
[![Language](https://img.shields.io/badge/Language-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?logo=windows)](https://www.microsoft.com/windows)
[![Layout](https://img.shields.io/badge/UI-Dual--Pane%20%7C%20Tabs%20%7C%20Tree%20%7C%20ZIP-22C55E)](#features)
[![UI Languages](https://img.shields.io/badge/UI-KO%20%7C%20EN%20%7C%20JA%20%7C%20ZH-60A5FA)](#multi-language-ui)
[![Config](https://img.shields.io/badge/Config-Portable%20starCmd.ini-38BDF8)](#quick-start--portable-configuration)
[![Size](https://img.shields.io/badge/Binary-~1.0%20MB%20Single%20EXE-blue)](#performance)
[![License](https://img.shields.io/badge/License-MIT-yellow)](LICENSE)

<br />

[English](README.md) | **한국어**

<br />

[![Download Latest starCmd.exe](https://img.shields.io/badge/Download_Latest-starCmd.exe_%28Windows_x64%29-2563EB?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/starcrislab-alt/starCmd/releases/latest/download/starCmd.exe)

**[최신 빌드 바로 다운로드 (`starCmd.exe`)](https://github.com/starcrislab-alt/starCmd/releases/latest/download/starCmd.exe)** · **[전체 릴리즈 보기 (Releases)](https://github.com/starcrislab-alt/starCmd/releases/latest)**

</div>

---

## Download

별도 설치 과정 없이 단일 실행 파일(`starCmd.exe`)을 다운로드하여 바로 실행할 수 있습니다.

| 항목 | 내용 |
| --- | --- |
| **최신 빌드 다운로드** | **[`starCmd.exe` 직접 다운로드 (Latest Release)](https://github.com/starcrislab-alt/starCmd/releases/latest/download/starCmd.exe)** |
| **릴리즈 페이지** | [GitHub Releases (`v0.1.0`)](https://github.com/starcrislab-alt/starCmd/releases/latest) |
| **지원 환경** | Windows 10 / 11 (64-bit, `x86_64`) |
| **배포 형태 / 크기** | 단일 포터블 실행 파일 (`~1.00 MB` / `1,050,624 bytes`) |
| **필수 런타임** | 없음 (추가 DLL, WebView2, .NET, VC++ 재배포 패키지 불필요) |
| **SHA-256 (`v0.1.0`)** | `fb9bf17b1c144e28498733111967854a736b4bd002eb841b8aeca230f34ecbeb` |

> **사용 안내**
> - **즉시 실행 & 포터블 설정**: 다운로드한 `starCmd.exe`를 원하는 폴더에 두고 더블클릭하면 바로 실행됩니다. 모든 설정, 탭, 창 크기, 즐겨찾기는 실행 파일과 같은 폴더의 `starCmd.ini`에 자동 저장됩니다.
> - **무결성 확인 (PowerShell)**: `Get-FileHash .\starCmd.exe -Algorithm SHA256`
> - **Windows SmartScreen**: 최초 실행 시 경고가 표시되면 [`추가 정보` → `실행`](#security--windows-smartscreen-note)을 선택해 실행할 수 있습니다.

---

## Overview

**starCmd**는 Windows 10/11 환경에서 **가장 빠른 실행 속도와 쾌적한 파일·폴더 관리**를 위해 Rust와 순수 Win32 API로 개발된 독립 실행형 Total Commander 스타일 듀얼 패널 파일 관리자입니다.  
Electron, WebView2, Qt/GTK 같은 무거운 런타임 없이 **단일 `.exe` 파일(~820 KB)** 만으로 즉시 실행되며, 멀티 해상도 아이콘, 버전 등록정보, Per-Monitor V2 DPI 및 ComCtl32 v6 매니페스트가 실행 파일 내부에 내장되어 있습니다.

---

## Features

### 듀얼 패널 & 고급 멀티 탭 관리
- **좌/우 분할 듀얼 패널**: 드래그 가능한 중앙 스플리터(더블클릭 시 50:50 초기화), 활성 패널 강조 표시, 좌/우 경로 교환(`Ctrl+U`) 및 동일 경로 동기화 지원
- **강력한 탭 관리**:
  - 탭 추가(`Ctrl+T` / `+` 버튼 / 빈 탭 바 더블클릭), 닫기(`Ctrl+W` / `×` / 휠 클릭), 전환(`Ctrl+Tab` / `Ctrl+Shift+Tab`), 복제, 이름 변경, 다른 탭 모두 닫기
  - **탭 잠금 (Lock)**: 중요한 작업 폴더 탭을 잠가 실수로 닫히는 것을 방지하며, 잠긴 탭을 더블클릭하거나 우클릭 메뉴로 원래 홈 폴더로 즉시 복귀
  - **비활성 탭 Lazy Load**: 시작 시 활성 좌/우 탭만 즉시 로드하고 나머지 탭은 클릭 시 로드하여 다수의 탭이 있어도 시작 속도 유지
- **드라이브 버튼 한쪽 / 양쪽 선택**:
  - **한쪽(공용) 모드**: 상단 툴바에 공용 드라이브 바 1줄과 활성 드라이브 볼륨/여유 공간 표시
  - **양쪽(각 패널) 모드**: 좌측과 우측 패널 상단에 각각 독립된 드라이브 버튼 바와 여유 공간 표시

### 하위 폴더 트리 보기 & 선택적 하위 폴더 용량 계산
- **계층적 트리 보기 (`트리 보기` 토글)**:
  - 가상 리스트뷰 안에서 현재 폴더의 하위 폴더까지 계층적 트리(`▾` / `▸` 및 들여쓰기)로 펼쳐 표시하며, 기존 컬럼(`이름`, `확장자`, `크기`, `수정일시`, `속성`)과 모든 파일 작업(`F3`~`F8`, 선택, 우클릭 메뉴)을 그대로 사용 가능
  - `Enter`, 더블클릭, `→`, `←` 키로 개별 폴더를 즉시 펼치고 접기 가능
- **선택적 폴더 용량 계산 (`용량 계산` 토글)**:
  - **OFF (기본값)**: 추가 디스크 탐색 없이 `<DIR>`로 즉시 표시하여 트리 펼침 속도를 최우선으로 유지
  - **ON**: 트리 보기에서 펼쳐진 모든 하위 폴더를 포함해 현재 패널의 폴더 용량을 `rayon` 멀티스레드로 병렬 계산하여 `크기` 컬럼에 실시간 표시

### 초고속 엔진 & 내장 생산성 도구
- **네이티브 Win32 고속 파일 열거**: `FindFirstFileExW` (`FindExInfoBasic` + `FIND_FIRST_EX_LARGE_FETCH`)로 8.3 짧은 이름 조회를 생략하고 `\\?\` 긴 경로를 안전하게 처리
- **0ms 가상 렌더링**: `LVS_OWNERDATA` 가상 리스트뷰 + `LVS_EX_DOUBLEBUFFER` + 메모리 DC 더블 버퍼링 + Zero-I/O 시스템 아이콘 캐시(`SHGetFileInfoW` + `SHGFI_USEFILEATTRIBUTES`)
- **비동기 파일 작업**: 1 MiB 청크 복사/이동, 동일 드라이브 O(1) 즉시 이동, 휴지통(`SHFileOperationW`) 및 영구 삭제, 취소 가능한 실시간 진행률 창 제공
- **ZIP 압축 파일 같은 창 내 탐색 (가상 폴더)**:
  - `.zip` 파일을 `Enter` 또는 더블클릭하면 별도 프로그램 없이 현재 패널 안에서 일반 폴더처럼 탐색 가능 (하위 폴더, 트리 보기, 빠른 필터, UTF-8 및 한글 CP949 파일명 자동 디코딩 지원)
  - ZIP 내부 파일도 `F3` 메모리 고속 미리보기(텍스트/Hex), `F5` 선택 항목 압축 풀기, `Enter` 임시 해제 실행 지원
- **내장 고속 파일 뷰어 (`F3`)**: 1 MiB 즉시 미리보기, 바이너리 자동 감지, 텍스트 ↔ Hex 덤프 전환(`H`)을 지원하는 모델리스 뷰어
- **멀티스레드 하위 폴더 병렬 검색 (`Alt+F7`)**: `rayon` 병렬 스캔으로 와일드카드 파일명(`*.rs`, `*report*`)과 파일 내용 텍스트 검색을 고속 수행, 결과 더블클릭 시 해당 폴더/파일로 즉시 이동
- **실시간 빠른 필터 (`Ctrl+S`)**: 패널별 0ms 부분 일치 및 와일드카드 필터링 (`Esc`로 즉시 해제)

### Multi-Language UI
- **4개 언어 기본 내장**: 한국어 (`KO`), English (`EN`), 日本語 (`JA`), 中文简体 (`ZH`)
- **시스템 언어 자동 감지**: 기본 실행(`language=auto`) 시 Windows OS UI 언어(`GetUserDefaultUILanguage`)를 자동 감지하여 표시하며, **`설정` → `언어`** 메뉴 또는 환경 설정 창에서 재시작 없이 즉시 전환 가능

### 환경 설정 & 네이티브 쉘 통합
- **상단 메뉴 바 & 환경 설정 대화상자**: 드라이브 버튼 위치(`한쪽`/`양쪽`), 우클릭 메뉴 방식(`프로그램 메뉴`/`Windows 기본 메뉴`), 기본 편집기(`F4`), 숨김 파일 표시, 용량 계산, 종료 시 세션 자동 저장 등을 간편하게 설정
- **마우스 우클릭 메뉴 선택 지원**:
  - **프로그램 메뉴**: starCmd 전용 초고속 컨텍스트 메뉴
  - **Windows 기본 우클릭 메뉴**: COM(`IShellFolder` + `IContextMenu` / `IContextMenu2` / `IContextMenu3`)을 직접 호출하여 실제 탐색기 우클릭 메뉴(연결 프로그램, 보내기, 7-Zip, Git, VS Code, 속성 등)를 그대로 표시 및 실행
- **즐겨찾기 (`Ctrl+D`)**: 빠른 이동 팝업 메뉴 및 즐겨찾기 관리 창 제공 (`starCmd.ini` 저장)

---

## Performance

릴리즈 빌드(`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) 기준 실측치입니다.

| Metric | Result |
| --- | --- |
| **Binary Size** (`starCmd.exe`, 7종 멀티 해상도 아이콘 + 매니페스트 + 버전 정보) | **~1.00 MB** (`1,050,624 bytes`) |
| **20,000개 파일 병렬 자연 정렬** | **6.27 ms** (`rayon` 멀티코어 + Raw-byte 자연 정렬) |
| **100,000개 셀 가상 포맷팅** (날짜 + 크기, 힙 할당 0회 / Syscall 0회) | **25.79 ms** (화면 1프레임 200셀 기준 ~0.05 ms) |
| **병렬 폴더 용량 계산** (`598 MB` 워크스페이스 전체) | **25.17 ms** (Zero-alloc UTF-16 `FindFirstFileExW` + `rayon`) |
| **메모리 사용량 (Working Set)** | **~17 MB** |
| **External Runtime Dependencies** | **None** (Windows 시스템 DLL만 사용) |
| **Idle CPU Usage** | **~0%** (순수 Win32 이벤트 루프, 폴링 없음) |

---

## Quick Start & Portable Configuration

### 실행
`starCmd.exe`를 더블클릭하면 바로 실행됩니다. 최초 실행 시 `starCmd.exe`와 같은 폴더에 `starCmd.ini` 파일이 자동으로 생성됩니다.

### `starCmd.ini` 설정 구조
상단 메뉴의 **`설정` → `환경 설정...`** 창에서 설정하거나, `starCmd.ini`(UTF-8) 파일을 직접 편집할 수 있습니다.

```ini
[General]
language=auto                ; auto (시스템 자동) | ko | en | ja | zh
drive_bar_mode=single        ; single (한쪽 공용) | both (양쪽 패널)
context_menu_mode=app        ; app (프로그램 메뉴) | windows (Windows 우클릭)
show_hidden=false            ; true | false
save_session_on_exit=true    ; true | false
calc_dir_size=false          ; true | false
editor=notepad.exe           ; F4 편집기 실행 파일 경로
active_side=left             ; left | right
split_ratio=0.5000
```

`[Window]`, `[LeftTabs]`, `[RightTabs]`, `[Bookmarks]` 섹션에 창 위치/크기, 열려 있는 탭과 잠금 상태, 정렬 기준, 즐겨찾기가 자동으로 보관됩니다.

---

## Keyboard Shortcuts & Mouse

| Shortcut / Mouse | Action |
| --- | --- |
| `Tab` | 활성 패널 전환 (좌 ↔ 우) |
| `Enter` / 더블클릭 | 폴더 진입 / 파일 실행 (트리 모드: 폴더 펼치기/접기) |
| `→` / `←` | 트리 모드에서 현재 폴더 펼치기 / 접기 |
| `Backspace` | 상위 폴더로 이동 |
| `Alt + Left` / `Alt + Right` | 탭 방문 기록 뒤로 / 앞으로 |
| `Ctrl + L` | 주소창 포커스 (경로 직접 입력 후 `Enter`) |
| `Alt + F1` / `Alt + F2` | 왼쪽 / 오른쪽 패널 드라이브 선택 팝업 |
| `Space` / `Insert` | 현재 항목 선택(Mark) 토글 (`Space`는 폴더 용량 즉시 계산) |
| `Ctrl + A` | 전체 선택 / 해제 |
| `Num +` / `Num -` / `Num *` | 와일드카드 선택 / 선택 해제 / 선택 반전 |
| `F2` / `Ctrl + R` | 현재 패널 새로고침 |
| `F3` | 내장 고속 파일 뷰어 (`H`로 텍스트/Hex 전환, `Esc` 닫기) |
| `F4` | 설정된 편집기로 열기 |
| `F5` / `F6` | 선택 항목 반대편 패널로 복사 / 이동 |
| `Shift + F6` | 현재 항목 이름 변경 |
| `F7` | 새 폴더 만들기 (`a\b\c` 중첩 경로 지원) |
| `F8` / `Delete` | 휴지통으로 삭제 (`Shift + F8` / `Shift + Delete`: 영구 삭제) |
| `Ctrl + T` / `Ctrl + W` | 새 탭 열기 / 현재 탭 닫기 (탭 휠 클릭으로도 닫기 가능) |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | 다음 / 이전 탭 전환 |
| `Ctrl + S` | 실시간 빠른 필터 포커스 (`Esc`로 필터 해제) |
| `Alt + F7` | 멀티스레드 하위 폴더 병렬 검색 창 열기 |
| `Alt + Shift + Enter` | 현재 패널의 모든 폴더 용량 병렬 계산 |
| `Ctrl + D` | 즐겨찾기 메뉴 / 관리 창 열기 |
| `Ctrl + H` | 숨김 및 시스템 파일 표시 토글 |
| `Ctrl + U` | 좌/우 패널 경로 교환 |
| `Ctrl + C` | 선택 항목의 전체 경로를 클립보드에 복사 |
| `Alt + Enter` | Windows 파일/폴더 속성 창 열기 |

---

## Project Structure

```text
starCmd/
├── Cargo.toml                  # 크레이트 의존성 및 릴리스 프로파일 (opt-level=3, fat LTO, strip)
├── build.rs                    # Pure-Rust COFF .rsrc 빌더 (아이콘·버전정보·UAC 매니페스트 내장, windres 불필요)
├── starCmd.exe.manifest        # UAC asInvoker, Win10/11 호환, ComCtl32 v6, PerMonitorV2 DPI, longPathAware
├── starCmd.png                 # README 로고 이미지
├── starCmd_icon.png            # 원본 투명 PNG 아이콘
├── assets/
│   └── starCmd.ico             # 멀티 해상도 RGBA 아이콘 (16~256px, starCmd.exe에 내장)
└── src/
    ├── main.rs                 # 진입점, Per-Monitor V2 DPI, COM 및 공용 컨트롤 초기화
    ├── ui.rs                   # 메인 Win32 창, 메뉴 바, 듀얼 패널, 드라이브/탭/F-키 바, 가상 ListView
    ├── dialogs.rs              # 환경 설정, 입력, 진행률, F3 뷰어, Alt+F7 검색 및 즐겨찾기 대화상자
    ├── i18n.rs                 # 제로 오버헤드 정적 다국어 테이블 (KO / EN / JA / ZH + OS 언어 자동 감지)
    ├── zip_vfs.rs              # ZIP 가상 폴더 탐색(일반·트리), CP949/UTF-8 디코딩, F3 미리보기 및 F5 압축 풀기
    ├── shell_menu.rs           # Windows 네이티브 탐색기 우클릭 메뉴 (IContextMenu / 2 / 3)
    ├── fs_engine.rs            # FindFirstFileExW 고속 열거, 트리 열거, 드라이브 조회, 청크 복사/이동/삭제
    ├── worker.rs               # Rayon 병렬 폴더 용량 계산, 병렬 검색 및 비동기 파일 작업 워커
    ├── icons.rs                # 시스템 Small ImageList 및 Zero-I/O 확장자 아이콘 캐시
    ├── model.rs                # FileEntry, TabState, UserSettings, 자연 정렬 및 와일드카드 매처
    ├── config.rs               # 포터블 UTF-8 INI 설정 저장/로드 (실행 파일과 같은 경로 starCmd.ini)
    └── win_util.rs             # UTF-16, 긴 경로, ShellExecute, 클립보드 및 시간/크기 포맷 헬퍼
```

---

## Build from Source

### Prerequisites
- **Windows 10 / 11 (x64)**
- **Rust 1.89+** (`x86_64-pc-windows-gnu` 또는 `x86_64-pc-windows-msvc`)
- 별도의 리소스 컴파일러(`windres` / `rc.exe`) 없이 `build.rs`가 순수 Rust로 Win32 `.rsrc` COFF 객체를 생성해 자동 링크합니다.

### Build & Test

```powershell
# Cargo가 PATH에 없다면 추가
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# 단위 테스트 및 파일 작업 파이프라인 테스트 실행
cargo test

# 단일 실행 파일 릴리스 빌드
cargo build --release
```

빌드 완료 후 `target\release\starCmd.exe`가 생성됩니다.

---

## Security & Windows SmartScreen Note

- **PE 버전 정보 및 UAC 매니페스트 내장**: `starCmd.exe` 내부에 `VS_VERSION_INFO` 등록정보와 `asInvoker` UAC 매니페스트가 포함되어 있어 불필요한 관리자 권한 상승 없이 일반 사용자 권한으로 안전하게 실행됩니다.
- **Windows SmartScreen 경고 안내**: 코드 서명 인증서가 없는 오픈소스/자체 빌드 실행 파일은 Windows 11 최초 실행 시 *"Windows의 PC 보호"* 경고가 표시될 수 있습니다. 직접 소스에서 빌드하거나 공식 릴리즈에서 다운로드한 경우 **`추가 정보` → `실행`** 으로 실행할 수 있으며, 정식 배포 시에는 Authenticode 코드 서명(`signtool`)을 권장합니다.

---

## License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.
