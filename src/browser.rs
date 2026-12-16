use std::cell::RefCell;
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{ResizeDirection, Theme, Window, WindowBuilder};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebView, WebViewBuilder};

use crate::gradient::{generate_css_gradient, preset_themes, WorkspaceTheme};
use crate::icon::build_zen_icon;
use crate::shields::{resolve_omnibox, ShieldsEngine};
use crate::ui::{
    bookmarks_html, content_guard_script, history_html, newtab_html, settings_html, shields_html,
    sidebar_html, theme_html, top_bar_html, SIDEBAR_COMPACT_WIDTH, SIDEBAR_EXPANDED_WIDTH,
    SPLIT_GAP, TOP_BAR_HEIGHT,
};
use crate::workspace::{default_user_filters_path, EssentialItem, TabFolder, ZenState};

#[derive(Debug, Clone)]
enum UserEvent {
    IpcMessage { tab_id: Option<u64>, raw: String },
    TitleChanged { tab_id: u64, title: String },
    PageStarted { tab_id: u64, url: String },
    PageLoaded { tab_id: u64, url: String },
    BlockedNavigation { tab_id: u64 },
    OpenNewTab(String),
    ChromeReady,
    Quit,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcAction {
    NewTab,
    NewPrivateTab,
    SwitchTab {
        id: u64,
    },
    CloseTab {
        id: u64,
    },
    CloseActiveTab,
    DuplicateTab {
        id: u64,
    },
    TogglePin {
        id: u64,
    },
    CycleTabFolder {
        id: u64,
    },
    CreateFolder {
        name: String,
    },
    ToggleFolder {
        id: String,
    },
    DeleteFolder {
        id: String,
    },
    SplitWith {
        id: u64,
    },
    SwapSplit,
    ToggleSplit,
    ToggleCompact,
    Back,
    Forward,
    Reload,
    Navigate {
        url: String,
    },
    OpenOrNavigate {
        url: String,
    },
    SwitchWorkspace {
        id: String,
    },
    CreateWorkspace {
        name: String,
        icon: String,
    },
    ApplyPresetTheme {
        index: usize,
    },
    ApplyCustomTheme {
        c1: [u8; 3],
        c2: [u8; 3],
        angle: i32,
        dark_mode: bool,
    },
    SetGrain {
        grain: f32,
    },
    ToggleBookmark,
    RemoveBookmark {
        url: String,
    },
    AddEssential {
        title: String,
        url: String,
    },
    AddActiveToEssentials,
    RemoveEssential {
        id: String,
    },
    ClearHistory,
    ToggleGlobalShields,
    ToggleSiteShields {
        host: String,
    },
    ToggleHttpsUpgrade,
    ToggleStripTracking,
    CopyActiveUrl,
    FocusUrlbar,
    ToggleFind,
    FindInPage {
        query: String,
        backwards: bool,
    },
    ZoomIn,
    ZoomOut,
    ZoomReset,
    OpenDevtools,
    OpenSettings,
    SetSearchEngine {
        template: String,
    },
    SetHomepage {
        url: String,
    },
    DeleteWorkspace {
        id: String,
    },
    ResetSettings,
    DragWindow,
    DragResize {
        direction: String,
    },
    MinimizeWindow,
    ToggleMaximize,
    CloseWindow,
    ContentBlocked {
        url: String,
        source: String,
        filter: String,
    },
}

#[derive(Debug, Serialize)]
struct SidebarTabInfo {
    id: u64,
    title: String,
    url: String,
    pinned: bool,
    is_private: bool,
    is_loading: bool,
    folder_id: Option<String>,
    split_role: Option<&'static str>,
}

#[derive(Debug, Serialize)]
struct SidebarWorkspaceInfo {
    id: String,
    name: String,
    icon: String,
}

#[derive(Debug, Serialize)]
struct CommandPreviewItem {
    title: String,
    url: String,
}

#[derive(Debug, Serialize)]
struct SidebarSnapshot {
    compact_mode: bool,
    split_active: bool,
    dark_mode: bool,
    gradient_css: String,
    grain: f32,
    active_workspace_id: String,
    active_workspace_name: String,
    active_workspace_icon: String,
    workspaces: Vec<SidebarWorkspaceInfo>,
    folders: Vec<TabFolder>,
    essentials: Vec<EssentialItem>,
    tabs: Vec<SidebarTabInfo>,
    active_tab_id: u64,
    active_url: String,
    can_go_back: bool,
    can_go_forward: bool,
    is_bookmarked: bool,
    shields_active_for_site: bool,
    tab_blocked_count: u64,
    bookmarks_preview: Vec<CommandPreviewItem>,
    history_preview: Vec<CommandPreviewItem>,
}

#[derive(Debug, Serialize)]
struct TopBarSnapshot {
    dark_mode: bool,
    gradient_css: String,
    grain: f32,
    active_title: String,
    active_url: String,
    is_loading: bool,
    is_private: bool,
    split_active: bool,
    active_split_role: Option<&'static str>,
    zoom: f64,
    is_maximized: bool,
}

struct Tab {
    id: u64,
    workspace_id: String,
    folder_id: Option<String>,
    title: String,
    url: String,
    pinned: bool,
    is_private: bool,
    is_loading: bool,
    zoom: f64,
    blocked_count: u64,
    is_internal: bool,
    webview: WebView,
}

struct AppState {
    window: Window,
    sidebar: WebView,
    top_bar: WebView,
    tabs: Vec<Tab>,
    active_tab_id: u64,
    split_pair: Option<(u64, u64)>,
    next_tab_id: u64,
    shields: Rc<RefCell<ShieldsEngine>>,
    storage: ZenState,
    proxy: EventLoopProxy<UserEvent>,
}

impl AppState {
    fn logical_window_size(&self) -> (f64, f64) {
        let size = self.window.inner_size();
        let logical = size.to_logical::<f64>(self.window.scale_factor());
        (logical.width.max(480.0), logical.height.max(320.0))
    }

