use crate::gradient::{generate_css_gradient, preset_themes, WorkspaceTheme};
use crate::shields::{host_of, RecentBlock, ShieldsEngine};
use crate::workspace::ZenState;

pub const SIDEBAR_EXPANDED_WIDTH: f64 = 264.0;
pub const SIDEBAR_COMPACT_WIDTH: f64 = 58.0;
pub const TOP_BAR_HEIGHT: f64 = 38.0;
pub const SPLIT_GAP: f64 = 4.0;

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn favicon_img_tag(url: &str, fallback_char: &str, size: usize) -> String {
    let letter = escape_html(fallback_char);
    if url.starts_with("zen-rs://") {
        let glyph = match url {
            "zen-rs://theme" => "✦",
            "zen-rs://shields" => "🛡",
            "zen-rs://bookmarks" => "★",
            "zen-rs://history" => "↺",
            _ => "◎",
        };
        return format!(
            r#"<span style="width:{size}px;height:{size}px;border-radius:6px;background:rgba(247,111,83,0.18);color:#f76f53;display:inline-flex;align-items:center;justify-content:center;font-size:12px;font-weight:700;flex-shrink:0;">{glyph}</span>"#
        );
    }
    if let Some(host) = host_of(url) {
        let h_esc = escape_html(&host);
        return format!(
            r#"<span style="width:{size}px;height:{size}px;border-radius:6px;background:rgba(255,255,255,0.08);display:inline-flex;align-items:center;justify-content:center;overflow:hidden;flex-shrink:0;position:relative;"><img src="https://www.google.com/s2/favicons?domain={h_esc}&sz=64" width="{img_sz}" height="{img_sz}" alt="" style="object-fit:contain;border-radius:3px;" onerror="this.style.display='none';this.nextElementSibling.style.display='flex';" /><span style="display:none;width:100%;height:100%;align-items:center;justify-content:center;font-size:11px;font-weight:700;">{letter}</span></span>"#,
            img_sz = size.saturating_sub(4).max(14),
        );
    }
    format!(
        r#"<span style="width:{size}px;height:{size}px;border-radius:6px;background:rgba(255,255,255,0.08);display:inline-flex;align-items:center;justify-content:center;font-size:11px;font-weight:700;flex-shrink:0;">{letter}</span>"#
    )
}

pub fn top_bar_html() -> &'static str {
    r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  :root {
    --zen-gradient: linear-gradient(-30deg, rgb(9, 9, 29) 0%, rgb(21, 9, 28) 100%);
    --zen-grain: 0.14;
    --zen-text: rgba(255, 255, 255, 0.92);
    --zen-muted: rgba(255, 255, 255, 0.60);
    --zen-hover: rgba(255, 255, 255, 0.11);
    --zen-active: rgba(255, 255, 255, 0.17);
    --zen-border: rgba(255, 255, 255, 0.11);
    --zen-accent: #f76f53;
    --zen-private: #a855f7;
    --zen-ease: cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  * { box-sizing: border-box; user-select: none; }
  html, body {
    margin: 0; padding: 0; width: 100%; height: 100%; overflow: hidden;
    background: #101014; color: var(--zen-text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 12.5px;
  }
  body.light {
    --zen-text: rgba(18, 18, 22, 0.92);
    --zen-muted: rgba(18, 18, 22, 0.62);
    --zen-hover: rgba(0, 0, 0, 0.08);
    --zen-active: rgba(0, 0, 0, 0.14);
    --zen-border: rgba(0, 0, 0, 0.12);
    background: #f4f4f6;
  }

  .resize-edge { position: fixed; z-index: 90; }
  .resize-n { top: 0; left: 0; right: 8px; height: 4px; cursor: ns-resize; }
  .resize-e { top: 8px; right: 0; bottom: 0; width: 4px; cursor: ew-resize; }
  .resize-ne { top: 0; right: 0; width: 8px; height: 8px; cursor: nesw-resize; }

  .topbar {
    position: relative; width: 100%; height: 100%;
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 0 0 0 10px;
    background: var(--zen-gradient);
    border-bottom: 1px solid var(--zen-border);
  }
  .topbar::before {
    content: ""; position: absolute; inset: 0; pointer-events: none;
    opacity: var(--zen-grain);
    background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 180 180' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E");
  }
  .topbar > * { position: relative; z-index: 1; }

  .drag-region {
    flex: 1; min-width: 0; height: 100%;
    display: flex; align-items: center; gap: 8px;
    cursor: default;
  }
  .tab-chip {
    display: flex; align-items: center; gap: 7px; min-width: 0; max-width: 480px;
    padding: 4px 10px; border-radius: 8px;
    background: rgba(255, 255, 255, 0.06); border: 1px solid var(--zen-border);
    transition: background 0.2s var(--zen-ease), border-color 0.2s var(--zen-ease);
  }
  body.light .tab-chip { background: rgba(255, 255, 255, 0.52); }
  .fav-wrap {
    width: 16px; height: 16px; border-radius: 4px; overflow: hidden;
    display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
    background: rgba(255,255,255,0.08);
  }
  .fav-wrap img { width: 14px; height: 14px; object-fit: contain; }
  .fav-fallback { font-size: 10px; font-weight: 700; color: var(--zen-text); }
  .load-pulse {
    width: 7px; height: 7px; border-radius: 50%; background: var(--zen-accent);
    flex-shrink: 0; display: none;
    animation: zen-progress-bar-pulse 1.1s ease-in-out infinite;
  }
  .load-pulse.on { display: inline-block; }
  .page-title {
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-weight: 500; font-size: 12px; color: var(--zen-text);
  }
  .private-badge {
    font-size: 10px; font-weight: 700; padding: 1px 6px; border-radius: 999px;
    background: rgba(168, 85, 247, 0.24); color: #e9d5ff; border: 1px solid rgba(168, 85, 247, 0.48);
    flex-shrink: 0; display: none;
  }
  body.light .private-badge { color: #6b21a8; }
  .private-badge.on { display: inline-flex; }

  .split-pill {
    display: none; align-items: center; gap: 4px;
    padding: 3px 7px; border-radius: 999px;
    background: rgba(247, 111, 83, 0.16); border: 1px solid rgba(247, 111, 83, 0.42);
    font-size: 11px; font-weight: 600; color: var(--zen-text);
    animation: zen-dialog-fade-in 0.22s var(--zen-ease);
  }
  .split-pill.on { display: inline-flex; }
  .split-pane-tag { padding: 1px 5px; border-radius: 4px; opacity: 0.65; }
  .split-pane-tag.active { background: var(--zen-accent); color: #fff; opacity: 1; }

  .right-tools {
    display: flex; align-items: center; gap: 4px; height: 100%;
  }

  .find-bar {
    display: none; align-items: center; gap: 4px;
    height: 26px; padding: 0 6px; border-radius: 8px;
    background: rgba(0, 0, 0, 0.34); border: 1px solid var(--zen-accent);
    animation: zen-dialog-fade-in 0.18s var(--zen-ease);
  }
  body.light .find-bar { background: rgba(255, 255, 255, 0.85); }
  .find-bar.open { display: flex; }
  .find-input {
    width: 138px; border: none; outline: none; background: transparent;
    color: var(--zen-text); font-size: 12px; font-family: inherit; user-select: text;
  }

  .zoom-pill {
    display: none; align-items: center; gap: 2px;
    height: 24px; padding: 0 4px; border-radius: 7px;
    background: var(--zen-hover); border: 1px solid var(--zen-border);
    font-size: 11px; color: var(--zen-muted);
  }
  .zoom-pill.on { display: inline-flex; }

  .tool-btn {
    width: 26px; height: 26px; border: none; border-radius: 7px;
    background: transparent; color: var(--zen-muted); cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center; padding: 0;
    transition: background 0.18s var(--zen-ease), color 0.18s var(--zen-ease), transform 0.15s var(--zen-ease);
  }
  .tool-btn:hover { background: var(--zen-hover); color: var(--zen-text); }
  .tool-btn:active { transform: scale(0.93); }
  .mini-pill-btn {
    border: none; background: transparent; color: var(--zen-text); cursor: pointer;
    border-radius: 5px; padding: 1px 5px; font-size: 11px; font-weight: 600;
  }
  .mini-pill-btn:hover { background: var(--zen-hover); }

  .win-controls {
    display: flex; align-items: stretch; height: 100%; margin-left: 4px;
  }
  .win-btn {
    width: 44px; height: 100%; border: none; background: transparent;
    color: var(--zen-text); cursor: pointer;
    display: inline-flex; align-items: center; justify-content: center;
    transition: background 0.15s ease, color 0.15s ease;
  }
  .win-btn:hover { background: var(--zen-hover); }
  .win-btn.close:hover { background: #c42b1c; color: #ffffff; }

  @keyframes zen-progress-bar-pulse {
    0%, 100% { transform: scale(0.85); opacity: 0.55; }
    50% { transform: scale(1.25); opacity: 1; }
  }
  @keyframes zen-dialog-fade-in {
    from { opacity: 0; transform: translateY(-6px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>
</head>
<body>
<div class="resize-edge resize-n" data-dir="North"></div>
<div class="resize-edge resize-e" data-dir="East"></div>
<div class="resize-edge resize-ne" data-dir="NorthEast"></div>

<div class="topbar">
  <div class="drag-region" id="dragRegion">
    <div class="tab-chip" id="tabChip">
      <span class="load-pulse" id="loadPulse"></span>
      <span class="fav-wrap" id="favWrap"></span>
      <span class="page-title" id="pageTitle">New Tab</span>
      <span class="private-badge" id="privateBadge">Private</span>
    </div>

    <div class="split-pill" id="splitPill">
      <span class="split-pane-tag" id="splitL">L</span>
      <span style="opacity:0.45;">|</span>
      <span class="split-pane-tag" id="splitR">R</span>
      <button class="mini-pill-btn" id="swapSplitBtn" title="Swap Split Panes">⇄</button>
      <button class="mini-pill-btn" id="unsplitBtn" title="Exit Split View (Ctrl+Alt+S)">×</button>
    </div>
  </div>

  <div class="right-tools">
    <div class="find-bar" id="findBar">
      <input class="find-input" id="findInput" type="text" placeholder="Find in page..." />
      <button class="mini-pill-btn" id="findPrevBtn" title="Previous (Shift+Enter)">↑</button>
      <button class="mini-pill-btn" id="findNextBtn" title="Next (Enter)">↓</button>
      <button class="mini-pill-btn" id="findCloseBtn" title="Close (Esc)">×</button>
    </div>

    <div class="zoom-pill" id="zoomPill">
      <button class="mini-pill-btn" id="zoomOutBtn" title="Zoom Out (Ctrl+-)">−</button>
      <button class="mini-pill-btn" id="zoomResetBtn" title="Reset Zoom (Ctrl+0)"><span id="zoomPct">100%</span></button>
      <button class="mini-pill-btn" id="zoomInBtn" title="Zoom In (Ctrl+=)">+</button>
    </div>

    <button class="tool-btn" id="findBtn" title="Find in Page (Ctrl+F)" aria-label="Find">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/></svg>
    </button>
    <button class="tool-btn" id="copyUrlBtn" title="Copy URL (Ctrl+Shift+C)" aria-label="Copy URL">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>
    </button>
    <button class="tool-btn" id="devtoolsBtn" title="Developer Tools (F12)" aria-label="DevTools">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
    </button>

    <div class="win-controls">
      <button class="win-btn" id="minBtn" title="Minimize" aria-label="Minimize">
        <svg width="11" height="11" viewBox="0 0 12 12" stroke="currentColor" stroke-width="1.2"><line x1="1" y1="6" x2="11" y2="6"/></svg>
      </button>
      <button class="win-btn" id="maxBtn" title="Maximize" aria-label="Maximize">
        <svg id="maxIcon" width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2"><rect x="1.5" y="1.5" width="9" height="9" rx="1"/></svg>
      </button>
      <button class="win-btn close" id="closeBtn" title="Close" aria-label="Close">
        <svg width="11" height="11" viewBox="0 0 12 12" stroke="currentColor" stroke-width="1.3"><line x1="2" y1="2" x2="10" y2="10"/><line x1="10" y1="2" x2="2" y2="10"/></svg>
      </button>
    </div>
  </div>
</div>

<script>
  const send = (msg) => {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  };

  for (const edge of document.querySelectorAll('.resize-edge')) {
    edge.addEventListener('mousedown', (e) => {
      if (e.button === 0) {
        e.preventDefault();
        send({ type: 'drag_resize', direction: edge.dataset.dir });
      }
    });
  }

  const dragRegion = document.getElementById('dragRegion');
  dragRegion.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || e.target.closest('button')) return;
    if (e.detail === 2) {
      send({ type: 'toggle_maximize' });
    } else {
      send({ type: 'drag_window' });
    }
  });

  document.getElementById('swapSplitBtn').onclick = () => send({ type: 'swap_split' });
  document.getElementById('unsplitBtn').onclick = () => send({ type: 'toggle_split' });
  document.getElementById('zoomOutBtn').onclick = () => send({ type: 'zoom_out' });
  document.getElementById('zoomResetBtn').onclick = () => send({ type: 'zoom_reset' });
  document.getElementById('zoomInBtn').onclick = () => send({ type: 'zoom_in' });
  document.getElementById('copyUrlBtn').onclick = () => send({ type: 'copy_active_url' });
  document.getElementById('devtoolsBtn').onclick = () => send({ type: 'open_devtools' });
  document.getElementById('minBtn').onclick = () => send({ type: 'minimize_window' });
  document.getElementById('maxBtn').onclick = () => send({ type: 'toggle_maximize' });
  document.getElementById('closeBtn').onclick = () => send({ type: 'close_window' });

  const findBar = document.getElementById('findBar');
  const findInput = document.getElementById('findInput');
  window.__toggleFindBar = (forceOpen) => {
    const open = typeof forceOpen === 'boolean' ? forceOpen : !findBar.classList.contains('open');
    findBar.classList.toggle('open', open);
    if (open) {
      findInput.focus();
      findInput.select();
    } else {
      findInput.blur();
    }
  };
  document.getElementById('findBtn').onclick = () => window.__toggleFindBar();
  document.getElementById('findCloseBtn').onclick = () => window.__toggleFindBar(false);
  document.getElementById('findNextBtn').onclick = () => send({ type: 'find_in_page', query: findInput.value, backwards: false });
  document.getElementById('findPrevBtn').onclick = () => send({ type: 'find_in_page', query: findInput.value, backwards: true });
  findInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      send({ type: 'find_in_page', query: findInput.value, backwards: e.shiftKey });
    } else if (e.key === 'Escape') {
      e.preventDefault();
      window.__toggleFindBar(false);
    }
  });
  findInput.addEventListener('input', () => {
    if (findInput.value.trim()) {
      send({ type: 'find_in_page', query: findInput.value, backwards: false });
    }
  });

  function renderFavicon(el, url, title) {
    el.innerHTML = '';
    const ch = ((title || url || 'Z').trim()[0] || 'Z').toUpperCase();
    if (url && url.startsWith('zen-rs://')) {
      const span = document.createElement('span');
      span.className = 'fav-fallback';
      span.style.color = '#f76f53';
      span.textContent = url === 'zen-rs://theme' ? '✦' : url === 'zen-rs://shields' ? '🛡' : url === 'zen-rs://bookmarks' ? '★' : url === 'zen-rs://history' ? '↺' : '◎';
      el.appendChild(span);
      return;
    }
    try {
      const u = new URL(url);
      const img = document.createElement('img');
      img.src = 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(u.hostname) + '&sz=64';
      img.alt = '';
      const fb = document.createElement('span');
      fb.className = 'fav-fallback';
      fb.style.display = 'none';
      fb.textContent = ch;
      img.onerror = () => { img.style.display = 'none'; fb.style.display = 'inline'; };
      el.append(img, fb);
      return;
    } catch (_) {}
    const fb = document.createElement('span');
    fb.className = 'fav-fallback';
    fb.textContent = ch;
    el.appendChild(fb);
  }

  window.__updateTopBar = (s) => {
    document.body.classList.toggle('light', !s.dark_mode);
    document.documentElement.style.setProperty('--zen-gradient', s.gradient_css);
    document.documentElement.style.setProperty('--zen-grain', String((s.grain || 0.5) * 0.22));

    document.getElementById('pageTitle').textContent = s.active_title || s.active_url || 'New Tab';
    document.getElementById('loadPulse').classList.toggle('on', Boolean(s.is_loading));
    document.getElementById('privateBadge').classList.toggle('on', Boolean(s.is_private));
    renderFavicon(document.getElementById('favWrap'), s.active_url, s.active_title);

    const splitPill = document.getElementById('splitPill');
    splitPill.classList.toggle('on', Boolean(s.split_active));
    document.getElementById('splitL').classList.toggle('active', s.active_split_role === 'L');
    document.getElementById('splitR').classList.toggle('active', s.active_split_role === 'R');

    const pct = Math.round((s.zoom || 1.0) * 100);
    document.getElementById('zoomPct').textContent = pct + '%';
    document.getElementById('zoomPill').classList.toggle('on', pct !== 100);

    const maxIcon = document.getElementById('maxIcon');
    if (s.is_maximized) {
      maxIcon.innerHTML = '<rect x="1.5" y="3" width="7.5" height="7.5" rx="1"/><path d="M3.5 3V2a1 1 0 0 1 1-1H10a1 1 0 0 1 1 1v5.5a1 1 0 0 1-1 1H9"/>';
      document.getElementById('maxBtn').title = 'Restore';
    } else {
      maxIcon.innerHTML = '<rect x="1.5" y="1.5" width="9" height="9" rx="1"/>';
      document.getElementById('maxBtn').title = 'Maximize';
    }
  };
</script>
</body>
</html>
"##
}

