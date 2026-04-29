# Step 4: Implement Persistent Settings

## Goal
Create `settings.rs` to save/load user preferences between sessions.

## Tasks
- [ ] Define `Settings` struct:
  ```rust
  struct Settings {
      editor_window_pos: Option<(f32, f32)>,
      editor_window_size: (f32, f32),
      default_color_space: ColorSpace, // enum: Rgb, Hsl, Hsv, Oklch, Lab, Cmyk
      preferred_copy_format: CopyFormat, // enum: Hex, CssRgb, CssHsl, etc.
  }
  ```
- [ ] Implement `Settings::load() -> Result<Self>`:
  - Read from `~/.config/picker/settings.toml` (via `dirs::config_dir()`)
  - Return defaults if file doesn't exist
- [ ] Implement `Settings::save(&self) -> Result<()>`:
  - Serialize to TOML and write to config dir
- [ ] Define sensible defaults:
  - Window size: `400x600`
  - Default color space: `RGB`
  - Preferred copy format: `Hex`

## Deliverables
- `src/settings.rs` with load/save functionality
- Test that settings serialize and deserialize correctly
