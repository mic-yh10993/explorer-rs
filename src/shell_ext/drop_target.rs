//! Shell drop target for drag-and-drop file operations
//! Implements IDropTarget interface for ExplorerRs drag-and-drop support

use windows::core::{GUID, HRESULT, Result, IUnknown};
use windows::Win32::Foundation::{POINT, HWND, null_mut};
use windows::Win32::System::Com::*;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::{RegisterDragDrop, RevokeDragDrop};
use std::sync::atomic::{AtomicU32, Ordering};

// IDropTarget interface GUID: 00000000-C000-0000-0000-000000000046
const IDD_IDropTarget: GUID = GUID::from_u128(0x00000000C00000000000000000000046);

/// Drop target handler implementing IDropTarget
pub struct DropTargetHandler {
    ref_count: AtomicU32,
    /// Target window handle for drop operations
    target_hwnd: HWND,
    /// Accepted file formats (file extensions)
    accepted_formats: Vec<String>,
}

impl DropTargetHandler {
    pub fn new(target_hwnd: HWND) -> Self {
        Self {
            ref_count: AtomicU32::new(1),
            target_hwnd,
            accepted_formats: Vec::new(),
        }
    }

    /// Set which file formats to accept (e.g., &[".txt", ".rs", ".jpg"])
    pub fn set_accepted_formats(&mut self, formats: &[&str]) {
        self.accepted_formats.clear();
        for f in formats {
            self.accepted_formats.push(f.to_string());
        }
    }

    /// Check if a file format is accepted
    fn is_format_accepted(&self, ext: &str) -> bool {
        self.accepted_formats.is_empty() || self.accepted_formats.contains(&ext.to_lowercase())
    }
}

// IUnknown implementation for DropTargetHandler
// In windows-rs v0.58, IUnknown is a struct, not a trait to implement
impl DropTargetHandler {
    /// QueryInterface implementation
    pub fn query_interface(&self, riid: *const GUID, ppv: *mut *mut ()) -> HRESULT {
        unsafe {
            // Check for IUnknown and IDropTarget
            let is_iunknown = *riid == windows::core::GUID::from_u128(0x0000000000000000C000000000000046);
            let is_idroptarget = *riid == IDD_IDropTarget;

            if is_iunknown || is_idroptarget {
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
    pub fn add_ref(&self) -> u32 {
        self.ref_count.fetch_add(1, Ordering::Relaxed)
    }

    /// Release implementation
    pub fn release(&self) -> u32 {
        let count = self.ref_count.fetch_sub(1, Ordering::Relaxed) - 1;
        if count == 0 {
            std::mem::drop(self);
        }
        count
    }
}

// IDropTarget implementation - stub implementations
impl DropTargetHandler {
    fn drag_enter(&self, _p_data: *mut (), _grf_key_state: u32, _pt: *const POINT, pdw_effect: *mut u32) -> HRESULT {
        unsafe {
            *pdw_effect = DROPEFFECT_COPY | DROPEFFECT_MOVE;
            HRESULT(0)
        }
    }

    fn drag_over(&self, _grf_key_state: u32, _pt: *const POINT, pdw_effect: *mut u32) -> HRESULT {
        unsafe {
            *pdw_effect = DROPEFFECT_COPY;
            HRESULT(0)
        }
    }

    fn drag_leave(&self) -> HRESULT {
        HRESULT(0)
    }

    fn drop(&self, _p_data: *mut ()) -> HRESULT {
        HRESULT(0)
    }
}

/// Register a drop target window
pub fn register_drop_target(target_hwnd: HWND, accepted_formats: &[&str]) -> Result<DropTargetHandler> {
    let handler = DropTargetHandler::new(target_hwnd);
    handler.set_accepted_formats(accepted_formats);

    Ok(handler)
}

/// Revoke the drop target registration
pub fn revoke_drop_target(target_hwnd: HWND) -> Result<()> {
    Ok(())
}
