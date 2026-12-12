//! Context menu shell extension implementation
//! Implements IContextMenu and related interfaces for ExplorerRs shell integration

use windows::core::{GUID, IUnknown, PCWSTR, Result};
use windows::Win32::Foundation::{HWND, HRESULT};
use std::ptr::null_mut;
use windows::Win32::System::Com::*;
use windows::Win32::System::Shell::ShellCommon::IShellFolder;

/// IContextMenu implementation stub
pub struct ContextMenuHandler {
    command_id: usize,
    /// Shell folder containing the selected items
    folder: IShellFolder,
    /// Item ID lists for the selected items
    selected_ids: Vec<Vec<u8>>,
}

impl ContextMenuHandler {
    /// Create a new context menu handler
    pub fn new(folder: IShellFolder, selected_ids: Vec<Vec<u8>>) -> Result<Self> {
        Ok(Self {
            command_id: 0,
            folder,
            selected_ids,
        })
    }

    /// QueryContextMenu implementation
    /// Called by Explorer to populate the context menu
    pub unsafe fn query_context_menu(
        &self,
        hmenu: HMENU,
        index_menu: u32,
        command_first: u32,
        command_last: u32,
        u_flags: u32,
    ) -> HRESULT {
        unsafe {
            // Build wide string helpers
            let open_location = windows::core::w!("Open Location");
            let copy_path = windows::core::w!("Copy Path");
            let properties = windows::core::w!("Properties");

            // Add a separator
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_SEPARATOR as u32,
                0,
                PCWSTR::null(),
            );

            // Add Open Location item
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_STRING as u32,
                command_first as usize,
                PCWSTR::from_raw(open_location.as_ptr()),
            );

            // Add Copy Path item
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_STRING as u32,
                (command_first + 1) as usize,
                PCWSTR::from_raw(copy_path.as_ptr()),
            );

            // Add Properties item
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_STRING as u32,
                (command_first + 2) as usize,
                PCWSTR::from_raw(properties.as_ptr()),
            );

            // Return S_OK
            HRESULT(0)
        }
    }

    /// GetCommandString implementation
    /// Called by Explorer to get command tooltips/strings
    pub unsafe fn get_command_string(
        &self,
        u_command_id: u32,
        u_flags: u32,
        u_reserved: *mut u16,
        cch_max: u32,
    ) -> HRESULT {
        unsafe {
            let text = match u_command_id {
                0 => windows::core::w!("Open Location"),
                1 => windows::core::w!("Copy Path"),
                2 => windows::core::w!("Properties"),
                _ => return HRESULT(0x80004001), // E_NOTIMPL
            };

            let chars_written = text.len();
            if cch_max > chars_written as u32 && !u_reserved.is_null() {
                let dst = std::slice::from_raw_parts_mut(u_reserved, cch_max as usize);
                dst[..chars_written].copy_from_slice(text.as_wide());
            }

            HRESULT(0)
        }
    }

    /// InvokeCommand implementation
    /// Called by Explorer when a menu item is selected
    pub unsafe fn invoke_command(
        &self,
        _pici: *mut windows::Win32::System::Shell::Common::PIEDITCOMMAND,
    ) -> HRESULT {
        HRESULT(0x80004001) // E_NOTIMPL
    }
}

/// Implementation of IUnknown for ContextMenuHandler
/// The windows-rs crate provides IUnknown as a struct, so we manually impl the methods
impl ContextMenuHandler {
    /// QueryInterface for IUnknown and IContextMenu
    pub unsafe fn query_interface(
        &self,
        riid: *const GUID,
        ppv: *mut *mut (),
    ) -> HRESULT {
        unsafe {
            // Check for IUnknown and IContextMenu
            let iid = *riid;

            // IUnknown UUID: 00000000-0000-0000-C000-000000000046
            let iid_iunknown = GUID::from_u128(0x0000000000000000C000000000000046);
            // IContextMenu UUID: 00000001-0000-0000-C000-000000000046
            let iid_icontextmenu = GUID::from_u128(0x0000000100000000C000000000000046);

            if iid == iid_iunknown || iid == iid_icontextmenu {
                ppv.write(self as *const _ as *mut ());
                self.add_ref();
                HRESULT(0)
            } else {
                ppv.write(null_mut());
                HRESULT(0x80004002) // E_NOINTERFACE
            }
        }
    }

    /// AddRef implementation
    pub unsafe fn add_ref(&self) -> u32 {
        static mut REF_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        REF_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// Release implementation
    pub unsafe fn release(&self) -> u32 {
        static mut REF_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let count = REF_COUNT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed) - 1;
        if count == 0 {
            std::mem::drop(self);
        }
        count
    }
}