    fn sidebar_width(&self) -> f64 {
        if self.storage.settings.compact_mode {
            SIDEBAR_COMPACT_WIDTH
        } else {
            SIDEBAR_EXPANDED_WIDTH
        }
    }

    fn default_content_bounds(&self) -> Rect {
        let (w, h) = self.logical_window_size();
        let sw = self.sidebar_width();
        Rect {
            position: LogicalPosition::new(sw, TOP_BAR_HEIGHT).into(),
            size: LogicalSize::new((w - sw).max(160.0), (h - TOP_BAR_HEIGHT).max(160.0)).into(),
        }
    }

    fn layout_all(&self) {
        let (w, h) = self.logical_window_size();
        let sw = self.sidebar_width();
        let _ = self.sidebar.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(sw, h).into(),
        });
        let _ = self.top_bar.set_bounds(Rect {
            position: LogicalPosition::new(sw, 0.0).into(),
            size: LogicalSize::new((w - sw).max(160.0), TOP_BAR_HEIGHT).into(),
        });

        let active_ws = &self.storage.active_workspace_id;
        let valid_split = self.split_pair.filter(|&(l, r)| {
            l != r
                && self
                    .tabs
                    .iter()
                    .any(|t| t.id == l && &t.workspace_id == active_ws)
                && self
                    .tabs
                    .iter()
                    .any(|t| t.id == r && &t.workspace_id == active_ws)
        });

