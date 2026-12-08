//! File operation commands - copy, move, delete, rename, properties

use std::path::PathBuf;
use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::Foundation::*;

/// Execute a shell verb on a file/folder
pub enum ShellVerb {
    Open,
    Explore,
    Properties,
    Delete,
    Rename,
    Copy,
    Cut,
    Paste,
    SendTo,
}

impl ShellVerb {
    pub fn as_wide(&self) -> PCWSTR {
        let name = match self {
            ShellVerb::Open => "open",
            ShellVerb::Explore => "explore",
            ShellVerb::Properties => "properties",
            ShellVerb::Delete => "delete",
            ShellVerb::Rename => "rename",
            ShellVerb::Copy => "copy",
            ShellVerb::Cut => "cut",
            ShellVerb::Paste => "paste",
            ShellVerb::SendTo => "sendto",
        };
        PCWSTR::from_raw(name.encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr())
    }
}

/// Execute a verb on a file path using ShellExecuteEx
pub fn execute_verb(path: &str, verb: ShellVerb, params: Option<&str>) -> WinResult<()> {
    unsafe {
        let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.fMask = SEE_MASK_INVOKEIDLIST | SEE_MASK_FLAG_NO_UI;
        let wide_path: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
        sei.lpFile = PCWSTR::from_raw(wide_path.as_ptr());
        sei.lpVerb = verb.as_wide();
        if let Some(p) = params {
            let wide_params: Vec<u16> = p.encode_utf16().chain(Some(0)).collect();
            sei.lpParameters = PCWSTR::from_raw(wide_params.as_ptr());
        }
        sei.nShow = SW_SHOWNORMAL.0 as u32;
        ShellExecuteExW(&sei)?;
        Ok(())
    }
}

/// Copy a file or folder using IFileOperation (Vista+)
pub fn shell_copy(source: &PathBuf, destination: &PathBuf) -> WinResult<()> {
    unsafe {
        let mut pfo: Option<IFileOperation> = None;
        CoCreateInstance(
            &CLSID_FileOperation,
            None,
            CLSCTX_ALL,
            &mut pfo,
        )?;
        if let Some(op) = pfo {
            op.SetOperationFlags(FOF_NO_UI | FOF_NOCONFIRMATION)?;
            
            let wide_source: Vec<u16> = source.to_string_lossy().encode_utf16().chain(Some(0)).collect();
            let wide_dest: Vec<u16> = destination.to_string_lossy().encode_utf16().chain(Some(0)).collect();
            
            let pidl_source = Pidl::from_path(source.to_str().unwrap())?;
            let pidl_dest = Pidl::from_path(destination.to_str().unwrap())?;
            
            op.NewItem(&pidl_source.inner, 0, PCWSTR::null(), None)?;
            op.PerformOperations()?;
        }
        Ok(())
    }
}

/// Delete a file or folder using SHFileOperation
pub fn shell_delete(path: &str, hwnd: HWND) -> WinResult<()> {
    unsafe {
        let mut shfileop: SHFILEOPSTRUCTW = std::mem::zeroed();
        shfileop.hwnd = hwnd;
        shfileop.wFunc = FO_DELETE;
        
        let wide_path: Vec<u16> = path.encode_utf16().chain(Some(0)).chain(Some(0)).collect();
        shfileop.pFrom = PCWSTR::from_raw(wide_path.as_ptr());
        shfileop.pTo = PCWSTR::null();
        shfileop.fFlags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI;
        
        SHFileOperationW(&shfileop)?;
        Ok(())
    }
}

/// Get file attributes via SHGetFileInfo
pub fn get_file_info(path: &str) -> WinResult<SHFILEINFOW> {
    unsafe {
        let mut sfi: SHFILEINFOW = std::mem::zeroed();
        let wide_path: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
        SHGetFileInfoW(
            PCWSTR::from_raw(wide_path.as_ptr()),
            0,
            &mut sfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON | SHGFI_TYPENAME | SHGFI_ATTRIBUTES,
        )?;
        Ok(sfi)
    }
}

struct Pidl {
    inner: PIDLIST_ABSOLUTE,
}

impl Pidl {
    fn from_path(path: &str) -> WinResult<Self> {
        unsafe {
            let mut pidl: PIDLIST_ABSOLUTE = std::mem::zeroed();
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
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
}

impl Drop for Pidl {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe { CoTaskMemFree(self.inner as *mut _); }
        }
    }
}
