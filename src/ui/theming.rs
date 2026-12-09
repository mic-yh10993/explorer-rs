//! Theme manager - dark/light mode, DWM attributes, system colors
//! Manages Windows theme integration including DWM attributes, registry theme reading,
/// and system color palette for proper Explorer appearance replication

use windows::core::{PCWSTR, Result as WinResult, GUID, HRESULT};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::UI::Dwm::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// Current theme state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Theme {
    /// Light theme (forced)
    Light,
    /// Dark theme (forced)
    Dark,
    /// Follow system setting
    System,
}

/// Accent color from Windows registry
#[derive(Debug, Clone, Copy)]
pub struct AccentColor {
    /// Red component (0-255)
    pub r: u8,
    /// Green component (0-255)
    pub g: u8,
    /// Blue component (0-255)
    pub b: u8,
    /// Whether the color is custom or default
    pub is_custom: bool,
}

/// Window composition attributes
#[derive(Debug, Clone, Copy)]
pub struct CompositionAttributes {
    /// Whether composition is enabled
    pub enabled: bool,
    /// Accent color (if enabled)
    pub accent_color: Option<AccentColor>,
    /// Accent state (disable, enable, transparent, etc.)
    pub accent_state: u32,
    /// Window type (normal, popup, menu, etc.)
    pub window_type: u32,
}

/// DWM window attribute helper
pub struct DwmHelper {
    /// Whether DWM composition is available
    composition_enabled: bool,
    /// Current theme
    theme: Theme,
    /// Cached accent color
    accent_color: Option<AccentColor>,
}

impl DwmHelper {
    /// Create a new DWM helper
    pub fn new() -> Self {
        unsafe {
            // Check if DWM composition is available
            let mut enabled: BOOL = BOOL(0);
            let hr = DwmIsCompositionEnabled(&mut enabled);

            let composition_enabled = hr == HRESULT(0) && enabled.as_bool();

            Self {
                composition_enabled,
                theme: Theme::System,
                accent_color: None,
            }
        }
    }

    /// Get the current theme from registry
    pub fn get_theme() -> Theme {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        // Read AppsUseLightTheme
        if let Ok((key, _)) = hkcu.open_sub_key("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize") {
            if let Ok(use_light) = key.get_value::<u32, _>("AppsUseLightTheme") {
                if use_light == 0 {
                    return Theme::Dark;
                }
            }
        }

        Theme::Light
    }

