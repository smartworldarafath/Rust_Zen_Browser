<div align="center">

<img src="assets/app_icon.svg" width="112" alt="Zen-RS" />

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/badges/title-dark.svg" />
    <img src="assets/badges/title-light.svg" alt="Zen-RS" />
  </picture>
</h1>

<a href="#overview"><img src="assets/badges/badge-zen.svg" alt="Zen UI Windows 11" /></a>
<a href="#how-every-feature-works--verification"><img src="assets/badges/badge-rust.svg" alt="Pure Rust Forbid Unsafe" /></a>
<a href="#compatibility-and-limits"><img src="assets/badges/badge-windows.svg" alt="Windows 10 &amp; 11 x64" /></a>
<a href="#how-every-feature-works--verification"><img src="assets/badges/badge-shields.svg" alt="Adblock Rust Shields" /></a>
<a href="https://github.com/smartworldarafath/Rust_Zen_Browser/releases/tag/v0.3.0"><img src="assets/badges/badge-release.svg" alt="Release v0.3.0" /></a>

</div>

<br />

<img src="assets/banner-overview.svg" alt="Zen-RS Windows 11 pure-Rust browser overview" width="100%" />

<br />

<p align="center">
  <a href="https://github.com/smartworldarafath/Rust_Zen_Browser/releases"><img src="https://img.shields.io/github/downloads/smartworldarafath/Rust_Zen_Browser/total?style=for-the-badge&logo=github&color=0ea5e9&label=Downloads" alt="Total Downloads" /></a>
  <a href="https://github.com/smartworldarafath/Rust_Zen_Browser/releases/tag/v0.3.0"><img src="https://img.shields.io/github/v/release/smartworldarafath/Rust_Zen_Browser?style=for-the-badge&logo=github&color=f76f53&label=Release" alt="Latest Release" /></a>
  <a href="https://github.com/smartworldarafath/Rust_Zen_Browser/watchers"><img src="https://img.shields.io/github/watchers/smartworldarafath/Rust_Zen_Browser?style=for-the-badge&logo=github&color=10b981&label=Watching" alt="Watching" /></a>
</p>

## Overview

**Zen-RS** (`v0.3.0`) brings the **Zen Browser Windows 11** look, vertical workspace workflow, and perceptual **OKLab 12-stop gradient** theming to a lightweight, `#![forbid(unsafe_code)]` pure-Rust desktop browser powered by **Windows Edge WebView2** (`wry 0.58` + `tao 0.38`) and **`adblock-rust`**.

Instead of embedding a massive C++ Gecko fork (~30M+ LOC), Zen-RS pairs a custom frameless Windows 11 Rust shell, slim `32px` top strip, translucent vertical sidebar (`242px` / `54px` compact), collapsible Tab Folders, Split View, Private Tabs, and built-in Privacy Shields directly with the OS-native WebView2 engine—delivering a compact `~5.3 MB` Windows executable.

---

## Highlights

<table>
<tr>
<td width="33%" valign="top">

### Zen Windows 11 UI & Themes
- Frameless Windows 11 chrome with 8-edge resize & native caption controls (`─`, `□`, `×`)
- Slim `32px` gradient top strip, monochrome inline SVGs & custom thin scrollbars
- Ported **OKLab 12-stop** gradient presets, live preview & adjustable SVG noise grain

</td>
<td width="33%" valign="top">

### Workspaces, Split View & Settings
- Isolated vertical Workspaces, persisted **Tab Folders** & frosted Essentials squircles
- Non-overlapping **Split View** (`L | R` indicator, pane swap `⇄`) & `54px` Compact rail
- Two-column **Browser Settings** (`zen-rs://settings`, `Ctrl+,`) with animated `.zen-toggle` switches

</td>
<td width="33%" valign="top">

### Pure-Rust Privacy & Shields
- **`adblock-rust`** network & cosmetic element blocking with per-site toggles
- Automatic `utm_*` / `fbclid` / `gclid` tracking-parameter stripping & HTTPS upgrades
- Isolated **Private Tabs (`Ctrl+Shift+P`)**, Find-in-Page (`Ctrl+F`), Zoom & DevTools (`F12`)

</td>
</tr>
</table>

---

## Status Legend

| Badge | Meaning |
| :--- | :--- |
| <img src="assets/badges/status-working.svg" alt="Working" /> | Implemented cleanly in pure Rust (`#![forbid(unsafe_code)]`) and verified on Windows 11 x64. |
| <img src="assets/badges/status-runtime.svg" alt="WebView2" /> | Powered by Microsoft Edge WebView2 Runtime on Windows 10/11 (strictly non-overlapping child HWNDs). |
| <img src="assets/badges/status-gecko-only.svg" alt="Gecko Only" /> | Exclusive to Mozilla Gecko/Firefox C++ builds (e.g., Firefox XPI extensions or Gecko engine internals). |

---

## How Every Feature Works & Verification

