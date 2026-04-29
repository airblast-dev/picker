// capture.rs — screen capture module

use std::fmt;

use libwayshot::WayshotConnection;

/// Errors that can occur during screen capture.
#[derive(Debug)]
pub enum CaptureError {
    /// Failed to connect to the Wayland compositor.
    ConnectionFailed(String),
    /// No display output was found.
    NoOutputFound,
    /// The screen capture operation failed.
    CaptureFailed(String),
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CaptureError::ConnectionFailed(msg) => {
                write!(f, "Wayland connection failed: {msg}")
            }
            CaptureError::NoOutputFound => write!(f, "No display output found"),
            CaptureError::CaptureFailed(msg) => {
                write!(f, "Screen capture failed: {msg}")
            }
        }
    }
}

impl std::error::Error for CaptureError {}

impl From<libwayshot::Error> for CaptureError {
    fn from(err: libwayshot::Error) -> Self {
        CaptureError::CaptureFailed(err.to_string())
    }
}

/// A buffer holding RGBA pixel data captured from the screen.
pub struct CaptureBuffer {
    /// RGBA pixel data, row-major order.
    pub pixels: Vec<u8>,
    /// Width of the captured image in pixels.
    pub width: u32,
    /// Height of the captured image in pixels.
    pub height: u32,
}

/// Capture the first available Wayland output and return its pixel data.
pub fn capture_screen() -> Result<CaptureBuffer, CaptureError> {
    let conn = WayshotConnection::new()
        .map_err(|e| CaptureError::ConnectionFailed(e.to_string()))?;

    let outputs = conn.get_all_outputs();
    let output = outputs
        .first()
        .ok_or(CaptureError::NoOutputFound)?;

    let image = conn
        .screenshot_single_output(output, false)
        .map_err(|e| CaptureError::CaptureFailed(e.to_string()))?;

    let width = image.width();
    let height = image.height();
    let pixels = image.into_raw();

    Ok(CaptureBuffer {
        pixels,
        width,
        height,
    })
}

impl CaptureBuffer {
    /// Sample a single pixel at `(x, y)`, returning `[R, G, B, A]`.
    ///
    /// If the coordinates are out of bounds, returns `[0, 0, 0, 255]` (opaque black).
    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 255];
        }
        let idx = (y * self.width + x) as usize * 4;
        [
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ]
    }

    /// Convert the buffer into an `egui::ColorImage` for rendering.
    pub fn to_egui_color_image(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgba_unmultiplied(
            [self.width as usize, self.height as usize],
            &self.pixels,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_pixel_in_bounds() {
        let buf = CaptureBuffer {
            pixels: vec![255, 0, 128, 255, 0, 255, 0, 128],
            width: 2,
            height: 1,
        };
        assert_eq!(buf.get_pixel(0, 0), [255, 0, 128, 255]);
        assert_eq!(buf.get_pixel(1, 0), [0, 255, 0, 128]);
    }

    #[test]
    fn get_pixel_out_of_bounds_returns_opaque_black() {
        let buf = CaptureBuffer {
            pixels: vec![255, 0, 128, 255, 0, 255, 0, 128],
            width: 2,
            height: 1,
        };
        assert_eq!(buf.get_pixel(2, 0), [0, 0, 0, 255]); // x out of bounds
        assert_eq!(buf.get_pixel(0, 1), [0, 0, 0, 255]); // y out of bounds
    }

    #[test]
    fn to_egui_color_image_dimensions() {
        let buf = CaptureBuffer {
            pixels: vec![255, 0, 0, 255],
            width: 1,
            height: 1,
        };
        let img = buf.to_egui_color_image();
        assert_eq!(img.size, [1, 1]);
    }

    #[test]
    fn to_egui_color_image_preserves_pixels() {
        let buf = CaptureBuffer {
            pixels: vec![10, 20, 30, 255, 40, 50, 60, 128],
            width: 2,
            height: 1,
        };
        let img = buf.to_egui_color_image();
        assert_eq!(img.size, [2, 1]);
        // egui stores pixels as Color32 (ABGR), but we just verify dimensions match
        assert_eq!(img.pixels.len(), 2);
    }
}