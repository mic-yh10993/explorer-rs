//! Application model and state management
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;

/// Application-wide state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub window_placement: WindowPlacement,
    pub theme: Theme,
    pub current_folder: PathBuf,
    pub view_mode: ViewMode,
    pub sort_by: SortBy,
    pub sort_ascending: bool,
    pub show_hidden_files: bool,
    pub show_extensions: bool,
    pub recent_folders: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WindowPlacement {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
}

impl Default for WindowPlacement {
    fn default() -> Self {
        Self {
            x: 100,
            y: 100,
            width: 1200,
            height: 800,
            maximized: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::System
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ViewMode {
    Icons,
    List,
    Details,
    Tiles,
    Content,
}

impl Default for ViewMode {
    fn default() -> Self {
        ViewMode::Details
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum SortBy {
    Name,
    DateModified,
    DateCreated,
    Size,
    Type,
}

impl Default for SortBy {
    fn default() -> Self {
        SortBy::Name
    }
}

/// File item in a folder view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub path: PathBuf,
    pub name: String,
    pub display_name: String,
    pub is_folder: bool,
    pub size: u64,
    pub date_modified: u64,
    pub date_created: u64,
    pub icon_index: i32,
    pub attributes: u32,
}

impl FileItem {
    pub fn new(path: PathBuf) -> Self {
        let name = path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        Self {
            path: path.clone(),
            name: name.clone(),
            display_name: name,
            is_folder: false,
            size: 0,
            date_modified: 0,
            date_created: 0,
            icon_index: 0,
            attributes: 0,
        }
    }
}

/// Application context shared across modules
pub struct App {
    pub state: AppState,
    pub main_window: Option<HWND>,
    pub file_items: Vec<FileItem>,
    pub settings: Settings,
}

/// User-configurable settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: Theme,
    pub view_mode: ViewMode,
    pub show_hidden_files: bool,
    pub show_extensions: bool,
    pub sort_by: SortBy,
    pub sort_ascending: bool,
    pub window_width: i32,
    pub window_height: i32,
    pub window_maximized: bool,
    pub window_x: i32,
    pub window_y: i32,
    pub single_click_open: bool,
    pub show_tooltips: bool,
    pub show_status_bar: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            view_mode: ViewMode::Details,
            show_hidden_files: false,
            show_extensions: true,
            sort_by: SortBy::Name,
            sort_ascending: true,
            window_width: 1200,
            window_height: 800,
            window_maximized: false,
            window_x: 100,
            window_y: 100,
            single_click_open: false,
            show_tooltips: true,
            show_status_bar: true,
        }
    }
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let settings = Settings::load().unwrap_or_default();
        let state = AppState {
            window_placement: WindowPlacement {
                x: settings.window_x,
                y: settings.window_y,
                width: settings.window_width,
                height: settings.window_height,
                maximized: settings.window_maximized,
            },
            theme: settings.theme,
            current_folder: dirs::document_dir().unwrap_or_else(|| std::env::current_dir().unwrap_or_default()),
            view_mode: settings.view_mode,
            sort_by: settings.sort_by,
            sort_ascending: settings.sort_ascending,
            show_hidden_files: settings.show_hidden_files,
            show_extensions: settings.show_extensions,
            recent_folders: Vec::new(),
        };

        Ok(Self {
            state,
            main_window: None,
            file_items: Vec::new(),
            settings,
        })
    }

    pub fn save_settings(&self) -> anyhow::Result<()> {
        self.settings.save()
    }
}

impl Settings {
    const SETTINGS_KEY: &'static str = "Software\\ExplorerRs\\Settings";

    pub fn load() -> anyhow::Result<Self> {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.create_sub_key(Self::SETTINGS_KEY) {
            // Read settings from registry - simplified for now
        }
        Ok(Self::default())
    }

    pub fn save(&self) -> anyhow::Result<()> {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.create_sub_key(Self::SETTINGS_KEY) {
            // Write settings to registry - simplified for now
        }
        Ok(())
    }
}
