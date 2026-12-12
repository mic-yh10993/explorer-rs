//! ExplorerRS shell preview.
//!
//! This is intentionally opt-in (`--shell-preview`). It provides a reversible
//! desktop/taskbar/start-menu surface for UI development without replacing the
//! user's real Windows shell or changing Winlogon configuration.

use std::ffi::c_void;

use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, SetBkMode, SetTextColor,
    TextOutW, HBRUSH, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::WindowsAndMessaging::*;

const DESKTOP_CLASS: PCWSTR = w!("ExplorerRsPreviewDesktop");
const TASKBAR_CLASS: PCWSTR = w!("ExplorerRsPreviewTaskbar");
const START_CLASS: PCWSTR = w!("ExplorerRsPreviewStartMenu");
const ID_START: usize = 2001;
const ID_EXPLORER: usize = 2002;
const ID_SETTINGS: usize = 2003;
const ID_EXPLORER_WINDOW: usize = 2004;
const ID_DESKTOP_HOME: usize = 3001;
const ID_DESKTOP_RECYCLE: usize = 3002;
const ID_CLOCK: usize = 3003;

static mut START_MENU: HWND = HWND(std::ptr::null_mut());

pub fn run() -> Result<()> {
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        register_class(instance, DESKTOP_CLASS, Some(desktop_proc))?;
        register_class(instance, TASKBAR_CLASS, Some(taskbar_proc))?;
        register_class(instance, START_CLASS, Some(start_proc))?;

        let work_area = work_area();
        let desktop = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            DESKTOP_CLASS,
            w!("ExplorerRS Desktop Preview"),
            WS_POPUP | WS_VISIBLE,
            work_area.left,
            work_area.top,
            work_area.right - work_area.left,
            work_area.bottom - work_area.top,
            None,
            None,
            instance,
            None,
        )?;
        create_desktop_icons(desktop, instance);
        let taskbar_height = 48;
        let taskbar = CreateWindowExW(
            WS_EX_TOPMOST,
            TASKBAR_CLASS,
            w!("ExplorerRS Taskbar Preview"),
            WS_POPUP | WS_VISIBLE,
            work_area.left,
            work_area.bottom - taskbar_height,
            work_area.right - work_area.left,
            taskbar_height,
            desktop,
            None,
            instance,
            None,
        )?;
        create_taskbar_buttons(taskbar, instance);

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

unsafe fn register_class(instance: HINSTANCE, name: PCWSTR, proc: WNDPROC) -> Result<()> {
    let class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: proc,
        hInstance: instance,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hbrBackground: HBRUSH(std::ptr::null_mut()),
        lpszClassName: name,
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

unsafe fn work_area() -> RECT {
    let mut rect = RECT::default();
    let _ = SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        Some(&mut rect as *mut _ as *mut c_void),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    );
    if rect.right <= rect.left || rect.bottom <= rect.top {
        rect = RECT {
            left: 0,
            top: 0,
            right: 1280,
            bottom: 720,
        };
    }
    rect
}

unsafe fn create_taskbar_buttons(parent: HWND, instance: HINSTANCE) {
    let buttons = [
        (ID_START, "⊞", 8, 48),
        (ID_EXPLORER, "文件", 64, 72),
        (ID_EXPLORER_WINDOW, "ExplorerRS", 144, 104),
    ];
    for (id, title, x, width) in buttons {
        let wide = to_wide(title);
        let _ = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Button"),
            PCWSTR::from_raw(wide.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            x,
            7,
            width,
            34,
            parent,
            HMENU(id as *mut c_void),
            instance,
            None,
        );
    }
    let clock = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        w!("Static"),
        w!("--:--"),
        WS_CHILD | WS_VISIBLE,
        0,
        13,
        88,
        22,
        parent,
        HMENU(ID_CLOCK as *mut c_void),
        instance,
        None,
    );
    let _ = SetTimer(parent, 1, 1000, None);
    if let Ok(clock) = clock {
        update_clock(clock);
    }
}

