//! Shell extensions - context menu, drop target, property sheets, column provider

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

/// Context menu handler for right-click on files
pub struct ContextMenuHandler;

impl ContextMenuHandler {
    pub fn query_context_menu(
        hwnd: HWND,
        hmenu: HMENU,
        index_menu: u32,
        id_cmd_first: u32,
        id_cmd_last: u32,
        flags: u32,
    ) -> WinResult<u32> {
        // Add standard verbs: Open, Explore, Properties, Delete, Rename
        unsafe {
            let verbs = [
                ("打开(&O)", 0),
                ("浏览(&E)", 1),
                ("属性(&R)", 2),
                ("删除(&D)", 3),
                ("重命名(&M)", 4),
            ];
            let mut count: u32 = 0;
            for (text, _) in verbs.iter() {
                let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                InsertMenuW(
                    hmenu,
                    index_menu + count,
                    MF_BYPOSITION | MF_STRING,
                    id_cmd_first + count as u32,
                    PCWSTR::from_raw(wide.as_ptr()),
                )?;
                count += 1;
            }
            Ok(count)
        }
    }

    pub fn invoke_command(hwnd: HWND, verb_id: u32) -> WinResult<()> {
        match verb_id {
            0 => { // Open
                // TODO: Get selected file path and open it
            }
            1 => { // Explore
            }
            2 => { // Properties
            }
            3 => { // Delete
            }
            4 => { // Rename
            }
            _ => {}
        }
        Ok(())
    }
}

/// Drop target for drag-drop operations
pub struct DropTarget;

impl DropTarget {
    pub fn register(hwnd: HWND) -> WinResult<()> {
        unsafe {
            // RegisterDropTarget requires IDropTarget implementation
            // Simplified - full implementation would need a COM class
            Ok(())
        }
    }
}

/// Property sheet handler for file properties dialog
pub struct PropertySheetHandler;

impl PropertySheetHandler {
    pub fn add_pages(hwnd: HWND, files: &[String]) -> WinResult<()> {
        // Add custom property pages to file properties dialog
        Ok(())
    }
}

/// Column provider for details view columns
pub struct ColumnProvider;

impl ColumnProvider {
    pub fn get_column_info() -> Vec<(String, i32)> {
        vec![
            ("名称".to_string(), 200),
            ("修改日期".to_string(), 150),
            ("类型".to_string(), 100),
            ("大小".to_string(), 100),
            ("创建日期".to_string(), 150),
        ]
    }
}
