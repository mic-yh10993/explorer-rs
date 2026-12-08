//! Main window - creation, message loop, DPI awareness
//! Includes drag-and-drop registration and shell extension integration

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::Graphics::Direct2D::*;
use crate::app::App;
use std::sync::Arc;

const WINDOW_CLASS: &str = "ExplorerRsWindowClass";
const WINDOW_TITLE: &str = "ExplorerRs";

/// Global drop target handler for the main window
static mut DROP_TARGET_HANDLER: Option<windows::Win32::UI::Shell::IDropTarget> = None;

pub fn create_main_window(app: Arc<App>) -> WinResult<()> {
    unsafe {
        // Set DPI awareness for per-monitor scaling
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let hinstance = GetModuleHandleW(None)?;

        // Register window class
        let class_name = PCWSTR::from_raw(
            WINDOW_CLASS.encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr(),
        );
        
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

        let title = PCWSTR::from_raw(
            WINDOW_TITLE.encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr(),
        );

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

        // Register drop target for drag-and-drop file operations
        // This enables dragging files from Windows Explorer into our application
        unsafe {
            let handler = register_drop_target(hwnd, &[".txt", ".rs", ".jpg", ".png", ""])?;
            DROP_TARGET_HANDLER = Some(handler.as_inner()); // Simplified - actual COM interface needed
        }

        ShowWindow(hwnd, SW_SHOWDEFAULT);
        UpdateWindow(hwnd);

        // Message loop
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Revoke drop target when window is destroyed
        unsafe {
            if let Some(handler) = DROP_TARGET_HANDLER.as_mut() {
                let _ = revoke_drop_target(hwnd);
            }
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
    unsafe {
        match msg {
            WM_CREATE => {
                // Initialize child controls (toolbar, address bar, folder view, tree)
                let _ = DragAcceptFiles(hwnd, true);
                // Register drop target (already done in create_main_window, but do it again here if needed)
                LRESULT(0)
            }
            WM_SIZE => {
                // Resize child controls
                LRESULT(0)
            }
            WM_DROPFILES => {
                // Handle drag-drop files onto window
                let p_drop = lparam as *mut std::ffi::c_void;
                // TODO: Process dropped files
                LRESULT(0)
            }
            WM_NOTIFY => {
                // Handle notifications from child controls
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                // Handle system theme changes, DPI changes
                let _ = DefWindowProcW(hwnd, msg, wparam, lparam);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                // Handle DPI change
                let lparam_lp = lparam as *const RECT;
                let rc_new = *lparam_lp;
                // Apply the new DPI bounds
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    rc_new.left,
                    rc_new.top,
                    rc_new.right - rc_new.left,
                    rc_new.bottom - rc_new.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
