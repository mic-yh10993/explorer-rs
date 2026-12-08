//! Theming - dark/light mode, accent colors

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::Graphics::Dwm::*;
use crate::app::Theme;

pub struct ThemeManager {
    pub current_theme: Theme,
}

impl ThemeManager {
    pub fn new() -> Self {
        Self { current_theme: Theme::System }
    }

    pub fn apply_theme(&self, hwnd: HWND, theme: Theme) -> WinResult<()> {
        match theme {
            Theme::Dark => {
                unsafe {
                    let mut attr: i32 = 1; // DWMWA_USE_IMMERSIVE_DARK_MODE = 1 (Win10 1809+)
                    DwmSetWindowAttribute(
                        hwnd,
                        DWMWINDOWATTRIBUTE(19), // DWMWA_USE_IMMERSIVE_DARK_MODE
                        &mut attr as *mut i32 as *mut _,
                        std::mem::size_of::<i32>() as u32,
                    )?;
                }
            }
            Theme::Light => {
                unsafe {
                    let mut attr: i32 = 0;
                    DwmSetWindowAttribute(
                        hwnd,
                        DWMWINDOWATTRIBUTE(19),
                        &mut attr as *mut i32 as *mut _,
                        std::mem::size_of::<i32>() as u32,
                    )?;
                }
            }
            Theme::System => {
                // Follow system setting - do nothing special
            }
        }
        Ok(())
    }

    pub fn get_system_theme() -> Theme {
        // Read from registry: AppsUseLightTheme
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.open_sub_key("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize") {
            if let Ok(val) = key.get_value::<u32, _>("AppsUseLightTheme") {
                if val == 0 {
                    return Theme::Dark;
                }
            }
        }
        Theme::Light
    }

    pub fn get_accent_color() -> u32 {
        // Read accent color from registry
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.open_sub_key("Software\\Microsoft\\Windows\\DWM") {
            if let Ok(val) = key.get_value::<u32, _>("AccentColor") {
                return val;
            }
        }
        0x0078D7 // Default Windows blue
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}
