//! Direct2D helpers - text rendering, shapes, images

use windows::core::{w, PCWSTR, Result as WinResult};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

pub struct D2DContext {
    pub factory: ID2D1Factory1,
    pub render_target: Option<ID2D1HwndRenderTarget>,
    pub brush: Option<ID2D1SolidColorBrush>,
    pub text_format: Option<IDWriteTextFormat>,
}

impl D2DContext {
    pub fn new(hwnd: HWND) -> WinResult<Self> {
        unsafe {
            let factory: ID2D1Factory1 = D2D1CreateFactory(
                D2D1_FACTORY_TYPE_SINGLE_THREADED,
            )?;

            let rect: RECT = std::mem::zeroed();
            // Use GetClientRect via windows::Win32::Foundation::GetClientRect
            let rect = windows::Win32::Foundation::GetClientRect(hwnd);

            let size = D2D1_SIZE_F {
                width: (rect.right - rect.left) as f32,
                height: (rect.bottom - rect.top) as f32,
            };

            let render_target: ID2D1HwndRenderTarget = factory.CreateHwndRenderTarget(
                &D2D1_RENDER_TARGET_PROPERTIES {
                    type_: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_IGNORE,
                    },
                    ..Default::default()
                },
                &D2D1_HWND_RENDER_TARGET_PROPERTIES {
                    hwnd,
                    pixelSize: size.into(),
                    presentOptions: D2D1_PRESENT_OPTIONS_NONE,
                },
            )?;

            let brush: ID2D1SolidColorBrush = render_target.CreateSolidColorBrush(
                D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
                None,
            )?;

            let dw_factory: IDWriteFactory = DWriteCreateFactory(
                DWRITE_FACTORY_TYPE_SHARED,
            )?;

            let text_format: IDWriteTextFormat = dw_factory.CreateTextFormat(
                PCWSTR::from_raw(w!("Segoe UI").as_ptr()),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                14.0,
                w!("en-US"),
            )?;

            Ok(Self {
                factory,
                render_target: Some(render_target),
                brush: Some(brush),
                text_format: Some(text_format),
            })
        }
    }

    pub fn begin_draw(&mut self) -> WinResult<()> {
        if let Some(ref rt) = self.render_target {
            unsafe { rt.BeginDraw() };
        }
        Ok(())
    }

    pub fn end_draw(&mut self) -> WinResult<()> {
        if let Some(ref rt) = self.render_target {
            unsafe { rt.EndDraw(None, None)? };
        }
        Ok(())
    }

    pub fn clear(&mut self, r: f32, g: f32, b: f32, a: f32) -> WinResult<()> {
        if let Some(ref rt) = self.render_target {
            unsafe { rt.Clear(D2D1_COLOR_F { r, g, b, a }) };
        }
        Ok(())
    }

    pub fn draw_text(&mut self, text: &str, x: f32, y: f32, width: f32, height: f32) -> WinResult<()> {
        if let Some(ref rt) = self.render_target {
            if let Some(ref brush) = self.brush {
                if let Some(ref fmt) = self.text_format {
                    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
                    let layout_rect = D2D1_RECT_F { left: x, top: y, right: x + width, bottom: y + height };
                    unsafe {
                        rt.DrawText(
                            PCWSTR::from_raw(wide.as_ptr()),
                            wide.len().saturating_sub(1),
                            fmt,
                            &layout_rect,
                            brush,
                            D2D1_DRAW_TEXT_OPTIONS_NONE,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                }
            }
        }
        Ok(())
    }

    pub fn draw_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, r: f32, g: f32, b: f32, a: f32) -> WinResult<()> {
        if let Some(ref rt) = self.render_target {
            if let Some(ref brush) = self.brush {
                unsafe {
                    brush.SetColor(D2D1_COLOR_F { r, g, b, a });
                    rt.DrawRectangle(
                        &D2D1_RECT_F { left: x, top: y, right: x + width, bottom: y + height },
                        brush,
                        1.0,
                        None,
                    );
                }
            }
        }
        Ok(())
    }

    pub fn fill_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, r: f32, g: f32, b: f32, a: f32) -> WinResult<()> {
        if let Some(ref rt) = self.render_target {
            if let Some(ref brush) = self.brush {
                unsafe {
                    brush.SetColor(D2D1_COLOR_F { r, g, b, a });
                    rt.FillRectangle(
                        &D2D1_RECT_F { left: x, top: y, right: x + width, bottom: y + height },
                        brush,
                    );
                }
            }
        }
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) -> WinResult<()> {
        if let Some(ref mut rt) = self.render_target {
            unsafe {
                rt.Resize(D2D1_SIZE_U { width, height })?;
            }
        }
        Ok(())
    }
}

impl Drop for D2DContext {
    fn drop(&mut self) {
        // Resources are automatically released via COM smart pointers
    }
}
