//! Folder view - list/details/tiles view modes
//! Implements SysListView32 (WC_LISTVIEW) with full column support
//! This is the core "details" view of Windows Explorer

use anyhow::Result;
use windows::core::{PCWSTR, w};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Controls::*;
use crate::app::FileItem;

/// Folder view modes matching Windows Explorer
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FolderViewMode {
    /// Large icons view
    IconsLarge,
    /// Small icons view
    IconsSmall,
    /// List view (details preview on right)
    List,
    /// Details view (columns + sorting)
    Details,
    /// Tiles view (wide single-column)
    Tiles,
    /// Content view (preview + details)
    Content,
}

/// Column identifier for details view
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Column {
    /// File name
    Name,
    /// File extension
    Type,
    /// File size
    Size,
    /// Date modified
    DateModified,
    /// Date created
    DateCreated,
    /// File attributes (read-only, hidden, etc.)
    Attributes,
}

impl Column {
    /// Get the column width (default in pixels)
    pub fn default_width(&self) -> i32 {
        match self {
            Column::Name => 200,
            Column::Type => 100,
            Column::Size => 100,
            Column::DateModified => 150,
            Column::DateCreated => 150,
            Column::Attributes => 120,
        }
    }

    /// Get the column text/heading for the list view
    pub fn heading_text(&self) -> &'static str {
        match self {
            Column::Name => "名称",
            Column::Type => "类型",
            Column::Size => "大小",
            Column::DateModified => "修改日期",
            Column::DateCreated => "创建日期",
            Column::Attributes => "属性",
        }
    }

    /// Get the sub-item index for this column (0-based)
    pub fn sub_item_index(&self) -> i32 {
        match self {
            Column::Name => 0,
            Column::Type => 1,
            Column::Size => 2,
            Column::DateModified => 3,
            Column::DateCreated => 4,
            Column::Attributes => 5,
        }
    }
}

/// Details column header data
#[derive(Debug, Clone)]
pub struct ColumnHeader {
    /// Column identifier
    pub id: Column,
    /// Column width in pixels
    pub width: i32,
    /// Column heading text
    pub text: &'static str,
    /// Format string for displaying data (printf-style)
    pub format: &'static str,
}

impl ColumnHeader {
    /// Get all default columns for details view
    pub fn all_columns() -> &'static [Self] {
        static COLUMNS: [ColumnHeader; 6] = [
            ColumnHeader {
                id: Column::Name,
                width: 200,
                text: "名称",
                format: "{}",
            },
            ColumnHeader {
                id: Column::Type,
                width: 100,
                text: "类型",
                format: "{}",
            },
            ColumnHeader {
                id: Column::Size,
                width: 100,
                text: "大小",
                format: "{}",
            },
            ColumnHeader {
                id: Column::DateModified,
                width: 150,
                text: "修改日期",
                format: "yyyy-MM-dd HH:mm",
            },
            ColumnHeader {
                id: Column::DateCreated,
                width: 150,
                text: "创建日期",
                format: "yyyy-MM-dd HH:mm",
            },
            ColumnHeader {
                id: Column::Attributes,
                width: 120,
                text: "属性",
                format: "{}",
            },
        ];
        &COLUMNS
    }

    /// Setup the columns on the list view control
    pub fn setup_columns(list_view: HWND) -> Result<()> {
        unsafe {
            for (i, col) in Self::all_columns().iter().enumerate() {
                let mut column: LV_COLUMNW = std::mem::zeroed();
                column.mask = LVCF_TEXT | LVCF_WIDTH | LVCF_SUBITEM;
                column.cx = col.width;
                column.pszText = col.text.as_ptr() as *mut u16;
                column.cchTextMax = col.text.len() as i32;
                column.iSubItem = i as i32;
                ListView_InsertColumnW(list_view, i as i32, &column);
            }
        }
        Ok(())
    }
}

/// Folder view window
pub struct FolderView {
    /// Handle to the SysListView32 window
    list_view: HWND,
    /// Current view mode
    mode: FolderViewMode,
    /// Column configuration
    columns: Vec<ColumnHeader>,
    /// Sorted column state
    sorted_column: Option<Column>,
    /// Sort ascending/descending
    sorted_ascending: bool,
}