pub fn sidebar_html() -> &'static str {
    r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  :root {
    --zen-gradient: linear-gradient(-30deg, rgb(9, 9, 29) 0%, rgb(21, 9, 28) 100%);
    --zen-grain: 0.14;
    --zen-text: rgba(255, 255, 255, 0.92);
    --zen-muted: rgba(255, 255, 255, 0.58);
    --zen-hover: rgba(255, 255, 255, 0.10);
    --zen-active: rgba(255, 255, 255, 0.17);
    --zen-border: rgba(255, 255, 255, 0.12);
    --zen-accent: #f76f53;
    --zen-private: #a855f7;
    --zen-dialog-bg: #1c1c20;
    --zen-shadow-sm: 0 0 6px 1px rgba(0, 0, 0, 0.22);
    --zen-big-shadow: rgba(0, 0, 0, 0.34) 0px 6px 16px;
    --zen-ease: cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  * { box-sizing: border-box; user-select: none; }
  html, body {
    margin: 0; padding: 0; width: 100%; height: 100%; overflow: hidden;
    background: #101014; color: var(--zen-text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 13px;
  }
  body.light {
    --zen-text: rgba(18, 18, 22, 0.92);
    --zen-muted: rgba(18, 18, 22, 0.62);
    --zen-hover: rgba(0, 0, 0, 0.08);
    --zen-active: rgba(0, 0, 0, 0.14);
    --zen-border: rgba(0, 0, 0, 0.13);
    --zen-dialog-bg: #fafafa;
    background: #f4f4f6;
  }

  .resize-edge { position: fixed; z-index: 95; }
  .resize-w { top: 8px; bottom: 8px; left: 0; width: 4px; cursor: ew-resize; }
  .resize-s { bottom: 0; left: 8px; right: 0; height: 4px; cursor: ns-resize; }
  .resize-nw { top: 0; left: 0; width: 8px; height: 8px; cursor: nwse-resize; }
  .resize-sw { bottom: 0; left: 0; width: 8px; height: 8px; cursor: nesw-resize; }

  .sidebar {
    position: relative; width: 100%; height: 100%;
    display: flex; flex-direction: column; gap: 7px;
    padding: 9px 10px 10px 10px;
    background: var(--zen-gradient);
    border-right: 1px solid var(--zen-border);
    transition: padding 0.22s var(--zen-ease);
  }
  .sidebar::before {
    content: ""; position: absolute; inset: 0; pointer-events: none;
    opacity: var(--zen-grain);
    background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 180 180' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E");
  }
  .sidebar > * { position: relative; z-index: 1; }

  .top-actions {
    display: flex; align-items: center; justify-content: space-between; gap: 4px;
  }
  .nav-group { display: flex; align-items: center; gap: 2px; }
  .icon-btn {
    width: 28px; height: 28px; border: none; border-radius: 7px;
    background: transparent; color: var(--zen-text); cursor: pointer;
    display: flex; align-items: center; justify-content: center; flex-shrink: 0;
    transition: background 0.18s var(--zen-ease), transform 0.16s var(--zen-ease), opacity 0.18s ease;
  }
  .icon-btn:hover:not(:disabled) { background: var(--zen-hover); }
  .icon-btn:active:not(:disabled) { transform: scale(0.92); }
  .icon-btn:disabled { opacity: 0.32; cursor: default; }
  .icon-btn.active { background: var(--zen-active); box-shadow: var(--zen-shadow-sm); }
  .icon-btn.spinning svg { animation: zen-spin 0.9s linear infinite; }

  .urlbar-wrap { position: relative; z-index: 30; }
  .urlbar {
    position: relative; overflow: hidden;
    display: flex; align-items: center; gap: 4px;
    height: 34px; padding: 0 7px 0 10px;
    border-radius: 10px; background: rgba(0, 0, 0, 0.26);
    border: 1px solid var(--zen-border);
    transition: border-color 0.2s var(--zen-ease), box-shadow 0.25s var(--zen-ease), background 0.2s var(--zen-ease);
  }
  body.light .urlbar { background: rgba(255, 255, 255, 0.62); }
  .urlbar:focus-within {
    border-color: var(--zen-accent);
    box-shadow: 0 0 0 2px rgba(247, 111, 83, 0.22);
    animation: zen-urlbar-searchmode 1.8s var(--zen-ease) infinite alternate;
  }
  .urlbar.loading::after {
    content: ""; position: absolute; left: 0; bottom: 0; height: 2px; width: 42%;
    background: linear-gradient(90deg, transparent, var(--zen-accent), #fbbf24, transparent);
    animation: zen-progress-bar-long-load 1.25s var(--zen-ease) infinite;
  }
  .url-input {
    flex: 1; min-width: 0; border: none; outline: none; background: transparent;
    color: var(--zen-text); font-size: 12.5px; font-family: inherit; user-select: text;
  }
  .shield-chip {
    border: none; border-radius: 999px; padding: 2px 6px; font-size: 10.5px;
    font-weight: 600; cursor: pointer; background: rgba(247, 111, 83, 0.22);
    color: var(--zen-text); display: flex; align-items: center; gap: 3px;
    transition: opacity 0.2s ease, background 0.2s ease;
  }
  .shield-chip.off { opacity: 0.42; }

  .cmd-dropdown {
    display: none; position: absolute; left: 0; right: 0; top: 38px;
    max-height: 260px; overflow-y: auto; padding: 5px;
    border-radius: 11px; background: var(--zen-dialog-bg);
    border: 1px solid var(--zen-border); box-shadow: var(--zen-big-shadow);
    z-index: 50; animation: zen-dialog-fade-in 0.18s var(--zen-ease);
  }
  .cmd-dropdown.open { display: block; }
  .cmd-item {
    width: 100%; border: none; background: transparent; color: var(--zen-text);
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 6px 8px; border-radius: 7px; cursor: pointer; text-align: left; font-size: 12px;
  }
  .cmd-item:hover, .cmd-item.selected { background: var(--zen-active); }
  .cmd-kind {
    font-size: 9.5px; padding: 1px 5px; border-radius: 999px;
    background: var(--zen-hover); color: var(--zen-muted); flex-shrink: 0;
  }

  .essentials {
    display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px;
  }
  .ess-tile {
    height: 46px; border-radius: 10px; border: 1px solid var(--zen-border);
    background: var(--zen-hover); color: var(--zen-text); cursor: pointer;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 3px; padding: 3px; overflow: hidden;
    transition: background 0.2s var(--zen-ease), border-color 0.2s var(--zen-ease), transform 0.16s var(--zen-ease);
  }
  .ess-tile:hover {
    background: var(--zen-active); border-color: rgba(255,255,255,0.28);
    transform: translateY(-1px);
  }
  .ess-tile:active { transform: scale(0.96); }
  .ess-lbl { font-size: 9.5px; color: var(--zen-muted); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .fav-box {
    width: 17px; height: 17px; border-radius: 5px;
    display: inline-flex; align-items: center; justify-content: center;
    background: rgba(255, 255, 255, 0.09); overflow: hidden; flex-shrink: 0;
  }
  .fav-box img { width: 14px; height: 14px; object-fit: contain; border-radius: 2px; }
  .fav-letter { font-size: 10px; font-weight: 700; color: var(--zen-text); }

  .ws-header {
    display: flex; align-items: center; justify-content: space-between; gap: 6px;
    padding: 3px 4px; font-size: 12px; font-weight: 600; color: var(--zen-muted);
  }
  .ws-name { display: flex; align-items: center; gap: 6px; color: var(--zen-text); min-width: 0; }
  .ws-name-text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ws-header-acts { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .theme-pill {
    border: 1px solid var(--zen-border); background: transparent; color: var(--zen-muted);
    border-radius: 999px; padding: 2px 7px; font-size: 10.5px; cursor: pointer;
    transition: color 0.18s ease, background 0.18s ease;
  }
  .theme-pill:hover { color: var(--zen-text); background: var(--zen-hover); }

  .inline-popover {
    display: none; gap: 5px; align-items: center; padding: 6px;
    border-radius: 9px; background: var(--zen-dialog-bg); border: 1px solid var(--zen-border);
    box-shadow: var(--zen-big-shadow);
    animation: zen-dialog-fade-in 0.18s var(--zen-ease);
  }
  .inline-popover.open { display: flex; }
  .pop-input {
    flex: 1; min-width: 0; border: 1px solid var(--zen-border); border-radius: 6px;
    background: rgba(0, 0, 0, 0.22); color: var(--zen-text); padding: 4px 7px;
    font-size: 12px; outline: none; user-select: text;
  }
  body.light .pop-input { background: rgba(255, 255, 255, 0.85); }
  .pop-btn {
    border: none; border-radius: 6px; background: var(--zen-accent); color: #fff;
    padding: 4px 8px; font-size: 11px; font-weight: 600; cursor: pointer;
  }

  .tabs-scroll {
    flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 3px;
    scrollbar-width: thin;
  }
  .tabs-divider {
    height: 1px; background: var(--zen-border); margin: 4px 4px; flex-shrink: 0;
  }

  .folder-block { display: flex; flex-direction: column; gap: 2px; margin-bottom: 2px; }
  .folder-head {
    display: flex; align-items: center; gap: 6px; height: 28px; padding: 0 7px;
    border-radius: 7px; cursor: pointer; color: var(--zen-muted);
    transition: background 0.18s var(--zen-ease), color 0.18s ease;
  }
  .folder-head:hover { background: var(--zen-hover); color: var(--zen-text); }
  .folder-chev {
    font-size: 10px; transition: transform 0.2s var(--zen-ease); display: inline-block;
  }
  .folder-block.collapsed .folder-chev { transform: rotate(-90deg); }
  .folder-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; font-weight: 600; }
  .folder-count { font-size: 10px; opacity: 0.65; }
  .folder-children {
    display: grid; grid-template-rows: 1fr;
    transition: grid-template-rows 0.22s var(--zen-ease);
    padding-left: 10px;
  }
  .folder-block.collapsed .folder-children { grid-template-rows: 0fr; }
  .folder-inner { overflow: hidden; display: flex; flex-direction: column; gap: 3px; }

  .tab-item {
    display: flex; align-items: center; gap: 7px; height: 32px; padding: 0 7px;
    border-radius: 8px; cursor: pointer; color: var(--zen-muted); flex-shrink: 0;
    border: 1px solid transparent;
    transition: background 0.18s var(--zen-ease), color 0.18s var(--zen-ease), border-color 0.18s var(--zen-ease), transform 0.16s var(--zen-ease);
    animation: zen-tab-enter 0.22s var(--zen-ease);
  }
  .tab-item:hover { background: var(--zen-hover); color: var(--zen-text); }
  .tab-item.active {
    background: var(--zen-active); color: var(--zen-text);
    border-color: var(--zen-border); box-shadow: var(--zen-shadow-sm);
  }
  .tab-item.loading .fav-box {
    outline: 1.5px solid var(--zen-accent);
    animation: zen-progress-bar-pulse 1s ease-in-out infinite;
  }
  .priv-dot {
    width: 6px; height: 6px; border-radius: 50%; background: var(--zen-private); flex-shrink: 0;
  }
  .split-tag {
    font-size: 9px; font-weight: 700; padding: 1px 4px; border-radius: 4px;
    background: var(--zen-accent); color: #fff; flex-shrink: 0;
  }
  .tab-title {
    flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-size: 12.5px;
  }
  .tab-actions { display: none; align-items: center; gap: 1px; }
  .tab-item:hover .tab-actions { display: flex; }
  .mini-btn {
    width: 19px; height: 19px; border: none; border-radius: 5px;
    background: transparent; color: var(--zen-muted); cursor: pointer;
    display: flex; align-items: center; justify-content: center; font-size: 11px; padding: 0;
    transition: background 0.15s ease, color 0.15s ease;
  }
  .mini-btn:hover { background: var(--zen-active); color: var(--zen-text); }

  .new-tab-row {
    display: flex; align-items: center; gap: 8px; height: 31px; padding: 0 10px;
    border: none; border-radius: 8px; background: transparent; color: var(--zen-muted);
    cursor: pointer; font-size: 12.5px; text-align: left; flex-shrink: 0;
    transition: background 0.18s var(--zen-ease), color 0.18s ease;
  }
  .new-tab-row:hover { background: var(--zen-hover); color: var(--zen-text); }

  #zen-urlbar-notification {
    display: none; align-items: center; justify-content: center; text-align: center;
    padding: 6px 10px; border-radius: 9px;
    background: var(--zen-dialog-bg); border: 1px solid var(--zen-accent);
    box-shadow: var(--zen-big-shadow); color: var(--zen-text); font-size: 11.5px; font-weight: 600;
    animation: zen-dialog-fade-in 0.2s var(--zen-ease);
  }
  #zen-urlbar-notification.show { display: flex; }

  .bottom-dock {
    display: flex; flex-direction: column; gap: 6px; padding-top: 6px;
    border-top: 1px solid var(--zen-border);
  }
  .ws-dock {
    display: flex; align-items: center; gap: 4px; flex-wrap: wrap;
  }
  .ws-btn {
    height: 27px; min-width: 27px; padding: 0 7px; border-radius: 7px;
    border: 1px solid transparent; background: transparent; color: var(--zen-muted);
    cursor: pointer; font-size: 12px; display: flex; align-items: center; gap: 5px;
    transition: background 0.18s var(--zen-ease), color 0.18s ease, transform 0.16s var(--zen-ease);
  }
  .ws-btn:hover { background: var(--zen-hover); color: var(--zen-text); }
  .ws-btn.active {
    background: var(--zen-active); color: var(--zen-text); border-color: var(--zen-border);
  }
  .ws-btn.active .ws-ico { animation: zen-swipe-add-icon-jump 0.36s var(--zen-ease); display: inline-block; }
  .footer-tools {
    display: flex; align-items: center; justify-content: space-between;
  }

  /* Compact Mode (58px icon rail) */
  body.compact .sidebar { padding: 8px 6px; align-items: center; }
  body.compact .top-actions { flex-direction: column; gap: 4px; }
  body.compact .nav-group { flex-direction: column; }
  body.compact .urlbar-wrap,
  body.compact .ws-header,
  body.compact .inline-popover,
  body.compact .folder-head,
  body.compact .tab-title,
  body.compact .tab-actions,
  body.compact .ess-lbl,
  body.compact .new-tab-lbl,
  body.compact .ws-lbl,
  body.compact .footer-tools { display: none; }
  body.compact .folder-children { padding-left: 0; }
  body.compact .essentials { grid-template-columns: 1fr; width: 100%; }
  body.compact .ess-tile { height: 34px; }
  body.compact .tabs-scroll { width: 100%; align-items: center; }
  body.compact .tab-item { width: 38px; height: 34px; justify-content: center; padding: 0; }
  body.compact .new-tab-row { width: 38px; justify-content: center; padding: 0; }
  body.compact .ws-dock { flex-direction: column; }
  body.compact .ws-btn { width: 34px; justify-content: center; padding: 0; }

  @keyframes zen-progress-bar-long-load {
    0% { transform: translateX(-110%); }
    100% { transform: translateX(260%); }
  }
  @keyframes zen-progress-bar-pulse {
    0%, 100% { opacity: 0.55; transform: scale(0.95); }
    50% { opacity: 1; transform: scale(1.05); }
  }
  @keyframes zen-tab-enter {
    from { opacity: 0; transform: translateX(-6px); }
    to { opacity: 1; transform: translateX(0); }
  }
  @keyframes zen-swipe-add-icon-jump {
    0% { transform: scale(1); }
    45% { transform: scale(1.28) translateY(-2px); }
    100% { transform: scale(1); }
  }
  @keyframes zen-urlbar-searchmode {
    from { box-shadow: 0 0 0 1px rgba(247, 111, 83, 0.25); }
    to { box-shadow: 0 0 10px 1px rgba(247, 111, 83, 0.42); }
  }
  @keyframes zen-dialog-fade-in {
    from { opacity: 0; transform: translateY(-6px); }
    to { opacity: 1; transform: translateY(0); }
  }
  @keyframes zen-spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
</style>
</head>
<body>
<div class="resize-edge resize-w" data-dir="West"></div>
<div class="resize-edge resize-s" data-dir="South"></div>
<div class="resize-edge resize-nw" data-dir="NorthWest"></div>
<div class="resize-edge resize-sw" data-dir="SouthWest"></div>

<div class="sidebar">
  <div class="top-actions">
    <div class="nav-group">
      <button class="icon-btn" id="compactBtn" title="Toggle Compact Mode (Ctrl+Alt+C)" aria-label="Compact Mode">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="3"/><line x1="9" y1="3" x2="9" y2="21"/></svg>
      </button>
      <button class="icon-btn" id="backBtn" title="Back (Alt+Left)" aria-label="Back">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M19 12H5"/><path d="m12 19-7-7 7-7"/></svg>
      </button>
      <button class="icon-btn" id="fwdBtn" title="Forward (Alt+Right)" aria-label="Forward">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>
      </button>
      <button class="icon-btn" id="reloadBtn" title="Reload (Ctrl+R)" aria-label="Reload">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-3-6.7"/><path d="M21 3v6h-6"/></svg>
      </button>
    </div>
    <div class="nav-group">
      <button class="icon-btn" id="privateBtn" title="New Private Tab (Ctrl+Shift+P)" aria-label="New Private Tab">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M2 12s3-5 10-5 10 5 10 5"/><circle cx="8" cy="14" r="2.5"/><circle cx="16" cy="14" r="2.5"/><path d="M10.5 14h3"/></svg>
      </button>
      <button class="icon-btn" id="splitBtn" title="Toggle Split View (Ctrl+Alt+S)" aria-label="Split View">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="16" rx="3"/><line x1="12" y1="4" x2="12" y2="20"/></svg>
      </button>
      <button class="icon-btn" id="newTabTopBtn" title="New Tab (Ctrl+T)" aria-label="New Tab">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
      </button>
    </div>
  </div>

  <div class="urlbar-wrap">
    <form class="urlbar" id="urlForm">
      <input class="url-input" id="urlInput" type="text" spellcheck="false" placeholder="Search, URL, or Ctrl+K..." />
      <button type="button" class="mini-btn" id="copyChipBtn" title="Copy URL (Ctrl+Shift+C)">⧉</button>
      <button type="button" class="mini-btn" id="addEssBtn" title="Pin Site to Essentials">+</button>
      <button type="button" class="mini-btn" id="bmBtn" title="Toggle Bookmark">☆</button>
      <button type="button" class="shield-chip" id="shieldChip" title="Zen Shields">🛡 <span id="shieldCount">0</span></button>
    </form>
    <div class="cmd-dropdown" id="cmdDropdown"></div>
  </div>

  <div class="essentials" id="essentials"></div>

  <div class="ws-header">
    <span class="ws-name"><span id="wsIcon">✦</span><span class="ws-name-text" id="wsTitle">Personal</span></span>
    <span class="ws-header-acts">
      <button class="theme-pill" id="newFolderBtn" title="Create Tab Folder">+ Folder</button>
      <button class="theme-pill" id="themeBtn" title="Workspace Theme Studio">Theme ✦</button>
    </span>
  </div>

  <div class="inline-popover" id="folderPopover">
    <input class="pop-input" id="folderNameInput" type="text" placeholder="Folder name..." />
    <button class="pop-btn" id="folderSaveBtn">Add</button>
  </div>

  <div class="tabs-scroll" id="tabsScroll"></div>

  <button class="new-tab-row" id="newTabRow">
    <span>+</span><span class="new-tab-lbl">New Tab</span>
  </button>

  <div id="zen-urlbar-notification"></div>

  <div class="bottom-dock">
    <div class="inline-popover" id="wsPopover">
      <input class="pop-input" id="wsIconInput" type="text" value="✦" style="max-width:34px;text-align:center;" />
      <input class="pop-input" id="wsNameInput" type="text" placeholder="Workspace name..." />
      <button class="pop-btn" id="wsSaveBtn">Create</button>
    </div>
    <div class="ws-dock" id="wsDock"></div>
    <div class="footer-tools">
      <button class="icon-btn" id="homeBtn" title="New Tab Dashboard">⌂</button>
      <button class="icon-btn" id="bookmarksBtn" title="Bookmarks">★</button>
      <button class="icon-btn" id="historyBtn" title="History">↺</button>
      <button class="icon-btn" id="shieldsBtn" title="Privacy & Shields">🛡</button>
      <button class="icon-btn" id="themeFooterBtn" title="Gradient Studio">✦</button>
    </div>
  </div>
</div>

<script>
  const send = (msg) => {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  };

  for (const edge of document.querySelectorAll('.resize-edge')) {
    edge.addEventListener('mousedown', (e) => {
      if (e.button === 0) {
        e.preventDefault();
        send({ type: 'drag_resize', direction: edge.dataset.dir });
      }
    });
  }

  let latestState = null;
  let cmdItems = [];
  let cmdIndex = -1;
  let toastTimer = null;

  window.__showToast = (msg) => {
    const el = document.getElementById('zen-urlbar-notification');
    el.textContent = msg;
    el.classList.add('show');
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 2200);
  };

  window.__copyText = async (text) => {
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(text);
        return;
      }
    } catch (_) {}
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand('copy'); } catch (_) {}
    ta.remove();
  };

  const urlInput = document.getElementById('urlInput');
  const cmdDropdown = document.getElementById('cmdDropdown');

  window.__focusUrlBar = () => {
    urlInput.focus();
    urlInput.select();
    renderCmdDropdown();
  };

  document.getElementById('compactBtn').onclick = () => send({ type: 'toggle_compact' });
  document.getElementById('backBtn').onclick = () => send({ type: 'back' });
  document.getElementById('fwdBtn').onclick = () => send({ type: 'forward' });
  document.getElementById('reloadBtn').onclick = () => send({ type: 'reload' });
  document.getElementById('privateBtn').onclick = () => send({ type: 'new_private_tab' });
  document.getElementById('splitBtn').onclick = () => send({ type: 'toggle_split' });
  document.getElementById('newTabTopBtn').onclick = () => send({ type: 'new_tab' });
  document.getElementById('newTabRow').onclick = () => send({ type: 'new_tab' });
  document.getElementById('copyChipBtn').onclick = () => send({ type: 'copy_active_url' });
  document.getElementById('addEssBtn').onclick = () => send({ type: 'add_active_to_essentials' });
  document.getElementById('bmBtn').onclick = () => send({ type: 'toggle_bookmark' });
  document.getElementById('shieldChip').onclick = () => send({ type: 'navigate', url: 'zen-rs://shields' });
  document.getElementById('themeBtn').onclick = () => send({ type: 'navigate', url: 'zen-rs://theme' });
  document.getElementById('homeBtn').onclick = () => send({ type: 'navigate', url: 'zen-rs://newtab' });
  document.getElementById('bookmarksBtn').onclick = () => send({ type: 'navigate', url: 'zen-rs://bookmarks' });
  document.getElementById('historyBtn').onclick = () => send({ type: 'navigate', url: 'zen-rs://history' });
  document.getElementById('shieldsBtn').onclick = () => send({ type: 'navigate', url: 'zen-rs://shields' });
  document.getElementById('themeFooterBtn').onclick = () => send({ type: 'navigate', url: 'zen-rs://theme' });

  const folderPopover = document.getElementById('folderPopover');
  const folderNameInput = document.getElementById('folderNameInput');
  document.getElementById('newFolderBtn').onclick = () => {
    const open = !folderPopover.classList.contains('open');
    folderPopover.classList.toggle('open', open);
    if (open) { folderNameInput.value = ''; folderNameInput.focus(); }
  };
  const submitFolder = () => {
    send({ type: 'create_folder', name: folderNameInput.value });
    folderPopover.classList.remove('open');
  };
  document.getElementById('folderSaveBtn').onclick = submitFolder;
  folderNameInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') submitFolder();
    if (e.key === 'Escape') folderPopover.classList.remove('open');
  });

  const wsPopover = document.getElementById('wsPopover');
  const wsNameInput = document.getElementById('wsNameInput');
  const wsIconInput = document.getElementById('wsIconInput');
  const submitWs = () => {
    send({ type: 'create_workspace', icon: wsIconInput.value, name: wsNameInput.value });
    wsPopover.classList.remove('open');
  };
  document.getElementById('wsSaveBtn').onclick = submitWs;
  wsNameInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') submitWs();
    if (e.key === 'Escape') wsPopover.classList.remove('open');
  });

  function renderCmdDropdown() {
    if (!latestState || document.activeElement !== urlInput) {
      cmdDropdown.classList.remove('open');
      return;
    }
    const rawQ = urlInput.value.trim().toLowerCase();
    const q = (urlInput.value === latestState.active_url) ? '' : rawQ;
    const items = [];
    for (const t of (latestState.tabs || [])) {
      const text = ((t.title || '') + ' ' + (t.url || '')).toLowerCase();
      if (!q || text.includes(q)) {
        items.push({ label: t.title || t.url, kind: t.is_private ? 'Private' : 'Tab', action: () => send({ type: 'switch_tab', id: t.id }) });
      }
    }
    const builtins = [
      { label: 'Theme & Workspace Studio', kind: 'Zen', action: () => send({ type: 'navigate', url: 'zen-rs://theme' }) },
      { label: 'Privacy & Shields', kind: 'Zen', action: () => send({ type: 'navigate', url: 'zen-rs://shields' }) },
      { label: 'Toggle Split View', kind: 'Cmd', action: () => send({ type: 'toggle_split' }) },
      { label: 'Toggle Compact Mode', kind: 'Cmd', action: () => send({ type: 'toggle_compact' }) },
      { label: 'New Private Tab', kind: 'Cmd', action: () => send({ type: 'new_private_tab' }) },
      { label: 'Find in Page', kind: 'Cmd', action: () => send({ type: 'toggle_find' }) },
    ];
    for (const b of builtins) {
      if (!q || b.label.toLowerCase().includes(q)) items.push(b);
    }
    for (const bm of (latestState.bookmarks_preview || [])) {
      if (!q || (bm.title + ' ' + bm.url).toLowerCase().includes(q)) {
        items.push({ label: bm.title, kind: 'Bookmark', action: () => send({ type: 'navigate', url: bm.url }) });
      }
    }
    for (const h of (latestState.history_preview || [])) {
      if (q && (h.title + ' ' + h.url).toLowerCase().includes(q)) {
        items.push({ label: h.title, kind: 'History', action: () => send({ type: 'navigate', url: h.url }) });
      }
    }
    cmdItems = items.slice(0, 8);
    cmdIndex = -1;
    cmdDropdown.innerHTML = '';
    if (cmdItems.length === 0) {
      cmdDropdown.classList.remove('open');
      return;
    }
    cmdItems.forEach((it, idx) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'cmd-item';
      const lbl = document.createElement('span');
      lbl.style.overflow = 'hidden';
      lbl.style.textOverflow = 'ellipsis';
      lbl.style.whiteSpace = 'nowrap';
      lbl.textContent = it.label;
      const kd = document.createElement('span');
      kd.className = 'cmd-kind';
      kd.textContent = it.kind;
      btn.append(lbl, kd);
      btn.onmousedown = (e) => {
        e.preventDefault();
        it.action();
        cmdDropdown.classList.remove('open');
        urlInput.blur();
      };
      btn.dataset.idx = String(idx);
      cmdDropdown.appendChild(btn);
    });
    cmdDropdown.classList.add('open');
  }

  urlInput.addEventListener('focus', () => renderCmdDropdown());
  urlInput.addEventListener('input', () => renderCmdDropdown());
  urlInput.addEventListener('blur', () => setTimeout(() => cmdDropdown.classList.remove('open'), 120));
  urlInput.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' && cmdItems.length > 0) {
      e.preventDefault();
      cmdIndex = (cmdIndex + 1) % cmdItems.length;
    } else if (e.key === 'ArrowUp' && cmdItems.length > 0) {
      e.preventDefault();
      cmdIndex = (cmdIndex - 1 + cmdItems.length) % cmdItems.length;
    } else if (e.key === 'Escape') {
      cmdDropdown.classList.remove('open');
      urlInput.blur();
      return;
    } else {
      return;
    }
    for (const el of cmdDropdown.querySelectorAll('.cmd-item')) {
      el.classList.toggle('selected', Number(el.dataset.idx) === cmdIndex);
    }
  });

  document.getElementById('urlForm').onsubmit = (e) => {
    e.preventDefault();
    if (cmdIndex >= 0 && cmdItems[cmdIndex]) {
      cmdItems[cmdIndex].action();
    } else {
      send({ type: 'navigate', url: urlInput.value });
    }
    cmdDropdown.classList.remove('open');
    urlInput.blur();
  };

  window.addEventListener('keydown', (e) => {
    const k = e.key.toLowerCase();
    const mod = e.ctrlKey || e.metaKey;
    if (mod && (k === 'l' || k === 'k')) {
      e.preventDefault(); window.__focusUrlBar();
    } else if (mod && e.shiftKey && k === 'p') {
      e.preventDefault(); send({ type: 'new_private_tab' });
    } else if (mod && e.shiftKey && k === 'c') {
      e.preventDefault(); send({ type: 'copy_active_url' });
    } else if (mod && e.altKey && k === 'c') {
      e.preventDefault(); send({ type: 'toggle_compact' });
    } else if (mod && e.altKey && k === 's') {
      e.preventDefault(); send({ type: 'toggle_split' });
    } else if (mod && k === 't') {
      e.preventDefault(); send({ type: 'new_tab' });
    } else if (mod && k === 'w') {
      e.preventDefault(); send({ type: 'close_active_tab' });
    } else if (mod && k === 'f') {
      e.preventDefault(); send({ type: 'toggle_find' });
    } else if (mod && k === 'r') {
      e.preventDefault(); send({ type: 'reload' });
    } else if (e.key === 'F12') {
      e.preventDefault(); send({ type: 'open_devtools' });
    }
  });

  function makeFavicon(url, fallback) {
    const box = document.createElement('span');
    box.className = 'fav-box';
    const ch = ((fallback || url || 'Z').trim()[0] || 'Z').toUpperCase();
    if (url && url.startsWith('zen-rs://')) {
      const s = document.createElement('span');
      s.className = 'fav-letter';
      s.style.color = '#f76f53';
      s.textContent = url === 'zen-rs://theme' ? '✦' : url === 'zen-rs://shields' ? '🛡' : url === 'zen-rs://bookmarks' ? '★' : url === 'zen-rs://history' ? '↺' : '◎';
      box.appendChild(s);
      return box;
    }
    try {
      const u = new URL(url);
      const img = document.createElement('img');
      img.src = 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(u.hostname) + '&sz=64';
      img.alt = '';
      const fb = document.createElement('span');
      fb.className = 'fav-letter';
      fb.style.display = 'none';
      fb.textContent = ch;
      img.onerror = () => { img.style.display = 'none'; fb.style.display = 'inline'; };
      box.append(img, fb);
      return box;
    } catch (_) {}
    const fb = document.createElement('span');
    fb.className = 'fav-letter';
    fb.textContent = ch;
    box.appendChild(fb);
    return box;
  }

  window.__updateSidebar = (s) => {
    latestState = s;
    document.body.classList.toggle('compact', Boolean(s.compact_mode));
    document.body.classList.toggle('light', !s.dark_mode);
    document.documentElement.style.setProperty('--zen-gradient', s.gradient_css);
    document.documentElement.style.setProperty('--zen-grain', String((s.grain || 0.5) * 0.22));

    document.getElementById('compactBtn').classList.toggle('active', Boolean(s.compact_mode));
    document.getElementById('splitBtn').classList.toggle('active', Boolean(s.split_active));
    document.getElementById('backBtn').disabled = !s.can_go_back;
    document.getElementById('fwdBtn').disabled = !s.can_go_forward;

    const activeTab = (s.tabs || []).find(t => t.id === s.active_tab_id);
    const activeLoading = Boolean(activeTab && activeTab.is_loading);
    document.getElementById('reloadBtn').classList.toggle('spinning', activeLoading);
    document.getElementById('urlForm').classList.toggle('loading', activeLoading);

    if (document.activeElement !== urlInput) {
      urlInput.value = s.active_url || '';
    }
    document.getElementById('bmBtn').textContent = s.is_bookmarked ? '★' : '☆';
    document.getElementById('bmBtn').style.color = s.is_bookmarked ? '#fbbf24' : '';
    document.getElementById('shieldChip').classList.toggle('off', !s.shields_active_for_site);
    document.getElementById('shieldCount').textContent = String(s.tab_blocked_count || 0);

    document.getElementById('wsIcon').textContent = s.active_workspace_icon || '✦';
    document.getElementById('wsTitle').textContent = s.active_workspace_name || 'Personal';

    const essEl = document.getElementById('essentials');
    essEl.innerHTML = '';
    for (const item of s.essentials) {
      const btn = document.createElement('button');
      btn.className = 'ess-tile';
      btn.title = item.title + ' — ' + item.url;
      btn.onclick = () => send({ type: 'open_or_navigate', url: item.url });
      const fav = makeFavicon(item.url, item.badge);
      const l = document.createElement('span');
      l.className = 'ess-lbl';
      l.textContent = item.title;
      btn.append(fav, l);
      essEl.appendChild(btn);
    }

    const tabsEl = document.getElementById('tabsScroll');
    tabsEl.innerHTML = '';
    const folders = s.folders || [];
    const folderIds = new Set(folders.map(f => f.id));

    const buildTabRow = (t) => {
      const row = document.createElement('div');
      row.className = 'tab-item' + (t.id === s.active_tab_id ? ' active' : '') + (t.is_loading ? ' loading' : '');
      row.title = (t.is_private ? '[Private] ' : '') + (t.title || t.url);
      row.onclick = () => send({ type: 'switch_tab', id: t.id });

      row.appendChild(makeFavicon(t.url, t.title));

      if (t.is_private) {
        const pd = document.createElement('span');
        pd.className = 'priv-dot';
        pd.title = 'Private Tab';
        row.appendChild(pd);
      }

      if (t.split_role) {
        const tag = document.createElement('span');
        tag.className = 'split-tag';
        tag.textContent = t.split_role;
        row.appendChild(tag);
      }

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = t.title || t.url || 'New Tab';
      row.appendChild(title);

      const acts = document.createElement('div');
      acts.className = 'tab-actions';

      const pinBtn = document.createElement('button');
      pinBtn.className = 'mini-btn';
      pinBtn.title = t.pinned ? 'Unpin' : 'Pin tab';
      pinBtn.textContent = t.pinned ? '◉' : '○';
      pinBtn.onclick = (e) => { e.stopPropagation(); send({ type: 'toggle_pin', id: t.id }); };

      const dupBtn = document.createElement('button');
      dupBtn.className = 'mini-btn';
      dupBtn.title = 'Duplicate tab';
      dupBtn.textContent = '⧉';
      dupBtn.onclick = (e) => { e.stopPropagation(); send({ type: 'duplicate_tab', id: t.id }); };

      acts.append(pinBtn);
      if (folders.length > 0) {
        const fldBtn = document.createElement('button');
        fldBtn.className = 'mini-btn';
        fldBtn.title = 'Move to next folder';
        fldBtn.textContent = '📁';
        fldBtn.onclick = (e) => { e.stopPropagation(); send({ type: 'cycle_tab_folder', id: t.id }); };
        acts.appendChild(fldBtn);
      }

      const splitBtn = document.createElement('button');
      splitBtn.className = 'mini-btn';
      splitBtn.title = 'Split View with this tab';
      splitBtn.textContent = '◫';
      splitBtn.onclick = (e) => { e.stopPropagation(); send({ type: 'split_with', id: t.id }); };

      const closeBtn = document.createElement('button');
      closeBtn.className = 'mini-btn';
      closeBtn.title = 'Close tab';
      closeBtn.textContent = '×';
      closeBtn.onclick = (e) => { e.stopPropagation(); send({ type: 'close_tab', id: t.id }); };

      acts.append(dupBtn, splitBtn, closeBtn);
      row.appendChild(acts);
      return row;
    };

    const pinned = s.tabs.filter(t => t.pinned);
    const inFolders = s.tabs.filter(t => !t.pinned && t.folder_id && folderIds.has(t.folder_id));
    const regular = s.tabs.filter(t => !t.pinned && (!t.folder_id || !folderIds.has(t.folder_id)));

    for (const t of pinned) tabsEl.appendChild(buildTabRow(t));
    if (pinned.length > 0 && (folders.length > 0 || regular.length > 0)) {
      const div = document.createElement('div');
      div.className = 'tabs-divider';
      tabsEl.appendChild(div);
    }

    for (const f of folders) {
      const fTabs = inFolders.filter(t => t.folder_id === f.id);
      const block = document.createElement('div');
      block.className = 'folder-block' + (f.collapsed ? ' collapsed' : '');

      const head = document.createElement('div');
      head.className = 'folder-head';
      head.onclick = () => send({ type: 'toggle_folder', id: f.id });
      const chev = document.createElement('span');
      chev.className = 'folder-chev';
      chev.textContent = '▾';
      const fn = document.createElement('span');
      fn.className = 'folder-name';
      fn.textContent = f.name;
      const fc = document.createElement('span');
      fc.className = 'folder-count';
      fc.textContent = String(fTabs.length);
      const del = document.createElement('button');
      del.className = 'mini-btn';
      del.title = 'Delete folder';
      del.textContent = '×';
      del.onclick = (e) => { e.stopPropagation(); send({ type: 'delete_folder', id: f.id }); };
      head.append(chev, fn, fc, del);

      const children = document.createElement('div');
      children.className = 'folder-children';
      const inner = document.createElement('div');
      inner.className = 'folder-inner';
      for (const ft of fTabs) inner.appendChild(buildTabRow(ft));
      children.appendChild(inner);

      block.append(head, children);
      tabsEl.appendChild(block);
    }

    for (const t of regular) tabsEl.appendChild(buildTabRow(t));

    const dockEl = document.getElementById('wsDock');
    dockEl.innerHTML = '';
    for (const w of s.workspaces) {
      const btn = document.createElement('button');
      btn.className = 'ws-btn' + (w.id === s.active_workspace_id ? ' active' : '');
      btn.title = w.name;
      btn.onclick = () => send({ type: 'switch_workspace', id: w.id });
      const ic = document.createElement('span');
      ic.className = 'ws-ico';
      ic.textContent = w.icon;
      const lb = document.createElement('span');
      lb.className = 'ws-lbl';
      lb.textContent = w.name;
      btn.append(ic, lb);
      dockEl.appendChild(btn);
    }
    const addWs = document.createElement('button');
    addWs.className = 'ws-btn';
    addWs.title = 'New Workspace';
    addWs.textContent = '+';
    addWs.onclick = () => {
      const open = !wsPopover.classList.contains('open');
      wsPopover.classList.toggle('open', open);
      if (open) { wsNameInput.value = ''; wsNameInput.focus(); }
    };
    dockEl.appendChild(addWs);
  };
