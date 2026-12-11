//! Context menu shell extension implementation
//! Implements IContextMenu and related interfaces for ExplorerRs shell integration

use windows::core::{GUID, IUnknown, PCWSTR, Result};
use windows::Win32::Foundation::{HWND, HRESULT, null_mut};
use windows::Win32::System::Com::{COM, IContextMenu, IContextMenu2, IContextMenu3};
use windows::Win32::System::Shell::ShellCommon::IShellFolder;
use std::ffi::OsString;

/// Context menu command IDs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContextMenuCommand {
    /// Open file location
    OpenLocation,
    /// Copy path
    CopyPath,
    /// Properties
    Properties,
}

/// IContextMenu implementation stub
pub struct ContextMenuHandler {
    command_id: ContextMenuCommand,
    /// Shell folder containing the selected items
    folder: IShellFolder,
    /// Item ID lists for the selected items
    selected_ids: Vec<Vec<u8>>,
}

impl ContextMenuHandler {
    /// Create a new context menu handler
    pub fn new(folder: IShellFolder, selected_ids: Vec<Vec<u8>>) -> Result<Self> {
        Ok(Self {
            command_id: ContextMenuCommand::OpenLocation,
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
            // Add our menu items
            let open_id = command_first;
            let sep_id = command_first + 1;
            let properties_id = command_first + 2;

            // Add a separator
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_SEPARATOR as u32,
                0,
                0,
            );

            // Add Open Location item
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_STRING as u32,
                open_id,
                PCWSTR::from_raw(L"Open Location\0").0 as isize,
            );

            // Add Copy Path item
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_STRING as u32,
                sep_id,
                PCWSTR::from_raw(L"Copy Path\0").0 as isize,
            );

            // Add Properties item
            let _ = windows::Win32::UI::WindowsAndMessaging::AppendMenuW(
                hmenu,
                MF_STRING as u32,
                properties_id,
                PCWSTR::from_raw(L"Properties\0").0 as isize,
            );

            // Return MAKE_HRESULT(SEVERITY_SUCCESS, FACILITY_NULL, 0)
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
            match u_command_id {
                0 => {
                    // Open Location
                    let text = "Open Location";
                    let chars_written = windows::core::w!(text).len();
                    if cch_max > chars_written as u32 {
                        let dst = std::slice::from_raw_mut(u_reserved);
                        dst[..chars_written].copy_from_slice(text.as_bytes());
                    }
                    HRESULT(0)
                }
                1 => {
                    // Copy Path
                    let text = "Copy Path";
                    let chars_written = windows::core::w!(text).len();
                    if cch_max > chars_written as u32 {
                        let dst = std::slice::from_raw_mut(u_reserved);
                        dst[..chars_written].copy_from_slice(text.as_bytes());
                    }
                    HRESULT(0)
                }
                2 => {
                    // Properties
                    let text = "Properties";
                    let chars_written = windows::core::w!(text).len();
                    if cch_max > chars_written as u32 {
                        let dst = std::slice::from_raw_mut(u_reserved);
                        dst[..chars_written].copy_from_slice(text.as_bytes());
                    }
                    HRESULT(0)
                }
                _ => HRESULT(0x80004001), // E_NOTIMPL
            }
        }
    }

    /// InvokeCommand implementation
    /// Called by Explorer when a menu item is selected
    pub unsafe fn invoke_command(
        &self,
        pici: *mut windows::Win32::System::Shell::Common::PIEDITCOMMAND,
    ) -> HRESULT {
        unsafe {
            if pici.is_null() {
                return HRESULT(0x80004002); // E_INVALIDARG
            }

            let _ = pici;
            HRESULT(0x80004001) // E_NOTIMPL
        }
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
