//! System icons and thumbnail extraction
//! Extracts icons from Windows Shell, file types, and provides thumbnail preview support
//! Uses SHGetFileInfo, System Image List, and IThumbnailProvider for comprehensive icon support

use windows::core::{GUID, w, Result, IUnknown};
use windows::Win32::Foundation::{HRESULT, HICON, HIMAGELIST, PCWSTR, PWSTR, null_mut, BOOL};
use windows::Win32::Graphics::Imaging::IImageList;
use windows::Win32::UI::Shell::Shell::SHGFI_ICON;
use windows::Win32::UI::Shell::Shell::SHGFI_SYSICONINDEX;
use windows::Win32::UI::Shell::Shell::SHGFI_SMALLICON;
use windows::Win32::UI::Shell::Shell::SHGFI_LARGEICON;
use windows::Win32::UI::Shell::Shell::SHGFI_EXTRALARGE;
use windows::Win32::UI::Shell::Shell::SHGFI_USEFILEATTRIBUTES;
use windows::Win32::UI::Shell::Shell::SHIL_LARGE;
use windows::Win32::UI::Shell::Shell::SHIL_SMALL;
use windows::Win32::UI::Shell::Shell::SHGetImageList;
use windows::Win32::UI::Shell::Shell::SHGetFileInfoW;
use windows::Win32::UI::Shell::Shell::SHCreateItemFromParsingName;
use windows::Win32::UI::Shell::Common::IShellItem;
use windows::Win32::UI::Shell::Common::IThumbnailProvider;
use windows::Win32::System::Com::CoCreateInstance;
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// Extracted icon information
#[derive(Debug, Clone)]
pub struct ExtractedIcon {
    /// Icon handle (HICON)
    pub icon: HICON,
    /// Icon width in pixels
    pub width: i32,
    /// Icon height in pixels
    pub height: i32,
    /// Icon type (small, large, extra large)
    pub icon_type: IconType,
    /// Source file path (for caching)
    pub source_path: PathBuf,
    /// File extension
    pub extension: String,
}

/// Icon type/size categories
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconType {
    /// Small icon (16x16 or 32x32)
    Small,
    /// Large icon (48x48 or 256x256)
    Large,
    /// Extra large icon (256x256+)
    ExtraLarge,
    /// Thumbnail (variable size)
    Thumbnail,
}

/// System image list wrapper
pub struct SystemImageList {
    /// Large image list (32x32, 48x48, 256x256)
    large_himl: HIMAGELIST,
    /// Small image list (16x16, 32x32)
    small_himl: HIMAGELIST,
    /// Image list reference count
    ref_count: AtomicU32,
}

impl SystemImageList {
    /// Create a new system image list
    pub fn new() -> Result<Self> {
        unsafe {
            // Get the large image list
            let mut large_himl: HIMAGELIST = std::mem::zeroed();
            let hr = SHGetImageList(
                SHIL_LARGE,
                &IImageList::IID,
                &mut large_himl as *mut HIMAGELIST as *mut *mut IUnknown,
            );

            // Get the small image list
            let mut small_himl: HIMAGELIST = std::mem::zeroed();
            let hr2 = SHGetImageList(
                SHIL_SMALL,
                &IImageList::IID,
                &mut small_himl as *mut HIMAGELIST as *mut *mut IUnknown,
            );

            if hr == HRESULT(0) && hr2 == HRESULT(0) && !large_himl.is_null() && !small_himl.is_null() {
                Ok(SystemImageList {
                    large_himl,
                    small_himl,
                    ref_count: AtomicU32::new(1),
                })
            } else {
                Err(windows::core::Error::from_win32().into())
            }
        }
    }

    /// Add reference count
    pub fn add_ref(&self) -> u32 {
        self.ref_count.fetch_add(1, Ordering::Relaxed)
    }

