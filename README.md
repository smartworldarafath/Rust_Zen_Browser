# Zen-RS (`v0.3.0`)

A lightweight, pure-Rust (`#![forbid(unsafe_code)]`) Windows browser inspired by [Zen Browser](https://github.com/zen-browser/desktop), built with **Windows WebView2** (`wry` + `tao`), **Zen OKLab 12-stop workspace gradients**, and **`adblock-rust`** privacy shields.

> **Architecture Note:** Zen-RS recreates Zen Browser's Windows look, vertical workspace workflow, animations, and privacy model in pure Rust + HTML/CSS/JS chrome on top of the system Microsoft Edge WebView2 Runtime rather than embedding Mozilla Gecko C++ (~30M+ LOC).

---

## Features

- **Frameless Windows 11 Chrome & Slim 32px Top Strip:** Custom gradient-matched top strip (`32px`) with window drag/double-click maximize, 8-edge window resizing, procedural concentric Zen taskbar icon, monochrome Fluent controls, and native-styled Windows 11 caption buttons (`─`, `□`, `×`).
- **Zen Windows UI & Frosted Glass Sidebar (`242px` / `54px` Compact):** Translucent glass surfaces, custom thin scrollbars, crisp monochrome thin-stroke inline SVGs, clean domain-on-blur URL bar, and live digital clock on the calm minimalist New Tab page.
- **Browser Settings (`zen-rs://settings`, `Ctrl+,`):** Accessible via gear icons in both the top strip and sidebar footer—two-column sticky-nav Settings page with animated `.zen-toggle` switches for default search engine, homepage URL, Compact Mode, Ambient Grain, workspace management, Privacy & Shields toggles, and profile reset.
- **Zen OKLab Theme Studio (`zen-rs://theme`):** 12-stop perceptual OKLab color-space interpolation ported from Zen's `ZenGradientGenerator`, 6 curated presets (`Zen Midnight`, `Zen Paper Light`, etc.), custom angle/two-stop picker, and adjustable SVG fractal-noise ambient grain (`0–100%`).
- **Vertical Tabs, Workspaces & Collapsible Tab Folders:** Isolated vertical tab groups (`Personal`, `Work`, `Research`, plus custom workspaces) persisted to `%APPDATA%\zen-rs\state.json`, collapsible Tab Folders (`+ Folder`), and icon-only frosted Essentials squircles with real website favicons.
- **Split View (`Ctrl+Alt+S`):** Side-by-side non-overlapping WebView2 panes with active pane indicator (`L | R`), pane swapping (`⇄`), and quick unsplit (`×`).
- **Zen-Style Animations & Toasts:** `cubic-bezier(0.2, 0.8, 0.2, 1)` transitions, URL bar loading shimmer (`zen-progress-bar-long-load`), tab loading pulse (`zen-progress-bar-pulse`), workspace icon spring bounce (`zen-swipe-add-icon-jump`), URL search focus glow, and slide-up `#zen-urlbar-notification` feedback toasts.
- **Live Command Search Dropdown (`Ctrl+L` / `Ctrl+K`):** Instant filtering across open tabs, bookmarks, recent history, and quick Zen commands with keyboard navigation.
- **Private Tabs (`Ctrl+Shift+P`), Find-in-Page (`Ctrl+F`), Zoom & DevTools (`F12`):** Isolated incognito WebView2 sessions (no history saved), inline animated Find bar, per-tab zoom (`50%–200%`), and built-in Chromium DevTools.
- **Zen Shields (`zen-rs://shields`):** Powered by `adblock` (`adblock-rust` `0.13`) with built-in filter rules, optional custom `%APPDATA%\zen-rs\filters.txt`, cosmetic element hiding, tracking parameter stripping (`utm_*`, `fbclid`, `gclid`, `msclkid`, etc.), automatic HTTP→HTTPS upgrade, and per-site overrides.

---

## Download (Windows x64)

Grab the latest binary or portable archive from **[GitHub Releases](../../releases)**:

- `zen-rs-v0.3.0-windows-x64.exe` — Standalone executable
- `zen-rs-v0.3.0-windows-x64.zip` — Portable archive (`zen-rs.exe`, `README.md`, `LICENSE`)
- `SHA256SUMS.txt` — SHA-256 verification checksums

> **Prerequisite:** Windows 10/11 with Microsoft Edge WebView2 Runtime installed (pre-installed on modern Windows 11 systems).

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+L` / `Ctrl+K` | Focus URL bar & open Command Search dropdown |
| `Ctrl+T` / `Ctrl+W` | Open new tab / Close active tab |
| `Ctrl+Shift+P` | Open new Private (incognito) tab |
| `Ctrl+Alt+S` | Toggle Split View |
| `Ctrl+Alt+C` | Toggle Compact Sidebar Mode |
| `Ctrl+F` | Toggle Find in Page bar |
| `Ctrl+Shift+C` | Copy active URL to clipboard |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom In / Zoom Out / Reset Zoom |
| `Ctrl+R` / `F5` | Reload active page |
| `Ctrl+,` | Open Browser Settings (`zen-rs://settings`) |
| `Alt+Left` / `Alt+Right` | Navigate Back / Forward |
| `F12` | Open WebView2 DevTools |

---

## Building & Running from Source

Requires Rust toolchain (`stable-x86_64-pc-windows-msvc`) and Visual Studio Build Tools / Windows SDK:

```powershell
git clone https://github.com/smartworldarafath/Rust_Zen_Browser.git
cd Rust_Zen_Browser
cargo test
cargo build --release
.\target\release\zen-rs.exe
```

### CLI Utilities

```powershell
.\target\release\zen-rs.exe --version
.\target\release\zen-rs.exe --smoke-test
.\target\release\zen-rs.exe --gradient-css 9,9,29 21,9,28
.\target\release\zen-rs.exe --check-url "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"
```

---

## Project Structure

- `src/main.rs` — CLI entrypoint, `--smoke-test`, `--check-url`, `--gradient-css`
- `src/browser.rs` — Frameless `tao` window + non-overlapping `wry` child WebView2 orchestrator & IPC dispatcher
- `src/ui.rs` — Seamless `top_bar_html()`, animated `sidebar_html()`, internal `zen-rs://*` pages, and `content_guard_script`
- `src/gradient.rs` — Ported Zen 12-stop OKLab color-space gradient math & theme presets
- `src/workspace.rs` — Persisted workspaces, folders, essentials, bookmarks, history, and site overrides (`state.json`)
- `src/shields.rs` — `adblock-rust` filter engine, cosmetic selector extraction, tracking-param stripper, and HTTPS upgrader
- `src/icon.rs` — Procedural 32×32 RGBA Zen emblem icon generator
- `tests/cli_tests.rs` — CLI integration tests

## License

See [LICENSE](LICENSE) for license details.
