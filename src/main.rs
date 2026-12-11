//! explorer-rs - Lightweight Windows Explorer rewrite in Rust
//! Architecture: Win32 + Direct2D/DirectWrite, no UWP, no .NET, no XAML Islands
//! Target: Windows 10 1809+

#![windows_subsystem = "windows"]

mod app;
mod ui;
mod shell_ext;
mod utils;

pub use ui::d2d;

use anyhow::Result;
use std::sync::Arc;

fn main() -> Result<()> {
    // Initialize COM for the apartment
    unsafe {
        windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        )
        .ok()?;
    }

    // Single-instance enforcement via named mutex
    let mutex_name = "Global\\ExplorerRs_Mutex_2026";
    let mutex = unsafe {
        windows::Win32::System::Threading::CreateMutexW(
            None,
            false,
            windows::core::PCWSTR::from_raw(mutex_name.encode_utf16().collect::<Vec<_>>().as_ptr()),
        )
    };

    let last_error = unsafe { windows::Win32::Foundation::GetLastError() };
    if last_error.0 == 183 {
        // ERROR_ALREADY_EXISTS - bring existing window to front
        let class_name = windows::core::PCWSTR::from_raw(
            "ExplorerRsWindowClass".encode_utf16().collect::<Vec<_>>().as_ptr(),
        );
        if let Ok(hwnd) = unsafe {
            windows::Win32::UI::WindowsAndMessaging::FindWindowW(class_name, None)
        } {
            if !hwnd.is_invalid() {
                unsafe {
                    windows::Win32::UI::WindowsAndMessaging::ShowWindow(
                        hwnd,
                        windows::Win32::UI::WindowsAndMessaging::SW_RESTORE,
                    );
                    windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow(hwnd);
                }
            }
        }
        return Ok(());
    }

    let app = app::App::new()?;
    let app = Arc::new(app);

    ui::run(app)?;

    Ok(())
}
