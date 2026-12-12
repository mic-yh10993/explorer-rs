//! ExplorerRS - a native Win32 file explorer written in Rust.
//!
//! This first vertical slice keeps the rendering stack small and dependable:
//! native common controls provide the navigation shell while the application
//! model owns the current folder and history. The visual layer can evolve
//! toward Fluent/Mica without rewriting navigation and enumeration.

#![windows_subsystem = "windows"]

mod shell_preview;

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows::core::{w, Result, PCWSTR, PWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, HBRUSH, PAINTSTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, HIMAGELIST, ICC_LISTVIEW_CLASSES, INITCOMMONCONTROLSEX, LVCF_SUBITEM,
    LVCF_TEXT, LVCF_WIDTH, LVCOLUMNW, LVIF_IMAGE, LVIF_PARAM, LVIF_TEXT, LVITEMW,
    LVM_DELETEALLITEMS, LVM_EDITLABELW, LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW,
    LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_SETIMAGELIST, LVM_SETITEMW, LVNI_SELECTED, LVN_ENDLABELEDITW,
    LVSIL_SMALL, LVS_EDITLABELS, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_EX_GRIDLINES,
    LVS_LIST, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR, NMLVDISPINFOW, NM_CLICK,
    NM_DBLCLK, NM_RCLICK,
};
use windows::Win32::UI::Shell::{
    SHFileOperationW, SHGetFileInfoW, ShellExecuteW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FO_DELETE,
    SHFILEINFOW, SHFILEOPSTRUCTW, SHGFI_SMALLICON, SHGFI_SYSICONINDEX, SHGFI_TYPENAME,
};
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS_NAME: PCWSTR = w!("ExplorerRsWindowClass");
const WINDOW_TITLE: PCWSTR = w!("ExplorerRS");
const ID_BACK: usize = 1001;
const ID_FORWARD: usize = 1002;
const ID_UP: usize = 1003;
const ID_ADDRESS: usize = 1004;
const ID_SEARCH: usize = 1005;
const ID_LIST: usize = 1006;
const ID_STATUS: usize = 1007;
const ID_NAV: usize = 1008;
const ID_CONTEXT_OPEN: usize = 1101;
const ID_CONTEXT_DELETE: usize = 1102;
const ID_CONTEXT_PROPERTIES: usize = 1103;
const ID_CONTEXT_RENAME: usize = 1104;

#[derive(Debug, Clone)]
struct Entry {
    path: PathBuf,
    name: String,
    is_directory: bool,
    size: u64,
}

struct ExplorerWindow {
    hwnd: HWND,
    address: HWND,
    search: HWND,
    nav: HWND,
    list: HWND,
    image_list: HIMAGELIST,
    status: HWND,
    buttons: [HWND; 3],
    current_path: PathBuf,
    back_stack: Vec<PathBuf>,
    forward_stack: Vec<PathBuf>,
    entries: Vec<Entry>,
    nav_paths: Vec<PathBuf>,
}

fn main() {
    let result = if std::env::args().any(|argument| argument == "--shell-preview") {
        shell_preview::run()
    } else {
        run()
    };
    if let Err(error) = result {
        let diagnostic =
            format!("ExplorerRS startup failed.\nDisplay: {error}\nDebug: {error:?}\n");
        let _ = std::fs::write("explorer-rs-startup-error.log", diagnostic);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    unsafe {
        let controls = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_LISTVIEW_CLASSES,
        };
        let _ = InitCommonControlsEx(&controls);
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        register_window_class(instance)?;

        let initial_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("C:\\"));
        let state_ptr = Box::into_raw(Box::new(ExplorerWindow::new(initial_path)));
        let _hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS_NAME,
            WINDOW_TITLE,
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1280,
            820,
            None,
            None,
            instance,
            Some(state_ptr.cast()),
        )?;

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

