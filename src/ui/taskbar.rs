//! Taskbar integration - thumbnails, progress, jump lists

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

pub struct Taskbar {
    pub taskbar_list: Option<ITaskbarList3>,
}

impl Taskbar {
    pub fn new() -> WinResult<Self> {
        unsafe {
            let mut tbl: Option<ITaskbarList3> = None;
            CoCreateInstance(
                &CLSID_TaskbarList,
                None,
                CLSCTX_ALL,
                &mut tbl,
            )?;
            if let Some(t) = tbl {
                t.HrInit()?;
                Ok(Self { taskbar_list: Some(t) })
            } else {
                Ok(Self { taskbar_list: None })
            }
        }
    }

    pub fn set_progress_value(&self, hwnd: HWND, current: u64, total: u64) -> WinResult<()> {
        if let Some(ref t) = self.taskbar_list {
            unsafe { t.SetProgressValue(hwnd, current, total)? };
        }
        Ok(())
    }

    pub fn set_progress_state(&self, hwnd: HWND, state: TBPFLAG) -> WinResult<()> {
        if let Some(ref t) = self.taskbar_list {
            unsafe { t.SetProgressState(hwnd, state)? };
        }
        Ok(())
    }

    pub fn set_thumbnail_clip(&self, hwnd: HWND, rect: &RECT) -> WinResult<()> {
        if let Some(ref t) = self.taskbar_list {
            unsafe { t.SetThumbnailClip(hwnd, rect)? };
        }
        Ok(())
    }

    pub fn register_tab(&self, hwnd: HWND, tab_hwnd: HWND) -> WinResult<()> {
        if let Some(ref t) = self.taskbar_list {
            unsafe { t.RegisterTab(hwnd, tab_hwnd)? };
        }
        Ok(())
    }
}

impl Default for Taskbar {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self { taskbar_list: None })
    }
}
