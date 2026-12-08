//! Known folders - FOLDERID_* wrappers

use std::path::PathBuf;
use windows::core::Result as WinResult;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

pub struct KnownFolders;

impl KnownFolders {
    pub fn documents() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_Documents)
    }

    pub fn downloads() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_Downloads)
    }

    pub fn desktop() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_Desktop)
    }

    pub fn computer() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_ComputerFolder)
    }

    pub fn pictures() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_Pictures)
    }

    pub fn music() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_Music)
    }

    pub fn videos() -> WinResult<PathBuf> {
        Self::get_path(&FOLDERID_Videos)
    }

    fn get_path(folder_id: &GUID) -> WinResult<PathBuf> {
        unsafe {
            let mut path: PWSTR = std::ptr::null_mut();
            SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None, &mut path)?;
            let len = (0..1024).position(|i| {
                *path.0.add(i) == 0
            }).unwrap_or(0);
            let slice = std::slice::from_raw_parts(path.0 as *const u16, len);
            let path_str: String = slice.iter().map(|&c| c as char).collect();
            CoTaskMemFree(path as *mut _);
            Ok(PathBuf::from(path_str))
        }
    }
}
