//! Application model and state management

pub mod model;
pub mod shell;
pub mod commands;

// Re-export commonly used types
pub use model::{App, AppState, Settings, FileItem, WindowPlacement, Theme, ViewMode, SortBy};
pub use commands::{copy_files, move_files, delete_files, FileOperationFlags, FileOperationResult, FileOperationProgress};
