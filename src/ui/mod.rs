//! UI module - main window, frame, views

pub mod window;
pub mod frame;
pub mod folder_view;
pub mod tree_nav;
pub mod taskbar;
pub mod theming;
pub mod d2d;

use crate::app::App;

/// Run the UI message loop
pub fn run(app: std::sync::Arc<App>) -> anyhow::Result<()> {
    window::create_main_window(app.clone())?;
    Ok(())
}
