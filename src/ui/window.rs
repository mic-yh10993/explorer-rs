//! Main window - creation, message loop, DPI awareness

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::Graphics::Gdi::*;
use crate::app::App;
use std::sync::Arc;

const WINDOW_CLASS: &str = "ExplorerRsWindowClass";
const WINDOW_TITLE: &str = "ExplorerRs";

pub fn create_main_window(app: Arc<App>) -> WinResult<()> {
    unsafe {
        // Set DPI awareness for per-monitor scaling
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let hinstance = GetModuleHandleW(None)?;

        // Register window class
        let class_name = PCWSTR::from_raw(WINDOW_CLASS.encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr());
        
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: GetStockObject(BLACK_BRUSH)?.into(),
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let title = PCWSTR::from_raw(WINDOW_TITLE.encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr());

        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW | WS_EX_ACCEPTFILES,
            class_name,
            title,
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            None,
            None,
            hinstance,
            None,
        )?;

        if hwnd.is_invalid() {
            return Err(WinResult::Err(windows::core::Error::from_win32()).unwrap_err());
        }

        ShowWindow(hwnd, SW_SHOWDEFAULT);
        UpdateWindow(hwnd);

        // Message loop
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        Ok(())
    }
}

/// Window procedure - handles all window messages
extern "system" fn window_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            // Initialize child controls (toolbar, address bar, folder view, tree)
            let _ = unsafe { DragAcceptFiles(hwnd, true) };
            LRESULT(0)
        }
        WM_SIZE => {
            // Resize child controls
            LRESULT(0)
        }
        WM_COMMAND => {
            // Handle menu/toolbar commands
            LRESULT(0)
        }
        WM_NOTIFY => {
            // Handle notifications from child controls
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        WM_DROPFILES => {
            // Handle drag-drop files onto window
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            // Handle system theme changes, DPI changes
            LRESULT(0)
        }
        WM_DPICHANGED => {
            // Handle DPI change
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