unsafe fn create_desktop_icons(parent: HWND, instance: HINSTANCE) {
    for (id, title, x, y) in [
        (ID_DESKTOP_HOME, "此电脑", 24, 112),
        (ID_DESKTOP_RECYCLE, "回收站", 24, 170),
    ] {
        let wide = to_wide(title);
        let _ = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Button"),
            PCWSTR::from_raw(wide.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            x,
            y,
            112,
            40,
            parent,
            HMENU(id as *mut c_void),
            instance,
            None,
        );
    }
}

unsafe fn update_clock(clock: HWND) {
    if clock.is_invalid() {
        return;
    }
    let time = GetLocalTime();
    let text = format!("{:02}:{:02}", time.wHour, time.wMinute);
    let wide = to_wide(&text);
    let _ = SetWindowTextW(clock, PCWSTR::from_raw(wide.as_ptr()));
}

unsafe extern "system" fn desktop_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND => {
            match (wparam.0 & 0xffff) as usize {
                ID_DESKTOP_HOME => launch_explorer(),
                ID_DESKTOP_RECYCLE => {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg("shell:RecycleBinFolder")
                        .spawn();
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let brush = CreateSolidBrush(COLORREF(0x00C9A46C));
            FillRect(hdc, &rect, brush);
            let _ = DeleteObject(brush);
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(0x00FFFFFF));
            let title = to_wide("ExplorerRS Desktop Preview");
            let _ = TextOutW(hdc, 40, 40, &title[..title.len() - 1]);
            let hint = to_wide("Shell Preview 模式：不会替换真实 Windows Shell");
            let _ = TextOutW(hdc, 40, 72, &hint[..hint.len() - 1]);
            let _ = EndPaint(hwnd, &paint);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn taskbar_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_SIZE => {
            if let Ok(clock) = GetDlgItem(hwnd, ID_CLOCK as i32) {
                let mut rect = RECT::default();
                let _ = GetClientRect(hwnd, &mut rect);
                let _ = MoveWindow(clock, rect.right - 96, 10, 88, 28, true);
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if let Ok(clock) = GetDlgItem(hwnd, ID_CLOCK as i32) {
                update_clock(clock);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match (wparam.0 & 0xffff) as usize {
                ID_START => toggle_start_menu(hwnd),
                ID_EXPLORER | ID_EXPLORER_WINDOW => launch_explorer(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let brush = CreateSolidBrush(COLORREF(0x00F4F4F4));
            FillRect(hdc, &rect, brush);
            let _ = DeleteObject(brush);
            let _ = EndPaint(hwnd, &paint);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn toggle_start_menu(taskbar: HWND) {
    if START_MENU.0.is_null() {
        let instance: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        let area = work_area();
        START_MENU = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            START_CLASS,
            w!("ExplorerRS Start Menu Preview"),
            WS_POPUP | WS_BORDER,
            area.left + 8,
            area.bottom - 360,
            420,
            312,
            taskbar,
            None,
            instance,
            None,
        )
        .unwrap_or_default();
        create_start_buttons(START_MENU, instance);
    }
    let visible = IsWindowVisible(START_MENU).as_bool();
    if visible {
        let _ = ShowWindow(START_MENU, SW_HIDE);
    } else {
        let _ = ShowWindow(START_MENU, SW_SHOW);
        let _ = SetForegroundWindow(START_MENU);
    }
}

unsafe fn create_start_buttons(parent: HWND, instance: HINSTANCE) {
    for (id, title, y) in [
        (ID_EXPLORER, "文件资源管理器", 68),
        (ID_SETTINGS, "设置", 112),
    ] {
        let wide = to_wide(title);
        let _ = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Button"),
            PCWSTR::from_raw(wide.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            28,
            y,
            350,
            34,
            parent,
            HMENU(id as *mut c_void),
            instance,
            None,
        );
    }
}

unsafe extern "system" fn start_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND => {
            match (wparam.0 & 0xffff) as usize {
                ID_EXPLORER => {
                    launch_explorer();
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                ID_SETTINGS => {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg("ms-settings:")
                        .spawn();
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let brush = CreateSolidBrush(COLORREF(0x00FFFFFF));
            FillRect(hdc, &rect, brush);
            let _ = DeleteObject(brush);
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(0x00111111));
            let title = to_wide("开始");
            let _ = TextOutW(hdc, 28, 24, &title[..title.len() - 1]);
            let _ = EndPaint(hwnd, &paint);
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn launch_explorer() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
