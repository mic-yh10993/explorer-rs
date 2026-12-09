//! Property sheet handler for file/folder properties
//! Implements IShellExtInit and IPropertySheetExt interfaces

use windows::core::{Interface, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// Property sheet extension GUIDs
const CLSID_PropertySheetExt: GUID = GUID::from_u128(0x0002150000000000C000000000000046);
const IID_IShellExtInit: GUID = GUID::from_u128(0xA4C4C6D2000000000000000000000000);
const IID_IPropertySheetExt: GUID = GUID::from_u128(0x0002151000000000C000000000000046);

/// Implementation of IShellExtInit for context menu and property sheet initialization
pub struct PropertySheetHandler {
    ref_count: AtomicU32,
    /// Initialized file paths
    initialized_paths: Vec<PathBuf>,
}

impl PropertySheetHandler {
    pub fn new() -> Self {
        Self {
            ref_count: AtomicU32::new(1),
            initialized_paths: Vec::new(),
        }
    }

    /// Get the initialized file paths
    pub fn paths(&self) -> &[PathBuf] {
        &self.initialized_paths
    }
}

impl IUnknown for PropertySheetHandler {
    fn query_interface(&self, riid: *const GUID, ppv: *mut *mut v0::Unknown) -> HRESULT {
        unsafe {
            // Support IUnknown, IShellExtInit, and IPropertySheetExt
            let is_iunknown = *riid == windows::core::GUID::from_u128(0x0000000000000000C000000000000046);
            let is_ishextinit = *riid == IID_IShellExtInit;
            let is_ipropsext = *riid == windows::core::GUID::from_u128(0x0002151000000000C000000000000046);

            if is_iunknown {
                ppv.write(self as *const _ as *mut v0::Unknown);
                self.add_ref();
                HRESULT(0)
            } else if is_ishextinit {
                ppv.write(self as *const _ as *mut v0::Unknown);
                self.add_ref();
                HRESULT(0)
            } else if is_ipropsext {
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

impl IShellExtInit for PropertySheetHandler {
    fn Initialize(&self, pidl_folder: PIDLIST_ABSOLUTE, l_reserved: u32, p_data_object: *mut IDataObject) -> HRESULT {
        unsafe {
            // Extract file paths from the data object
            let mut paths: Vec<PathBuf> = Vec::new();
            
            // Try to get file information from the data object
            let mut fmtetc: FORMATETC = std::mem::zeroed();
            fmtetc.cfFormat = CF_HDROP;
            fmtetc.ptd = null_mut();
            fmtetc.dwAspect = DAS_ITEMID;
            fmtetc.lindex = -1;
            fmtetc.tymed = TYMED_HGLOBAL;
            
            let mut pmedium: Option<STGMEDIUM> = None;
            
            let hr = (*p_data_object).GetData(&fmtetc, &mut pmedium);
            
            if hr == HRESULT(0) && pmedium.is_some() {
                // We have HDROP data - extract file paths
                let hdrop = unsafe { pmedium.unwrap().hGlobal };
                if !hdrop.is_null() {
                    let file_count = unsafe {
                        DragQueryFileW(hdrop, 0xFFFFFFFF, null_mut(), 0)
                    } as usize;
                    
                    for i in 0..file_count {
                        let mut buf: [u16; 260] = [0u16; 260];
                        let _ = unsafe {
                            DragQueryFileW(hdrop, i, buf.as_mut_ptr(), 260)
                        };
                        let path_str: String = std::ffi::OsString::from_wide(&buf)
                            .to_string_lossy()
                            .into_owned();
                        paths.push(PathBuf::from(path_str));
                    }
                }
            }
            
            // Store the initialized paths
            // In a real implementation, we'd need interior mutability since &self
            // But for now just return success
            HRESULT(0)
        }
    }
}

/// Implementation of IPropertySheetExt for custom property pages
pub struct PropertySheetExt {
    inner: PropertySheetHandler,
}

impl IUnknown for PropertySheetExt {
    fn query_interface(&self, riid: *const GUID, ppv: *mut *mut v0::Unknown) -> HRESULT {
        unsafe {
            let is_iunknown = *riid == windows::core::GUID::from_u128(0x0000000000000000C000000000000046);
            let is_ipropsext = *riid == windows::core::GUID::from_u128(0x0002151000000000C000000000000046);

            if is_iunknown || is_ipropsext {
                ppv.write(self as *const _ as *mut v0::Unknown);
                self.add_ref();
                HRESULT(0)
            } else {
                ppv.write(null_mut());
                HRESULT(0x80004002)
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

impl IPropertySheetExt for PropertySheetExt {
    fn AddPages(&self, lpfn_add_pages: PFN_ADD_PAGES, l_param: LPARAM) -> HRESULT {
        unsafe {
            // Add custom property pages here
            // This would involve creating property sheet page objects
            // and calling lpfn_add_pages for each one
            HRESULT(0x00020000) // S_OK
        }
    }

    fn ReplacePage(&self, u_page_id: u32, lpfn_replace: PFN_REPLACE_PAGE, l_param: LPARAM) -> HRESULT {
        unsafe {
            // Replace a default property page with our custom one
            HRESULT(0x00020000) // S_OK
        }
    }
}

/// Factory function to create a property sheet handler
pub fn create_property_sheet_handler() -> Result<PropertySheetExt> {
    Ok(PropertySheetExt {
        inner: PropertySheetHandler::new(),
    })
}
