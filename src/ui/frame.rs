//! Explorer frame - toolbar, address bar, search box

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::{HWND, HINSTANCE, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Controls::*;

pub struct Frame {
    pub toolbar: HWND,
    pub address_bar: HWND,
    pub search_box: HWND,
    pub status_bar: HWND,
}

impl Frame {
    pub fn create(hwnd_parent: HWND, hinstance: HINSTANCE) -> WinResult<Self> {
        unsafe {
            let toolbar = CreateWindowExW(
                0,
                PCWSTR::from_raw(w!("ToolbarWindow32").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | TBSTYLE_FLAT | TBSTYLE_TOOLTIPS | CCS_TOP,
                0, 0, 0, 0,
                hwnd_parent,
                None,
                hinstance,
                None,
            )?;

            let address_bar = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                PCWSTR::from_raw(w!("Edit").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                0, 0, 0, 0,
                hwnd_parent,
                None,
                hinstance,
                None,
            )?;

            let search_box = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                PCWSTR::from_raw(w!("Edit").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                0, 0, 0, 0,
                hwnd_parent,
                None,
                hinstance,
                None,
            )?;

            let status_bar = CreateWindowExW(
                0,
                PCWSTR::from_raw(w!("msctls_statusbar32").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | SBARS_SIZEGRIP,
                0, 0, 0, 0,
                hwnd_parent,
                None,
                hinstance,
                None,
            )?;

            Ok(Self { toolbar, address_bar, search_box, status_bar })
        }
    }

    pub fn layout(&self, rect: &RECT) {
        unsafe {
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            let toolbar_height = 32;
            let address_height = 24;
            let search_height = 24;
            let status_height = 22;

            MoveWindow(self.toolbar, 0, 0, width, toolbar_height, true);
            MoveWindow(self.address_bar, 0, toolbar_height, width, address_height, true);
            MoveWindow(self.search_box, 0, toolbar_height + address_height, width, search_height, true);
            MoveWindow(self.status_bar, 0, height - status_height, width, status_height, true);
        }
    }

    pub fn set_address_text(&self, text: &str) {
        unsafe {
            let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
            SetWindowTextW(self.address_bar, PCWSTR::from_raw(wide.as_ptr()));
        }
    }
}
