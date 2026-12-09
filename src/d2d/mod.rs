//! Direct2D rendering context wrapper
//! Provides hardware-accelerated 2D rendering for the application

use windows::core::{Interface, Result as WinError};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use std::sync::Mutex;

/// Direct2D rendering context with DirectWrite text rendering
pub struct D2DContext {
    factory: ID2D1Factory1,
    device_context: ID2D1DeviceContext,
    write_factory: IDWriteFactory,
    text_format: IDWriteTextFormat,
    render_target: Mutex<Option<ID2D1HwndRenderTarget>>,
    hwnd: HWND,
}

impl D2DContext {
    /// Create a new D2D context for the given window
    pub fn new(hwnd: HWND) -> WinError<Self> {
        unsafe {
            // Create D2D factory
            let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED)?;
            
            // Create DirectWrite factory
            let write_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            
            // Create text format for default text
            let text_format = write_factory.CreateTextFormat(
                "Segoe UI",
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                14.0,
                "en-us",
            )?;
            
            // Get window size
            let mut rect = windows::Win32::Foundation::RECT::default();
            windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rect)?;
            let width = (rect.right - rect.left) as u32;
            let height = (rect.bottom - rect.top) as u32;
            
            // Create device and device context
            let device = factory.CreateDevice()?;
            let device_context = device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            
            // Create render target for the window
            let render_target_props = D2D1_RENDER_TARGET_PROPERTIES {
                type_: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            
            let hwnd_render_target_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D1_SIZE_U { width, height },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            
            let render_target = factory.CreateHwndRenderTarget(&render_target_props, &hwnd_render_target_props)?;
            
            let render_target_mutex = Mutex::new(Some(render_target));
            
            Ok(Self {
                factory,
                device_context,
                write_factory,
                text_format,
                render_target: render_target_mutex,
                hwnd,
            })
        }
    }
    
    /// Begin a drawing operation
    pub fn begin_draw(&self) -> WinError<()> {
        if let Ok(mut rt_guard) = self.render_target.lock() {
            if let Some(rt) = rt_guard.as_ref() {
                rt.BeginDraw();
            }
        }
        Ok(())
    }
    
    /// End a drawing operation
    pub fn end_draw(&self) -> WinError<()> {
        if let Ok(mut rt_guard) = self.render_target.lock() {
            if let Some(rt) = rt_guard.as_ref() {
                rt.EndDraw(None, None)?;
            }
        }
        Ok(())
    }
    
    /// Clear the render target with a color
    pub fn clear(&self, r: f32, g: f32, b: f32, a: f32) -> WinError<()> {
        if let Ok(mut rt_guard) = self.render_target.lock() {
            if let Some(rt) = rt_guard.as_ref() {
                rt.Clear(Some(&D2D1_COLOR_F { r, g, b, a }));
            }
        }
        Ok(())
    }
    
    /// Draw text at the specified position
    pub fn draw_text(&self, text: &str, x: f32, y: f32, width: f32, height: f32) -> WinError<()> {
        if let Ok(mut rt_guard) = self.render_target.lock() {
            if let Some(rt) = rt_guard.as_ref() {
                let wide_text: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                
                let text_layout = self.write_factory.CreateTextLayout(
                    &wide_text,
                    self.text_format.clone(),
                    width,
                    height,
                )?;
                
                let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, None)?;
                
                rt.DrawTextLayout(
                    D2D1_POINT_2F { x, y },
                    &text_layout,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                );
            }
        }
        Ok(())
    }
    
    /// Resize the render target
    pub fn resize(&self, width: u32, height: u32) -> WinError<()> {
        if let Ok(mut rt_guard) = self.render_target.lock() {
            if let Some(rt) = rt_guard.as_ref() {
                rt.Resize(&D2D1_SIZE_U { width, height })?;
            }
        }
        Ok(())
    }
}