</script>
</body>
</html>
"##
}

fn page_shell(title: &str, theme: &WorkspaceTheme, body: &str) -> String {
    let grad = generate_css_gradient(theme);
    let light_cls = if theme.dark_mode { "" } else { "light" };
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<style>
  :root {{
    --bg-grad: {grad};
    --grain: {grain};
    --card: rgba(255, 255, 255, 0.06);
    --card-hover: rgba(255, 255, 255, 0.11);
    --border: rgba(255, 255, 255, 0.14);
    --text: rgba(255, 255, 255, 0.94);
    --muted: rgba(255, 255, 255, 0.62);
    --accent: #f76f53;
    --zen-ease: cubic-bezier(0.2, 0.8, 0.2, 1);
  }}
  body.light {{
    --card: rgba(255, 255, 255, 0.58);
    --card-hover: rgba(255, 255, 255, 0.82);
    --border: rgba(0, 0, 0, 0.12);
    --text: rgba(18, 18, 22, 0.94);
    --muted: rgba(18, 18, 22, 0.62);
  }}
  * {{ box-sizing: border-box; }}
  html, body {{
    margin: 0; min-height: 100%; background: var(--bg-grad); color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
  }}
  body {{ position: relative; padding: 36px 28px 64px; }}
  body::before {{
    content: ""; position: fixed; inset: 0; pointer-events: none; opacity: var(--grain);
    background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 180 180' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E");
  }}
  .wrap {{
    position: relative; z-index: 1; max-width: 920px; margin: 0 auto;
    animation: zen-page-in 0.34s var(--zen-ease);
  }}
  @keyframes zen-page-in {{
    from {{ opacity: 0; transform: translateY(8px); }}
    to {{ opacity: 1; transform: translateY(0); }}
  }}
  .head {{ display: flex; align-items: center; gap: 12px; margin-bottom: 24px; flex-wrap: wrap; }}
  .head h1 {{ margin: 0; font-size: 28px; font-weight: 700; letter-spacing: -0.02em; }}
  .pill {{
    font-size: 11.5px; font-weight: 600; padding: 4px 10px; border-radius: 999px;
    background: var(--card); border: 1px solid var(--border); color: var(--text);
  }}
  .search-box {{
    display: flex; gap: 10px; background: var(--card); border: 1px solid var(--border);
    padding: 10px 14px; border-radius: 14px; margin-bottom: 24px; backdrop-filter: blur(10px);
    transition: border-color 0.2s var(--zen-ease), box-shadow 0.25s var(--zen-ease);
  }}
  .search-box:focus-within {{
    border-color: var(--accent);
    box-shadow: 0 0 0 2px rgba(247, 111, 83, 0.24);
  }}
  .search-box input {{
    flex: 1; background: transparent; border: none; outline: none; color: var(--text); font-size: 15px;
  }}
  .btn {{
    background: var(--accent); color: #fff; border: none; border-radius: 9px;
    padding: 8px 14px; font-weight: 600; cursor: pointer; font-size: 13px;
    transition: transform 0.15s var(--zen-ease), filter 0.15s ease;
  }}
  .btn:hover {{ filter: brightness(1.06); }}
  .btn:active {{ transform: scale(0.97); }}
  .btn.secondary {{ background: var(--card); color: var(--text); border: 1px solid var(--border); }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(195px, 1fr)); gap: 12px; margin-bottom: 22px; }}
  .card {{
    background: var(--card); border: 1px solid var(--border); border-radius: 12px;
    padding: 15px; color: var(--text); text-align: left;
    transition: background 0.22s var(--zen-ease), border-color 0.22s var(--zen-ease), transform 0.22s var(--zen-ease);
  }}
  button.card {{ cursor: pointer; }}
  button.card:hover {{ background: var(--card-hover); border-color: var(--accent); transform: translateY(-2px); }}
  .stat-val {{ font-size: 26px; font-weight: 700; color: var(--accent); }}
  .stat-lbl {{ font-size: 12px; color: var(--muted); margin-top: 4px; }}
  .row {{
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    background: var(--card); border: 1px solid var(--border); border-radius: 11px;
    padding: 12px 16px; margin-bottom: 10px;
  }}
  .mono {{ font-family: ui-monospace, Consolas, monospace; font-size: 12px; color: var(--muted); word-break: break-all; }}
  .swatch {{ height: 48px; border-radius: 8px; margin-bottom: 10px; border: 1px solid var(--border); }}
  input.field {{
    background: rgba(0,0,0,0.25); color: var(--text); border: 1px solid var(--border);
    border-radius: 8px; padding: 7px 10px; font-size: 13px;
  }}
  kbd {{
    display: inline-block; padding: 2px 6px; border-radius: 5px;
    background: rgba(255,255,255,0.08); border: 1px solid var(--border);
    font-family: ui-monospace, Consolas, monospace; font-size: 11px;
  }}
