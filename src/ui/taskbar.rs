//! Taskbar integration - thumbnails, progress, jump lists
//! Implements ITaskbarList3, ITaskbarList4 for Windows 10+ taskbar features

use windows::core::{Interface, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use std::sync::atomic::{AtomicU32, Ordering};

// ITaskbarList3 GUID: 56FDF344-FD6D-11d0-958A-006097C9A090
const IID_ITaskbarList3: GUID = GUID::from_u128(0x56FDF344FD6D11D0958A006097C9A090);

// ITaskbarList4 GUID for Win10+: 602D0611-7E96-4964-A119-40911D85D799
const IID_ITaskbarList4: GUID = GUID::from_u128(0x602D06117E964964A11940911D85D799);

/// Taskbar progress state enumeration
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TaskbarProgressState {
    /// No progress
    None,
    /// Indeterminate progress (marquee)
    Indeterminate,
    /// Normal progress (solid)
    Normal,
    /// Error (red)
    Error,
    /// Paused (yellow)
    Paused,
}

/// Taskbar overlay icon mode
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TaskbarOverlay {
    /// No overlay
    None,
    /// Default overlay (waiting)
    Waiting,
    /// Progress in overlay
    Progress,
    /// Error overlay (red X)
    Error,
    /// Custom overlay (specified by resource ID)
    Custom(u32),
}

/// Taskbar progress value ranges
#[derive(Debug, Clone, Copy)]
pub struct TaskbarProgressValue {
    /// Current progress value
    pub current: u64,
    /// Maximum progress value
    pub maximum: u64,
    /// Whether state should be updated
    pub update_state: bool,
}

/// Jump list command destination
#[derive(Debug, Clone)]
pub struct JumpListDestination {
    /// Title shown in jump list
    pub title: String,
    /// Optional description
    pub description: Option<String>,
    /// Optional application user model ID
    pub app_id: Option<String>,
    /// Optional icon resource path
    pub icon_path: Option<String>,
    /// Optional command line arguments
    pub args: Option<String>,
}

/// Jump list separator marker
pub struct JumpListSeparator;

/// Jump list file item
pub struct JumpListFile {
    /// File path
    pub path: String,
    /// Optional title override
    pub title: Option<String>,
    /// Optional description
    pub description: Option<String>,
}

impl JumpListFile {
    /// Create a new jump list file from a path
    pub fn from_path(path: &str) -> Result<Self> {
        let p = std::path::Path::new(path);
        let title = p.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        
        Ok(JumpListFile {
            path: path.to_string(),
            title: Some(title),
            description: None,
        })
    }
}

/// Jump list collection - holds all items for a jump list
#[derive(Debug, Default)]
pub struct JumpListCollection {
    /// Custom destination items
    pub custom_dest: Vec<JumpListDestination>,
    /// Recent files
    pub recent: Vec<JumpListFile>,
    /// Separators
    pub separators: Vec<usize>, // Positions to insert separators
}

impl JumpListCollection {
    /// Add a custom destination item
    pub fn add_custom_destination(&mut self, dest: JumpListDestination) {
        self.custom_dest.push(dest);
    }
    
    /// Add a recent file
    pub fn add_recent_file(&mut self, file: JumpListFile) {
        self.recent.push(file);
    }
    
    /// Add a separator at the specified position
    pub fn add_separator(&mut self, position: usize) {
        self.separators.push(position);
    }
}

/// Taskbar integration manager
pub struct TaskbarManager {
    /// ITaskbarList3 interface pointer
    taskbar_list: Option<ITaskbarList3>,
    /// ITaskbarList4 interface pointer (for Win10+ features)
    taskbar_list4: Option<ITaskbarList4>,
    /// Window handle associated with the taskbar
    hwnd: HWND,
    /// Whether taskbar features are available
    features_available: bool,
}

impl TaskbarManager {
    /// Create a new taskbar manager for the specified window
    pub fn new(hwnd: HWND) -> Result<Self> {
        unsafe {
            // Initialize ITaskbarList3
            let mut tbl3: Option<ITaskbarList3> = None;
            let hr = CoCreateInstance(
                &CLSID_TaskbarList,
                None,
                CLSCTX_ALL,
                &mut tbl3,
            );
            
            if hr == HRESULT(0) && tbl3.is_some() {
                // Initialize the taskbar list
                if let Some(ref mut tbl) = tbl3 {
                    let init_hr = tbl.HrInit();
                    if init_hr == HRESULT(0) {
                        // Query for ITaskbarList4 if available (Windows 10+)
                        let mut tbl4: Option<ITaskbarList4> = None;
                        let _ = tbl.QueryInterface(&IID_ITaskbarList4, &mut tbl4);
                        
                        return Ok(TaskbarManager {
                            taskbar_list: tbl3,
                            taskbar_list4: tbl4,
                            hwnd,
                            features_available: true,
                        });
                    }
                }
            }
            
            // Fallback: try without full features
            Ok(TaskbarManager {
                taskbar_list: None,
                taskbar_list4: None,
                hwnd,
                features_available: false,
            })
        }
    }

    /// Set progress state on the taskbar button
    pub fn set_progress_state(&self, state: TaskbarProgressState) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let win_state = match state {
                    TaskbarProgressState::None => TBPF_NOPROGRESS,
                    TaskbarProgressState::Indeterminate => TBPF_INDETERMINATE,
                    TaskbarProgressState::Normal => TBPF_NORMAL,
                    TaskbarProgressState::Error => TBPF_ERROR,
                    TaskbarProgressState::Paused => TBPF_PAUSED,
                };
                let _ = tbl.SetProgressState(self.hwnd, win_state);
            }
            Ok(())
        }
    }

    /// Set progress value (determinate progress)
    pub fn set_progress_value(&self, current: u64, maximum: u64) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let _ = tbl.SetProgressValue(self.hwnd, current, maximum);
            }
            Ok(())
        }
    }

    /// Set overlay icon on the taskbar button
    pub fn set_overlay_icon(&self, hicon: HICON, description: &str) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let _ = tbl.SetOverlayImage(self.hwnd, hicon, 0);
            }
            Ok(())
        }
    }

    /// Set progress state and value together
    pub fn set_progress(&self, state: TaskbarProgressState, current: u64, maximum: u64) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let win_state = match state {
                    TaskbarProgressState::None => TBPF_NOPROGRESS,
                    TaskbarProgressState::Indeterminate => TBPF_INDETERMINATE,
                    TaskbarProgressState::Normal => TBPF_NORMAL,
                    TaskbarProgressState::Error => TBPF_ERROR,
                    TaskbarProgressState::Paused => TBPF_PAUSED,
                };
                let _ = tbl.SetProgressValue(self.hwnd, current, maximum);
                let _ = tbl.SetProgressState(self.hwnd, win_state);
            }
            Ok(())
        }
    }

    /// Set a thumbnail tooltip (text shown when hovering thumbnail)
    pub fn set_thumbnail_tooltip(&self, tooltip: &str) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let wide: Vec<u16> = tooltip.encode_utf16().chain(Some(0)).collect();
                let _ = tbl.SetThumbnailTooltip(self.hwnd, PCWSTR::from_raw(wide.as_ptr()));
            }
            Ok(())
        }
    }

    /// Set a thumbnail clip rectangle (defines the thumbnail area)
    pub fn set_thumbnail_clip(&self, rect: &RECT) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let _ = tbl.SetThumbnailClip(self.hwnd, rect);
            }
            Ok(())
        }
    }

    /// Append a button to the taskbar progress bar (button 1, button 2)
    pub fn set_progress_bar_button(&self, index: u32, hicon: HICON, text: &str, flags: u32) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                let _ = tbl.SetProgressBarButton(self.hwnd, index, hicon, PCWSTR::from_raw(wide.as_ptr()), flags);
            }
            Ok(())
        }
    }

    /// Remove a progress bar button
    pub fn remove_progress_bar_button(&self, index: u32) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let _ = tbl.SetProgressBarButton(self.hwnd, index, HICON(0), PCWSTR::null(), 0);
            }
            Ok(())
        }
    }

    /// Jump list operations

    /// Create a jump list for the application
    pub fn create_jump_list(&self, collection: &JumpListCollection) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                // Build the jump list XML format or use Shell API
                // For now, set up the basic structure
                
                // Add custom destinations
                for (i, dest) in collection.custom_dest.iter().enumerate() {
                    // TODO: Add custom destination with icons and actions
                    let _ = i; // Suppress unused warning
                    let _ = dest;
                }
                
                // Add recent files
                for recent in &collection.recent {
                    let _ = recent;
                }
                
                // Add separators at specified positions
                for sep_pos in &collection.separators {
                    let _ = sep_pos;
                }
            }
            Ok(())
        }
    }

    /// Show a taskbar notification (flash)
    pub fn flash_window(&self, flag: FLASHWFLAG) -> Result<()> {
        unsafe {
            if let Some(ref tbl) = self.taskbar_list {
                let _ = tbl.FlashWindow(self.hwnd, flag);
            }
            Ok(())
        }
    }
}