impl ExplorerWindow {
    fn new(current_path: PathBuf) -> Self {
        Self {
            hwnd: HWND::default(),
            address: HWND::default(),
            search: HWND::default(),
            nav: HWND::default(),
            list: HWND::default(),
            image_list: HIMAGELIST(0),
            status: HWND::default(),
            buttons: [HWND::default(); 3],
            current_path,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            entries: Vec::new(),
            nav_paths: Vec::new(),
        }
    }

    unsafe fn initialize(&mut self, hwnd: HWND, instance: HINSTANCE) {
        self.hwnd = hwnd;
        for (index, (id, label)) in [(ID_BACK, "‹"), (ID_FORWARD, "›"), (ID_UP, "↑")]
            .into_iter()
            .enumerate()
        {
            let wide = to_wide(label);
            self.buttons[index] = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("Button"),
                PCWSTR::from_raw(wide.as_ptr()),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
                0,
                0,
                0,
                0,
                hwnd,
                HMENU(id as *mut c_void),
                instance,
                None,
            )
            .unwrap_or_default();
        }
        self.address = create_child(
            w!("Edit"),
            w!(""),
            WS_EX_CLIENTEDGE,
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            hwnd,
            instance,
            ID_ADDRESS,
        );
        self.search = create_child(
            w!("Edit"),
            w!("搜索此文件夹"),
            WS_EX_CLIENTEDGE,
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            hwnd,
            instance,
            ID_SEARCH,
        );
        self.nav = create_child(
            w!("SysListView32"),
            w!(""),
            WS_EX_CLIENTEDGE,
            WS_CHILD
                | WS_VISIBLE
                | WS_TABSTOP
                | WINDOW_STYLE(LVS_LIST | LVS_SINGLESEL | LVS_SHOWSELALWAYS),
            hwnd,
            instance,
            ID_NAV,
        );
        self.list = create_child(
            w!("SysListView32"),
            w!(""),
            WS_EX_CLIENTEDGE,
            WS_CHILD
                | WS_VISIBLE
                | WS_TABSTOP
                | WINDOW_STYLE(LVS_REPORT | LVS_SHOWSELALWAYS | LVS_EDITLABELS),
            hwnd,
            instance,
            ID_LIST,
        );
        self.status = create_child(
            w!("Static"),
            w!(""),
            WINDOW_EX_STYLE(0),
            WS_CHILD | WS_VISIBLE,
            hwnd,
            instance,
            ID_STATUS,
        );