</style>
<script>
  const send = (msg) => {{
    if (window.ipc && window.ipc.postMessage) {{
      window.ipc.postMessage(JSON.stringify(msg));
    }}
  }};
</script>
</head>
<body class="{light_cls}">
  <div class="wrap">{body}</div>
</body>
</html>"##,
        title = escape_html(title),
        grad = grad,
        grain = theme.grain * 0.16,
        light_cls = light_cls,
        body = body,
    )
}

pub fn newtab_html(state: &ZenState, shields: &ShieldsEngine) -> String {
    let ws = state.active_workspace();
    let mut ess_cards = String::new();
    for item in &state.essentials {
        let js_url = serde_json::to_string(&item.url).unwrap_or_else(|_| "\"\"".to_string());
        let js_id = serde_json::to_string(&item.id).unwrap_or_else(|_| "\"\"".to_string());
        let fav = favicon_img_tag(&item.url, &item.badge, 22);
        ess_cards.push_str(&format!(
            r#"<div class="card" style="display:flex;flex-direction:column;gap:6px;">
  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
    <button style="display:flex;align-items:center;gap:8px;background:transparent;border:none;color:inherit;font-size:15px;font-weight:700;cursor:pointer;padding:0;text-align:left;" onclick='send({{type:"navigate",url:{js_url}}})'>{fav}<span>{title}</span></button>
    <button class="btn secondary" style="padding:2px 7px;font-size:11px;" onclick='send({{type:"remove_essential",id:{js_id}}})' title="Remove Essential">×</button>
  </div>
  <div class="mono">{url}</div>
</div>"#,
            title = escape_html(&item.title),
            url = escape_html(&item.url),
        ));
    }

    let body = format!(
        r##"<div class="head">
  <h1>Welcome to a calmer internet</h1>
  <span class="pill">{icon} {ws_name}</span>
  <span class="pill">Zen-RS v0.2 · Pure Rust</span>
</div>
<form class="search-box" onsubmit="event.preventDefault(); send({{type:'navigate', url:document.getElementById('q').value}});">
  <input id="q" type="text" placeholder="Search or enter address..." autofocus />
  <button class="btn" type="submit">Go</button>
</form>
<div class="grid">
  <div class="card"><div class="stat-val">{ads}</div><div class="stat-lbl">Trackers Blocked</div></div>
  <div class="card"><div class="stat-val">{stripped}</div><div class="stat-lbl">Query Trackers Stripped</div></div>
  <div class="card"><div class="stat-val">{upgrades}</div><div class="stat-lbl">HTTPS Upgrades</div></div>
</div>
<h3 style="margin:20px 0 10px;font-size:13px;color:var(--muted);text-transform:uppercase;letter-spacing:0.06em;">Essentials</h3>
<div class="grid">{ess_cards}</div>
<div class="row" style="flex-wrap:wrap;">
  <div><strong>Add Essential</strong><div class="mono">Pin a site to the top of your Zen sidebar</div></div>
  <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
    <input class="field" id="essTitle" placeholder="Title (e.g. Docs)" style="width:140px;" />
    <input class="field" id="essUrl" placeholder="https://docs.rs" style="width:200px;" />
    <button class="btn" onclick="send({{type:'add_essential',title:document.getElementById('essTitle').value,url:document.getElementById('essUrl').value}})">Add</button>
  </div>
</div>
<h3 style="margin:22px 0 10px;font-size:13px;color:var(--muted);text-transform:uppercase;letter-spacing:0.06em;">Keyboard Shortcuts</h3>
<div class="grid">
  <div class="card"><kbd>Ctrl+L</kbd> / <kbd>Ctrl+K</kbd><div class="stat-lbl">Command &amp; URL Search</div></div>
  <div class="card"><kbd>Ctrl+T</kbd> / <kbd>Ctrl+W</kbd><div class="stat-lbl">New Tab / Close Tab</div></div>
  <div class="card"><kbd>Ctrl+Shift+P</kbd><div class="stat-lbl">New Private Tab</div></div>
  <div class="card"><kbd>Ctrl+Alt+S</kbd><div class="stat-lbl">Toggle Split View</div></div>
  <div class="card"><kbd>Ctrl+Alt+C</kbd><div class="stat-lbl">Toggle Compact Sidebar</div></div>
  <div class="card"><kbd>Ctrl+F</kbd> · <kbd>Ctrl+Shift+C</kbd><div class="stat-lbl">Find in Page · Copy URL</div></div>
  <div class="card"><kbd>Ctrl+±</kbd> / <kbd>Ctrl+0</kbd><div class="stat-lbl">Zoom In / Out / Reset</div></div>
  <div class="card"><kbd>F12</kbd><div class="stat-lbl">Toggle DevTools</div></div>
</div>"##,
        icon = escape_html(&ws.icon),
        ws_name = escape_html(&ws.name),
        ads = state.total_ads_blocked + shields.ads_blocked,
        stripped = state.total_trackers_stripped + shields.trackers_stripped,
        upgrades = state.total_https_upgrades + shields.https_upgrades,
        ess_cards = ess_cards,
    );

    page_shell("New Tab — Zen-RS", &ws.theme, &body)
}

