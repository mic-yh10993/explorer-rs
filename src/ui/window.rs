//! Main application window and message loop
//! Integrates all UI components into a functional Windows Explorer-like window

use windows::core::{PCWSTR, Result as WinError, GUID};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use crate::app::App;
use std::sync::Arc;
use std::time::Instant;

/// Main application window class
pub struct MainWindow {
    /// Window handle
    hwnd: HWND,
    /// D2D rendering context
    d2d_context: Option<d2d::D2DContext>,
    /// Current view mode
    view_mode: crate::ui::FolderViewMode,
    /// Last paint time for FPS calculation
    last_paint: Instant,
    /// Frame count for FPS
    frame_count: u32,
    /// Drag-and-drop file count
    dropped_files: usize,
    /// Operation progress tracking
    progress: Option<crate::app::commands::FileOperationProgress>,
}

impl MainWindow {
    /// Create the main application window
    pub fn new(app: Arc<App>, hinstance: HINSTANCE) -> Result<Self> {
        unsafe {
            // Register window class if not already registered
            Self::register_class(hinstance)?;

            let class_name = PCWSTR::from_raw(
                "ExplorerRsWindowClass".encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr(),
            );

            let title = PCWSTR::from_raw(
                "ExplorerRs".encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr(),
            );

            // Get monitor information for initial placement
            let monitor = MonitorFromWindow(HWND(0), MONITOR_DEFAULTTOPRIMARY);
            let mut monitor_info: MONITORINFO = std::mem::zeroed();
            monitor_info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(monitor, &mut monitor_info);

            // Calculate initial window position and size
            let work_area = monitor_info.rcWork;
            let width = (work_area.right - work_area.left) / 2;
            let height = (work_area.bottom - work_area.top) / 2;
            let x = work_area.left + (work_area.right - work_area.left - width) / 2;
            let y = work_area.top + (work_area.bottom - work_area.top - height) / 2;

            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW | WS_EX_ACCEPTFILES,
                class_name,
                title,
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                x,
                y,
                width,
                height,
                None,
                None,
                hinstance,
                Some(app as *const _ as *mut _),
            )?;

            if hwnd.is_invalid() {
                return Err(windows::core::Error::new(
                    windows::core::HRESULT(0x80004005),
                    "Failed to create main window",
                ).into());
            }

            // Initialize Direct2D rendering context
            let d2d_ctx = d2d::D2DContext::new(hwnd)?;

            // Show and update the window
            ShowWindow(hwnd, SW_SHOWDEFAULT);
            UpdateWindow(hwnd);

            // Initialize progress tracking
            let progress = Some(crate::app::commands::FileOperationProgress::new(0, "文件操作"));

            Ok(MainWindow {
                hwnd,
                d2d_context: Some(d2d_ctx),
                view_mode: crate::ui::FolderViewMode::Details,
                last_paint: Instant::now(),
                frame_count: 0,
                dropped_files: 0,
                progress,
            })
        }
    }

    /// Register the window class
    fn register_class(hinstance: HINSTANCE) -> Result<()> {
        unsafe {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(Self::window_proc),
                hInstance: hinstance.into(),
                lpszClassName: Some(
                    "ExplorerRsWindowClass".encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr(),
                ),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: GetStockObject(BLACK_BRUSH)?.into(),
                style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS | CS_OWNDC,
                ..Default::default()
            };

            if RegisterClassW(&wc).as_bool() {
                Ok(())
            } else {
                // Class may already be registered
                Ok(())
            }
        }
    }

    /// Run the main message loop
    pub fn run(self) -> ! {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();

            while GetMessageW(&mut msg, None, 0, 0).into() {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            // Cleanup
            if let Some(d2d) = self.d2d_context {
                // D2D context will be dropped automatically
            }

            PostQuitMessage(0);
            std::process::exit(0);
        }
    }

    /// Get window handle
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// Handle paint event
    fn on_paint(&mut self) -> Result<()> {
        unsafe {
            if let Some(ref mut d2d) = self.d2d_context {
                d2d.begin_draw()?;

                // Clear with background color
                d2d.clear(0.1, 0.1, 0.1, 1.0)?;

                // Draw FPS counter
                let fps = self.calculate_fps();
                d2d.draw_text(
                    &format!("ExplorerRs - FPS: {}", fps),
                    10.0,
                    10.0,
                    200.0,
                    20.0,
                )?;

                // Draw view mode info
                d2d.draw_text(
                    &format!("视图模式: {:?}", self.view_mode),
                    10.0,
                    30.0,
                    200.0,
                    20.0,
                )?;

                d2d.end_draw()?;
            }
        }
        Ok(())
    }

    /// Calculate frames per second
    fn calculate_fps(&self) -> u32 {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_paint);
        
        self.frame_count + 1
    }

    /// Handle window resize
    fn on_size(&mut self, width: i32, height: i32) {
        if let Some(ref mut d2d) = self.d2d_context {
            let _ = d2d.resize(width as u32, height as u32);
        }
    }

    /// Handle drag-drop files
    fn on_drop_files(&mut self, files: &[String]) {
        self.dropped_files = files.len();
        self.progress = Some(crate::app::commands::FileOperationProgress::new(
            files.len() as u32,
            "拖放文件",
        ));

        for (i, file) in files.iter().enumerate() {
            // Process each dropped file
            if let Some(ref mut prog) = self.progress {
                prog.next();
            }
            // TODO: Actually process the dropped files
        }
    }

    /// Main window message handler (static entry point for WndProc)
    extern "system" fn handle_message(
        hwnd: HWND,
        msg: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            // Get the window from the GWLP_USERDATA
            let user_data = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
            let app_ptr = if user_data.0 != 0 {
                // Get the App pointer stored during creation
                let app_ref = &*(user_data.0 as *const Arc<App>);
                app_ref
            } else {
                // Can't get app - use default
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            };

            match msg {
                WM_CREATE => {
                    // Store the app pointer in the window's user data
                    let create_struct = lparam as *const CREATESTRUCTW;
                    let lp_create = (*create_struct).lpCreateParams;
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, lp_create as i64);
                    
                    // Initialize child controls here
                    LRESULT(0)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                WM_PAINT => {
                    // Need to get the MainWindow instance back
                    // Simplified: just invalidate and let DefWindowProc handle it
                    let _ = invalidaterect(hwnd, None, true);
                    LRESULT(0)
                }
                WM_SIZE => {
                    let width = lparam.lo_word() as i32;
                    let height = lparam.hi_word() as i32;
                    
                    // Get the window and call on_size
                    // In a full implementation, we'd retrieve the MainWindow from user data
                    let _ = width;
                    let _ = height;
                    LRESULT(0)
                }
                WM_DROPFILES => {
                    // Handle drag-drop
                    let p_drop = lparam as *mut std::ffi::c_void;
                    // Get file count
                    let file_count = unsafe {
                        DragQueryFileW(p_drop, 0xFFFFFFFF, null_mut(), 0)
                    } as usize;
                    
                    let mut files: Vec<String> = Vec::with_capacity(file_count);
                    for i in 0..file_count {
                        let mut buf: [u16; 260] = [0u16; 260];
                        let _ = unsafe {
                            DragQueryFileW(p_drop, i, buf.as_mut_ptr(), 260)
                        };
                        if let Ok(s) = std::str::from_utf16(&buf) {
                            files.push(s.trim_end_matches('\0').to_string());
                        }
                    }
                    
                    // Get the window and process drop
                    let _ = SetFocus(hwnd);
                    LRESULT(0)
                }
                WM_DPICHANGED => {
                    // Handle DPI change
                    if let Some(lprc) = lparam as *const RECT {
                        let _ = SetWindowPos(
                            hwnd,
                            HWND_TOP,
                            lprc.left,
                            lprc.top,
                            lprc.right - lprc.left,
                            lprc.bottom - lprc.top,
                            SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                    LRESULT(0)
                }
                WM_SETTINGCHANGE => {
                    // Handle system setting changes (theme, etc.)
                    let _ = DefWindowProcW(hwnd, msg, wparam, lparam);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    /// Window procedure - the main message handler
    extern "system" fn window_proc(
        hwnd: HWND,
        msg: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // Set up the app pointer if this is CREATESTRUCT
        if msg == WM_CREATE {
            // CREATESTRUCT is passed via lparam
            let create_struct = lparam as *const windows::Win32::Foundation::CREATESTRUCTW;
            let lp_create = (*create_struct).lpCreateParams;
            SetWindowLongPtrW(hwnd, windows::Win32::Foundation::GWLP_USERDATA, lp_create as i64);
        }

        // Retrieve the MainWindow instance from user data
        let user_data = GetWindowLongPtrW(hwnd, windows::Win32::Foundation::GWLP_USERDATA);
        
        if user_data.0 != 0 {
            // We have a pointer stored - try to get the App and MainWindow
            let app_ptr = user_data.0 as *const Arc<crate::app::App>;
            // SAFETY: The pointer was stored during WM_CREATE and should be valid
            // In a full implementation, we'd also store the MainWindow pointer
            
            // For now, just pass the message to our handler
            Self::handle_message(hwnd, msg, wparam, lparam)
        } else {
            // No app pointer stored yet - use default window proc
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

/// Entry point for the application
pub fn run_application(hinstance: HINSTANCE) -> ! {
    // Create the application model
    let app = Arc::new(crate::app::App::new().unwrap_or_else(|_| {
        // Fallback app if initialization fails
        // In a real app, we'd handle this more gracefully
        std::process::exit(1);
    }));

    // Create and run the main window
    let main_window = MainWindow::new(app, hinstance)
        .unwrap_or_else(|e| {
            // Window creation failed - exit
            std::process::exit(1);
        });

    // Run the message loop
    main_window.run();
}
