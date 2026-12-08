//! Navigation tree - folders, drives, network
//! Implements SysTreeView32 (WC_TREEVIEW) with drive enumeration and folder navigation

use windows::core::{PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Controls::*;
use std::path::PathBuf;

/// Tree view node types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TreeNodeType {
    /// Drive root (C:, D:, etc.)
    Drive,
    /// File folder
    Folder,
    /// Network location
    Network,
    /// Quick Access shortcut
    QuickAccess,
    /// Unknown/default
    Unknown,
}

/// Tree view node state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TreeNodeState {
    /// Collapsed (children hidden)
    Collapsed,
    /// Expanded (children visible)
    Expanded,
    /// Selected
    Selected,
    /// Focused
    Focused,
    /// Normal (neither selected nor focused)
    Normal,
}

/// Tree view item data
#[derive(Debug, Clone)]
pub struct TreeItem {
    /// Unique identifier for the item
    pub id: usize,
    /// Item text/label (e.g., "Local Disk (C:)")
    pub text: String,
    /// Node type (drive, folder, network)
    pub node_type: TreeNodeType,
    /// Full path if applicable
    pub path: Option<PathBuf>,
    /// Whether this item has children
    pub has_children: bool,
    /// Image index (for normal state)
    pub image_normal: i32,
    /// Image index (for selected state)
    pub image_selected: i32,
    /// Image index (for disabled/collapsed state)
    pub image_collapsed: i32,
}

impl TreeItem {
    /// Create a drive root item (e.g., "Local Disk (C:)")
    pub fn drive(drive_letter: char, path: PathBuf) -> Self {
        let letter = drive_letter.to_uppercase().to_string();
        let display_text = format!("{} ({})", letter, path.display());
        
        Self {
            id: 0, // Will be assigned by the tree
            text: display_text,
            node_type: TreeNodeType::Drive,
            path: Some(path),
            has_children: true,
            image_normal: 0, // Drive icon
            image_selected: 1,
            image_collapsed: 2,
        }
    }

    /// Create a folder item
    pub fn folder(text: String, path: PathBuf, has_children: bool) -> Self {
        Self {
            id: 0,
            text,
            node_type: TreeNodeType::Folder,
            path: Some(path),
            has_children,
            image_normal: 3, // Folder icon
            image_selected: 4,
            image_collapsed: 5,
        }
    }

    /// Create a network location item
    pub fn network(text: String) -> Self {
        Self {
            id: 0,
            text,
            node_type: TreeNodeType::Network,
            path: None,
            has_children: true,
            image_normal: 6, // Network icon
            image_selected: 7,
            image_collapsed: 8,
        }
    }

    /// Create a quick access shortcut
    pub fn quick_access(text: String) -> Self {
        Self {
            id: 0,
            text,
            node_type: TreeNodeType::QuickAccess,
            path: None,
            has_children: false,
            image_normal: 9, // Star/quick access icon
            image_selected: 10,
            image_collapsed: 11,
        }
    }
}

/// Navigation tree view
pub struct TreeNav {
    /// Handle to the SysTreeView32 window
    tree_view: HWND,
    /// Currently selected item ID
    selected_id: usize,
    /// All tree items (cached)
    items: Vec<TreeItem>,
    /// Expanded items set (which nodes are expanded)
    expanded: std::collections::HashSet<usize>,
}

impl TreeNav {
    /// Create a new navigation tree
    pub fn create(parent: HWND, hinstance: HINSTANCE) -> Result<Self> {
        unsafe {
            let tree_view = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                PCWSTR::from_raw(w!("SysTreeView32").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | 
                TVS_HASLINES | TVS_LINESATROOT | 
                TVS_HASBUTTONS | TVS_SHOWSELALWAYS | TVS_RUNWAY,
                0, 0, 0, 0,
                parent,
                None,
                hinstance,
                None,
            )?;

            // Initialize with root items (drives, network, quick access)
            Self::initialize_root_items(tree_view)?;

            Ok(TreeNav {
                tree_view,
                selected_id: 0,
                items: Vec::new(),
                expanded: std::collections::HashSet::new(),
            })
        }
    }

