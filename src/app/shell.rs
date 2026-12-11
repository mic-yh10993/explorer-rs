//! Shell namespace abstraction - PIDL, IShellFolder, IShellItem

use std::path::PathBuf;
use windows::core::{w, PCWSTR, PWSTR, GUID, Result as WinResult};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::Shell::Common::*;
use windows::Win32::Foundation::*;

/// Wrapper for PIDL (Pointer to Item ID List)
pub struct Pidl {
    pub inner: PIDLIST_ABSOLUTE,
}

impl Pidl {
    pub fn from_path(path: &str) -> WinResult<Self> {
        unsafe {
            let mut pidl: PIDLIST_ABSOLUTE = std::mem::zeroed();
            let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
            SHParseDisplayName(
                PCWSTR::from_raw(wide.as_ptr()),
                None,
                &mut pidl,
                0,
                std::ptr::null_mut(),
            )?;
            Ok(Self { inner: pidl })
        }
    }

    pub fn as_ptr(&self) -> *const ITEMIDLIST {
        self.inner.0 as *const _
    }
}

impl Drop for Pidl {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe {
                CoTaskMemFree(self.inner as *mut _);
            }
        }
    }
}

/// Wrapper for IShellFolder
pub struct ShellFolder {
    pub inner: IShellFolder,
}

impl ShellFolder {
    pub fn bind_to_parent(pidl: &Pidl) -> WinResult<Self> {
        unsafe {
            let mut ppsf: Option<IShellFolder> = None;
            let mut ppidl_child: PIDLIST_ABSOLUTE = std::mem::zeroed();
            SHBindToParent(
                pidl.inner,
                &IShellFolder::IID,
                &mut ppsf,
                &mut ppidl_child,
            )?;
            if let Some(folder) = ppsf {
                Ok(Self { inner: folder })
            } else {
                Err(windows::core::Error::new(HRESULT(0x80004005), w!("ShellFolder bind failed")))
            }
        }
    }

    pub fn enum_objects(&self, hwnd: HWND, flags: SHCONTF) -> WinResult<IEnumIDList> {
        unsafe {
            let mut penum: Option<IEnumIDList> = None;
            self.inner.EnumObjects(hwnd, flags, &mut penum)?;
            penum.ok_or_else(|| windows::core::Error::new(HRESULT(0x80004005), w!("EnumObjects failed")))
        }
    }

    pub fn get_display_name(&self, pidl: &Pidl, flags: SHGNF) -> WinResult<String> {
        unsafe {
            let mut str_ret: STRRET = std::mem::zeroed();
            self.inner.GetDisplayNameOf(pidl.inner, flags, &mut str_ret)?;
            let mut buf: [u16; 512] = [0; 512];
            StrRetToBufW(&str_ret, pidl.inner, &mut buf)?;
            Ok(buf.iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c as u16 as char)
                .collect())
        }
    }
}

/// Known folder shortcuts (FOLDERID wrappers)
pub struct KnownFolders;

impl KnownFolders {
    pub fn documents() -> WinResult<PathBuf> {
        Self::get_folder_path(&FOLDERID_Documents)
    }

    pub fn downloads() -> WinResult<PathBuf> {
        Self::get_folder_path(&FOLDERID_Downloads)
    }

    pub fn desktop() -> WinResult<PathBuf> {
        Self::get_folder_path(&FOLDERID_Desktop)
    }

    pub fn computer() -> WinResult<PathBuf> {
        Self::get_folder_path(&FOLDERID_ComputerFolder)
    }

    fn get_folder_path(folder_id: &GUID) -> WinResult<PathBuf> {
        unsafe {
            let mut path: PWSTR = std::ptr::null_mut();
            SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None, &mut path)?;
            let slice = std::slice::from_raw_parts(path.0 as *const u16, 1024);
            let len = slice.iter().position(|&c| c == 0).unwrap_or(0);
            let path_str: String = slice[..len].iter().map(|&c| c as char).collect();
            CoTaskMemFree(path as *mut _);
            Ok(PathBuf::from(path_str))
        }
    }
}
