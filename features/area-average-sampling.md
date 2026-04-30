# Area Average Color Sampling

## Overview

Add support for sampling the average color of a region on the screen instead of just a single pixel. This reduces noise from anti-aliasing, compression artifacts, and sub-pixel rendering.

## Motivation

Picking a single pixel is fragile. Two adjacent pixels can differ significantly due to font smoothing or image compression. Averaging an area produces a more stable and perceptually accurate color.

## Design

### 1. Sampling Modes

| Mode | Description | Interaction |
|---|---|---|
| `SinglePixel` | Current behavior: pick one pixel. | Default mode. |
| `Radius(u32)` | Average a square of `(2*radius+1)²` pixels centered on the cursor. | `Tab` to enter mode; `+`/`-` to grow/shrink radius. |
| `Rectangle` | Click-and-drag to define a rectangular region. | Left-click + drag to draw rectangle; release to pick average. |
| `MultiPixel` | Select individual pixels one by one. | `Shift + Click` to toggle pixels; `Enter` to confirm average; `Esc` to clear selection. |

### 2. UI / UX

- **Faint overlay**: In `Radius` and `Rectangle` modes, draw a semi-transparent white rectangle outline around the sampled region.
- **Pixel dots**: In `MultiPixel` mode, draw a small filled circle on each selected pixel.
- **HUD**: Top-left corner of the picker displays:
  - Current mode
  - Cursor coordinates `(x, y)`
  - Radius value (if applicable)
  - Selected pixel count (if applicable)
  - Current/average hex value
- **Magnifier**: The magnifier remains visible and shows the zoomed area around the cursor (unaffected by the sampling mode).

### 3. Input Handling (in `picker.rs`)

```text
Tab                 -> Cycle: SinglePixel -> Radius -> Rectangle -> MultiPixel
+ / -               -> Adjust radius by 1 (only in Radius mode)
Shift + Arrow Keys  -> Nudge cursor 10px (1px without Shift)
Left Click (drag)   -> Define rectangle (only in Rectangle mode)
Shift + Left Click  -> Toggle pixel selection (only in MultiPixel mode)
Enter               -> Confirm MultiPixel selection
Escape              -> Clear MultiPixel selection (or cancel if empty)
```

### 4. Algorithm

- `CaptureBuffer::average_rect(x, y, w, h)` iterates every pixel in the bounding box, sums each channel into `u64` to avoid overflow, then divides by the pixel count.
- `CaptureBuffer::average_pixels(&[(u32, u32)])` performs the same averaging over an explicit list of coordinates.
- Out-of-bounds coordinates are silently skipped (consistent with `get_pixel`).

## Implementation Steps

### Step 1: Extend `CaptureBuffer`

In `src/capture.rs`:

```rust
impl CaptureBuffer {
    /// Average a rectangular region. Out-of-bounds pixels are skipped.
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

    /// Average a list of pixel coordinates.
    pub fn average_pixels(&self, coords: &[(u32, u32)]) -> [u8; 4] {
        // Similar to average_rect, but iterates the provided list.
    }
}
```

Add unit tests for:
- Averaging a 2×2 block.
- Averaging a region partially out of bounds.
- Averaging an empty region.
- Averaging a list of explicit coordinates.

### Step 2: Define `SamplingMode`

In a new file `src/picker.rs` (or `src/settings.rs`):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SamplingMode {
    SinglePixel,
    Radius(u32),
    Rectangle,
    MultiPixel,
}

impl Default for SamplingMode {
    fn default() -> Self { SamplingMode::SinglePixel }
}
```

### Step 3: Extend `PickerState`

Add fields to `PickerState`:

```rust
pub struct PickerState {
    buffer: CaptureBuffer,
    // ... existing fields ...
    sampling_mode: SamplingMode,
    selected_pixels: Vec<(u32, u32)>, // For MultiPixel mode
    drag_start: Option<egui::Pos2>,   // For Rectangle mode
    drag_end: Option<egui::Pos2>,     // For Rectangle mode
}
```

### Step 4: Implement Mode Cycling & Radius Adjustment

In `handle_input`:

- On `Tab` pressed: cycle `SamplingMode`.
- On `+`/`-` pressed: if in `Radius(r)`, clamp `r` to `[0, 20]` and adjust.

### Step 5: Implement Rectangle Selection

- On `pointer.primary_pressed()` in `Rectangle` mode: store `drag_start`.
- On pointer movement while pressed: update `drag_end`.
- On `pointer.primary_released()`: compute the bounding box between `drag_start` and `drag_end`, sample `average_rect`, set `current_color`, emit `PickerAction::Picked`, clear drag state.
- Render a semi-transparent stroke rectangle between `drag_start` and `drag_end` every frame while dragging.

### Step 6: Implement MultiPixel Selection

- On `Shift + pointer.primary_clicked()` in `MultiPixel` mode:
  - If the pixel is already in `selected_pixels`, remove it.
  - Otherwise, append it.
- On `Enter` pressed:
  - If `selected_pixels` is not empty, sample `average_pixels`, emit `PickerAction::Picked`.
- On `Escape` pressed:
  - Clear `selected_pixels`.
- Render small filled circles (radius 3px logical) at each selected pixel.

### Step 7: Implement HUD Overlay

In `show`, after rendering the magnifier, render a top-left panel:

```rust
egui::Area::new(egui::Id::new("picker_hud"))
    .fixed_pos(screen_rect.min + Vec2::new(10.0, 10.0))
    .order(egui::Order::Foreground)
    .show(ctx, |ui| {
        ui.label(format!("Mode: {:?}", self.sampling_mode));
        ui.label(format!("Pos: ({:.0}, {:.0})", self.cursor.x, self.cursor.y));
        // ... radius / count / hex labels ...
    });
```

### Step 8: Enhanced Keyboard Nudging

In `handle_input`:

```rust
let speed = if i.modifiers.shift { 10.0 } else { 1.0 };
if i.key_pressed(egui::Key::ArrowLeft) { dx -= speed; }
// ... etc
```

### Step 9: Persist Sampling Mode

Add `sampling_mode` and `sample_radius` to `Settings`. Load them in `PickerState::new`.

### Step 10: Integration & Testing

- Run `cargo test`.
- Run `cargo clippy` (expect zero warnings).
- Test each mode manually under a Wayland session.

## Files to Modify

| File | Changes |
|---|---|
| `src/capture.rs` | Add `average_rect`, `average_pixels`, unit tests. |
| `src/picker.rs` | Add `SamplingMode`, mode cycling, rectangle drag, multi-pixel selection, HUD, enhanced nudging. |
| `src/settings.rs` | Add `sampling_mode` and `sample_radius` fields + tests. |
| `src/main.rs` | Pass initial settings into `PickerState`. |

## Open Questions / Notes

- Should `Rectangle` mode pick on release, or should it require a second click to confirm? **Decision**: Pick on release for speed.
- Should `MultiPixel` allow selecting the same pixel twice (no-op), or should it toggle? **Decision**: Toggle (remove if present).
- Maximum `Radius`: capped at 20 to avoid performance issues on large 4K captures.
