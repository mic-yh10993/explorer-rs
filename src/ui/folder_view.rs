//! Folder view - list/details/tiles view modes

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Controls::*;
use crate::app::FileItem;

pub struct FolderView {
    pub list_view: HWND,
}

impl FolderView {
    pub fn create(hwnd_parent: HWND, hinstance: HINSTANCE) -> WinResult<Self> {
        unsafe {
            let list_view = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                PCWSTR::from_raw(w!("SysListView32").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_AUTOARRANGE,
                0, 0, 0, 0,
                hwnd_parent,
                None,
                hinstance,
                None,
            )?;

            // Add columns for Details view
            let columns = [("名称", 200), ("修改日期", 150), ("类型", 100), ("大小", 100)];
            for (i, (name, width)) in columns.iter().enumerate() {
                let mut col: LV_COLUMNW = std::mem::zeroed();
                col.mask = LVCF_TEXT | LVCF_WIDTH;
                col.cx = *width as i32;
                let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
                col.pszText = wide.as_ptr() as *mut u16;
                col.cchTextMax = name.len() as i32;
                ListView_InsertColumnW(list_view, i as i32, &col);
            }

            Ok(Self { list_view })
        }
    }

    pub fn set_items(&self, items: &[FileItem]) {
        unsafe {
            ListView_DeleteAllItems(self.list_view);
            for (i, item) in items.iter().enumerate() {
                let mut item_data: LV_ITEMW = std::mem::zeroed();
                item_data.mask = LVIF_TEXT | LVIF_IMAGE | LVIF_PARAM;
                item_data.iItem = i as i32;
                item_data.iSubItem = 0;
                item_data.iImage = item.icon_index;
                item_data.lParam = i as usize as LPARAM;

                let wide: Vec<u16> = item.name.encode_utf16().chain(Some(0)).collect();
                item_data.pszText = wide.as_ptr() as *mut u16;
                item_data.cchTextMax = item.name.len() as i32;

                ListView_InsertItemW(self.list_view, &item_data);

                // Add sub-items
                let sub_items = [
                    item.display_name.as_str(),
                    "文件夹", // placeholder
                    if item.is_folder { "文件夹" } else { "文件" },
                    &format!("{}", item.size),
                ];
                for (j, text) in sub_items.iter().enumerate().skip(1) {
                    let mut sub_item: LV_ITEMW = std::mem::zeroed();
                    sub_item.mask = LVIF_TEXT;
                    sub_item.iItem = i as i32;
                    sub_item.iSubItem = j as i32;
                    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                    sub_item.pszText = wide.as_ptr() as *mut u16;
                    sub_item.cchTextMax = text.len() as i32;
                    ListView_SetItemW(self.list_view, &sub_item);
                }
            }
        }
    }

    pub fn layout(&self, rect: &RECT) {
        unsafe {
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            MoveWindow(self.list_view, 0, 0, width, height, true);
        }
    }
}

pub type HINSTANCE = isize;