impl FolderView {
    /// Create a new folder view window
    pub fn create(parent: HWND, hinstance: HINSTANCE, mode: FolderViewMode) -> Result<Self> {
        unsafe {
            let list_view = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                PCWSTR::from_raw(w!("SysListView32").as_ptr()),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE,
                0, 0, 0, 0,
                parent,
                None,
                hinstance,
                None,
            )?;

            // Initialize based on mode
            Self::initialize_view(list_view, mode)?;

            Ok(FolderView {
                list_view,
                mode,
                columns: ColumnHeader::all_columns().to_vec(),
                sorted_column: None,
                sorted_ascending: true,
            })
        }
    }

    /// Initialize the list view with the specified mode
    fn initialize_view(list_view: HWND, mode: FolderViewMode) -> Result<()> {
        unsafe {
            set_window_long_ptr_listview_style(list_view, mode)?;
            ColumnHeader::setup_columns(list_view)?;
        }
        Ok(())
    }

    /// Set the items displayed in the folder view
    pub fn set_items(&self, items: &[FileItem]) -> Result<()> {
        unsafe {
            // Clear existing items
            ListView_DeleteAllItems(self.list_view);

            // Set items
            for (i, item) in items.iter().enumerate() {
                // Insert main item
                let mut item_data: LV_ITEMW = std::mem::zeroed();
                item_data.mask = LVIF_TEXT | LVIF_IMAGE | LVIF_PARAM;
                item_data.iItem = i as i32;
                item_data.iSubItem = 0; // Name column
                item_data.iImage = item.icon_index;
                item_data.lParam = i as usize as LPARAM;

                let wide: Vec<u16> = item.name.encode_utf16().chain(Some(0)).collect();
                item_data.pszText = wide.as_ptr() as *mut u16;
                item_data.cchTextMax = item.name.len() as i32;

                ListView_InsertItemW(self.list_view, &item_data);

                // Set sub-items (columns 1-5)
                let sub_items = [
                    &item.display_name,
                    &item.type_name(), // TODO: Implement
                    &format!("{}", item.size),
                    &format!("{}", item.date_modified),
                    &format!("{}", item.date_created),
                    &format!("{}", item.attributes),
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
            Ok(())
        }
    }

    /// Layout the folder view within a rectangle
    pub fn layout(&self, rect: &RECT) {
        unsafe {
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            MoveWindow(self.list_view, 0, 0, width, height, true);
        }
    }

    /// Sort items by the specified column
    pub fn sort_items(&mut self, column: Column) {
        unsafe {
            if self.sorted_column == Some(column) {
                self.sorted_ascending = !self.sorted_ascending;
            } else {
                self.sorted_column = Some(column);
                self.sorted_ascending = true;
            }

            // Sort the list view items
            ListView_SortItemsEx(
                self.list_view,
                Some(Self::listview_compare),
                self.sorted_column.unwrap_or(Column::Name) as LPARAM,
            );
        }
    }

    /// Comparison function for ListView sorting
    extern "system" fn listview_compare(
        l_param1: LPARAM,
        l_param2: LPARAM,
        l_param_sort: LPARAM,
    ) -> i32 {
        unsafe {
            let item1 = l_param1.0 as *const FileItem;
            let item2 = l_param2.0 as *const FileItem;
            let sort_col = l_param_sort.0 as i32;

            if item1.is_null() || item2.is_null() {
                return 0;
            }

            let i1 = &*item1;
            let i2 = &*item2;

            match sort_col {
                0 => { // Name column
                    let name1 = i1.name.to_lowercase();
                    let name2 = i2.name.to_lowercase();
                    name1.cmp(&name2).reverse() // Reverse for descending
                }
                1 => { // Type column
                    let type1 = i1.type_name().to_lowercase();
                    let type2 = i2.type_name().to_lowercase();
                    type1.cmp(&type2)
                }
                2 => { // Size column
                    let size1 = i1.size;
                    let size2 = i2.size;
                    size1.cmp(&size2)
                }
                3 => { // Date Modified
                    let date1 = i1.date_modified;
                    let date2 = i2.date_modified;
                    date1.cmp(&date2)
                }
                4 => { // Date Created
                    let date1 = i1.date_created;
                    let date2 = i2.date_created;
                    date1.cmp(&date2)
                }
                5 => { // Attributes
                    let attr1 = i1.attributes;
                    let attr2 = i2.attributes;
                    attr1.cmp(&attr2)
                }
                _ => 0,
            }
        }
    }
}

// Helper to set list view styles based on mode
fn set_window_long_ptr_listview_style(list_view: HWND, mode: FolderViewMode) -> Result<()> {
    unsafe {
        let mut style: i32 = GetWindowLongPtrW(list_view, GWL_STYLE) as i32;

        match mode {
            FolderViewMode::IconsLarge => {
                style |= LVS_ICON | LVS_SINGLESEL | LVS_SHOWSELALWAYS;
                style &= !(LVS_REPORT | LVS_SMALLICON);
            }
            FolderViewMode::IconsSmall => {
                style |= LVS_ICON | LVS_SMALLICON | LVS_SINGLESEL | LVS_SHOWSELALWAYS;
                style &= !LVS_REPORT;
            }
            FolderViewMode::List | FolderViewMode::Details => {
                style |= LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS;
                style &= !(LVS_ICON | LVS_SMALLICON);
            }
            FolderViewMode::Tiles => {
                style |= LVS_TILEVIEW | LVS_SINGLESEL | LVS_SHOWSELALWAYS;
                style &= !(LVS_ICON | LVS_REPORT | LVS_SMALLICON);
            }
            FolderViewMode::Content => {
                style |= LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_TYPE;
                style &= !(LVS_ICON | LVS_SMALLICON);
            }
        }

        SetWindowLongPtrW(list_view, GWL_STYLE, style as isize);
        SetWindowPos(
            list_view,
            HWND_TOP,
            0, 0, 0, 0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
        );
        Ok(())
    }
}
