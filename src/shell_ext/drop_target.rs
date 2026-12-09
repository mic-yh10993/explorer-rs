//! Shell drop target for drag-and-drop file operations
//! Implements IDropTarget interface for ExplorerRs drag-and-drop support

use windows::core::{Interface, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// IDropTarget interface GUID: 00000000-C000-0000-0000-000000000046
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

impl IUnknown for DropTargetHandler {
    fn query_interface(&self, riid: *const GUID, ppv: *mut *mut v0::Unknown) -> HRESULT {
        unsafe {
            // Check for IUnknown and IDropTarget
            let is_iunknown = *riid == windows::core::GUID::from_u128(0x0000000000000000C000000000000046);
            let is_idroptarget = *riid == IDD_IDropTarget;

            if is_iunknown || is_idroptarget {
                ppv.write(self as *const _ as *mut v0::Unknown);
                self.add_ref();
                HRESULT(0)
            } else {
                ppv.write(null_mut());
                HRESULT(0x80004002) // E_NOINTERFACE
            }
        }
    }

    fn add_ref(&self) -> u32 {
        self.ref_count.fetch_add(1, Ordering::Relaxed)
    }

    fn release(&self) -> u32 {
        let count = self.ref_count.fetch_sub(1, Ordering::Relaxed) - 1;
        if count == 0 {
            std::mem::drop(self);
        }
        count
    }
}

impl IDropTarget for DropTargetHandler {
    fn drag_enter(&self, p_data: *mut IDataObject, grf_key_state: u32, pt: *const POINT, pdw_effect: *mut u32) -> HRESULT {
        unsafe {
            // Query the data object for file data
            let mut p_drop_source: Option<IDataObject> = None;
            let hr = (*p_data).QueryGetData(&FORMATETC {
                cfFormat: CF_HDROP,
                ptd: null_mut(),
                dwAspect: DAS_TEXT,
                lindex: -1,
                tymed: TYMED_HGLOBAL,
            });

            if hr == HRESULT(0) {
                // We have data - accept the drop
                *pdw_effect = DROPEFFECT_COPY | DROPEFFECT_MOVE;
                HRESULT(0)
            } else {
                // No file data - reject
                *pdw_effect = DROPEFFECT_NONE;
                HRESULT(0)
            }
        }
    }

    fn drag_over(&self, grf_key_state: u32, pt: *const POINT, pdw_effect: *mut u32) -> HRESULT {
        unsafe {
            // Continue to accept the drop if already accepted in drag_enter
            // Update the cursor effect based on key state
            let mut effect: u32 = DROPEFFECT_NONE;
            
            // Check if Ctrl is pressed (copy) or Shift is moved (move)
            if grf_key_state & MK_CONTROL != 0 {
                effect = DROPEFFECT_COPY;
            } else if grf_key_state & MK_SHIFT != 0 {
                effect = DROPEFFECT_MOVE;
            }
            
            *pdw_effect = effect;
            HRESULT(0)
        }
    }

    fn drag_leave(&self) -> HRESULT {
        unsafe {
            // Clean up any visual feedback
            HRESULT(0)
        }
    }

    fn drop(&self, p_data: *mut IDataObject) -> HRESULT {
        unsafe {
            // Try to get the file drop structure
            let mut fmtetc: FORMATETC = std::mem::zeroed();
            fmtetc.cfFormat = CF_HDROP;
            fmtetc.ptd = null_mut();
            fmtetc.dwAspect = DAS_TEXT;
            fmtetc.lindex = -1;
            fmtetc.tymed = TYMED_HGLOBAL;

            let mut pmedium: Option<TYMED> = None;
            
            // Get the data from the data object
            let hr = (*p_data).GetData(&fmtetc, &mut pmedium);
            
            if hr == HRESULT(0) && pmedium.is_some() {
                // We have drop data - extract file paths
                let global_handle = unsafe { pmedium.unwrap().GetHandle() };
                let global_ptr = GlobalLock(global_handle);
                
                if !global_ptr.is_null() {
                    // Lock succeeded - lock is a *const c_char
                    let drag_drop = *(global_ptr as *const DRAGFILEA);
                    let file_count = drag_drop.dwFileCount as usize;
                    
                    let file_paths: Vec<String> = (0..file_count)
                        .map(|i| {
                            let mut buf: [u8; 260] = [0; 260];
                            let src = unsafe { std::slice::from_raw_parts((*drag_drop.lpstrFile as *const u8).add(260 * i), 260) };
                            // Copy file path (skip the first 2 bytes which are the offset)
                            let _ = std::ptr::copy_nonoverlapping(src.as_ptr().add(2), buf.as_mut_ptr(), 258);
                            let path = std::str::from_utf8(&buf)
                                .unwrap_or("")
                                .to_string();
                            if !path.is_empty() {
                                Some(path)
                            } else {
                                None
                            }
                        })
                        .filter_map(|x| x)
                        .collect();
                    
                    GlobalUnlock(global_handle);
                    
                    // TODO: Process the dropped files
                    // For now, just accept the drop
                }
            }
            
            HRESULT(0)
        }
    }
}

/// Register a drop target window
/// This function registers the window as a drop target so it can receive files via drag-and-drop
pub fn register_drop_target(target_hwnd: HWND, accepted_formats: &[&str]) -> Result<DropTargetHandler> {
    let handler = DropTargetHandler::new(target_hwnd);
    handler.set_accepted_formats(accepted_formats);
    
    // Register the window as a drop target
    unsafe {
        let hr = RegisterDragDrop(target_hwnd, handler);
        if hr == HRESULT(0) {
            Ok(handler)
        } else {
            Err(windows::core::Error::from_win32().into())
        }
    }
}

/// Revoke the drop target registration
/// Call this when the window is being destroyed
pub fn revoke_drop_target(target_hwnd: HWND) -> Result<()> {
    unsafe {
        let hr = RevokeDragDrop(target_hwnd);
        if hr == HRESULT(0) {
            Ok(())
        } else {
            Err(windows::core::Error::from_win32().into())
        }
    }
}
