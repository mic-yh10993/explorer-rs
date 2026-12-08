//! Navigation tree - folders, drives, network

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Controls::*;
use crate::app::App;

pub struct TreeNav {
    pub tree_view: HWND,
}

impl TreeNav {
    pub fn create(hwnd_parent: HWND, hinstance: HINSTANCE) -> WinResult<Self> {
        unsafe {
            let tree_view = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                PCWSTR::from_raw(w!("SysTreeView32").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | TVS_HASLINES | TVS_LINESATROOT | TVS_HASBUTTONS | TVS_SHOWSELALWAYS,
                0, 0, 0, 0,
                hwnd_parent,
                None,
                hinstance,
                None,
            )?;

            // Add root items
            Self::add_root_item(tree_view, w!("此电脑"), 0);
            Self::add_root_item(tree_view, w!("网络"), 1);
            Self::add_root_item(tree_view, w!("快速访问"), 2);

            Ok(Self { tree_view })
        }
    }

    fn add_root_item(hwnd: HWND, text: PCWSTR, image: i32) {
        unsafe {
            let mut item: TV_INSERTSTRUCTW = std::mem::zeroed();
            item.hParent = TVI_ROOT;
            item.hInsertAfter = TVI_LAST;
            item.item.mask = TVIF_TEXT | TVIF_IMAGE | TVIF_SELECTEDIMAGE;
            item.item.pszText = text.0 as *mut u16;
            item.item.iImage = image;
            item.item.iSelectedImage = image;
            TreeView_InsertItemW(hwnd, &item);
        }
    }

    pub fn layout(&self, rect: &RECT) {
        unsafe {
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            MoveWindow(self.tree_view, 0, 0, width, height, true);
        }
    }
}

pub type HINSTANCE = isize;
