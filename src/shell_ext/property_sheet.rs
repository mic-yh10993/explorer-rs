//! Shell property sheet extension for ExplorerRs
//! Implements IPropertySheetProvider and related interfaces for context sheet integration

use windows::core::{GUID, IUnknown, Result};
use windows::Win32::Foundation::{HWND, HRESULT};
use std::ptr::null_mut;
use windows::Win32::System::Com::*;
use std::ffi::OsString;

/// Property sheet page descriptor
#[derive(Debug, Clone)]
pub struct PropertySheetPage {
    /// Page title/description
    pub title: String,
    /// Window procedure for the page
    pub proc: Option<unsafe fn(HWND, u32, usize, *mut ()) -> LRESULT>,
    /// User data passed to the procedure
    pub user_data: usize,
    /// ID of the dialog template resource
    pub dialog_template_id: u32,
    /// Help context ID
    pub help_context: u32,
}

impl PropertySheetPage {
    /// Create a new property sheet page
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            proc: None,
            user_data: 0,
            dialog_template_id: 0,
            help_context: 0,
        }
    }

    /// Set the dialog procedure
    pub fn with_proc(mut self, proc: unsafe fn(HWND, u32, usize, *mut ()) -> LRESULT) -> Self {
        self.proc = Some(proc);
        self
    }

    /// Set user data
    pub fn with_user_data(mut self, data: usize) -> Self {
        self.user_data = data;
        self
    }

    /// Set dialog template ID
    pub fn with_dialog_id(mut self, id: u32) -> Self {
        self.dialog_template_id = id;
        self
    }

    /// Set help context
    pub fn with_help(mut self, context: u32) -> Self {
        self.help_context = context;
        self
    }
}

/// IPropertySheetProvider implementation stub
pub struct PropertySheetProvider {
    ref_count: std::sync::atomic::AtomicU32,
    /// Pages to display in the sheet
    pages: Vec<PropertySheetPage>,
}

impl PropertySheetProvider {
    /// Create a new property sheet provider
    pub fn new(pages: Vec<PropertySheetPage>) -> Result<Self> {
        Ok(Self {
            ref_count: std::sync::atomic::AtomicU32::new(1),
            pages,
        })
    }

    /// QueryInterface for IUnknown and IPropertySheetProvider
    pub unsafe fn query_interface(
        &self,
        riid: *const GUID,
        ppv: *mut *mut (),
    ) -> HRESULT {
        unsafe {
            // Check for IUnknown and IPropertySheetProvider
            let iid = *riid;

            // IUnknown UUID: 00000000-0000-0000-C000-000000000046
            let iid_iunknown = GUID::from_u128(0x0000000000000000C000000000000046);
            // IPropertySheetProvider UUID: 000214F5-0000-0000-C000-000000000046
            let iid_propsht_provider = GUID::from_u128(0x000214F500000000C000000000000046);

            if iid == iid_iunknown || iid == iid_propsht_provider {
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
        self.ref_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// Release implementation
    pub unsafe fn release(&self) -> u32 {
        let count = self.ref_count.fetch_sub(1, std::sync::atomic::Ordering::Relaxed) - 1;
        if count == 0 {
            std::mem::drop(self);
        }
        count
    }
}

/// Invoke a property sheet for a given window
pub unsafe fn invoke_property_sheet(
    _owner: HWND,
    pages: &[PropertySheetPage],
) -> Result<i32> {
    // Create an IPropertySheetProvider instance
    let _provider = PropertySheetProvider::new(pages.to_vec())?;

    // This is a stub - actual implementation would call OleCreatePropertySheetPage or
    // use the IPropertySheetProvider::CreatePropertySheetPage and IPropertySheetProvider::QueryPages
    Ok(0)
}