pub fn theme_html(state: &ZenState) -> String {
    let ws = state.active_workspace();
    let presets = preset_themes();
    let mut cards = String::new();
    for (idx, preset) in presets.iter().enumerate() {
        let p_grad = generate_css_gradient(preset);
        cards.push_str(&format!(
            r#"<button class="card" onclick='send({{type:"apply_preset_theme",index:{idx}}})'>
  <div class="swatch" style="background:{p_grad};"></div>
  <div style="font-weight:600;">{name}</div>
  <div class="mono">{mode} · {angle}deg</div>
</button>"#,
            name = escape_html(&preset.name),
            mode = if preset.dark_mode { "Dark" } else { "Light" },
            angle = preset.angle,
        ));
    }

    let c1 = ws.theme.stops.first().copied().unwrap_or([9, 9, 29]);
    let c2 = ws.theme.stops.last().copied().unwrap_or([21, 9, 28]);
    let hex1 = format!("#{:02x}{:02x}{:02x}", c1[0], c1[1], c1[2]);
    let hex2 = format!("#{:02x}{:02x}{:02x}", c2[0], c2[1], c2[2]);
    let grain_pct = (ws.theme.grain * 100.0).round() as i32;

    let body = format!(
        r##"<div class="head">
  <h1>Zen Theme &amp; Workspace Studio</h1>
  <span class="pill">{icon} {ws_name}</span>
</div>
<h3 style="font-size:13px;color:var(--muted);text-transform:uppercase;letter-spacing:0.06em;">OKLab Gradient Presets (ZenGradientGenerator)</h3>
<div class="grid">{cards}</div>

<div class="row" style="flex-wrap:wrap;">
  <div><strong>Custom OKLab Gradient</strong><div class="mono">Pick two colors and angle for the active workspace</div></div>
  <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
    <input type="color" id="c1" value="{hex1}" />
    <input type="color" id="c2" value="{hex2}" />
    <input class="field" type="number" id="ang" value="{angle}" style="width:74px;" title="Angle deg" />
    <label class="mono"><input type="checkbox" id="dk" {dark_chk} /> Dark UI</label>
    <button class="btn" onclick="applyCustom()">Apply</button>
  </div>
</div>

<div class="row" style="flex-wrap:wrap;">
  <div><strong>Ambient Grain Texture</strong><div class="mono">Subtle paper/noise grain over workspace chrome ({grain_pct}%)</div></div>
  <div style="display:flex;gap:10px;align-items:center;">
    <input type="range" id="grainSlider" min="0" max="100" value="{grain_pct}" oninput="document.getElementById('grainVal').textContent=this.value+'%'" onchange="send({{type:'set_grain',grain:parseInt(this.value,10)/100}})" />
    <span class="mono" id="grainVal">{grain_pct}%</span>
  </div>
</div>

<div class="row" style="flex-wrap:wrap;">
  <div><strong>Create New Workspace</strong><div class="mono">Isolated vertical tab group with its own gradient theme</div></div>
  <div style="display:flex;gap:8px;align-items:center;">
    <input class="field" id="wsIconIn" value="✦" style="width:48px;text-align:center;" />
    <input class="field" id="wsNameIn" placeholder="Workspace name (e.g. Gaming)" />
    <button class="btn" onclick="createWs()">Create</button>
  </div>
</div>

<script>
  const hexToRgb = (h) => [parseInt(h.slice(1,3),16), parseInt(h.slice(3,5),16), parseInt(h.slice(5,7),16)];
  function applyCustom() {{
    send({{
      type: 'apply_custom_theme',
      c1: hexToRgb(document.getElementById('c1').value),
      c2: hexToRgb(document.getElementById('c2').value),
      angle: parseInt(document.getElementById('ang').value || '-30', 10),
      dark_mode: document.getElementById('dk').checked
    }});
  }}
  function createWs() {{
    send({{
      type: 'create_workspace',
      icon: document.getElementById('wsIconIn').value,
      name: document.getElementById('wsNameIn').value
    }});
  }}
</script>"##,
        icon = escape_html(&ws.icon),
        ws_name = escape_html(&ws.name),
        cards = cards,
        hex1 = hex1,
        hex2 = hex2,
        angle = ws.theme.angle,
        dark_chk = if ws.theme.dark_mode { "checked" } else { "" },
    );

    page_shell("Theme Studio — Zen-RS", &ws.theme, &body)
}

