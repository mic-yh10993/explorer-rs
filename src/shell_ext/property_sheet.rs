//! Property sheet handler for file/folder properties
//! Implements IShellExtInit and IPropertySheetExt interfaces

use windows::core::{GUID, HRESULT, PCWSTR, IUnknown};
use windows::Win32::Foundation::{HWND, null_mut, BOOL};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

// Property sheet extension GUIDs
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

// IUnknown implementation for PropertySheetHandler (manual, not trait impl)
impl PropertySheetHandler {
    /// QueryInterface implementation
    pub fn query_interface(&self, riid: *const GUID, ppv: *mut *mut ()) -> HRESULT {
        unsafe {
            let is_iunknown = *riid == windows::core::GUID::from_u128(0x0000000000000000C000000000000046);
            let is_ishextinit = *riid == IID_IShellExtInit;
            let is_ipropsext = *riid == windows::core::GUID::from_u128(0x0002151000000000C000000000000046);

            if is_iunknown {
                ppv.write(self as *const _ as *mut ());
                self.add_ref();
                HRESULT(0)
            } else if is_ishextinit {
                ppv.write(self as *const _ as *mut ());
                self.add_ref();
                HRESULT(0)
            } else if is_ipropsext {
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

    fn Initialize(&self, pidl_folder: *mut (), l_reserved: u32, p_data_object: *mut ()) -> HRESULT {
        unsafe {
            // Extract file paths from the data object
            let mut paths: Vec<PathBuf> = Vec::new();

            // Try to get file information from the data object
            let mut fmtetc: FORMATETC = std::mem::zeroed();
            fmtetc.cfFormat = CF_HDROP;
            fmtetc.ptd = null_mut();
            fmtetc.dwAspect = DVASPECT_CONTENT;
            fmtetc.lindex = -1;
            fmtetc.tymed = TYMED_HGLOBAL;

            let _pmedium: Option<STGMEDIUM> = None;

            // We would call GetData on IDataObject here
            // For now, just return success
            let _paths = paths;
            let _ = pidl_folder;
            let _ = l_reserved;
            let _ = p_data_object;

            HRESULT(0)
        }
    }
}

/// Implementation of IPropertySheetExt for custom property pages
pub struct PropertySheetExt {
    inner: PropertySheetHandler,
}

impl PropertySheetExt {
    pub fn new() -> Self {
        Self {
            inner: PropertySheetHandler::new(),
        }
    }
}

// IUnknown implementation for PropertySheetExt
impl PropertySheetExt {
    pub fn query_interface(&self, riid: *const GUID, ppv: *mut *mut ()) -> HRESULT {
        self.inner.query_interface(riid, ppv)
    }

    pub fn add_ref(&self) -> u32 {
        self.inner.add_ref()
    }

    pub fn release(&self) -> u32 {
        self.inner.release()
    }
}

// IPropertySheetExt implementation
impl PropertySheetExt {
    pub fn AddPages(&self, lpfn_add_pages: *mut (), l_param: isize) -> HRESULT {
        unsafe {
            // Add custom property pages here
            let _ = lpfn_add_pages;
            let _ = l_param;
            HRESULT(0x00020000) // S_OK
        }
    }

    pub fn ReplacePage(&self, u_page_id: u32, lpfn_replace: *mut (), l_param: isize) -> HRESULT {
        unsafe {
            // Replace a default property page with our custom one
            let _ = u_page_id;
            let _ = lpfn_replace;
            let _ = l_param;
            HRESULT(0x00020000) // S_OK
        }
    }
}

/// Factory function to create a property sheet handler
pub fn create_property_sheet_handler() -> Result<PropertySheetExt> {
    Ok(PropertySheetExt::new())
}
