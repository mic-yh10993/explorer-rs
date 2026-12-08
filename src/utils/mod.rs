//! Utility modules - PIDL, imaging, icons, known folders

// Re-export commonly used types
pub mod pidl;
pub mod imaging;
pub mod icons;
pub mod known_folders;

// Common exports for the project
pub use utils::icons::{extract_icon_for_path, extract_small_icon, extract_large_icon, 
                     extract_folder_icon, extract_thumbnail, ExtractedIcon, IconType};
pub use utils::known_folders::{KnownFolders, documents, downloads, desktop, computer, pictures, music, videos};