    /// Initialize root-level items (drives, network, quick access)
    fn initialize_root_items(tree_view: HWND) -> Result<()> {
        unsafe {
            // Enumerate logical drives (C:, D:, etc.)
            let mut drives: Vec<String> = Vec::new();
            
            // Get drive bits from GetLogicalDrives
            let drive_bits = unsafe { GetLogicalDrives() };
            
            for letter in b'A'..=b'Z' {
                if drive_bits & (1 << (letter as usize - b'A' as usize)) != 0 {
                    let _drv = format!("{}:\\", letter as char);
                    drives.push(_drv);
                }
            }

            // Add each drive as a root node
            for drive_path in &drives {
                let item = TreeItem::drive(
                    drive_path.chars().next().unwrap_or(' '),
                    std::path::PathBuf::from(drive_path),
                );
                
                let wide: Vec<u16> = item.text.encode_utf16().chain(Some(0)).collect();
                
                // Insert the item
                let mut insert_struct: TV_INSERTSTRUCTW = std::mem::zeroed();
                insert_struct.hinsertafter = TVI_LAST;
                insert_struct.itemmask = TVIF_TEXT | TVIF_IMAGE | TVIF_SELECTEDIMAGE | TVIF_PARAM | TVIF_CHILDREN;
                insert_struct.item.psztext = wide.as_ptr() as *mut u16;
                insert_struct.item.cchTextMax = item.text.len() as i32;
                insert_struct.item.iimage = item.image_normal;
                insert_struct.item.iselectedimage = item.image_selected;
                insert_struct.item.lparam = item.id as LPARAM;
                insert_struct.item.cchildren = if item.has_children { 1 } else { 0 };
                
                let _ = TreeView_InsertItemW(tree_view, &insert_struct);
            }

            // Add network neighborhood
            let network_item = TreeItem::network("网络".to_string());
            let mut network_insert = std::mem::zeroed();
            network_insert.hinsertafter = TVI_LAST;
            network_insert.itemmask = TVIF_TEXT | TVIF_IMAGE | TVIF_SELECTEDIMAGE | TVIF_PARAM;
            let wide = network_item.text.encode_utf16().chain(Some(0)).collect();
            network_insert.item.psztext = wide.as_ptr() as *mut u16;
            network_insert.item.cchTextMax = network_item.text.len() as i32;
            network_insert.item.iimage = network_item.image_normal;
            network_insert.item.iselectedimage = network_item.image_selected;
            network_insert.item.lparam = network_item.id as LPARAM;
            
            let _ = TreeView_InsertItemW(tree_view, &mut network_insert);

            // Add quick access
            let quick_item = TreeItem::quick_access("快速访问".to_string());
            let mut quick_insert = std::mem::zeroed();
            quick_insert.hinsertafter = TVI_LAST;
            quick_insert.itemmask = TVIF_TEXT | TVIF_IMAGE | TVIF_SELECTEDIMAGE | TVIF_PARAM;
            let wide = quick_item.text.encode_utf16().chain(Some(0)).collect();
            quick_insert.item.psztext = wide.as_ptr() as *mut u16;
            quick_insert.item.cchTextMax = quick_item.text.len() as i32;
            quick_insert.item.iimage = quick_item.image_normal;
            quick_insert.item.iselectedimage = quick_item.image_selected;
            quick_insert.item.lparam = quick_item.id as LPARAM;
            
            let _ = TreeView_InsertItemW(tree_view, &mut quick_insert);
        }
        Ok(())
    }

    /// Expand or collapse a tree node
    pub fn set_item_expanded(&self, item_id: usize, expanded: bool) -> Result<()> {
        unsafe {
            let mut hitem = TVI_FIRST;
            loop {
                let hitem_next = TreeView_GetNextItem(self.tree_view, hitem, TVGN_NEXT);
                if hitem == TVI_NULL {
                    break;
                }
                
                let mut item_param: LPARAM = 0;
                let mut item_state = std::mem::zeroed();
                item_state.mask = TVIS_STATEIMAGEMASK | TVIS_SELECTED;
                
                TreeView_GetItem(self.tree_view, &mut item_state);
                
                // Check if this is the item we're looking for
                // Compare lparam to find the matching item
                let item_lparam = item_state.lParam;
                
                if item_lparam == item_id as LPARAM {
                    if expanded {
                        TreeView_Expand(self.tree_view, hitem, TVE_EXPAND);
                    } else {
                        TreeView_Expand(self.tree_view, hitem, TVE_COLLAPSE);
                    }
                    break;
                }
                
                hitem = hitem_next;
            }
            Ok(())
        }
    }

