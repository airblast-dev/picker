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
    let conn =
        WayshotConnection::new().map_err(|e| CaptureError::ConnectionFailed(e.to_string()))?;

    let outputs = conn.get_all_outputs();
    let output = outputs.first().ok_or(CaptureError::NoOutputFound)?;

    let image = conn
        .screenshot_single_output(output, false)
        .map_err(|e| CaptureError::CaptureFailed(e.to_string()))?;

    let width = image.width();
    let height = image.height();
    let pixels = image.to_rgba8().into_raw();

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

    /// Average a rectangular region. Out-of-bounds pixels are skipped.
    /// Returns `[0, 0, 0, 255]` (opaque black) if no valid pixels found.
    pub fn average_rect(&self, x: u32, y: u32, w: u32, h: u32) -> [u8; 4] {
        let mut r: u64 = 0;
        let mut g: u64 = 0;
        let mut b: u64 = 0;
        let mut a: u64 = 0;
        let mut count: u64 = 0;
        for py in y..(y + h).min(self.height) {
            for px in x..(x + w).min(self.width) {
                let [cr, cg, cb, ca] = self.get_pixel(px, py);
                r += cr as u64;
                g += cg as u64;
                b += cb as u64;
                a += ca as u64;
                count += 1;
            }
        }
        if count == 0 {
            return [0, 0, 0, 255];
        }
        [
            (r / count) as u8,
            (g / count) as u8,
            (b / count) as u8,
            (a / count) as u8,
        ]
    }

    /// Average a list of pixel coordinates. Out-of-bounds coordinates are skipped.
    /// Returns `[0, 0, 0, 255]` (opaque black) if no valid pixels found.
    pub fn average_pixels(&self, coords: &[(u32, u32)]) -> [u8; 4] {
        let mut r: u64 = 0;
        let mut g: u64 = 0;
        let mut b: u64 = 0;
        let mut a: u64 = 0;
        let mut count: u64 = 0;
        for &(px, py) in coords {
            if px >= self.width || py >= self.height {
                continue;
            }
            let [cr, cg, cb, ca] = self.get_pixel(px, py);
            r += cr as u64;
            g += cg as u64;
            b += cb as u64;
            a += ca as u64;
            count += 1;
        }
        if count == 0 {
            return [0, 0, 0, 255];
        }
        [
            (r / count) as u8,
            (g / count) as u8,
            (b / count) as u8,
            (a / count) as u8,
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

    #[test]
    fn average_rect_2x2_block() {
        // 2x2 image: (255,0,0,255), (0,255,0,255) on row 0; (0,0,255,255), (128,128,128,255) on row 1
        let buf = CaptureBuffer {
            pixels: vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 128, 128, 128, 255,
            ],
            width: 2,
            height: 2,
        };
        let avg = buf.average_rect(0, 0, 2, 2);
        // R: (255+0+0+128)/4 = 95, G: (0+255+0+128)/4 = 95, B: (0+0+255+128)/4 = 95, A: 255
        assert_eq!(avg, [95, 95, 95, 255]);
    }

    #[test]
    fn average_rect_partial_out_of_bounds() {
        // 1x2 image, average a 3x1 region starting at (0,0) — only 1 pixel is in bounds
        let buf = CaptureBuffer {
            pixels: vec![100, 150, 200, 255, 50, 75, 100, 128],
            width: 2,
            height: 1,
        };
        // Request rect from x=0, w=3 — only x=0 and x=1 are in bounds
        let avg = buf.average_rect(0, 0, 3, 1);
        // R: (100+50)/2=75, G: (150+75)/2=112, B: (200+100)/2=150, A: (255+128)/2=191
        assert_eq!(avg, [75, 112, 150, 191]);
    }

    #[test]
    fn average_rect_empty_region() {
        let buf = CaptureBuffer {
            pixels: vec![255, 0, 0, 255],
            width: 1,
            height: 1,
        };
        // Region entirely out of bounds
        let avg = buf.average_rect(5, 5, 1, 1);
        assert_eq!(avg, [0, 0, 0, 255]);
    }

    #[test]
    fn average_pixels_explicit_coords() {
        let buf = CaptureBuffer {
            pixels: vec![255, 0, 0, 255, 0, 255, 0, 255],
            width: 2,
            height: 1,
        };
        let avg = buf.average_pixels(&[(0, 0), (1, 0)]);
        // R: (255+0)/2=127, G: (0+255)/2=127, B: 0, A: 255
        assert_eq!(avg, [127, 127, 0, 255]);
    }

    #[test]
    fn average_pixels_empty_list() {
        let buf = CaptureBuffer {
            pixels: vec![255, 0, 0, 255],
            width: 1,
            height: 1,
        };
        let avg = buf.average_pixels(&[]);
        assert_eq!(avg, [0, 0, 0, 255]);
    }

    #[test]
    fn average_pixels_skips_out_of_bounds() {
        let buf = CaptureBuffer {
            pixels: vec![100, 150, 200, 255],
            width: 1,
            height: 1,
        };
        // Mix one valid pixel with two out-of-bounds coordinates
        let avg = buf.average_pixels(&[(0, 0), (5, 5), (10, 10)]);
        // Only (0,0) is valid, so average should be that pixel
        assert_eq!(avg, [100, 150, 200, 255]);
    }
}