    /// Release reference count
    pub fn release(&self) -> u32 {
        let count = self.ref_count.fetch_sub(1, Ordering::Relaxed) - 1;
        if count == 0 {
            // Destroy image lists
            unsafe {
                ImageList_Destroy(self.large_himl);
                ImageList_Destroy(self.small_himl);
            }
        }
        count
    }

    /// Get icon index for a file path
    pub fn get_icon_index(&self, path: &str) -> Result<i32> {
        unsafe {
            let mut sfi: SHFILEINFOW = std::mem::zeroed();
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();

            let result = SHGetFileInfoW(
                PCWSTR::from_raw(wide.as_ptr()),
                0,
                &mut sfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_SYSICONINDEX | SHGFI_SMALLICON,
            );

            if result.as_bool() && !sfi.hIcon.is_null() {
                // Get the small icon index
                let small_index = sfi.iIcon as i32;

                // Also get large icon index
                let mut sfi_large: SHFILEINFOW = std::mem::zeroed();
                let result2 = SHGetFileInfoW(
                    PCWSTR::from_raw(wide.as_ptr()),
                    0,
                    &mut sfi_large,
                    std::mem::size_of::<SHFILEINFOW>() as u32,
                    SHGFI_ICON | SHGFI_LARGEICON | SHGFI_SYSICONINDEX,
                );

                let large_index = if result2.as_bool() {
                    sfi_large.iIcon as i32
                } else {
                    small_index
                };

                // Dispose of the icon handles
                if !sfi.hIcon.is_null() {
                    let _ = DestroyIcon(sfi.hIcon);
                }
                if !sfi_large.hIcon.is_null() {
                    let _ = DestroyIcon(sfi_large.hIcon);
                }

                Ok(large_index) // Return large index as primary
            } else {
                Err(windows::core::Error::from_win32().into())
            }
        }
    }

    /// Get icon for a file path (returns HICON)
    pub fn get_icon(&self, path: &str, icon_type: IconType) -> Result<ExtractedIcon> {
        unsafe {
            let mut sfi: SHFILEINFOW = std::mem::zeroed();
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            let flags = SHGFI_ICON | SHGFI_SYSICONINDEX;

            let (flags, cx, cy) = match icon_type {
                IconType::Small => {
                    (flags | SHGFI_SMALLICON, 16, 16)
                }
                IconType::Large => {
                    (flags | SHGFI_LARGEICON, 32, 32)
                }
                IconType::ExtraLarge => {
                    (flags | SHGFI_EXTRALARGE, 256, 256)
                }
                IconType::Thumbnail => {
                    // Thumbnails need IThumbnailProvider
                    return self.get_thumbnail_icon(path);
                }
            };

            let result = SHGetFileInfoW(
                PCWSTR::from_raw(wide.as_ptr()),
                0,
                &mut sfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                flags,
            );

            if result.as_bool() && !sfi.hIcon.is_null() {
                let icon_type_str = match icon_type {
                    IconType::Small => "small",
                    IconType::Large => "large",
                    IconType::ExtraLarge => "extra large",
                    IconType::Thumbnail => "thumbnail",
                };

                let ext = Self::extract_extension(path);

                Ok(ExtractedIcon {
                    icon: sfi.hIcon,
                    width: cx,
                    height: cy,
                    icon_type: icon_type,
                    source_path: PathBuf::from(path),
                    extension: ext,
                })
            } else {
                // Fallback: return a generic folder icon
                Self::get_folder_icon(icon_type)
            }
        }
    }

    /// Get a folder icon (generic)
    fn get_folder_icon(icon_type: IconType) -> Result<ExtractedIcon> {
        unsafe {
            let mut sfi: SHFILEINFOW = std::mem::zeroed();
            let result = SHGetFileInfoW(
                PCWSTR::from_raw(w!("folder").encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr()),
                0,
                &mut sfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_SYSICONINDEX | (match icon_type {
                    IconType::Small => SHGFI_SMALLICON,
                    IconType::Large => SHGFI_LARGEICON,
                    _ => SHGFI_SMALLICON,
                }),
            );

            if result.as_bool() && !sfi.hIcon.is_null() {
                let (cx, cy) = match icon_type {
                    IconType::Small => (16, 16),
                    IconType::Large => (32, 32),
                    IconType::ExtraLarge => (256, 256),
                    _ => (16, 16),
                };

                let ext = ".folder".to_string();

                Ok(ExtractedIcon {
                    icon: sfi.hIcon,
                    width: cx,
                    height: cy,
                    icon_type,
                    source_path: PathBuf::from("folder"),
                    extension: ext,
                })
            } else {
                Err(windows::core::Error::new(
                    windows::core::HRESULT(0x80004005),
                    "Failed to get folder icon"
                ).into())
            }
        }
    }