/// Flags for FlashWindow
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlashWindowFlag {
    /// Stop flashing
    Stop = 0,
    /// Flash window caption
    Caption = 1,
    /// Flash taskbar button
    Taskbar = 2,
    /// Continuous flash (until function called again)
    Continuous = 3,
    /// Toggle between flash and no flash
    Toggle = 4,
}

impl From<FlashWindowFlag> for FLASHWFLAG {
    fn from(flag: FlashWindowFlag) -> Self {
        match flag {
            FlashWindowFlag::Stop => FLASHWFLAG.FLASHW_STOP,
            FlashWindowFlag::Caption => FLASHWFLAG.FLASHW_CAPTION,
            FlashWindowFlag::Taskbar => FLASHWFLAG.FLASHW_TASKBAR,
            FlashWindowFlag::Continuous => FLASHWFLAG.FLASHW_TIMERNOFG,
            FlashWindowFlag::Toggle => FLASHWFLAG.FLASHW_TRAY,
        }
    }
}

/// Convenience function to flash the taskbar button
pub fn flash_taskbar(hwnd: HWND, count: u32) -> Result<()> {
    unsafe {
        let mut tbl: Option<ITaskbarList3> = None;
        let _ = CoCreateInstance(
            &CLSID_TaskbarList,
            None,
            CLSCTX_ALL,
            &mut tbl,
        );
        
        if let Some(ref mut taskbar) = tbl {
            let _ = taskbar.HrInit();
            let _ = taskbar.FlashWindow(hwnd, FLASHWFLAG.FLASHW_TIMERNOFG);
        }
        Ok(())
    }
}