        let content_h = (h - TOP_BAR_HEIGHT).max(160.0);
        if let Some((left_id, right_id)) = valid_split {
            let avail = (w - sw - SPLIT_GAP).max(200.0);
            let left_w = (avail / 2.0).floor();
            let right_w = (avail - left_w).max(100.0);
            let left_bounds = Rect {
                position: LogicalPosition::new(sw, TOP_BAR_HEIGHT).into(),
                size: LogicalSize::new(left_w, content_h).into(),
            };
            let right_bounds = Rect {
                position: LogicalPosition::new(sw + left_w + SPLIT_GAP, TOP_BAR_HEIGHT).into(),
                size: LogicalSize::new(right_w, content_h).into(),
            };
            for tab in &self.tabs {
                if tab.id == left_id {
                    let _ = tab.webview.set_bounds(left_bounds);
                    let _ = tab.webview.set_visible(true);
                } else if tab.id == right_id {
                    let _ = tab.webview.set_bounds(right_bounds);
                    let _ = tab.webview.set_visible(true);
                } else {
                    let _ = tab.webview.set_visible(false);
                }
            }
        } else {
            let full = self.default_content_bounds();
            for tab in &self.tabs {
                if tab.id == self.active_tab_id && &tab.workspace_id == active_ws {
                    let _ = tab.webview.set_bounds(full);
                    let _ = tab.webview.set_visible(true);
                } else {
                    let _ = tab.webview.set_visible(false);
                }
            }
        }
    }

    fn show_toast(&self, msg: &str) {
        if let Ok(json) = serde_json::to_string(msg) {
            let script = format!("if (window.__showToast) window.__showToast({json});");
            let _ = self.sidebar.evaluate_script(&script);
        }
    }

    fn create_tab_opts(
        &mut self,
        initial_input: Option<&str>,
        switch_to_new: bool,
        is_private: bool,
        folder_id: Option<String>,
    ) -> Option<u64> {
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;

        let target = initial_input
            .map(|u| resolve_omnibox(u, &self.storage.settings.search_engine))
            .unwrap_or_else(|| self.storage.settings.homepage.clone());

        let (initial_html, final_url, is_internal, init_script) = {
            let mut shields = self.shields.borrow_mut();
            let blocked_json = shields.blocked_hosts_json();
            if target.starts_with("zen-rs://") {
                let html = self.render_internal_page_locked(&target, &shields);
                let guard = content_guard_script(&blocked_json, "");
                (Some(html), target, true, guard)
            } else {
                let (stripped, _) = shields.strip_tracking_params(&target);
                let (upgraded, _) = shields.upgrade_to_https(&stripped);
                let css = shields.cosmetic_css(&upgraded);
                let guard = content_guard_script(&blocked_json, &css);
                (None, upgraded, false, guard)
            }
        };

        let proxy_ipc = self.proxy.clone();
        let proxy_title = self.proxy.clone();
        let proxy_load = self.proxy.clone();
        let proxy_win = self.proxy.clone();
        let proxy_nav = self.proxy.clone();
        let shields_nav = Rc::clone(&self.shields);

        let bg = if self.storage.active_workspace().theme.dark_mode {
            (16, 16, 20, 255)
        } else {
            (248, 248, 250, 255)
        };

        let mut builder = WebViewBuilder::new()
            .with_bounds(self.default_content_bounds())
            .with_background_color(bg)
            .with_incognito(is_private)
            .with_initialization_script(&init_script)
            .with_ipc_handler(move |req| {
                let _ = proxy_ipc.send_event(UserEvent::IpcMessage {
                    tab_id: Some(tab_id),
                    raw: req.body().clone(),
                });
            })
            .with_document_title_changed_handler(move |title| {
                let _ = proxy_title.send_event(UserEvent::TitleChanged { tab_id, title });
            })
            .with_on_page_load_handler(move |event, url| match event {
                PageLoadEvent::Started => {
                    let _ = proxy_load.send_event(UserEvent::PageStarted { tab_id, url });
                }
                PageLoadEvent::Finished => {
                    let _ = proxy_load.send_event(UserEvent::PageLoaded { tab_id, url });
                }
            })
            .with_new_window_req_handler(move |url, _| {
                let _ = proxy_win.send_event(UserEvent::OpenNewTab(url));
                NewWindowResponse::Deny
            })
            .with_navigation_handler(move |url| {
                if url.starts_with("about:")
                    || url.starts_with("data:")
                    || url.starts_with("zen-rs://")
                {
                    return true;
                }
                let blocked = {
                    let mut shields = shields_nav.borrow_mut();
                    shields.check_request(&url, &url, "document").blocked
                };
                if blocked {
                    let _ = proxy_nav.send_event(UserEvent::BlockedNavigation { tab_id });
                    return false;
                }
                true
            });

        if let Some(html) = initial_html {
            builder = builder.with_html(html);
        } else {
            builder = builder.with_url(&final_url);
        }

        let webview = builder.build_as_child(&self.window).ok()?;
        let tab = Tab {
            id: tab_id,
            workspace_id: self.storage.active_workspace_id.clone(),
            folder_id,
            title: if is_internal {
                internal_title(&final_url)
            } else {
                final_url.clone()
            },
            url: final_url,
            pinned: false,
            is_private,
            is_loading: !is_internal,
            zoom: 1.0,
            blocked_count: 0,
            is_internal,
            webview,
        };
        self.tabs.push(tab);
        if switch_to_new {
            self.active_tab_id = tab_id;
        }
        self.layout_all();
        self.sync_chrome();
        Some(tab_id)
    }

    fn create_tab(&mut self, initial_input: Option<&str>, switch_to_new: bool) -> Option<u64> {
        self.create_tab_opts(initial_input, switch_to_new, false, None)
    }

    fn switch_tab(&mut self, id: u64) {
        if let Some(ws_id) = self
            .tabs
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.workspace_id.clone())
        {
            self.storage.switch_workspace(&ws_id);
        }
        self.active_tab_id = id;
        self.layout_all();
        self.sync_chrome();
    }

    fn close_tab(&mut self, id: u64) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let ws_id = self.tabs[pos].workspace_id.clone();
        if let Some((l, r)) = self.split_pair {
            if l == id || r == id {
                self.split_pair = None;
            }
        }
        let removed = self.tabs.remove(pos);
        drop(removed);

        let next_in_ws = self
            .tabs
            .iter()
            .find(|t| t.workspace_id == ws_id)
            .map(|t| t.id);

        if let Some(nid) = next_in_ws {
            if self.active_tab_id == id {
                self.active_tab_id = nid;
            }
            self.layout_all();
            self.sync_chrome();
        } else if ws_id == self.storage.active_workspace_id {
            self.create_tab(Some("zen-rs://newtab"), true);
        } else {
            self.layout_all();
            self.sync_chrome();
        }
    }

    fn switch_workspace(&mut self, ws_id: &str) {
        if !self.storage.switch_workspace(ws_id) {
            return;
        }
        self.split_pair = None;
        if let Some(existing) = self
            .tabs
            .iter()
            .find(|t| t.workspace_id == ws_id)
            .map(|t| t.id)
        {
            self.active_tab_id = existing;
            self.layout_all();
            self.refresh_internal_tabs();
            self.sync_chrome();
        } else {
            self.create_tab(Some("zen-rs://newtab"), true);
        }
    }

    fn toggle_split(&mut self) {
        if self.split_pair.is_some() {
            self.split_pair = None;
            self.layout_all();
            self.sync_chrome();
            self.show_toast("Split View exited");
            return;
        }

        let left_id = self.active_tab_id;
        let active_ws = self.storage.active_workspace_id.clone();
        let right_opt = self
            .tabs
            .iter()
            .find(|t| t.workspace_id == active_ws && t.id != left_id)
            .map(|t| t.id);

        let right_id = match right_opt {
            Some(id) => Some(id),
            None => self.create_tab(Some("zen-rs://newtab"), false),
        };

        if let Some(rid) = right_id {
            self.split_pair = Some((left_id, rid));
            self.layout_all();
            self.sync_chrome();
            self.show_toast("Split View active");
        }
    }

    fn split_with(&mut self, target_id: u64) {
        let active_id = self.active_tab_id;
        if target_id == active_id {
            self.toggle_split();
            return;
        }
        self.split_pair = Some((active_id, target_id));
        self.layout_all();
        self.sync_chrome();
        self.show_toast("Split View active");
    }

    fn navigate_active(&mut self, raw_input: &str) {
        let resolved = resolve_omnibox(raw_input, &self.storage.settings.search_engine);
        let active_id = self.active_tab_id;

        if resolved.starts_with("zen-rs://") {
            let html = {
                let shields = self.shields.borrow();
                self.render_internal_page_locked(&resolved, &shields)
            };
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == active_id) {
                tab.is_internal = true;
                tab.is_loading = false;
                tab.url = resolved.clone();
                tab.title = internal_title(&resolved);
                let _ = tab.webview.load_html(&html);
            }
            self.sync_chrome();
            return;
        }

        let final_url = {
            let mut shields = self.shields.borrow_mut();
            let (stripped, _) = shields.strip_tracking_params(&resolved);
            let (upgraded, _) = shields.upgrade_to_https(&stripped);
            upgraded
        };

        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == active_id) {
            tab.is_internal = false;
            tab.is_loading = true;
            tab.url = final_url.clone();
            let _ = tab.webview.load_url(&final_url);
        }
        self.sync_chrome();
    }

    fn render_internal_page_locked(&self, url: &str, shields: &ShieldsEngine) -> String {
        let active_url = self
            .tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .map(|t| t.url.as_str())
            .unwrap_or("zen-rs://newtab");

        match url {
            "zen-rs://theme" => theme_html(&self.storage),
            "zen-rs://shields" => {
                let blocks = shields.recent_blocks();
                shields_html(&self.storage, shields, active_url, &blocks)
            }
            "zen-rs://bookmarks" => bookmarks_html(&self.storage),
            "zen-rs://history" => history_html(&self.storage),
            "zen-rs://settings" => settings_html(&self.storage, shields),
            _ => newtab_html(&self.storage, shields),
        }
    }

    fn refresh_internal_tabs(&mut self) {
        let active_ws = self.storage.active_workspace_id.clone();
        let targets: Vec<(u64, String)> = self
            .tabs
            .iter()
            .filter(|t| t.is_internal && t.workspace_id == active_ws)
            .map(|t| (t.id, t.url.clone()))
            .collect();

        for (tid, url) in targets {
            let html = {
                let shields = self.shields.borrow();
                self.render_internal_page_locked(&url, &shields)
            };
            if let Some(tab) = self.tabs.iter().find(|t| t.id == tid) {
                let _ = tab.webview.load_html(&html);
            }
        }
    }

    fn sync_chrome(&self) {
        let ws = self.storage.active_workspace();
        let gradient_css = generate_css_gradient(&ws.theme);
        self.window.set_theme(Some(if ws.theme.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        }));

        let active = self.tabs.iter().find(|t| t.id == self.active_tab_id);
        let active_url = active.map(|t| t.url.clone()).unwrap_or_default();
        let active_title = active.map(|t| t.title.clone()).unwrap_or_default();
        let active_loading = active.map(|t| t.is_loading).unwrap_or(false);
        let active_private = active.map(|t| t.is_private).unwrap_or(false);
        let active_zoom = active.map(|t| t.zoom).unwrap_or(1.0);
        let can_go_back = active
            .and_then(|t| t.webview.can_go_back().ok())
            .unwrap_or(false);
        let can_go_forward = active
            .and_then(|t| t.webview.can_go_forward().ok())
            .unwrap_or(false);
        let tab_blocked_count = active.map(|t| t.blocked_count).unwrap_or(0);
        let shields_active_for_site = {
            let shields = self.shields.borrow();
            let host = crate::shields::host_of(&active_url);
            shields.is_enabled_for_host(host.as_deref())
        };

        let active_split_role = match self.split_pair {
            Some((l, _)) if l == self.active_tab_id => Some("L"),
            Some((_, r)) if r == self.active_tab_id => Some("R"),
            _ => None,
        };

        let tabs_info: Vec<SidebarTabInfo> = self
            .tabs
            .iter()
            .filter(|t| t.workspace_id == ws.id)
            .map(|t| {
                let split_role = match self.split_pair {
                    Some((l, _)) if l == t.id => Some("L"),
                    Some((_, r)) if r == t.id => Some("R"),
                    _ => None,
                };
                SidebarTabInfo {
                    id: t.id,
                    title: t.title.clone(),
                    url: t.url.clone(),
                    pinned: t.pinned,
                    is_private: t.is_private,
                    is_loading: t.is_loading,
                    folder_id: t.folder_id.clone(),
                    split_role,
                }
            })
            .collect();

        let ws_folders: Vec<TabFolder> = self
            .storage
            .folders
            .iter()
            .filter(|f| f.workspace_id == ws.id)
            .cloned()
            .collect();

        let bookmarks_preview: Vec<CommandPreviewItem> = self
            .storage
            .bookmarks
            .iter()
            .take(12)
            .map(|b| CommandPreviewItem {
                title: b.title.clone(),
                url: b.url.clone(),
            })
            .collect();

        let history_preview: Vec<CommandPreviewItem> = self
            .storage
            .history
            .iter()
            .take(12)
            .map(|h| CommandPreviewItem {
                title: h.title.clone(),
                url: h.url.clone(),
            })
            .collect();

        let sidebar_snapshot = SidebarSnapshot {
            compact_mode: self.storage.settings.compact_mode,
            split_active: self.split_pair.is_some(),
            dark_mode: ws.theme.dark_mode,
            gradient_css: gradient_css.clone(),
            grain: ws.theme.grain,
            active_workspace_id: ws.id.clone(),
            active_workspace_name: ws.name.clone(),
            active_workspace_icon: ws.icon.clone(),
            workspaces: self
                .storage
                .workspaces
                .iter()
                .map(|w| SidebarWorkspaceInfo {
                    id: w.id.clone(),
                    name: w.name.clone(),
                    icon: w.icon.clone(),
                })
                .collect(),
            folders: ws_folders,
            essentials: self.storage.essentials.clone(),
            tabs: tabs_info,
            active_tab_id: self.active_tab_id,
            active_url: active_url.clone(),
            can_go_back,
            can_go_forward,
            is_bookmarked: self.storage.is_bookmarked(&active_url),
            shields_active_for_site,
            tab_blocked_count,
            bookmarks_preview,
            history_preview,
        };

        if let Ok(json) = serde_json::to_string(&sidebar_snapshot) {
            let script = format!("if (window.__updateSidebar) window.__updateSidebar({json});");
            let _ = self.sidebar.evaluate_script(&script);
        }

        let top_snapshot = TopBarSnapshot {
            dark_mode: ws.theme.dark_mode,
            gradient_css,
            grain: ws.theme.grain,
            active_title,
            active_url,
            is_loading: active_loading,
            is_private: active_private,
            split_active: self.split_pair.is_some(),
            active_split_role,
            zoom: active_zoom,
            is_maximized: self.window.is_maximized(),
        };

        if let Ok(json) = serde_json::to_string(&top_snapshot) {
            let script = format!("if (window.__updateTopBar) window.__updateTopBar({json});");
            let _ = self.top_bar.evaluate_script(&script);
        }
    }

    fn adjust_zoom(&mut self, delta: Option<f64>) {
        let mut new_zoom = 1.0_f64;
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == self.active_tab_id) {
            new_zoom = match delta {
                Some(d) => (tab.zoom + d).clamp(0.5, 2.0),
                None => 1.0,
            };
            new_zoom = (new_zoom * 10.0).round() / 10.0;
            tab.zoom = new_zoom;
            let _ = tab.webview.zoom(new_zoom);
        }
        self.sync_chrome();
        self.show_toast(&format!("Zoom {}%", (new_zoom * 100.0).round() as i32));
    }

    fn persist_state(&mut self) {
        {
            let shields = self.shields.borrow();
            self.storage.settings.shields_enabled = shields.global_enabled;
            self.storage.settings.https_upgrade = shields.https_upgrade;
            self.storage.settings.strip_tracking = shields.strip_tracking;
            self.storage.site_shields = shields.site_overrides.clone();
            self.storage.total_ads_blocked += shields.ads_blocked;
            self.storage.total_trackers_stripped += shields.trackers_stripped;
            self.storage.total_https_upgrades += shields.https_upgrades;
        }
        let _ = self.storage.save();
    }

    fn handle_ipc(&mut self, source_tab_id: Option<u64>, raw: &str) {
        let Ok(action) = serde_json::from_str::<IpcAction>(raw) else {
            return;
        };
        match action {
            IpcAction::NewTab => {
                self.create_tab(Some("zen-rs://newtab"), true);
            }
            IpcAction::NewPrivateTab => {
                self.create_tab_opts(Some("zen-rs://newtab"), true, true, None);
                self.show_toast("Private Tab opened");
            }
            IpcAction::SwitchTab { id } => self.switch_tab(id),
            IpcAction::CloseTab { id } => self.close_tab(id),
            IpcAction::CloseActiveTab => self.close_tab(self.active_tab_id),
            IpcAction::DuplicateTab { id } => {
                if let Some((url, priv_mode, fld)) = self
                    .tabs
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| (t.url.clone(), t.is_private, t.folder_id.clone()))
                {
                    self.create_tab_opts(Some(&url), true, priv_mode, fld);
                    self.show_toast("Tab duplicated");
                }
            }
            IpcAction::TogglePin { id } => {
                let mut now_pinned = false;
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.pinned = !tab.pinned;
                    now_pinned = tab.pinned;
                }
                self.sync_chrome();
                self.show_toast(if now_pinned {
                    "Tab pinned"
                } else {
                    "Tab unpinned"
                });
            }
            IpcAction::CycleTabFolder { id } => {
                let active_ws = self.storage.active_workspace_id.clone();
                let ws_folders: Vec<(String, String)> = self
                    .storage
                    .folders
                    .iter()
                    .filter(|f| f.workspace_id == active_ws)
                    .map(|f| (f.id.clone(), f.name.clone()))
                    .collect();
                let mut toast_msg = None;
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    if !ws_folders.is_empty() {
                        let next = match tab
                            .folder_id
                            .as_deref()
                            .and_then(|cur| ws_folders.iter().position(|(fid, _)| fid == cur))
                        {
                            None => Some(ws_folders[0].clone()),
                            Some(idx) if idx + 1 < ws_folders.len() => {
                                Some(ws_folders[idx + 1].clone())
                            }
                            Some(_) => None,
                        };
                        match next {
                            Some((fid, fname)) => {
                                tab.folder_id = Some(fid);
                                toast_msg = Some(format!("Moved to {fname}"));
                            }
                            None => {
                                tab.folder_id = None;
                                toast_msg = Some("Removed from folder".to_string());
                            }
                        }
                    }
                }
                self.sync_chrome();
                if let Some(msg) = toast_msg {
                    self.show_toast(&msg);
                }
            }
            IpcAction::CreateFolder { name } => {
                let ws_id = self.storage.active_workspace_id.clone();
                let folder = self.storage.add_folder(&ws_id, &name);
                let _ = self.storage.save();
                self.sync_chrome();
                self.show_toast(&format!("Folder \"{}\" created", folder.name));
            }
            IpcAction::ToggleFolder { id } => {
                self.storage.toggle_folder_collapsed(&id);
                let _ = self.storage.save();
                self.sync_chrome();
            }
            IpcAction::DeleteFolder { id } => {
                for tab in &mut self.tabs {
                    if tab.folder_id.as_deref() == Some(id.as_str()) {
                        tab.folder_id = None;
                    }
                }
                self.storage.remove_folder(&id);
                let _ = self.storage.save();
                self.sync_chrome();
                self.show_toast("Folder removed");
            }
            IpcAction::SplitWith { id } => self.split_with(id),
            IpcAction::SwapSplit => {
                if let Some((l, r)) = self.split_pair {
                    self.split_pair = Some((r, l));
                    self.layout_all();
                    self.sync_chrome();
                    self.show_toast("Split panes swapped");
                }
            }
            IpcAction::ToggleSplit => self.toggle_split(),
            IpcAction::ToggleCompact => {
                self.storage.settings.compact_mode = !self.storage.settings.compact_mode;
                let _ = self.storage.save();
                self.layout_all();
                self.refresh_internal_tabs();
                self.sync_chrome();
            }
            IpcAction::Back => {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    let _ = tab.webview.go_back();
                }
            }
            IpcAction::Forward => {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    let _ = tab.webview.go_forward();
                }
            }
            IpcAction::Reload => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == self.active_tab_id) {
                    if tab.is_internal {
                        self.refresh_internal_tabs();
                    } else {
                        tab.is_loading = true;
                        let _ = tab.webview.reload();
                        self.sync_chrome();
                    }
                }
            }
            IpcAction::Navigate { url } => self.navigate_active(&url),
            IpcAction::OpenOrNavigate { url } => {
                if let Some(existing) = self
                    .tabs
                    .iter()
                    .find(|t| t.workspace_id == self.storage.active_workspace_id && t.url == url)
                    .map(|t| t.id)
                {
                    self.switch_tab(existing);
                } else {
                    self.navigate_active(&url);
                }
            }
            IpcAction::SwitchWorkspace { id } => self.switch_workspace(&id),
            IpcAction::CreateWorkspace { name, icon } => {
                let theme = self.storage.active_workspace().theme.clone();
                let ws = self.storage.add_workspace(&name, &icon, theme);
                let _ = self.storage.save();
                self.create_tab(Some("zen-rs://newtab"), true);
                self.show_toast(&format!("Workspace \"{}\" created", ws.name));
            }
            IpcAction::ApplyPresetTheme { index } => {
                let presets = preset_themes();
                if let Some(theme) = presets.get(index).cloned() {
                    let t_name = theme.name.clone();
                    self.storage.set_active_theme(theme);
                    let _ = self.storage.save();
                    self.refresh_internal_tabs();
                    self.sync_chrome();
                    self.show_toast(&format!("Theme: {t_name}"));
                }
            }
            IpcAction::ApplyCustomTheme {
                c1,
                c2,
                angle,
                dark_mode,
            } => {
                let cur = self.storage.active_workspace().theme.clone();
                let theme = WorkspaceTheme {
                    name: "Custom OKLab".to_string(),
                    stops: vec![c1, c2],
                    angle,
                    opacity: cur.opacity,
                    grain: cur.grain,
                    dark_mode,
                };
                self.storage.set_active_theme(theme);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.sync_chrome();
                self.show_toast("Custom gradient applied");
            }
            IpcAction::SetGrain { grain } => {
                self.storage.set_active_grain(grain);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.sync_chrome();
            }
            IpcAction::ToggleBookmark => {
                let mut added = false;
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    added = self.storage.toggle_bookmark(&tab.title, &tab.url);
                    let _ = self.storage.save();
                }
                self.refresh_internal_tabs();
                self.sync_chrome();
                self.show_toast(if added {
                    "Bookmark saved"
                } else {
                    "Bookmark removed"
                });
            }
            IpcAction::RemoveBookmark { url } => {
                self.storage.remove_bookmark(&url);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.sync_chrome();
            }
            IpcAction::AddEssential { title, url } => {
                let resolved = resolve_omnibox(&url, &self.storage.settings.search_engine);
                self.storage.add_essential(&title, &resolved);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.sync_chrome();
                self.show_toast("Added to Essentials");
            }
            IpcAction::AddActiveToEssentials => {
                if let Some((title, url)) = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| (t.title.clone(), t.url.clone()))
                {
                    if url.starts_with("zen-rs://") {
                        self.show_toast("Open a web page to pin as Essential");
                    } else {
                        self.storage.add_essential(&title, &url);
                        let _ = self.storage.save();
                        self.refresh_internal_tabs();
                        self.sync_chrome();
                        self.show_toast("Pinned to Essentials");
                    }
                }
            }
            IpcAction::RemoveEssential { id } => {
                self.storage.remove_essential(&id);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.sync_chrome();
            }
            IpcAction::ClearHistory => {
                self.storage.clear_history();
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.show_toast("History cleared");
            }
            IpcAction::ToggleGlobalShields => {
                self.shields.borrow_mut().global_enabled ^= true;
                self.refresh_internal_tabs();
                self.sync_chrome();
            }
            IpcAction::ToggleSiteShields { host } => {
                {
                    let mut shields = self.shields.borrow_mut();
                    let cur = shields.is_enabled_for_host(Some(&host));
                    shields.set_site_override(&host, Some(!cur));
                }
                self.refresh_internal_tabs();
                self.sync_chrome();
            }
            IpcAction::ToggleHttpsUpgrade => {
                self.shields.borrow_mut().https_upgrade ^= true;
                self.refresh_internal_tabs();
            }
            IpcAction::ToggleStripTracking => {
                self.shields.borrow_mut().strip_tracking ^= true;
                self.refresh_internal_tabs();
            }
            IpcAction::CopyActiveUrl => {
                if let Some(url) = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                {
                    if let Ok(json_url) = serde_json::to_string(&url) {
                        let js = format!("if (window.__copyText) window.__copyText({json_url});");
                        let _ = self.sidebar.evaluate_script(&js);
                        self.show_toast("URL copied to clipboard");
                    }
                }
            }
            IpcAction::FocusUrlbar => {
                if self.storage.settings.compact_mode {
                    self.storage.settings.compact_mode = false;
                    self.layout_all();
                    self.sync_chrome();
                }
                let _ = self.sidebar.focus();
                let _ = self
                    .sidebar
                    .evaluate_script("if (window.__focusUrlBar) window.__focusUrlBar();");
            }
            IpcAction::ToggleFind => {
                let _ = self.top_bar.focus();
                let _ = self
                    .top_bar
                    .evaluate_script("if (window.__toggleFindBar) window.__toggleFindBar(true);");
            }
            IpcAction::FindInPage { query, backwards } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    if let Ok(q_json) = serde_json::to_string(&query) {
                        let js = format!(
                            "if (window.__zenFind) window.__zenFind({q_json}, {backwards});"
                        );
                        let _ = tab.webview.evaluate_script(&js);
                    }
                }
            }
            IpcAction::ZoomIn => self.adjust_zoom(Some(0.1)),
            IpcAction::ZoomOut => self.adjust_zoom(Some(-0.1)),
            IpcAction::ZoomReset => self.adjust_zoom(None),
            IpcAction::OpenDevtools => {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    tab.webview.open_devtools();
                }
            }
            IpcAction::OpenSettings => {
                self.navigate_active("zen-rs://settings");
            }
            IpcAction::SetSearchEngine { template } => {
                self.storage.set_search_engine(&template);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.show_toast("Search engine saved");
            }
            IpcAction::SetHomepage { url } => {
                self.storage.set_homepage(&url);
                let _ = self.storage.save();
                self.refresh_internal_tabs();
                self.show_toast("Homepage saved");
            }
            IpcAction::DeleteWorkspace { id } => {
                if self.storage.remove_workspace(&id) {
                    if let Some((l, r)) = self.split_pair {
                        let l_del = self.tabs.iter().any(|t| t.id == l && t.workspace_id == id);
                        let r_del = self.tabs.iter().any(|t| t.id == r && t.workspace_id == id);
                        if l_del || r_del {
                            self.split_pair = None;
                        }
                    }
                    self.tabs.retain(|t| t.workspace_id != id);
                    let active_ws = self.storage.active_workspace_id.clone();
                    if !self
                        .tabs
                        .iter()
                        .any(|t| t.id == self.active_tab_id && t.workspace_id == active_ws)
                    {
                        if let Some(existing) = self
                            .tabs
                            .iter()
                            .find(|t| t.workspace_id == active_ws)
                            .map(|t| t.id)
                        {
                            self.active_tab_id = existing;
                        } else {
                            self.create_tab(Some("zen-rs://newtab"), true);
                        }
                    }
                    let _ = self.storage.save();
                    self.layout_all();
                    self.refresh_internal_tabs();
                    self.sync_chrome();
                    self.show_toast("Workspace deleted");
                } else {
                    self.show_toast("Cannot delete the last workspace");
                }
            }
            IpcAction::ResetSettings => {
                self.storage.reset_settings();
                {
                    let mut shields = self.shields.borrow_mut();
                    shields.global_enabled = self.storage.settings.shields_enabled;
                    shields.https_upgrade = self.storage.settings.https_upgrade;
                    shields.strip_tracking = self.storage.settings.strip_tracking;
                }
                let _ = self.storage.save();
                self.layout_all();
                self.refresh_internal_tabs();
                self.sync_chrome();
                self.show_toast("Settings reset to defaults");
            }
            IpcAction::DragWindow => {
                let _ = self.window.drag_window();
            }
            IpcAction::DragResize { direction } => {
                if let Some(dir) = parse_resize_direction(&direction) {
                    let _ = self.window.drag_resize_window(dir);
                }
            }
            IpcAction::MinimizeWindow => {
                self.window.set_minimized(true);
            }
            IpcAction::ToggleMaximize => {
                self.window.set_maximized(!self.window.is_maximized());
                self.sync_chrome();
            }
            IpcAction::CloseWindow => {
                self.persist_state();
                let _ = self.proxy.send_event(UserEvent::Quit);
            }
            IpcAction::ContentBlocked {
                url,
                source,
                filter,
            } => {
                self.shields
                    .borrow_mut()
                    .record_external_block(&url, &source, &filter);
                if let Some(tid) = source_tab_id {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tid) {
                        tab.blocked_count += 1;
                    }
                }
                self.sync_chrome();
            }
        }
    }
}

