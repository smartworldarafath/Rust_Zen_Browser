use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::gradient::{preset_themes, WorkspaceTheme};
use crate::shields::DEFAULT_SEARCH_TEMPLATE;

const MAX_HISTORY_ENTRIES: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub theme: WorkspaceTheme,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EssentialItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub badge: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabFolder {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub added_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ZenSettings {
    pub compact_mode: bool,
    pub shields_enabled: bool,
    pub https_upgrade: bool,
    pub strip_tracking: bool,
    pub search_engine: String,
    pub homepage: String,
}

impl Default for ZenSettings {
    fn default() -> Self {
        Self {
            compact_mode: false,
            shields_enabled: true,
            https_upgrade: true,
            strip_tracking: true,
            search_engine: DEFAULT_SEARCH_TEMPLATE.to_string(),
            homepage: "zen-rs://newtab".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ZenState {
    pub settings: ZenSettings,
    pub workspaces: Vec<Workspace>,
    pub active_workspace_id: String,
    pub folders: Vec<TabFolder>,
    pub essentials: Vec<EssentialItem>,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub site_shields: HashMap<String, bool>,
    pub total_ads_blocked: u64,
    pub total_trackers_stripped: u64,
    pub total_https_upgrades: u64,
    #[serde(skip)]
    storage_path: PathBuf,
}

impl Default for ZenState {
    fn default() -> Self {
        let workspaces = default_workspaces();
        let active_workspace_id = workspaces[0].id.clone();
        Self {
            settings: ZenSettings::default(),
            workspaces,
            active_workspace_id,
            folders: Vec::new(),
            essentials: default_essentials(),
            bookmarks: default_bookmarks(),
            history: Vec::new(),
            site_shields: HashMap::new(),
            total_ads_blocked: 0,
            total_trackers_stripped: 0,
            total_https_upgrades: 0,
            storage_path: default_state_path(),
        }
    }
}

impl ZenState {
    pub fn load_default() -> Self {
        Self::load_from(default_state_path())
    }

    pub fn load_from(path: PathBuf) -> Self {
        let mut state = match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str::<ZenState>(&raw).unwrap_or_default(),
            Err(_) => ZenState::default(),
        };
        if state.workspaces.is_empty() {
            state.workspaces = default_workspaces();
        }
        if !state
            .workspaces
            .iter()
            .any(|w| w.id == state.active_workspace_id)
        {
            state.active_workspace_id = state.workspaces[0].id.clone();
        }
        state.storage_path = path;
        state
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.storage_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        fs::write(&self.storage_path, json)
    }

    pub fn active_workspace(&self) -> &Workspace {
        self.workspaces
            .iter()
            .find(|w| w.id == self.active_workspace_id)
            .unwrap_or(&self.workspaces[0])
    }

    pub fn active_workspace_mut(&mut self) -> &mut Workspace {
        let target_id = self.active_workspace_id.clone();
        if let Some(pos) = self.workspaces.iter().position(|w| w.id == target_id) {
            &mut self.workspaces[pos]
        } else {
            &mut self.workspaces[0]
        }
    }

    pub fn switch_workspace(&mut self, id: &str) -> bool {
        if self.workspaces.iter().any(|w| w.id == id) {
            self.active_workspace_id = id.to_string();
            true
        } else {
            false
        }
    }

    pub fn add_workspace(&mut self, name: &str, icon: &str, theme: WorkspaceTheme) -> Workspace {
        let clean_name = if name.trim().is_empty() {
            format!("Space {}", self.workspaces.len() + 1)
        } else {
            name.trim().to_string()
        };
        let clean_icon = if icon.trim().is_empty() {
            "✦".to_string()
        } else {
            icon.trim().to_string()
        };
        let id = format!("ws-{}-{}", self.workspaces.len() + 1, now_epoch());
        let ws = Workspace {
            id: id.clone(),
            name: clean_name,
            icon: clean_icon,
            theme,
        };
        self.workspaces.push(ws.clone());
        self.active_workspace_id = id;
        ws
    }

    pub fn set_active_theme(&mut self, theme: WorkspaceTheme) {
        self.active_workspace_mut().theme = theme;
    }

    pub fn set_active_grain(&mut self, grain: f32) {
        self.active_workspace_mut().theme.grain = grain.clamp(0.0, 1.0);
    }

    pub fn add_folder(&mut self, workspace_id: &str, name: &str) -> TabFolder {
        let count_in_ws = self
            .folders
            .iter()
            .filter(|f| f.workspace_id == workspace_id)
            .count();
        let clean_name = if name.trim().is_empty() {
            format!("Folder {}", count_in_ws + 1)
        } else {
            name.trim().to_string()
        };
        let folder = TabFolder {
            id: format!("fld-{}-{}", self.folders.len() + 1, now_epoch()),
            workspace_id: workspace_id.to_string(),
            name: clean_name,
            collapsed: false,
        };
        self.folders.push(folder.clone());
        folder
    }

    pub fn toggle_folder_collapsed(&mut self, folder_id: &str) -> bool {
        if let Some(folder) = self.folders.iter_mut().find(|f| f.id == folder_id) {
            folder.collapsed = !folder.collapsed;
            true
        } else {
            false
        }
    }

    pub fn remove_folder(&mut self, folder_id: &str) -> bool {
        let before = self.folders.len();
        self.folders.retain(|f| f.id != folder_id);
        self.folders.len() != before
    }

    pub fn set_search_engine(&mut self, template: &str) {
        let trimmed = template.trim();
        self.settings.search_engine = if trimmed.is_empty() {
            DEFAULT_SEARCH_TEMPLATE.to_string()
        } else {
            trimmed.to_string()
        };
    }

    pub fn set_homepage(&mut self, url: &str) {
        let trimmed = url.trim();
        self.settings.homepage = if trimmed.is_empty() {
            "zen-rs://newtab".to_string()
        } else {
            trimmed.to_string()
        };
    }

    pub fn remove_workspace(&mut self, id: &str) -> bool {
        if self.workspaces.len() <= 1 {
            return false;
        }
        let before = self.workspaces.len();
        self.workspaces.retain(|w| w.id != id);
        if self.workspaces.len() == before {
            return false;
        }
        self.folders.retain(|f| f.workspace_id != id);
        if self.active_workspace_id == id {
            self.active_workspace_id = self.workspaces[0].id.clone();
        }
        true
    }

    pub fn reset_settings(&mut self) {
        self.settings = ZenSettings::default();
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, title: &str, url: &str) -> bool {
        if let Some(pos) = self.bookmarks.iter().position(|b| b.url == url) {
            self.bookmarks.remove(pos);
            false
        } else {
            let clean_title = if title.trim().is_empty() { url } else { title };
            self.bookmarks.insert(
                0,
                Bookmark {
                    title: clean_title.to_string(),
                    url: url.to_string(),
                    added_epoch: now_epoch(),
                },
            );
            true
        }
    }

    pub fn remove_bookmark(&mut self, url: &str) -> bool {
        let before = self.bookmarks.len();
        self.bookmarks.retain(|b| b.url != url);
        self.bookmarks.len() != before
    }

    pub fn add_essential(&mut self, title: &str, url: &str) {
        if url.starts_with("zen-rs://") || self.essentials.iter().any(|e| e.url == url) {
            return;
        }
        let clean_title = if title.trim().is_empty() { url } else { title };
        let badge = clean_title
            .chars()
            .next()
            .unwrap_or('Z')
            .to_ascii_uppercase()
            .to_string();
        self.essentials.push(EssentialItem {
            id: format!("ess-{}", now_epoch()),
            title: clean_title.to_string(),
            url: url.to_string(),
            badge,
        });
    }

    pub fn remove_essential(&mut self, id: &str) {
        self.essentials.retain(|e| e.id != id);
    }

    pub fn record_visit(&mut self, title: &str, url: &str) {
        if url.starts_with("zen-rs://") || url == "about:blank" {
            return;
        }
        let clean_title = if title.trim().is_empty() { url } else { title };
        if let Some(first) = self.history.first_mut() {
            if first.url == url {
                first.title = clean_title.to_string();
                first.visited_epoch = now_epoch();
                return;
            }
        }
        self.history.insert(
            0,
            HistoryEntry {
                title: clean_title.to_string(),
                url: url.to_string(),
                visited_epoch: now_epoch(),
            },
        );
        self.history.truncate(MAX_HISTORY_ENTRIES);
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }
}

pub fn app_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("zen-rs")
}

pub fn default_state_path() -> PathBuf {
    app_data_dir().join("state.json")
}

pub fn default_user_filters_path() -> PathBuf {
    app_data_dir().join("filters.txt")
}

fn default_workspaces() -> Vec<Workspace> {
    let presets = preset_themes();
    vec![
        Workspace {
            id: "ws-personal".to_string(),
            name: "Personal".to_string(),
            icon: "✦".to_string(),
            theme: presets[0].clone(),
        },
        Workspace {
            id: "ws-work".to_string(),
            name: "Work".to_string(),
            icon: "⌘".to_string(),
            theme: presets[3].clone(),
        },
        Workspace {
            id: "ws-research".to_string(),
            name: "Research".to_string(),
            icon: "◈".to_string(),
            theme: presets[1].clone(),
        },
    ]
}

fn default_essentials() -> Vec<EssentialItem> {
    vec![
        EssentialItem {
            id: "ess-search".to_string(),
            title: "Search".to_string(),
            url: "https://duckduckgo.com/".to_string(),
            badge: "S".to_string(),
        },
        EssentialItem {
            id: "ess-github".to_string(),
            title: "GitHub".to_string(),
            url: "https://github.com/zen-browser/desktop".to_string(),
            badge: "G".to_string(),
        },
        EssentialItem {
            id: "ess-youtube".to_string(),
            title: "YouTube".to_string(),
            url: "https://www.youtube.com/".to_string(),
            badge: "Y".to_string(),
        },
        EssentialItem {
            id: "ess-rust".to_string(),
            title: "Rust".to_string(),
            url: "https://www.rust-lang.org/".to_string(),
            badge: "R".to_string(),
        },
    ]
}

fn default_bookmarks() -> Vec<Bookmark> {
    vec![
        Bookmark {
            title: "Zen Browser".to_string(),
            url: "https://zen-browser.app/".to_string(),
            added_epoch: 0,
        },
        Bookmark {
            title: "Zen GitHub".to_string(),
            url: "https://github.com/zen-browser/desktop".to_string(),
            added_epoch: 0,
        },
        Bookmark {
            title: "Rust Language".to_string(),
            url: "https://www.rust-lang.org/".to_string(),
            added_epoch: 0,
        },
    ]
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_state_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "zen_rs_test_{}_{}_{}.json",
            name,
            std::process::id(),
            now_epoch()
        ))
    }

    #[test]
    fn persists_workspaces_essentials_and_history() {
        let path = temp_state_path("roundtrip");
        let _ = fs::remove_file(&path);

        let mut state = ZenState::load_from(path.clone());
        assert_eq!(state.workspaces.len(), 3);
        let custom = state.add_workspace("Design", "✎", preset_themes()[2].clone());
        assert_eq!(state.active_workspace_id, custom.id);

        state.add_essential("Docs.rs", "https://docs.rs/");
        state.record_visit("Docs.rs", "https://docs.rs/");
        state.save().expect("save state");

        let reloaded = ZenState::load_from(path.clone());
        assert_eq!(reloaded.workspaces.len(), 4);
        assert_eq!(reloaded.active_workspace().name, "Design");
        assert!(reloaded
            .essentials
            .iter()
            .any(|e| e.url == "https://docs.rs/"));
        assert_eq!(reloaded.history.len(), 1);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn skips_internal_urls_and_dedups_visits() {
        let path = temp_state_path("dedup");
        let mut state = ZenState::load_from(path);
        state.record_visit("New Tab", "zen-rs://newtab");
        assert!(state.history.is_empty());

        state.record_visit("One", "https://example.com/");
        state.record_visit("Two", "https://example.com/");
        assert_eq!(state.history.len(), 1);
        assert_eq!(state.history[0].title, "Two");
    }

    #[test]
    fn persists_tab_folders_and_grain() {
        let path = temp_state_path("folders_grain");
        let _ = fs::remove_file(&path);

        let mut state = ZenState::load_from(path.clone());
        let ws_id = state.active_workspace_id.clone();
        let folder = state.add_folder(&ws_id, "Reading");
        assert_eq!(folder.name, "Reading");
        assert!(!folder.collapsed);

        assert!(state.toggle_folder_collapsed(&folder.id));
        state.set_active_grain(0.85);
        state.save().expect("save folder state");

        let mut reloaded = ZenState::load_from(path.clone());
        assert_eq!(reloaded.folders.len(), 1);
        assert!(reloaded.folders[0].collapsed);
        assert!((reloaded.active_workspace().theme.grain - 0.85).abs() < 0.001);
        assert!(reloaded.remove_folder(&folder.id));
        assert!(reloaded.folders.is_empty());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn updates_settings_and_removes_workspace() {
        let path = temp_state_path("settings_ws");
        let mut state = ZenState::load_from(path);
        state.set_search_engine("https://www.google.com/search?q=%s");
        assert_eq!(
            state.settings.search_engine,
            "https://www.google.com/search?q=%s"
        );
        state.set_homepage("https://zen-browser.app/");
        assert_eq!(state.settings.homepage, "https://zen-browser.app/");

        let active_id = state.active_workspace_id.clone();
        assert!(state.remove_workspace(&active_id));
        assert_eq!(state.workspaces.len(), 2);
        assert_ne!(state.active_workspace_id, active_id);

        let second_id = state.workspaces[0].id.clone();
        assert!(state.remove_workspace(&second_id));
        assert_eq!(state.workspaces.len(), 1);
        let last_id = state.workspaces[0].id.clone();
        assert!(!state.remove_workspace(&last_id));

        state.reset_settings();
        assert_eq!(state.settings.search_engine, DEFAULT_SEARCH_TEMPLATE);
        assert_eq!(state.settings.homepage, "zen-rs://newtab");
    }
}
