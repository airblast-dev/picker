# Step 5: Implement Picker Mode

## Goal
Build the fullscreen frozen-screen picker with magnifier and nudging.

## Tasks
- [ ] In `picker.rs`, create the picker UI logic:
  - Display the captured screenshot as a fullscreen `egui::Image`
  - Track cursor position and update in real-time
- [ ] Implement the magnifier:
  - Sample a 21×21 pixel region around the cursor from the capture buffer
  - Render it as an `egui::Image` scaled 10x with nearest-neighbor filtering
  - Draw a 1px crosshair in the center
  - Position it near the cursor but offset so it doesn't block the view
- [ ] Implement arrow-key nudging:
  - On `Key::ArrowUp/Down/Left/Right`, move the virtual cursor by 1 pixel
  - Update the OS cursor position to match (best effort via `winit`/`eframe` APIs)
  - Re-sample the magnifier region
- [ ] On left-click:
  - Sample the pixel under the cursor using `capture::get_pixel()`
  - Convert the `[u8; 4]` to `AppColor`
  - Transition to `AppState::Editing`

## Key Considerations
- The screenshot texture should be drawn once and reused.
- The magnifier texture needs to be regenerated every frame (or when cursor moves).
- Escape key should cancel/quit the application from picker mode.

## Deliverables
- `src/picker.rs` with fullscreen overlay, magnifier, and nudging
- Working pixel sampling on click