pub fn shields_html(
    state: &ZenState,
    shields: &ShieldsEngine,
    active_url: &str,
    recent_blocks: &[RecentBlock],
) -> String {
    let ws = state.active_workspace();
    let active_host = host_of(active_url);
    let site_row = match &active_host {
        Some(host) => {
            let site_on = shields.is_enabled_for_host(Some(host));
            let label = if site_on { "Enabled" } else { "Disabled" };
            let js_host = serde_json::to_string(host).unwrap_or_else(|_| "\"\"".to_string());
            format!(
                r#"<div class="row"><div><strong>Site Shields ({h})</strong><div class="mono">Per-site override</div></div><button class="btn {cls}" onclick='send({{type:"toggle_site_shields",host:{js_host}}})'>{label}</button></div>"#,
                h = escape_html(host),
                cls = if site_on { "" } else { "secondary" },
            )
        }
        None => String::new(),
    };

    let mut log_rows = String::new();
    if recent_blocks.is_empty() {
        log_rows.push_str("<div class=\"row\"><span class=\"mono\">No blocked requests recorded yet.</span></div>");
    } else {
        for item in recent_blocks.iter().take(40) {
            log_rows.push_str(&format!(
                "<div class=\"row\"><div><div><strong>{}</strong></div><div class=\"mono\">Rule: {} · Source: {}</div></div></div>",
                escape_html(&item.url),
                escape_html(&item.filter),
                escape_html(&item.source),
            ));
        }
    }

    let body = format!(
        r#"<div class="head"><h1>Privacy &amp; Shields</h1><span class="pill">{rules} adblock-rust rules</span></div>
<div class="grid">
  <div class="card"><div class="stat-val">{ads}</div><div class="stat-lbl">Ads &amp; Trackers Blocked</div></div>
  <div class="card"><div class="stat-val">{stripped}</div><div class="stat-lbl">Query Trackers Stripped</div></div>
  <div class="card"><div class="stat-val">{upgrades}</div><div class="stat-lbl">HTTPS Upgrades</div></div>
</div>
<div class="row"><div><strong>Global Shields</strong><div class="mono">Block ads, trackers, and cosmetic ad elements</div></div><button class="btn {g_cls}" onclick='send({{type:"toggle_global_shields"}})'>{g_lbl}</button></div>
{site_row}
<div class="row"><div><strong>Upgrade HTTP to HTTPS</strong><div class="mono">Automatically upgrade http:// (excluding localhost)</div></div><button class="btn {h_cls}" onclick='send({{type:"toggle_https_upgrade"}})'>{h_lbl}</button></div>
<div class="row"><div><strong>Strip Tracking Parameters</strong><div class="mono">Remove utm_*, fbclid, gclid, msclkid, etc.</div></div><button class="btn {t_cls}" onclick='send({{type:"toggle_strip_tracking"}})'>{t_lbl}</button></div>
<h3 style="margin:20px 0 10px;font-size:13px;color:var(--muted);text-transform:uppercase;letter-spacing:0.06em;">Recent Blocked Requests</h3>
{log_rows}"#,
        rules = shields.rule_count(),
        ads = state.total_ads_blocked + shields.ads_blocked,
        stripped = state.total_trackers_stripped + shields.trackers_stripped,
        upgrades = state.total_https_upgrades + shields.https_upgrades,
        g_cls = if shields.global_enabled {
            ""
        } else {
            "secondary"
        },
        g_lbl = if shields.global_enabled { "ON" } else { "OFF" },
        site_row = site_row,
        h_cls = if shields.https_upgrade {
            ""
        } else {
            "secondary"
        },
        h_lbl = if shields.https_upgrade { "ON" } else { "OFF" },
        t_cls = if shields.strip_tracking {
            ""
        } else {
            "secondary"
        },
        t_lbl = if shields.strip_tracking { "ON" } else { "OFF" },
        log_rows = log_rows,
    );

    page_shell("Shields — Zen-RS", &ws.theme, &body)
}

