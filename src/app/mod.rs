//! Application model and state management

pub mod model;
pub mod shell;
pub mod commands;

// Re-export commonly used types
pub use model::{App, AppState, Settings, FileItem};
pub use commands::{FileOperationResult};