| Feature / Module | Status | How It Works in Zen-RS |
| :--- | :---: | :--- |
| **Frameless Chrome & Slim 32px Top Strip** | <img src="assets/badges/status-working.svg" alt="Working" /> | Uses `tao` undecorated shadow + custom `top_bar_html()` (`drag_window`, 8-edge resize, caption buttons, Find-in-Page, Zoom pill, Split indicator). |
| **Vertical Sidebar, Folders & Essentials** | <img src="assets/badges/status-working.svg" alt="Working" /> | `sidebar_html()` (`242px` / `54px` compact) renders clean domain-on-blur Omnibox, live Command Search, frosted Essentials squircles, and CSS accordion Tab Folders persisted to `%APPDATA%\zen-rs\state.json`. |
| **OKLab Gradients & Zen Animations** | <img src="assets/badges/status-working.svg" alt="Working" /> | `src/gradient.rs` interpolates 12 perceptual OKLab stops; UI uses `cubic-bezier(0.2, 0.8, 0.2, 1)`, loading shimmer (`zen-progress-bar-long-load`), workspace icon bounce, and `#zen-urlbar-notification` toasts. |
| **Split View & Private Tabs** | <img src="assets/badges/status-runtime.svg" alt="WebView2" /> | Computes disjoint `Rect` bounds for side-by-side WebView2 panes with pane swap (`⇄`); Private Tabs use `with_incognito(true)` and skip history persistence. |
| **Browser Settings (`zen-rs://settings`)** | <img src="assets/badges/status-working.svg" alt="Working" /> | Accessible via top strip & sidebar gear buttons or `Ctrl+,`; configures default search engine, homepage, compact rail, grain texture, workspaces, Shields, and profile reset. |
| **Zen Shields (`adblock-rust`)** | <img src="assets/badges/status-working.svg" alt="Working" /> | `src/shields.rs` enforces built-in + optional `%APPDATA%\zen-rs\filters.txt` rules across navigation requests, `fetch`/`XHR`/`sendBeacon` guards, cosmetic CSS, and tracking-param stripping. |
| **Global Shortcuts, Zoom & DevTools** | <img src="assets/badges/status-runtime.svg" alt="WebView2" /> | `content_guard_script` relays `Ctrl+T/W/L/K/F/R`, `Ctrl+,`, `Ctrl+±/0`, `Ctrl+Shift+P/C`, `Ctrl+Alt+C/S`, and `F12` directly from active web pages to Rust IPC. |

---

## Compatibility and Limits

| Scenario / Platform | Status | Technical Reason |
| :--- | :---: | :--- |
| **Windows 10 / 11 (x64)** | <img src="assets/badges/status-runtime.svg" alt="WebView2" /> | Requires Microsoft Edge WebView2 Runtime (built into Windows 11 and automatically present on most Windows 10 systems). |
| **Firefox XPI Extensions / Gecko Mods** | <img src="assets/badges/status-gecko-only.svg" alt="Gecko Only" /> | Zen-RS renders web pages using Windows WebView2 rather than embedding Mozilla Firefox/Gecko C++ internals (`omni.ja` / WebExtension APIs). |
| **macOS / Linux Desktop** | <img src="assets/badges/status-gecko-only.svg" alt="Gecko Only" /> | Current release builds target `x86_64-pc-windows-msvc` and Windows-specific `tao` window shadow/caption polish. |

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+L` / `Ctrl+K` | Focus URL bar & open Command Search dropdown |
| `Ctrl+T` / `Ctrl+W` | Open new tab / Close active tab |
| `Ctrl+Shift+P` | Open new Private (incognito) tab |
| `Ctrl+Alt+S` | Toggle Split View |
| `Ctrl+Alt+C` | Toggle Compact Sidebar Mode (`54px` rail) |
| `Ctrl+,` | Open Browser Settings (`zen-rs://settings`) |
| `Ctrl+F` | Toggle Find in Page bar |
| `Ctrl+Shift+C` | Copy active URL to clipboard |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom In / Zoom Out / Reset Zoom |
| `Ctrl+R` / `F5` · `Alt+Left/Right` · `F12` | Reload · Back/Forward · Open DevTools |

---

## Setup and Installation

1. Download **`zen-rs-v0.3.0-windows-x64.exe`** (`5.35 MB`) or **`zen-rs-v0.3.0-windows-x64.zip`** (plus **`SHA256SUMS.txt`**) from the **[v0.3.0 Release](https://github.com/smartworldarafath/Rust_Zen_Browser/releases/tag/v0.3.0)**.
2. Run `zen-rs-v0.3.0-windows-x64.exe` directly on Windows 10/11 (portable, no installer bloat).
3. To rebuild locally from source (`stable-x86_64-pc-windows-msvc` + VS Build Tools):
   ```powershell
   git clone https://github.com/smartworldarafath/Rust_Zen_Browser.git
   cd Rust_Zen_Browser
   cargo test
   cargo build --release
   .\target\release\zen-rs.exe --smoke-test
   .\target\release\zen-rs.exe
   ```

## License

See [LICENSE](LICENSE) for license details.