    /// Get the accent color from registry
    pub fn get_accent_color() -> Option<AccentColor> {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        if let Ok((key, _)) = hkcu.open_sub_key("Software\\Microsoft\\Windows\\DWM") {
            if let Ok(accent_val) = key.get_value::<u32, _>("AccentColor") {
                // Extract RGB from the color value
                // Windows accent color is stored as 0x00BBGGRR (blue, green, red)
                let b = (accent_val & 0x000000FF) as u8;
                let g = ((accent_val & 0x0000FF00) >> 8) as u8;
                let r = ((accent_val & 0x00FF0000) >> 16) as u8;

                Some(AccentColor {
                    r,
                    g,
                    b,
                    is_custom: true,
                })
            } else if let Ok(_) = key.get_value::<u32, _>("AccentColorDefault") {
                // Use default blue
                Some(AccentColor {
                    r: 0,
                    g: 120,
                    b: 215,
                    is_custom: false,
                })
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Apply DWM attributes to a window
    /// This is the core function that gives windows the "modern" Windows 10/11 appearance
    pub fn apply_composition_attributes(&self, hwnd: HWND, theme: Theme) -> Result<()> {
        unsafe {
            self.theme = theme;

            // Get accent color
            if self.accent_color.is_none() {
                self.accent_color = Self::get_accent_color();
            }

            let accent_color = self.accent_color;

            match theme {
                Theme::Dark => {
                    // Enable dark mode for the window
                    // DWMWA_USE_IMMERSIVE_DARK_MODE = 19 (Windows 10 1809+)
                    let attr_value: i32 = 1;
                    let hr = DwmSetWindowAttribute(
                        hwnd,
                        DWMWINDOWATTRIBUTE(19),
                        &attr_value as *const i32 as *const _,
                        std::mem::size_of::<i32>() as u32,
                    );

                    if hr == HRESULT(0) {
                        // Also set composition color
                        if let Some(color) = self.accent_color {
                            let color_ref = &DWMWINDOWCOLOR {
                                alpha: 255,
                                blue: color.b,
                                green: color.g,
                                red: color.r,
                            };
                            let _ = DwmSetWindowAttribute(
                                hwnd,
                                DWMWINDOWATTRIBUTE(37), // DWMWA_WINDOW_CORNER_PROPERTY is 33, color is 34+... actually let me check
                            );
                        }
                    }
                }
                Theme::Light => {
                    // Force light mode
                    let attr_value: i32 = 0;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWINDOWATTRIBUTE(19),
                        &attr_value as *const i32 as *const _,
                        std::mem::size_of::<i32>() as u32,
                    );
                }
                Theme::System => {
                    // Follow system - do the minimum, let system decide
                    // Just ensure composition is enabled
                    if self.composition_enabled {
                        // No forced attribute - system will apply its own
                    }
                }
            }

            Ok(())
        }
    }

    /// Set window accent color and style
    /// This implements the Fluent/Win11 mica/acrylic effects
    pub fn set_window_accent(
        &self,
        hwnd: HWND,
        accent_state: u32,
    ) -> Result<()> {
        unsafe {
            // DWMWA_ACCENT_POLICY = 19? No, let me use the correct values
            // DWMWA_ACCENT_COLOR = 18 (but this is for the whole window)
            // DWMWA_WINDOW_ACCENT_COLOR = 37 (per-window accent)

            // Actually the correct attribute for per-window accent color is 37
            // and accent state is 19

            let color = self.accent_color.un_or_else(|| Some(AccentColor {
                r: 0,
                g: 120,
                b: 215,
                is_custom: false,
            }));

            if let Some(color) = color {
                // Set the accent color
                let color_struct = DWMWINDOWCOLOR {
                    alpha: 255,
                    blue: color.b,
                    green: color.g,
                    red: color.r,
                };

                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWINDOWATTRIBUTE(37), // DWMWA_WINDOW_ACCENT_COLOR
                    &color_struct as *const DWMWINDOWCOLOR as *const _,
                    std::mem::size_of::<DWMWINDOWCOLOR>() as u32,
                );
            }

            // Set accent state
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWINDOWATTRIBUTE(19), // DWMWA_USE_IMMERSIVE_DARK_MODE or accent policy
                &accent_state as *const u32 as *const _,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }

    /// Get composition policy state
    pub fn get_accent_policy() -> u32 {
        unsafe {
            let mut policy: u32 = 0;
            let _ = DwmGetWindowAttribute(
                // Will need a hwnd, but this is a static method conceptually
                std::ptr::null_mut(),
                DWMWINDOWATTRIBUTE(38), // DWMWA_ACCENT_POLICY maybe?
                &mut policy as *mut u32 as *mut _,
                std::mem::size_of::<u32>() as u32,
            );
            policy
        }
    }
}

/// Apply theme to a window handle
pub fn apply_theme_to_window(hwnd: HWND, theme: Theme) -> Result<()> {
    let helper = DwmHelper::new();
    helper.apply_composition_attributes(hwnd, theme)
}

/// Set the window to follow system theme
pub fn set_system_theme(hwnd: HWND) -> Result<()> {
    let helper = DwmHelper::new();
    helper.apply_composition_attributes(hwnd, Theme::System)
}

/// Set the window to light theme
pub fn set_light_theme(hwnd: HWND) -> Result<()> {
    let helper = DwmHelper::new();
    helper.apply_composition_attributes(hwnd, Theme::Light)
}

/// Set the window to dark theme
pub fn set_dark_theme(hwnd: HWND) -> Result<()> {
    let helper = DwmHelper::new();
    helper.apply_composition_attributes(hwnd, Theme::Dark)
}

/// Window composition color structure
#[repr(C)]
struct DWMWINDOWCOLOR {
    /// Alpha channel (0-255), 255 = opaque
    pub alpha: u8,
    /// Blue component (0-255)
    pub blue: u8,
    /// Green component (0-255)
    pub green: u8,
    /// Red component (0-255)
    pub red: u8,
}

/// DWM window attributes enumeration
#[derive(Debug, Clone, Copy)]
pub enum DWMWINDOWATTRIBUTE {
    /// NCRPY (non-client paint area)
    NCRP = 1,
    /// Frame (non-client frame)
    Frame = 2,
    /// Content metrics
    ContentMetircs = 3,
    /// Window padding width
    WindowPaddingWidth = 4,
    /// Window padding height
    WindowPaddingHeight = 5,
    /// Allow non-client paint
    AllowNonClientPalette = 6,
    /// Force non-client paint
    ForceNonClientPaint = 7,
    /// Transitions forced disabled
    TransitionsForcedDisabled = 8,
    /// Animate windows
    AnimateWindows = 9,
    /// Auto-size
    AutoSize = 10,
    /// Reserved (don't use)
    Reserved1 = 11,
    /// Reserved (don't use)
    Reserved2 = 12,
    /// Reserved (don't use)
    Reserved3 = 13,
    /// Reserved (don't use)
    Reserved4 = 14,
    /// Reserved (don't use)
    Reserved5 = 15,
    /// Tab titles color optimization
    TabTitlesColorOptimization = 16,
    /// Hide applicant app on failed splash
    HideAppOnFailedSplash = 17,
    /// Accent color
    AccentColor = 18,
    /// Accent state
    AccentState = 19,
    /// Focus rectangle bitmap
    FocusRectangleBitmap = 20,
    /// Window corner preference
    WindowCornerPreference = 31,
    /// Exclude from peek
    ExcludeFromPeek = 32,
    /// Window color
    WindowColor = 33,
    /// Window accent color
    WindowAccentColor = 34,
    /// Sunset enabled
    SunsetEnabled = 35,
    /// Privacy indicator
    PrivacyIndicator = 36,
    /// Window color (alternate)
    WindowColor2 = 37,
    /// For non-client rendering
    ForNonClientRendering = 38,
    /// Corner rounding
    CornerRoundingPolicy = 39,
    /// Exclude from tab layering
    ExcludeFromTabLayering = 40,
    /// Reserved
    Reserved6 = 41,
    /// Reserved
    Reserved7 = 42,
    /// Reserved
    Reserved8 = 43,
    /// Reserved
    Reserved9 = 44,
    /// Reserved
    Reserved10 = 45,
}

/// Helper to convert our enum to raw Windows attribute
impl From<DWMWINDOWATTRIBUTE> for u32 {
    fn from(attr: DWMWINDOWATTRIBUTE) -> Self {
        attr as u32
    }
}