        let _ = SendMessageW(
            self.nav,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            WPARAM(LVS_EX_DOUBLEBUFFER as usize),
            LPARAM(LVS_EX_DOUBLEBUFFER as isize),
        );
        let extended = LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES | LVS_EX_DOUBLEBUFFER;
        let _ = SendMessageW(
            self.list,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            WPARAM(extended as usize),
            LPARAM(extended as isize),
        );
        self.add_columns();
        self.populate_navigation();
        self.refresh_current_folder();
    }

    unsafe fn populate_navigation(&mut self) {
        let home = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("C:\\"));
        let candidates = [
            ("主页", home.clone()),
            ("桌面", home.join("Desktop")),
            ("文档", home.join("Documents")),
            ("下载", home.join("Downloads")),
            ("图片", home.join("Pictures")),
            ("音乐", home.join("Music")),
            ("视频", home.join("Videos")),
        ];
        for (title, path) in candidates {
            if !path.is_dir() {
                continue;
            }
            let index = self.nav_paths.len();
            self.nav_paths.push(path);
            let mut text = to_wide(title);
            let item = LVITEMW {
                mask: LVIF_TEXT | LVIF_PARAM,
                iItem: index as i32,
                pszText: PWSTR(text.as_mut_ptr()),
                lParam: LPARAM(index as isize),
                ..Default::default()
            };
            let _ = SendMessageW(
                self.nav,
                LVM_INSERTITEMW,
                WPARAM(0),
                LPARAM((&item as *const LVITEMW) as isize),
            );
        }
    }

    unsafe fn add_columns(&self) {
        for (index, (title, width)) in [("名称", 360), ("类型", 160), ("大小", 120)]
            .into_iter()
            .enumerate()
        {
            let mut title = to_wide(title);
            let column = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_WIDTH | LVCF_SUBITEM,
                cx: width,
                pszText: PWSTR(title.as_mut_ptr()),
                iSubItem: index as i32,
                ..Default::default()
            };
            let _ = SendMessageW(
                self.list,
                LVM_INSERTCOLUMNW,
                WPARAM(index),
                LPARAM((&column as *const LVCOLUMNW) as isize),
            );
        }
    }

    unsafe fn refresh_current_folder(&mut self) {
        self.entries = read_entries(&self.current_path);
        SendMessageW(self.list, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));
        for (index, entry) in self.entries.iter().enumerate() {
            let (image_list, image_index) = shell_icon(&entry.path);
            if self.image_list.0 == 0 && image_list.0 != 0 {
                self.image_list = image_list;
                let _ = SendMessageW(
                    self.list,
                    LVM_SETIMAGELIST,
                    WPARAM(LVSIL_SMALL as usize),
                    LPARAM(self.image_list.0),
                );
            }
            let mut name = to_wide(&entry.name);
            let mut item = LVITEMW {
                mask: LVIF_TEXT | LVIF_PARAM | LVIF_IMAGE,
                iItem: index as i32,
                pszText: PWSTR(name.as_mut_ptr()),
                iImage: image_index,
                lParam: LPARAM(index as isize),
                ..Default::default()
            };
            let _ = SendMessageW(
                self.list,
                LVM_INSERTITEMW,
                WPARAM(0),
                LPARAM((&item as *const LVITEMW) as isize),
            );
            let values = [
                String::new(),
                if entry.is_directory {
                    "文件夹".to_string()
                } else {
                    shell_type_name(&entry.path)
                },
                if entry.is_directory {
                    String::new()
                } else {
                    format_size(entry.size)
                },
            ];
            for (sub_item, value) in values.into_iter().enumerate().skip(1) {
                let mut text = to_wide(&value);
                item.mask = LVIF_TEXT;
                item.iSubItem = sub_item as i32;
                item.pszText = PWSTR(text.as_mut_ptr());
                let _ = SendMessageW(
                    self.list,
                    LVM_SETITEMW,
                    WPARAM(0),
                    LPARAM((&item as *const LVITEMW) as isize),
                );
            }
        }
        set_text(self.address, &self.current_path.to_string_lossy());
        set_text(self.status, &format!("{} 个项目", self.entries.len()));
    }

    unsafe fn navigate_to(&mut self, path: PathBuf, record_history: bool) {
        if !path.is_dir() {
            return;
        }
        if record_history && path != self.current_path {
            self.back_stack.push(self.current_path.clone());
            self.forward_stack.clear();
        }
        self.current_path = path;
        self.refresh_current_folder();
    }

    unsafe fn navigate_back(&mut self) {
        if let Some(path) = self.back_stack.pop() {
            self.forward_stack.push(self.current_path.clone());
            self.current_path = path;
            self.refresh_current_folder();
        }
    }

    unsafe fn navigate_forward(&mut self) {
        if let Some(path) = self.forward_stack.pop() {
            self.back_stack.push(self.current_path.clone());
            self.current_path = path;
            self.refresh_current_folder();
        }
    }

    unsafe fn navigate_up(&mut self) {
        if let Some(parent) = self.current_path.parent().map(Path::to_path_buf) {
            self.navigate_to(parent, true);
        }
    }

    unsafe fn activate_selected(&mut self) {
        let index = self.selected_index();
        if let Some(entry) = self.entries.get(index) {
            if entry.is_directory {
                self.navigate_to(entry.path.clone(), true);
            } else {
                let _ = std::process::Command::new("explorer.exe")
                    .arg(&entry.path)
                    .spawn();
            }
        }
    }

    unsafe fn selected_index(&self) -> usize {
        SendMessageW(
            self.list,
            LVM_GETNEXTITEM,
            WPARAM(usize::MAX),
            LPARAM(LVNI_SELECTED as isize),
        )
        .0 as usize
    }

    unsafe fn show_context_menu(&mut self) {
        let index = self.selected_index();
        let Some(entry) = self.entries.get(index).cloned() else {
            return;
        };
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, ID_CONTEXT_OPEN, w!("打开"));
        let _ = AppendMenuW(menu, MF_STRING, ID_CONTEXT_RENAME, w!("重命名"));
        let _ = AppendMenuW(menu, MF_STRING, ID_CONTEXT_DELETE, w!("删除"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, ID_CONTEXT_PROPERTIES, w!("属性"));
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            point.x,
            point.y,
            0,
            self.hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        match command.0 as usize {
            ID_CONTEXT_OPEN => {
                if entry.is_directory {
                    self.navigate_to(entry.path, true);
                } else {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg(entry.path)
                        .spawn();
                }
            }
            ID_CONTEXT_DELETE => {
                if move_to_recycle_bin(&self.hwnd, &entry.path) {
                    self.refresh_current_folder();
                }
            }
            ID_CONTEXT_RENAME => {
                let _ = SendMessageW(self.list, LVM_EDITLABELW, WPARAM(index), LPARAM(0));
            }
            ID_CONTEXT_PROPERTIES => show_properties(&self.hwnd, &entry.path),
            _ => {}
        }
    }

    unsafe fn finish_rename(&mut self, info: &NMLVDISPINFOW) -> bool {
        if info.item.pszText.is_null() {
            return false;
        }
        let old_index = info.item.iItem as usize;
        let Some(entry) = self.entries.get(old_index) else {
            return false;
        };
        let Ok(new_name) = PCWSTR::from_raw(info.item.pszText.0).to_string() else {
            return false;
        };
        if new_name.is_empty() || new_name == entry.name || new_name.contains(['\\', '/']) {
            return false;
        }
        let target = entry.path.with_file_name(new_name);
        if std::fs::rename(&entry.path, target).is_ok() {
            self.refresh_current_folder();
            true
        } else {
            false
        }
    }

    unsafe fn search(&mut self) {
        let query = get_text(self.search).to_lowercase();
        SendMessageW(self.list, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));
        for (index, entry) in self
            .entries
            .iter()
            .filter(|entry| query.is_empty() || entry.name.to_lowercase().contains(&query))
            .enumerate()
        {
            let mut name = to_wide(&entry.name);
            let mut item = LVITEMW {
                mask: LVIF_TEXT | LVIF_PARAM | LVIF_IMAGE,
                iItem: index as i32,
                pszText: PWSTR(name.as_mut_ptr()),
                iImage: shell_icon(&entry.path).1,
                lParam: LPARAM(index as isize),
                ..Default::default()
            };
            let _ = SendMessageW(
                self.list,
                LVM_INSERTITEMW,
                WPARAM(0),
                LPARAM((&item as *const LVITEMW) as isize),
            );
            let type_name = shell_type_name(&entry.path);
            let mut type_text = to_wide(&type_name);
            item.mask = LVIF_TEXT;
            item.iSubItem = 1;
            item.pszText = PWSTR(type_text.as_mut_ptr());
            let _ = SendMessageW(
                self.list,
                LVM_SETITEMW,
                WPARAM(0),
                LPARAM((&item as *const LVITEMW) as isize),
            );
        }
    }
}

