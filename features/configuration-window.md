# Configuration Window

## Overview

Add a persistent settings window that allows users to customize the application's appearance, picker behavior, and output preferences. The window is reachable from the color editor.

## Motivation

Currently the only configurable items are `default_color_space` and editor window geometry. Users should be able to change the theme, magnifier behavior, default copy format, and color history without editing TOML by hand.

## Design

### 1. Settings Schema Expansion

In `src/settings.rs`, extend `Settings`:

```rust
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    // Existing fields
    pub editor_window_pos: Option<(f32, f32)>,
    pub editor_window_size: (f32, f32),
    pub default_color_space: ColorSpace,

    // New fields
    pub theme: Theme,
    pub accent_color: Option<(u8, u8, u8)>,
    pub magnifier_zoom: f32,
    pub magnifier_size: usize,
    pub sampling_mode: SamplingMode,
    pub sample_radius: u32,
    pub direct_copy_format: Option<CopyFormat>,
    pub color_history: Vec<String>,
    pub max_history: usize,
    pub restore_editor_geometry: bool,
}
```

#### Enums

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Theme {
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CopyFormat {
    Hex,
    CssRgb,
    CssHsl,
    Oklch,
}
```

Default values:

| Field | Default |
|---|---|
| `theme` | `System` |
| `accent_color` | `None` |
| `magnifier_zoom` | `10.0` |
| `magnifier_size` | `21` |
| `sampling_mode` | `SinglePixel` |
| `sample_radius` | `1` |
| `direct_copy_format` | `None` (open editor) |
| `color_history` | `[]` |
| `max_history` | `10` |
| `restore_editor_geometry` | `true` |

### 2. Config Window UI (`src/config.rs`)

A scrollable egui window with the following sections:

#### Appearance

- **Theme** — dropdown: `System`, `Dark`, `Light`.
- **Accent Color** — hex input (e.g., `FF8800`) + live color swatch. Empty means no custom accent.
- A small preview label shows the accent color applied to a mock selection.

#### Picker

- **Default Sampling Mode** — dropdown: `SinglePixel`, `Radius`, `Rectangle`, `MultiPixel`.
- **Sample Radius** — slider `0..=20` (only relevant when mode is `Radius`).
- **Magnifier Zoom** — slider `2.0..=20.0`.
- **Magnifier Size** — slider `5..=51` (odd numbers only; enforced in code).

#### Behavior

- **After Picking** — dropdown:
  - `Open editor`
  - `Copy Hex and close`
  - `Copy CSS RGB and close`
  - `Copy CSS HSL and close`
  - `Copy OKLCH and close`
- **Max Color History** — slider `0..=50`.
- **Restore Editor Geometry** — checkbox.
- **Clear History** — button that empties `color_history` (with confirmation).

#### Actions

- **Save** — writes to `~/.config/picker/settings.toml`, applies changes immediately, returns to editor.
- **Cancel** — discards changes, returns to editor.

### 3. State Machine Update

In `src/main.rs`, add `AppState::Config`:

```rust
enum AppState {
    Picker(PickerState),
    Editor(EditorState),
    Config(ConfigState),
    Error(String),
}
```

Transitions:

```text
Editor -> Config   (click Settings gear button)
Config -> Editor   (click Save or Cancel)
```

The `ConfigState` receives a mutable reference to `Settings` (or a clone that is merged back on save).

### 4. OS Theme Detection

In `main.rs`, during `eframe::run_native`, inspect `cc.integration_info.system_theme` on first launch:

```rust
fn setup_visuals(ctx: &egui::Context, settings: &Settings) {
    let visuals = match settings.theme {
        Theme::Dark => egui::Visuals::dark(),
        Theme::Light => egui::Visuals::light(),
        Theme::System => match cc.integration_info.system_theme {
            Some(egui::SystemTheme::Dark) => egui::Visuals::dark(),
            _ => egui::Visuals::light(),
        }
    };
    ctx.set_visuals(visuals);
}
```

If `accent_color` is `Some((r,g,b))`, mutate the visuals:

```rust
if let Some((r,g,b)) = settings.accent_color {
    let c = egui::Color32::from_rgb(r, g, b);
    visuals.selection.bg_color = c;
    visuals.hyperlink_color = c;
}
```

### 5. Gear Button in Editor

In `src/editor.rs`, add a small `⚙ Settings` button at the bottom of the scroll area (or top-right). Clicking it emits a new `EditorAction::OpenSettings` variant, which the main loop handles by switching to `AppState::Config`.

## Implementation Steps

### Step 1: Expand `Settings`

- Add all new fields to `Settings`.
- Update `Default` impl.
- Update `load_from` to use `toml::from_str` (it already does); missing fields will use defaults thanks to `serde(default)` if needed, or simply fail gracefully by returning `Self::default()` on parse error.
- Add unit tests for save/load round-trip of new fields.

### Step 2: Create `src/config.rs`

```rust
use crate::settings::Settings;
use crate::color::AppColor;

pub enum ConfigAction {
    None,
    Save,
    Cancel,
}

pub struct ConfigState {
    settings: Settings,
}

impl ConfigState {
    pub fn new(settings: Settings) -> Self { Self { settings } }

    pub fn show(&mut self, ctx: &egui::Context) -> ConfigAction {
        // Render scrollable config UI
        // ...
    }
}
```

### Step 3: Update `AppState` in `main.rs`

- Add `Config(ConfigState)`.
- In `update`, handle `AppState::Config` similarly to `Editor`.
- When `ConfigAction::Save` is returned, replace `self.settings` and call `self.settings.save()`.

### Step 4: Apply Theme on Startup

In the `eframe::NativeOptions` closure, apply visuals based on loaded settings before returning `PickerApp`.

### Step 5: Add Settings Button to Editor

- Add `EditorAction::OpenSettings`.
- Render button.
- Handle in `main.rs`.

### Step 6: Persist Color History

- Every time a color is picked, push its hex to `settings.color_history`.
- Trim to `max_history`.
- Call `settings.save()` after modification.

### Step 7: Direct Copy Mode

- If `direct_copy_format` is `Some(fmt)`, skip spawning the editor process and instead:
  1. Format the color according to `fmt`.
  2. `ctx.copy_text(...)`.
  3. Close the viewport.

### Step 8: Testing

- `cargo test` — verify settings round-trips and defaults.
- `cargo clippy` — zero warnings.
- Manual test: open editor, click Settings, change theme to Light, save, restart app, confirm Light theme.

## Files to Modify / Create

| File | Action |
|---|---|
| `src/settings.rs` | Expand struct, update defaults and tests. |
| `src/config.rs` | **Create** — Config window UI. |
| `src/main.rs` | Add `AppState::Config`, theme setup, state transitions. |
| `src/editor.rs` | Add `OpenSettings` action and button. |
| `src/picker.rs` | Load initial `sampling_mode` and `sample_radius` from settings. |
| `src/color.rs` | Optionally add `to_format(&self, CopyFormat) -> String`. |

## Open Questions / Notes

- Should the magnifier size be restricted to odd numbers only? **Decision**: yes, enforce `|n % 2 == 1|` in the UI or clamp to nearest odd.
- Should the accent color override the entire theme palette, or just selection/hyperlink colors? **Decision**: keep it minimal—only selection and hyperlink colors to avoid breaking contrast.