pub fn bookmarks_html(state: &ZenState) -> String {
    let ws = state.active_workspace();
    let mut rows = String::new();
    if state.bookmarks.is_empty() {
        rows.push_str(
            "<div class=\"row\"><span class=\"mono\">No bookmarks saved yet.</span></div>",
        );
    } else {
        for bm in &state.bookmarks {
            let js_url = serde_json::to_string(&bm.url).unwrap_or_else(|_| "\"\"".to_string());
            let ch = bm
                .title
                .chars()
                .next()
                .unwrap_or('B')
                .to_ascii_uppercase()
                .to_string();
            let fav = favicon_img_tag(&bm.url, &ch, 24);
            rows.push_str(&format!(
                r#"<div class="row">
  <div style="display:flex;align-items:center;gap:10px;min-width:0;flex:1;">{fav}<div style="min-width:0;"><div><strong>{title}</strong></div><div class="mono">{url}</div></div></div>
  <div style="display:flex;gap:8px;">
    <button class="btn" onclick='send({{type:"navigate",url:{js_url}}})'>Open</button>
    <button class="btn secondary" onclick='send({{type:"remove_bookmark",url:{js_url}}})'>Delete</button>
  </div>
</div>"#,
                title = escape_html(&bm.title),
                url = escape_html(&bm.url),
            ));
        }
    }
    let body = format!(
        "<div class=\"head\"><h1>Bookmarks</h1><span class=\"pill\">{} saved</span></div>{}",
        state.bookmarks.len(),
        rows
    );
    page_shell("Bookmarks — Zen-RS", &ws.theme, &body)
}

