//! UI module - main window, frame, views

pub mod window;
pub mod frame;
pub mod folder_view;
pub mod tree_nav;
pub mod taskbar;
pub mod theming;
pub mod d2d;

use crate::app::App;
use windows::Win32::Foundation::HINSTANCE;

/// Run the UI message loop
pub fn run(app: std::sync::Arc<App>) -> anyhow::Result<()> {
    // Get module handle
    let hinstance = unsafe {
        windows::Win32::System::LibraryLoader::GetModuleHandleW(None)?
    };
    
    // Run the application (this never returns)
    window::run_application(app, hinstance);
    Ok(())
}
