//! Icon utilities - system image list, icon extraction

use windows::core::{PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Shell::*;

pub struct SystemImageList {
    pub himagelist: HIMAGELIST,
}

impl SystemImageList {
    pub fn get() -> WinResult<Self> {
        unsafe {
            let mut himl: HIMAGELIST = std::mem::zeroed();
            SHGetImageList(
                SHIL_LARGE,
                &IImageList::IID,
                &mut himl as *mut HIMAGELIST as *mut *mut std::ffi::c_void,
            )?;
            Ok(Self { himagelist: himl })
        }
    }

    pub fn get_icon_index(path: &str) -> WinResult<i32> {
        unsafe {
            let mut sfi: SHFILEINFOW = std::mem::zeroed();
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            SHGetFileInfoW(
                PCWSTR::from_raw(wide.as_ptr()),
                0,
                &mut sfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_SMALLICON | SHGFI_SYSICONINDEX,
            )?;
            Ok(sfi.iIcon as i32)
        }
    }
}

impl Drop for SystemImageList {
    fn drop(&mut self) {
        if !self.himagelist.is_null() {
            unsafe { ImageList_Destroy(self.himagelist); }
        }
    }
}

pub fn get_stock_icon(icon_id: u32) -> WinResult<HCURSOR> {
    unsafe {
        Ok(LoadImageW(
            None,
            PCWSTR::from_raw(icon_id.to_string().encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr()),
            IMAGE_CURSOR,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        )?.into())
    }
}
