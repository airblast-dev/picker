# Step 2: Implement Screen Capture

## Goal
Implement `capture.rs` to capture the primary monitor using `libwayshot`.

## Tasks
- [ ] Create a `CaptureBuffer` struct that holds:
  - The raw RGBA buffer from `libwayshot`
  - Width and height of the captured output
- [ ] Implement `capture_screen() -> Result<CaptureBuffer>`:
  - Connect to Wayland via `libwayshot`
  - Get the primary output (or first available output)
  - Capture the full output into memory
  - Convert the `libwayshot` buffer format to a flat `Vec<u8>` RGBA buffer
- [ ] Implement `get_pixel(&self, x: u32, y: u32) -> [u8; 4]` for sampling individual pixels
- [ ] Implement `to_egui_color_image(&self) -> egui::ColorImage` for rendering the screenshot

## Key Considerations
- `libwayshot` returns a `RgbaImage` from the `image` crate. We can use `image.into_raw()`.
- Must handle errors gracefully (e.g., not on Wayland, compositor doesn't support screencopy).

## Deliverables
- `src/capture.rs` with working capture and pixel sampling
- A simple test in `main.rs` that captures and prints buffer dimensions
