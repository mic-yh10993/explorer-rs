//! explorer-rs - Lightweight Windows Explorer rewrite in Rust.
//!
//! The legacy feature modules remain in the tree for incremental migration, while
//! the executable entry point uses the stable windows 0.58 Win32 surface.

#![windows_subsystem = "windows"]

use windows::core::{w, Result};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::HBRUSH;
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
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}