    /// Select a tree node
    pub fn select_item(&self, item_id: usize) -> Result<()> {
        unsafe {
            let mut hitem = TVI_FIRST;
            loop {
                let hitem_next = TreeView_GetNextItem(self.tree_view, hitem, TVGN_NEXT);
                if hitem == TVI_NULL {
                    break;
                }
                
                let mut item_lparam: LPARAM = 0;
                TreeView_GetItem(self.tree_view, &mut item_lparam);
                
                if item_lparam == item_id as LPARAM {
                    TreeView_SelectItem(self.tree_view, hitem);
                    self.selected_id = item_id;
                    break;
                }
                
                hitem = hitem_next;
            }
            Ok(())
        }
    }

    /// Get the selected item's path
    pub fn get_selected_path(&self) -> Option<PathBuf> {
        unsafe {
            let mut hitem = TreeView_GetSelection(self.tree_view);
            if hitem == TVI_NULL {
                return None;
            }
            
            let mut item_lparam: LPARAM = 0;
            let mut buf: [u16; 260] = [0u16; 260];
            
            TreeView_GetItemTextW(self.tree_view, hitem, buf.as_mut_ptr(), 260);
            
            // Get the lParam associated with this item
            let mut item = std::mem::zeroed();
            item.hItem = hitem;
            TreeView_GetItem(self.tree_view, &mut item);
            
            if item.lParam != 0 {
                if let Some(path) = item.lParam.as_ref().and_then(|p| Some(PathBuf::from(p))) {
                    return Some(path);
                }
            }
            
            // Try to parse the text as a path
            let text = std::ffi::OsString::from_wide(&buf).to_string_lossy().into_owned();
            if !text.is_empty() {
                // Could be a drive letter like "C:\\"
                if text.ends_with('\\') {
                    return Some(PathBuf::from(&text[..text.len()-1]));
                }
            }
            
            None
        }
    }

    /// Layout the tree view within a rectangle
    pub fn layout(&self, rect: &RECT) {
        unsafe {
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            MoveWindow(self.tree_view, 0, 0, width, height, true);
        }
    }

    /// Refresh the tree view - re-enumerate drives and folders
    pub fn refresh(&self) -> Result<()> {
        unsafe {
            // Delete all existing items except root
            TreeView_DeleteAllItems(self.tree_view);
            
            // Re-add root items
            Self::initialize_root_items(self.tree_view)?;
        }
        Ok(())
    }
}

/// Helper constants for tree view image lists
mod tree_icons {
    /// Image indices for different node types
    pub const DRIVE_NORMAL: i32 = 0;
    pub const DRIVE_SELECTED: i32 = 1;
    pub const DRIVE_OPEN: i32 = 2;
    pub const FOLDER_NORMAL: i32 = 3;
    pub const FOLDER_SELECTED: i32 = 4;
    pub const FOLDER_COLLAPSED: i32 = 5;
    pub const NETWORK_NORMAL: i32 = 6;
    pub const NETWORK_SELECTED: i32 = 7;
    pub const QUICK_ACCESS: i32 = 8;
}

/// Initialize the tree view image list
fn init_tree_image_list(tree_view: HWND) -> Result<()> {
    unsafe {
        // Create image list for tree view icons
        let himl = ImageList_Create(
            16, // width
            16, // height
            ILC_COLOR32 | ILC_MASK, // color + mask
            12, // initial count
            0, // growth factor
        );
        
        if !himl.is_null() {
            // Associate image list with tree view
            let _ = TreeView_SetImageList(tree_view, himl, TVSIL_NORMAL);
            Ok(())
        } else {
            Err(windows::core::Error::new(
                windows::core::HRESULT(0x80004005),
                "Failed to create tree image list"
            ).into())
        }
    }
}