pub fn history_html(state: &ZenState) -> String {
    let ws = state.active_workspace();
    let mut rows = String::new();
    if state.history.is_empty() {
        rows.push_str(
            "<div class=\"row\"><span class=\"mono\">No browsing history yet.</span></div>",
        );
    } else {
        for entry in state.history.iter().take(100) {
            let js_url = serde_json::to_string(&entry.url).unwrap_or_else(|_| "\"\"".to_string());
            let ch = entry
                .title
                .chars()
                .next()
                .unwrap_or('H')
                .to_ascii_uppercase()
                .to_string();
            let fav = favicon_img_tag(&entry.url, &ch, 24);
            rows.push_str(&format!(
                r#"<div class="row"><div style="display:flex;align-items:center;gap:10px;min-width:0;flex:1;">{fav}<div style="min-width:0;"><div><strong>{title}</strong></div><div class="mono">{url}</div></div></div><button class="btn" onclick='send({{type:"navigate",url:{js_url}}})'>Open</button></div>"#,
                title = escape_html(&entry.title),
                url = escape_html(&entry.url),
            ));
        }
    }
    let body = format!(
        r#"<div class="head" style="justify-content:space-between;"><div style="display:flex;align-items:center;gap:12px;"><h1>History</h1><span class="pill">{} entries</span></div><button class="btn secondary" onclick='send({{type:"clear_history"}})'>Clear</button></div>{}"#,
        state.history.len(),
        rows
    );
    page_shell("History — Zen-RS", &ws.theme, &body)
}

pub fn content_guard_script(blocked_hosts_json: &str, cosmetic_css: &str) -> String {
    let css_json = serde_json::to_string(cosmetic_css).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function() {{
  if (window.__zenRsGuardInstalled) return;
  window.__zenRsGuardInstalled = true;
  const blockedPatterns = {blocked_hosts_json};
  const initialCss = {css_json};

  window.__zenFind = (query, backwards) => {{
    if (query && window.find) {{
      window.find(String(query), false, Boolean(backwards), true);
    }}
  }};

  const postIpc = (payload) => {{
    try {{
      if (window.ipc && window.ipc.postMessage) {{
        window.ipc.postMessage(JSON.stringify(payload));
      }}
    }} catch (_) {{}}
  }};

  window.addEventListener('keydown', (e) => {{
    const k = (e.key || '').toLowerCase();
    const mod = e.ctrlKey || e.metaKey;
    if (e.key === 'F12') {{
      e.preventDefault(); postIpc({{ type: 'open_devtools' }}); return;
    }}
    if (e.key === 'F5') {{
      e.preventDefault(); postIpc({{ type: 'reload' }}); return;
    }}
    if (e.altKey && !mod && e.key === 'ArrowLeft') {{
      e.preventDefault(); postIpc({{ type: 'back' }}); return;
    }}
    if (e.altKey && !mod && e.key === 'ArrowRight') {{
      e.preventDefault(); postIpc({{ type: 'forward' }}); return;
    }}
    if (!mod) return;
    if (e.altKey && k === 'c') {{
      e.preventDefault(); postIpc({{ type: 'toggle_compact' }});
    }} else if (e.altKey && k === 's') {{
      e.preventDefault(); postIpc({{ type: 'toggle_split' }});
    }} else if (e.shiftKey && k === 'p') {{
      e.preventDefault(); postIpc({{ type: 'new_private_tab' }});
    }} else if (e.shiftKey && k === 'c') {{
      e.preventDefault(); postIpc({{ type: 'copy_active_url' }});
    }} else if (!e.altKey && !e.shiftKey && k === 't') {{
      e.preventDefault(); postIpc({{ type: 'new_tab' }});
    }} else if (!e.altKey && !e.shiftKey && k === 'w') {{
      e.preventDefault(); postIpc({{ type: 'close_active_tab' }});
    }} else if (!e.altKey && !e.shiftKey && (k === 'l' || k === 'k')) {{
      e.preventDefault(); postIpc({{ type: 'focus_urlbar' }});
    }} else if (!e.altKey && !e.shiftKey && k === 'r') {{
      e.preventDefault(); postIpc({{ type: 'reload' }});
    }} else if (!e.altKey && !e.shiftKey && k === 'f') {{
      e.preventDefault(); postIpc({{ type: 'toggle_find' }});
    }} else if (k === '=' || k === '+') {{
      e.preventDefault(); postIpc({{ type: 'zoom_in' }});
    }} else if (k === '-') {{
      e.preventDefault(); postIpc({{ type: 'zoom_out' }});
    }} else if (k === '0') {{
      e.preventDefault(); postIpc({{ type: 'zoom_reset' }});
    }}
  }}, true);

  const injectCss = (cssText) => {{
    if (!cssText) return;
    const target = document.head || document.documentElement;
    if (!target) {{
      window.addEventListener('DOMContentLoaded', () => injectCss(cssText), {{ once: true }});
      return;
    }}
    let style = document.getElementById('__zen_rs_cosmetic');
    if (!style) {{
      style = document.createElement('style');
      style.id = '__zen_rs_cosmetic';
      target.appendChild(style);
    }}
    style.textContent = cssText;
  }};
  window.__zenRsApplyCosmetic = injectCss;
  injectCss(initialCss);

  const matchPattern = (rawUrl) => {{
    if (typeof rawUrl !== 'string') return null;
    const low = rawUrl.toLowerCase();
    for (const pat of blockedPatterns) {{
      if (low.includes(pat)) return pat;
    }}
    return null;
  }};

  const notifyBlocked = (url, pat) => {{
    postIpc({{
      type: 'content_blocked',
      url: String(url),
      source: location.href,
      filter: '||' + pat + '^'
    }});
  }};

  const origFetch = window.fetch;
  if (origFetch) {{
    window.fetch = function(input) {{
      const u = typeof input === 'string' ? input : (input && input.url) || '';
      const pat = matchPattern(u);
      if (pat) {{
        notifyBlocked(u, pat);
        return Promise.reject(new TypeError('Blocked by Zen-RS Shields'));
      }}
      return origFetch.apply(this, arguments);
    }};
  }}

  const origOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function(method, url) {{
    const pat = matchPattern(url);
    if (pat) {{
      notifyBlocked(url, pat);
      return origOpen.call(this, method, 'about:blank');
    }}
    return origOpen.apply(this, arguments);
  }};

  const origSendBeacon = navigator.sendBeacon;
  if (origSendBeacon) {{
    navigator.sendBeacon = function(url) {{
      const pat = matchPattern(url);
      if (pat) {{
        notifyBlocked(url, pat);
        return false;
      }}
      return origSendBeacon.apply(this, arguments);
    }};
  }}
}})();"#,
        blocked_hosts_json = blocked_hosts_json,
        css_json = css_json,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_and_renders_zen_pages() {
        let mut state = ZenState::default();
        let shields = ShieldsEngine::new();
        assert!(state.toggle_bookmark("<script>xss</script>", "https://example.com/"));

        let bm = bookmarks_html(&state);
        assert!(!bm.contains("<script>xss</script>"));
        assert!(bm.contains("&lt;script&gt;xss&lt;/script&gt;"));

        let nt = newtab_html(&state, &shields);
        assert!(nt.contains("Welcome to a calmer internet"));
        assert!(theme_html(&state).contains("Zen Midnight"));
        assert!(theme_html(&state).contains("Ambient Grain Texture"));
    }

    #[test]
    fn renders_zen_animations_topbar_and_shortcuts() {
        let tb = top_bar_html();
        assert!(tb.contains("__updateTopBar"));
        assert!(tb.contains("findInput"));
        assert!(tb.contains("minimize_window"));
        assert!(tb.contains("drag_resize"));

        let sb = sidebar_html();
        assert!(sb.contains("zen-progress-bar-long-load"));
        assert!(sb.contains("zen-dialog-fade-in"));
        assert!(sb.contains("zen-swipe-add-icon-jump"));
        assert!(sb.contains("#zen-urlbar-notification"));
        assert!(sb.contains("cmdDropdown"));

        let guard = content_guard_script("[]", "");
        assert!(guard.contains("__zenFind"));
        assert!(guard.contains("toggle_compact"));
        assert!(guard.contains("new_private_tab"));
    }
}
