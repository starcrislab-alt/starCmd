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
| **배포 형태 / 크기** | 단일 포터블 실행 파일 (`~1.03 MB` / `1,076,224 bytes`) |
| **필수 런타임** | 없음 (추가 DLL, WebView2, .NET, VC++ 재배포 패키지 불필요) |
| **SHA-256 (`v0.1.0`)** | `031cf3777ec89239e5825a8acb7e086b3634fc3f217174c0345524ffcb94f9f6` |

> **사용 안내**
> - **즉시 실행 & 포터블 설정**: 다운로드한 `starCmd.exe`를 원하는 폴더에 두고 더블클릭하면 바로 실행됩니다. 모든 설정, 탭, 창 크기, 즐겨찾기는 실행 파일과 같은 폴더의 `starCmd.ini`에 자동 저장됩니다.
> - **무결성 확인 (PowerShell)**: `Get-FileHash .\starCmd.exe -Algorithm SHA256`
> - **Windows SmartScreen**: 최초 실행 시 경고가 표시되면 [`추가 정보` → `실행`](#security--windows-smartscreen-note)을 선택해 실행할 수 있습니다.

---

## Overview

**starCmd**는 Windows 10/11 환경에서 **가장 빠른 실행 속도와 쾌적한 파일·폴더 관리**를 위해 Rust와 순수 Win32 API로 개발된 독립 실행형 Total Commander 스타일 듀얼 패널 파일 관리자입니다.  
Electron, WebView2, Qt/GTK 같은 무거운 런타임 없이 **단일 `.exe` 파일(~1.00 MB)** 만으로 즉시 실행되며, 멀티 해상도 아이콘, 버전 등록정보, Per-Monitor V2 DPI 및 ComCtl32 v6 매니페스트가 실행 파일 내부에 내장되어 있습니다.

---

## Features

### 듀얼 패널 & 고급 멀티 탭 관리
- **좌/우 분할 듀얼 패널**: 드래그 가능한 중앙 스플리터(더블클릭 시 50:50 초기화), 활성 패널 강조 표시, 좌/우 경로 교환(`Ctrl+U`) 및 동일 경로 동기화 지원
- **강력한 탭 관리**:
  - 탭 추가(`Ctrl+T` / `+` 버튼 / 빈 탭 바 더블클릭), 닫기(`Ctrl+W` / `×` / 휠 클릭), 전환(`Ctrl+Tab` / `Ctrl+Shift+Tab`), 복제, 이름 변경, 다른 탭 모두 닫기
  - **탭 잠금 (Lock)**: 중요한 작업 폴더 탭을 잠가 실수로 닫히는 것을 방지하며, 잠긴 탭을 더블클릭하거나 우클릭 메뉴로 원래 홈 폴더로 즉시 복귀
  - **비활성 탭 Lazy Load**: 시작 시 활성 좌/우 탭만 즉시 로드하고 나머지 탭은 클릭 시 로드하여 다수의 탭이 있어도 시작 속도 유지
- **파일 리스트 3가지 보기 방식 (`Ctrl+1` / `Ctrl+2` / `Ctrl+3` 또는 패널별 버튼)**:
  - **이름만 표기 (`Ctrl+1`)**: 작은 아이콘과 파일명을 여러 열(셀)로 촘촘하게 나열 (`LV_VIEW_LIST`)
  - **리스트 표시 (`Ctrl+2`, 기본값)**: 5개 컬럼 자세히 보기 (`이름`, `확장자`, `크기`, `수정일시`, `속성`)
  - **썸네일 보기 (`Ctrl+3`)**: 네이티브 GDI+ 백그라운드 병렬 디코딩으로 이미지 파일(PNG, JPG, BMP, GIF, ICO, TIFF)을 96×96 미리보기 카드로 표시하고, 폴더/일반 파일은 큰 시스템 아이콘으로 깔끔하게 표시
- **양쪽 패널 & 선택한 탭 전용 드라이브·용량 표시 (기본: 양쪽 모드)**:
  - 좌/우 패널 각각의 탭 바 바로 아래에 드라이브 버튼, 여유 공간, 트리 보기, 용량 계산, 보기 방식 전환 바를 표시하며, **현재 선택한 탭에서만 독립적으로 적용·표시**됩니다.

### 하위 폴더 트리 보기 & 선택 탭 전용 용량 계산
- **필요 시 펼치는 트리 보기 (`트리` 토글)**:
  - 트리 보기를 켜도 하위 폴더를 미리 열어두지 않고 모두 **접힌 상태(`▸`)**로 0ms 즉시 표시합니다.
  - 사용자가 원하는 폴더만 `Enter`, 더블클릭, `→`, `←` 키로 자유롭게 펼치고 접을 수 있으며, 모든 컬럼과 파일 작업(`F3`~`F8`)이 그대로 유지됩니다.
- **선택한 탭 전용 용량 계산 (`용량` 토글)**:
  - 전역이 아닌 **현재 선택한 탭에서만 독립적으로 동작·표시**됩니다(다른 탭이나 반대편 패널에 영향 없음).
  - **OFF (기본값)**: 추가 디스크 탐색 없이 `<DIR>`로 즉시 표시
  - **ON**: 현재 선택한 탭의 표시 중인 폴더(트리 모드에서 펼친 하위 폴더 포함)의 용량을 `rayon` 멀티스레드로 병렬 계산하여 `크기` 컬럼에 실시간 표시

### 초고속 엔진 & 내장 생산성 도구
- **네이티브 Win32 고속 파일 열거**: `FindFirstFileExW` (`FindExInfoBasic` + `FIND_FIRST_EX_LARGE_FETCH`)로 8.3 짧은 이름 조회를 생략하고 `\\?\` 긴 경로를 안전하게 처리
- **0ms 가상 렌더링**: `LVS_OWNERDATA` 가상 리스트뷰 + `LVS_EX_DOUBLEBUFFER` + 메모리 DC 더블 버퍼링 + Zero-I/O 시스템 아이콘 캐시(`SHGetFileInfoW` + `SHGFI_USEFILEATTRIBUTES`)
- **비동기 파일 작업**: Win32 `CopyFileExW` 커널 가속 복사, 동일 드라이브 O(1) 즉시 이동, 휴지통(`SHFileOperationW`) 및 영구 삭제, 취소 가능한 실시간 진행률 창 제공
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

## 전체 기능 안내 (Complete Feature Guide)

### 1. 화면 구성 한눈에 보기
```text
┌──────────────────────────────────────────────────────────────────────┐
│ 상단 메뉴 바: 파일(F) | 탭(T) | 보기(V) | 즐겨찾기(B) | 설정(S) | 도움말(H) │
├──────────────────────────────────────────────────────────────────────┤
│ 상단 툴바   : [C:] [D:] ... | [트리 보기] [용량 계산] | 드라이브 여유 공간 │
├──────────────────────────────────┬───────────────────────────────────┤
│ (양쪽 모드 시) 좌측 드라이브 바    │ (양쪽 모드 시) 우측 드라이브 바     │
│ 좌측 탭 바 [탭1] [탭2] [+]        │ 우측 탭 바 [탭1] [+]               │
│ [◀][▶][▲][★] 주소창 (직접 입력)   │ [◀][▶][▲][★] 주소창 (직접 입력)    │
│ 가상 파일 목록 (이름/확장자/크기  │ 가상 파일 목록 (이름/확장자/크기   │
│  /수정일시/속성)                  │  /수정일시/속성)                   │
│ 필터: [_____________________] [×] │ 필터: [_____________________] [×]  │
│ 좌측 상태 바 (선택/전체 통계)      │ 우측 상태 바 (선택/전체 통계)       │
├──────────────────────────────────┴───────────────────────────────────┤
│ 하단 F-키 바: [F3 보기] [F4 편집] [F5 복사] [F6 이동] [F7 새폴더] ... │
└──────────────────────────────────────────────────────────────────────┘
```
- **활성 패널 구분**: 현재 작업 중인 패널은 주소창 상단과 활성 탭에 파란색 강조선이 표시됩니다. `Tab` 키 또는 마우스 클릭으로 좌/우 패널을 즉시 전환합니다.
- **중앙 스플리터**: 마우스로 드래그해 좌/우 패널 비율을 자유롭게 조절할 수 있으며, **더블클릭하면 50:50으로 초기화**됩니다.
- **하단 F-키 바**: 8개 버튼(`F3 보기`, `F4 편집`, `F5 복사`, `F6 이동`, `F7 새폴더`, `F8 삭제`, `Alt+F7 검색`, `Ctrl+T 새탭`)은 단축키뿐 아니라 마우스 클릭으로도 바로 실행됩니다.

### 2. 상단 메뉴별 기능 안내
| 메뉴 | 제공 기능 |
| --- | --- |
| **파일 (`F`)** | 파일 보기(`F3`), 편집(`F4`), 복사 / 압축 풀기(`F5`), 이동(`F6`), 이름 변경(`Shift+F6`), 새 폴더(`F7`), 휴지통으로 삭제(`F8`), 영구 삭제(`Shift+F8`), 하위 폴더 병렬 검색(`Alt+F7`), 종료(`Alt+F4`) |
| **탭 (`T`)** | 새 탭 열기(`Ctrl+T`), 현재 탭 닫기(`Ctrl+W`), 현재 탭 잠금/해제, 다른 탭 모두 닫기 |
| **보기 (`V`)** | 이름만 보기(`Ctrl+1`), 리스트 표시(`Ctrl+2`), 썸네일 보기(`Ctrl+3`), 트리 보기(폴더 계층), 용량 계산(선택한 탭), 숨김/시스템 파일 표시(`Ctrl+H`), 좌/우 패널 교환(`Ctrl+U`), 반대편 패널 동일 경로로, 새로고침(`F2`) |
| **즐겨찾기 (`B`)** | 현재 폴더 즐겨찾기 추가, 즐겨찾기 관리(`Ctrl+D`), 등록된 즐겨찾기 목록 바로 이동(추가/삭제 시 자동 갱신) |
| **설정 (`S`)** | 환경 설정 대화상자, 드라이브 버튼 위치(`한쪽 공용` / `양쪽 개별`), 우클릭 메뉴(`프로그램 메뉴` / `Windows 기본 메뉴`), 언어(`시스템 자동` / `한국어` / `English` / `日本語` / `中文简体`), `starCmd.ini` 설정 파일 열기 |
| **도움말 (`H`)** | 주요 단축키 안내, `starCmd` 정보(현재 사용 중인 `starCmd.ini` 경로 표시) |

### 3. 기능별 상세 사용 가이드

#### 멀티 탭 & 탭 잠금 (Lock)
- **탭 열기 / 닫기**: `Ctrl+T`, `+` 버튼 클릭, 또는 탭 바 빈 공간 더블클릭으로 현재 경로의 새 탭을 엽니다. `Ctrl+W`, 탭의 `×` 클릭, 또는 탭 휠(중) 클릭으로 닫습니다.
- **탭 우클릭 메뉴**: 새 탭 열기, 현재 탭 복제, **탭 잠금(Lock)**, 잠긴 탭 홈 폴더로 복귀, 탭 이름 변경(사용자 지정 라벨), 반대편 패널에 열기, 이 탭 닫기, 다른 탭 모두 닫기.
- **잠긴 탭 동작**: 잠금 설정 시 주황색 `* ` 접두사와 `L` 배지가 표시되며, 닫기 전 확인 창으로 보호되고 "다른 탭 모두 닫기"에서도 유지됩니다. 잠긴 탭에서 다른 폴더로 이동했더라도 **잠긴 탭을 더블클릭하면 원래 홈 폴더로 즉시 복귀**합니다.
- **세션 자동 저장 및 복원**: 종료 시 좌/우 모든 탭, 잠긴 루트, 커스텀 이름, 정렬 상태, 스플리터 비율, 창 크기가 `starCmd.ini`에 저장되며, 재실행 시 활성 탭 2개만 먼저 로드하고 나머지 탭은 Lazy Load로 빠르게 복원합니다.

#### 하위 폴더 트리 보기 & 선택적 하위 폴더 용량 계산
- **트리 보기 전환**: 툴바의 **`트리 보기`** 버튼(또는 `보기 → 트리 보기`)을 누르면 현재 폴더의 하위 폴더까지 계층적 트리(`▾` / `▸` + 들여쓰기)로 펼쳐 표시합니다.
- **개별 폴더 펼치기 / 접기**: 폴더 행에서 `Enter`, 더블클릭, `→`(펼치기), `←`(접기)로 원하는 하위 폴더만 자유롭게 열고 닫을 수 있습니다. 트리 내 특정 폴더를 기준 경로로 이동하려면 우클릭 후 **"이 폴더로 이동"**을 선택합니다.
- **선택적 용량 계산 (`용량 계산` 버튼)**:
  - **OFF (기본값)**: 하위 폴더 용량을 계산하지 않고 `<DIR>`로 즉시 표시해 트리 펼침 속도를 최우선으로 유지합니다.
  - **ON**: 트리 보기에서 펼쳐진 모든 하위 폴더를 포함하여 표시 중인 폴더들의 용량을 `rayon` 멀티스레드로 병렬 계산하고 `크기` 컬럼에 실시간 반영합니다. OFF로 끄면 진행 중인 계산을 취소하고 `<DIR>`로 되돌립니다.

#### ZIP 압축 파일 같은 창 내 탐색
- **가상 폴더처럼 진입**: `.zip` 파일에서 `Enter` 또는 더블클릭(또는 주소창에 `.zip` 경로 입력)하면 외부 압축 프로그램 없이 현재 패널 안에서 ZIP 내부 폴더와 파일을 탐색합니다(컬럼·상태 바에 `[ZIP]` 표시).
- **인메모리 캐시 고속 탐색**: ZIP 진입 시 센트럴 디렉터리와 하위 폴더 용량을 메모리에 1회만 인덱싱(`ZipIndex`)하므로, 이후 ZIP 내부 폴더 이동·정렬·빠른 필터·트리 보기가 디스크 I/O 없이 즉시 동작합니다.
- **파일명 인코딩 자동 대응**: UTF-8뿐만 아니라 한글 Windows에서 생성된 구형 CP949(ANSI) ZIP 파일명도 깨짐 없이 자동 디코딩합니다.
- **ZIP 내부 지원 작업**:
  - `F3`: 디스크에 풀지 않고 메모리로 바로 읽어 내장 텍스트/Hex 뷰어로 미리보기
  - `F5`: 선택한 파일·폴더를 반대편 패널 또는 지정 경로로 즉시 압축 풀기(폴더 구조 유지, Zip Slip 보안 차단)
  - `Enter` / 더블클릭(파일): 임시 폴더(`%TEMP%\starCmd_zip\`)에 해제 후 기본 Windows 앱으로 실행
  - `Backspace` / `[..]`: ZIP 내부 상위 폴더로 이동, ZIP 루트에서는 원래 호스트 폴더로 복귀

#### 파일 작업 · 다중 선택 · 정렬
- **Total Commander 스타일 다중 선택**: `Space`(폴더인 경우 용량 즉시 계산) 또는 `Insert`로 항목을 빨간 강조색으로 마킹하고 커서를 아래로 이동합니다. `Ctrl+A`(전체 선택), `Num +`(와일드카드 패턴 선택), `Num -`(패턴 선택 해제), `Num *`(선택 반전)을 지원합니다.
- **복사 / 이동 / 삭제**: `F5`는 Win32 `CopyFileExW` 커널 가속 복사(메타데이터·수정시각 보존, 취소 가능한 진행률 창), `F6`은 동일 드라이브 O(1) 즉시 이동(타 드라이브 자동 복사 후 삭제), `F8`/`Delete`는 휴지통 이동, `Shift+F8`/`Shift+Delete`는 확인 후 영구 삭제합니다.
- **이름 변경 & 중첩 새 폴더**: `Shift+F6`으로 즉시 이름 변경, `F7`로 단일 폴더 또는 중첩 폴더(`docs\2026\specs`) 한 번에 생성.
- **자연 정렬 & 병렬 정렬**: 컬럼 헤더(`이름`, `확장자`, `크기`, `수정일시`) 클릭 시 오름/내림차순(`▲`/`▼`) 정렬(폴더 우선, `file2` < `file10` 자연 정렬). 항목 2,048개 이상은 멀티코어 병렬 정렬로 자동 전환됩니다.

#### 내장 고속 뷰어 (`F3`) · 빠른 필터 (`Ctrl+S`) · 병렬 검색 (`Alt+F7`)
- **F3 고속 뷰어**: 모델리스 창으로 여러 파일을 동시에 열 수 있으며(최대 1 MiB 즉시 로드), UTF-8 / UTF-16LE / 바이너리를 자동 판별하고 `H` 키 또는 버튼으로 **텍스트 ↔ Hex 덤프**를 전환합니다(`Esc` 닫기).
- **실시간 빠른 필터 (`Ctrl+S`)**: 패널 하단 필터 입력창에 문자열이나 와일드카드(`*.rs`, `*test*`)를 입력하면 현재 목록이 0ms로 즉시 필터링됩니다(`Esc` 또는 `×` 버튼으로 해제).
- **하위 폴더 고속 병렬 검색 (`Alt+F7`)**: 멀티스레드 병렬 탐색으로 파일명 패턴과 파일 내용 텍스트(대소문자 무시 ASCII 및 UTF-8)를 고속 검색하며, 결과 더블클릭 또는 `Enter` 시 활성 패널이 해당 파일 위치로 즉시 이동합니다.

#### 우클릭 메뉴 전환 · 드라이브 바 · 다국어 환경 설정 (`starCmd.ini`)
- **드라이브 버튼 위치**: **한쪽(상단 공용)**과 **양쪽(좌/우 패널 각각 + 개별 여유 공간 표시)**을 설정 창이나 메뉴에서 실시간 전환합니다.
- **마우스 우클릭 메뉴**: **프로그램 메뉴**(열기, 보기, 편집, 복사/압축풀기, 이동, 이름변경, 삭제, 새 탭, 반대편 열기, 경로 복사, 탐색기 열기, 여기서 PowerShell 열기, 폴더 용량 계산, 속성)와 **Windows 기본 우클릭 메뉴**(탐색기 쉘 확장 `IContextMenu` 전체) 중 원하는 방식을 선택합니다.
- **다국어 지원**: 최초 실행 시 Windows OS 언어를 자동 감지(`language=auto`)하며, **`설정 → 언어`** 메뉴나 환경 설정 창에서 **한국어 · English · 日本語 · 中文简体**를 재시작 없이 즉시 전환합니다.

---

## Performance

릴리즈 빌드(`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) 기준 실측치입니다.

| Metric | Result |
| --- | --- |
| **Binary Size** (`starCmd.exe`, 7종 멀티 해상도 아이콘 + 매니페스트 + 버전 정보) | **~1.03 MB** (`1,076,224 bytes`) |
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
drive_bar_mode=both          ; both (양쪽 패널) | single (한쪽 공용)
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
| `Ctrl + 1` / `2` / `3` | 보기 방식 전환: 이름만(여러 셀) / 리스트 표시 / 썸네일 보기 |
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
    ├── thumb.rs                # 동적 GDI+ 96x96 병렬 이미지 썸네일 엔진 및 큰 아이콘 타일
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
