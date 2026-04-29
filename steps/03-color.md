# Step 3: Implement Color Conversions

## Goal
Build `color.rs` as a wrapper around the `palette` crate supporting all requested color spaces.

## Tasks
- [ ] Define an `AppColor` struct wrapping `palette::Srgb<f32>` (our canonical representation)
- [ ] Implement conversions to/from all supported spaces:
  - **RGB**: `(u8, u8, u8)` and `(f32, f32, f32)` (0-1)
  - **HSL**: `(f32, f32, f32)` — Hue 0-360, Sat/Light 0-100
  - **HSV**: `(f32, f32, f32)` — Hue 0-360, Sat/Value 0-100
  - **OKLCH**: `(f32, f32, f32)` — L 0-1, C 0-0.4, H 0-360
  - **LAB**: `(f32, f32, f32)`
  - **CMYK**: `(f32, f32, f32, f32)` — 0-100
- [ ] Implement formatting:
  - `to_hex(&self) -> String` → `#RRGGBB`
  - `to_hex_alpha(&self, alpha: f32) -> String` → `#RRGGBBAA`
  - `to_css_rgb(&self) -> String` → `rgb(255, 128, 0)`
  - `to_css_hsl(&self) -> String`
  - `to_css_oklch(&self) -> String`
- [ ] Implement parsing:
  - `from_hex(hex: &str) -> Option<AppColor>`
  - `from_rgb(r: u8, g: u8, b: u8) -> AppColor`

## Key Considerations
- Use `palette::FromColor` and `palette::IntoColor` traits.
- Ensure all conversions are bidirectional and lossless (within floating-point precision).
- Clamp values to valid ranges to prevent NaN or out-of-gamut colors.

## Deliverables
- `src/color.rs` with full conversion and formatting support
- Unit tests for round-trip conversions (RGB → HSL → RGB, etc.)