unsafe fn move_to_recycle_bin(hwnd: &HWND, path: &Path) -> bool {
    let mut source = to_wide(&path.to_string_lossy());
    source.push(0);
    let mut operation = SHFILEOPSTRUCTW {
        hwnd: *hwnd,
        wFunc: FO_DELETE,
        pFrom: PCWSTR::from_raw(source.as_ptr()),
        fFlags: (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0) as u16,
        ..Default::default()
    };
    SHFileOperationW(&mut operation) == 0 && !operation.fAnyOperationsAborted.as_bool()
}

unsafe fn show_properties(hwnd: &HWND, path: &Path) {
    let wide = to_wide(&path.to_string_lossy());
    let _ = ShellExecuteW(
        *hwnd,
        w!("properties"),
        PCWSTR::from_raw(wide.as_ptr()),
        None,
        None,
        SW_SHOWNORMAL,
    );
}

unsafe fn shell_type_name(path: &Path) -> String {
    let wide = to_wide(&path.to_string_lossy());
    let mut info = SHFILEINFOW::default();
    let result = SHGetFileInfoW(
        PCWSTR::from_raw(wide.as_ptr()),
        Default::default(),
        Some(&mut info),
        std::mem::size_of::<SHFILEINFOW>() as u32,
        SHGFI_TYPENAME,
    );
    if result != 0 {
        let length = info
            .szTypeName
            .iter()
            .position(|value| *value == 0)
            .unwrap_or(info.szTypeName.len());
        let value = String::from_utf16_lossy(&info.szTypeName[..length]);
        if !value.is_empty() {
            return value;
        }
    }
    file_type(&path.to_string_lossy()).to_string()
}

