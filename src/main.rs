//! explorer-rs - Lightweight Windows Explorer rewrite in Rust.
//!
//! The legacy feature modules remain in the tree for incremental migration, while
//! the executable entry point uses the stable windows 0.58 Win32 surface.

#![windows_subsystem = "windows"]

use windows::core::{w, Result};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, SetBkMode, SetTextColor,
    TextOutW, HBRUSH, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS_NAME: windows::core::PCWSTR = w!("ExplorerRsWindowClass");
const WINDOW_TITLE: windows::core::PCWSTR = w!("ExplorerRs");

fn main() {
    if let Err(error) = run() {
        let diagnostic = format!(
            "ExplorerRS startup failed.\nDisplay: {error}\nDebug: {error:?}\n"
        );
        let _ = std::fs::write("explorer-rs-startup-error.log", diagnostic);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        register_window_class(instance)?;
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS_NAME,
            WINDOW_TITLE,
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1200,
            800,
            None,
            None,
            instance,
            None,
        )?;
        let _ = ShowWindow(hwnd, SW_SHOW);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            // FALSE is normal for messages that do not translate keyboard input.
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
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
    match message {
        WM_PAINT => {
            paint_explorer_page(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn paint_explorer_page(hwnd: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut paint);
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);

    let background = CreateSolidBrush(COLORREF(0x00FFFFFF));
    FillRect(hdc, &client, background);
    let _ = DeleteObject(background);

    let header = RECT { left: 0, top: 0, right: client.right, bottom: 72 };
    let header_brush = CreateSolidBrush(COLORREF(0x00F3F7FB));
    FillRect(hdc, &header, header_brush);
    let _ = DeleteObject(header_brush);

    let sidebar = RECT { left: 0, top: 72, right: 250, bottom: client.bottom };
    let sidebar_brush = CreateSolidBrush(COLORREF(0x00F7F9FC));
    FillRect(hdc, &sidebar, sidebar_brush);
    let _ = DeleteObject(sidebar_brush);

    let _ = SetBkMode(hdc, TRANSPARENT);
    let _ = SetTextColor(hdc, COLORREF(0x001F2937));
    let _ = TextOutW(hdc, 28, 20, w!("ExplorerRS").as_wide());
    let _ = SetTextColor(hdc, COLORREF(0x004B5563));
    let _ = TextOutW(hdc, 28, 45, w!("A lightweight Windows file explorer").as_wide());

    let _ = SetTextColor(hdc, COLORREF(0x00111827));
    let _ = TextOutW(hdc, 28, 105, w!("Quick access").as_wide());
    let _ = TextOutW(hdc, 44, 145, w!("Desktop").as_wide());
    let _ = TextOutW(hdc, 44, 180, w!("Downloads").as_wide());
    let _ = TextOutW(hdc, 44, 215, w!("Documents").as_wide());
    let _ = TextOutW(hdc, 44, 250, w!("Pictures").as_wide());
    let _ = TextOutW(hdc, 28, 310, w!("This PC").as_wide());
    let _ = TextOutW(hdc, 44, 350, w!("Local Disk (C:)").as_wide());
    let _ = TextOutW(hdc, 44, 385, w!("Network").as_wide());

    let _ = SetTextColor(hdc, COLORREF(0x00111827));
    let _ = TextOutW(hdc, 290, 105, w!("Home").as_wide());
    let _ = TextOutW(hdc, 290, 150, w!("Welcome to ExplorerRS").as_wide());
    let _ = SetTextColor(hdc, COLORREF(0x004B5563));
    let _ = TextOutW(hdc, 290, 185, w!("Select a location from Quick access to get started.").as_wide());
    let _ = TextOutW(hdc, 290, 245, w!("ExplorerRS is running").as_wide());

    let _ = EndPaint(hwnd, &paint);
}