fn parse_resize_direction(dir: &str) -> Option<ResizeDirection> {
    match dir {
        "North" => Some(ResizeDirection::North),
        "South" => Some(ResizeDirection::South),
        "East" => Some(ResizeDirection::East),
        "West" => Some(ResizeDirection::West),
        "NorthEast" => Some(ResizeDirection::NorthEast),
        "NorthWest" => Some(ResizeDirection::NorthWest),
        "SouthEast" => Some(ResizeDirection::SouthEast),
        "SouthWest" => Some(ResizeDirection::SouthWest),
        _ => None,
    }
}

fn internal_title(url: &str) -> String {
    match url {
        "zen-rs://theme" => "Theme Studio".to_string(),
        "zen-rs://shields" => "Shields".to_string(),
        "zen-rs://bookmarks" => "Bookmarks".to_string(),
        "zen-rs://history" => "History".to_string(),
        "zen-rs://settings" => "Settings".to_string(),
        _ => "New Tab".to_string(),
    }
}

pub fn run(initial_url: Option<String>) {
    let storage = ZenState::load_default();
    let mut shields = ShieldsEngine::new();
    let filters_path = default_user_filters_path();
    if filters_path.exists() {
        let _ = shields.load_user_rules_file(&filters_path);
    }
    shields.global_enabled = storage.settings.shields_enabled;
    shields.https_upgrade = storage.settings.https_upgrade;
    shields.strip_tracking = storage.settings.strip_tracking;
    shields.site_overrides = storage.site_shields.clone();

    let shields = Rc::new(RefCell::new(shields));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let dark_mode = storage.active_workspace().theme.dark_mode;
    let initial_theme = if dark_mode { Theme::Dark } else { Theme::Light };

    let mut wb = WindowBuilder::new()
        .with_title("Zen-RS — Welcome to a calmer internet")
        .with_inner_size(tao::dpi::LogicalSize::new(1360.0, 860.0))
        .with_decorations(false)
        .with_resizable(true)
        .with_theme(Some(initial_theme))
        .with_window_icon(build_zen_icon());

    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        wb = wb.with_undecorated_shadow(true);
    }

    let window = wb.build(&event_loop).expect("create zen-rs window");

    let logical = window.inner_size().to_logical::<f64>(window.scale_factor());
    let win_w = logical.width.max(480.0);
    let win_h = logical.height.max(320.0);
    let sw = if storage.settings.compact_mode {
        SIDEBAR_COMPACT_WIDTH
    } else {
        SIDEBAR_EXPANDED_WIDTH
    };
    let chrome_bg = if dark_mode {
        (16, 16, 20, 255)
    } else {
        (244, 244, 246, 255)
    };

    let sidebar_proxy = proxy.clone();
    let sidebar_ready_proxy = proxy.clone();
    let sidebar = WebViewBuilder::new()
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(sw, win_h).into(),
        })
        .with_background_color(chrome_bg)
        .with_html(sidebar_html())
        .with_on_page_load_handler(move |ev, _| {
            if matches!(ev, PageLoadEvent::Finished) {
                let _ = sidebar_ready_proxy.send_event(UserEvent::ChromeReady);
            }
        })
        .with_ipc_handler(move |req| {
            let _ = sidebar_proxy.send_event(UserEvent::IpcMessage {
                tab_id: None,
                raw: req.body().clone(),
            });
        })
        .build_as_child(&window)
        .expect("create zen sidebar webview");

    let topbar_proxy = proxy.clone();
    let topbar_ready_proxy = proxy.clone();
    let top_bar = WebViewBuilder::new()
        .with_bounds(Rect {
            position: LogicalPosition::new(sw, 0.0).into(),
            size: LogicalSize::new((win_w - sw).max(160.0), TOP_BAR_HEIGHT).into(),
        })
        .with_background_color(chrome_bg)
        .with_html(top_bar_html())
        .with_on_page_load_handler(move |ev, _| {
            if matches!(ev, PageLoadEvent::Finished) {
                let _ = topbar_ready_proxy.send_event(UserEvent::ChromeReady);
            }
        })
        .with_ipc_handler(move |req| {
            let _ = topbar_proxy.send_event(UserEvent::IpcMessage {
                tab_id: None,
                raw: req.body().clone(),
            });
        })
        .build_as_child(&window)
        .expect("create zen top bar webview");

    let mut app = AppState {
        window,
        sidebar,
        top_bar,
        tabs: Vec::new(),
        active_tab_id: 0,
        split_pair: None,
        next_tab_id: 1,
        shields,
        storage,
        proxy,
    };

    app.create_tab(initial_url.as_deref(), true);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.persist_state();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                app.layout_all();
                app.sync_chrome();
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::IpcMessage { tab_id, raw } => app.handle_ipc(tab_id, &raw),
                UserEvent::ChromeReady => app.sync_chrome(),
                UserEvent::Quit => *control_flow = ControlFlow::Exit,
                UserEvent::TitleChanged { tab_id, title } => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !tab.is_internal && !title.trim().is_empty() {
                            tab.title = title;
                        }
                    }
                    app.sync_chrome();
                }
                UserEvent::PageStarted { tab_id, url } => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !tab.is_internal && !url.starts_with("about:") && !url.starts_with("data:")
                        {
                            tab.is_loading = true;
                            tab.url = url;
                        }
                    }
                    app.sync_chrome();
                }
                UserEvent::PageLoaded { tab_id, url } => {
                    let mut cosmetic = String::new();
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.is_loading = false;
                        if !tab.is_internal && !url.starts_with("about:") && !url.starts_with("data:")
                        {
                            tab.url = url.clone();
                            if !tab.is_private {
                                app.storage.record_visit(&tab.title, &url);
                            }
                            let shields = app.shields.borrow();
                            let host = crate::shields::host_of(&url);
                            if shields.is_enabled_for_host(host.as_deref()) {
                                cosmetic = shields.cosmetic_css(&url);
                            }
                        }
                    }
                    if !cosmetic.is_empty() {
                        if let Some(tab) = app.tabs.iter().find(|t| t.id == tab_id) {
                            if let Ok(css_json) = serde_json::to_string(&cosmetic) {
                                let js = format!(
                                    "if (window.__zenRsApplyCosmetic) window.__zenRsApplyCosmetic({css_json});"
                                );
                                let _ = tab.webview.evaluate_script(&js);
                            }
                        }
                    }
                    app.sync_chrome();
                }
                UserEvent::BlockedNavigation { tab_id } => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.blocked_count += 1;
                    }
                    app.sync_chrome();
                }
                UserEvent::OpenNewTab(url) => {
                    app.create_tab(Some(&url), true);
                }
            },
            _ => {}
        }
    });
}