    /// Get thumbnail icon via IThumbnailProvider
    fn get_thumbnail_icon(&self, path: &str) -> Result<ExtractedIcon> {
        // Try to get IThumbnailProvider from the file
        unsafe {
            // Create an IShellItem from the path
            let mut p_shell_item: Option<IShellItem> = None;
            let hr = SHCreateItemFromParsingName(
                PCWSTR::from_raw(
                    path.encode_utf16().chain(Some(0)).collect::<Vec<_>>().as_ptr(),
                ),
                None,
                &IShellItem::IID,
                &mut p_shell_item,
            );

            if hr == HRESULT(0) && p_shell_item.is_some() {
                // Try to get IThumbnailProvider
                let mut p_thumb_provider: Option<IThumbnailProvider> = None;
                let hr2 = p_shell_item.unwrap().QueryInterface(
                    &IThumbnailProvider::IID,
                    &mut p_thumb_provider,
                );

                if hr2 == HRESULT(0) && p_thumb_provider.is_some() {
                    // Get the thumbnail
                    let mut p_thumb_provider = p_thumb_provider.unwrap();

                    // Get thumbnail size (96x96 is standard)
                    let mut cx: u32 = 96;
                    let mut cy: u32 = 96;

                    // Initialize with file path
                    let mut hicon: HICON = std::mem::zeroed();
                    let hr4 = p_thumb_provider.GetThumbnail(&mut cx, &mut cy, &mut hicon, 0);

                    if hr4 == HRESULT(0) && !hicon.is_null() {
                        Ok(ExtractedIcon {
                            icon: hicon,
                            width: cx as i32,
                            height: cy as i32,
                            icon_type: IconType::Thumbnail,
                            source_path: PathBuf::from(path),
                            extension: Self::extract_extension(path),
                        })
                    } else {
                        // Fallback
                        Self::get_folder_icon(IconType::Thumbnail)
                    }
                } else {
                    Self::get_folder_icon(IconType::Thumbnail)
                }
            } else {
                Self::get_folder_icon(IconType::Thumbnail)
            }
        }
    }

    /// Extract file extension from path
    fn extract_extension(path: &str) -> String {
        let p = std::path::Path::new(path);
        p.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    }
}

/// High-level icon extraction function
pub fn extract_icon_for_path(path: &str, icon_type: IconType) -> Result<ExtractedIcon> {
    let image_list = SystemImageList::new()?;
    image_list.get_icon(path, icon_type)
}

/// Extract small icon (16x16/32x32) for a file path
pub fn extract_small_icon(path: &str) -> Result<ExtractedIcon> {
    extract_icon_for_path(path, IconType::Small)
}

/// Extract large icon (32x32/48x48/256x256) for a file path
pub fn extract_large_icon(path: &str) -> Result<ExtractedIcon> {
    extract_icon_for_path(path, IconType::Large)
}

/// Extract folder icon
pub fn extract_folder_icon(icon_type: IconType) -> Result<ExtractedIcon> {
    let image_list = SystemImageList::new()?;
    SystemImageList::get_folder_icon(icon_type)
}

/// Extract thumbnail for a file path (uses IThumbnailProvider if available)
pub fn extract_thumbnail(path: &str) -> Result<ExtractedIcon> {
    let image_list = SystemImageList::new()?;
    image_list.get_thumbnail_icon(path)
}