unsafe fn shell_icon(path: &Path) -> (HIMAGELIST, i32) {
    let wide = to_wide(&path.to_string_lossy());
    let mut info = SHFILEINFOW::default();
    let image_list = SHGetFileInfoW(
        PCWSTR::from_raw(wide.as_ptr()),
        Default::default(),
        Some(&mut info),
        std::mem::size_of::<SHFILEINFOW>() as u32,
        SHGFI_SYSICONINDEX | SHGFI_SMALLICON,
    );
    if image_list == 0 {
        (HIMAGELIST(0), 0)
    } else {
        (HIMAGELIST(image_list as isize), info.iIcon)
    }
}

unsafe fn register_window_class(instance: HINSTANCE) -> Result<()> {
    let class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hbrBackground: HBRUSH(std::ptr::null_mut()),
        lpszClassName: CLASS_NAME,
        ..Default::default()
    };
    if RegisterClassW(&class) == 0 {
        let error = windows::Win32::Foundation::GetLastError();
        if error.0 != windows::Win32::Foundation::ERROR_CLASS_ALREADY_EXISTS.0 {
            return Err(windows::core::Error::from_win32());
        }
    }
    Ok(())
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
    }
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ExplorerWindow;
    match message {
        WM_CREATE => {
            if !state_ptr.is_null() {
                (*state_ptr).initialize(hwnd, GetModuleHandleW(None).unwrap().into());
            }
            LRESULT(0)
        }
        WM_SIZE => {
            if !state_ptr.is_null() {
                layout_controls(&*state_ptr);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            if !state_ptr.is_null() {
                let id = (wparam.0 & 0xffff) as usize;
                let notification = ((wparam.0 >> 16) & 0xffff) as u16;
                match id {
                    ID_BACK => (*state_ptr).navigate_back(),
                    ID_FORWARD => (*state_ptr).navigate_forward(),
                    ID_UP => (*state_ptr).navigate_up(),
                    ID_ADDRESS if notification == 13 => (*state_ptr)
                        .navigate_to(PathBuf::from(get_text((*state_ptr).address)), true),
                    ID_SEARCH if notification == EN_CHANGE as u16 => (*state_ptr).search(),
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_NOTIFY => {
            let mut notify_result = 0;
            if !state_ptr.is_null() {
                let header = &*(lparam.0 as *const NMHDR);
                if header.idFrom as usize == ID_LIST && header.code == NM_DBLCLK {
                    (*state_ptr).activate_selected();
                } else if header.idFrom as usize == ID_LIST && header.code == NM_RCLICK {
                    (*state_ptr).show_context_menu();
                } else if header.idFrom as usize == ID_NAV
                    && (header.code == NM_CLICK || header.code == NM_DBLCLK)
                {
                    let index = SendMessageW(
                        (*state_ptr).nav,
                        LVM_GETNEXTITEM,
                        WPARAM(usize::MAX),
                        LPARAM(LVNI_SELECTED as isize),
                    )
                    .0 as usize;
                    if let Some(path) = (&(*state_ptr).nav_paths).get(index).cloned() {
                        (*state_ptr).navigate_to(path, true);
                    }
                } else if header.idFrom as usize == ID_LIST && header.code == LVN_ENDLABELEDITW {
                    let info = &*(lparam.0 as *const NMLVDISPINFOW);
                    notify_result = (*state_ptr).finish_rename(info) as isize;
                }
            }
            LRESULT(notify_result)
        }
        WM_PAINT => {
            paint_background(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if !state_ptr.is_null() {
                drop(Box::from_raw(state_ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn layout_controls(state: &ExplorerWindow) {
    let mut rect = RECT::default();
    let _ = GetClientRect(state.hwnd, &mut rect);
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    let button_width = 38;
    for (index, button) in state.buttons.into_iter().enumerate() {
        let _ = MoveWindow(
            button,
            (index as i32) * button_width,
            8,
            button_width,
            30,
            true,
        );
    }
    let _ = MoveWindow(
        state.address,
        3 * button_width + 8,
        8,
        width - 3 * button_width - 220,
        30,
        true,
    );
    let _ = MoveWindow(state.search, width - 200, 8, 192, 30, true);
    let _ = MoveWindow(state.nav, 8, 46, 220, height - 82, true);
    let _ = MoveWindow(state.list, 236, 46, width - 244, height - 82, true);
    let _ = MoveWindow(state.status, 8, height - 28, width - 16, 20, true);
}

unsafe fn create_child(
    class_name: PCWSTR,
    title: PCWSTR,
    ex_style: WINDOW_EX_STYLE,
    style: WINDOW_STYLE,
    parent: HWND,
    instance: HINSTANCE,
    id: usize,
) -> HWND {
    CreateWindowExW(
        ex_style,
        class_name,
        title,
        style,
        0,
        0,
        0,
        0,
        parent,
        HMENU(id as *mut c_void),
        instance,
        None,
    )
    .unwrap_or_default()
}

unsafe fn paint_background(hwnd: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut paint);
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);
    let background = CreateSolidBrush(COLORREF(0x00FAFAFA));
    FillRect(hdc, &client, background);
    let _ = DeleteObject(background);
    let _ = EndPaint(hwnd, &paint);
}

unsafe fn set_text(hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    let _ = SetWindowTextW(hwnd, PCWSTR::from_raw(wide.as_ptr()));
}

unsafe fn get_text(hwnd: HWND) -> String {
    let length = GetWindowTextLengthW(hwnd) as usize;
    let mut buffer = vec![0u16; length + 1];
    let read = GetWindowTextW(hwnd, &mut buffer) as usize;
    String::from_utf16_lossy(&buffer[..read])
}

fn read_entries(path: &Path) -> Vec<Entry> {
    let mut entries: Vec<_> = std::fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let metadata = entry.metadata().ok()?;
            Some(Entry {
                path: entry.path(),
                name: entry.file_name().to_string_lossy().to_string(),
                is_directory: metadata.is_dir(),
                size: metadata.len(),
            })
        })
        .collect();
    entries.sort_by_key(|entry| (!entry.is_directory, entry.name.to_lowercase()));
    entries
}

fn file_type(name: &str) -> &str {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| match extension.to_ascii_lowercase().as_str() {
            "exe" | "msi" => "应用程序",
            "png" | "jpg" | "jpeg" | "gif" | "bmp" => "图片",
            "txt" | "md" | "rs" | "toml" | "json" => "文本文档",
            "zip" | "7z" | "rar" => "压缩文件",
            _ => "文件",
        })
        .unwrap_or("文件")
}

fn format_size(size: u64) -> String {
    const UNITS: [&str; 4] = ["字节", "KB", "MB", "GB"];
    let mut value = size as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", size, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{file_type, format_size};
    #[test]
    fn formats_human_readable_sizes() {
        assert_eq!(format_size(0), "0 字节");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
    }
    #[test]
    fn classifies_common_files() {
        assert_eq!(file_type("photo.png"), "图片");
        assert_eq!(file_type("Cargo.toml"), "文本文档");
        assert_eq!(file_type("unknown.bin"), "文件");
    }
}
