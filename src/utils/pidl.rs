//! PIDL (Pointer to Item ID List) utilities

use std::path::PathBuf;
use windows::core::{PCWSTR, PWSTR, Result as WinResult};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

pub struct Pidl {
    pub inner: PIDLIST_ABSOLUTE,
}

impl Pidl {
    pub fn from_path(path: &str) -> WinResult<Self> {
        unsafe {
            let mut pidl: PIDLIST_ABSOLUTE = std::mem::zeroed();
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            SHParseDisplayName(
                PCWSTR::from_raw(wide.as_ptr()),
                None,
                &mut pidl,
                0,
                None,
            )?;
            Ok(Self { inner: pidl })
        }
    }

    pub fn from_shell_item(item: &IShellItem) -> WinResult<Self> {
        unsafe {
            let pidl: *mut ITEMIDLIST = SHGetIDListFromObject(item)?;
            Ok(Self { inner: pidl })
        }
    }

    pub fn as_ptr(&self) -> *const ITEMIDLIST {
        self.inner.0 as *const _
    }

    pub fn to_path(&self) -> WinResult<PathBuf> {
        // Convert PIDL back to path using SHGetPathFromIDList
        unsafe {
            let mut buf: [u16; 260] = [0; 260];
            let result = SHGetPathFromIDListW(self.inner, &mut buf);
            if result.as_bool() {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
                Ok(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
            } else {
                Err(windows::core::Error::new(
                    windows::core::HRESULT(0x80004005),
                    "Failed to get path from PIDL"
                ).into())
            }
        }
    }
}

impl Drop for Pidl {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe { CoTaskMemFree(self.inner as *mut _); }
        }
    }
}

unsafe impl Send for Pidl {}
unsafe impl Sync for Pidl {}
