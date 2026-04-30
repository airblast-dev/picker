# Picker

A Wayland color picker built with Rust and egui.

## Features

- **Screen capture overlay** — click anywhere on your screen to pick a color
- **Magnifier** — zoomed view around the cursor (configurable zoom and size)
- **4 sampling modes** — Single Pixel, Radius (average a square region), Rectangle (drag to select), Multi-Pixel (shift-click to select multiple points)
- **Color editor** — view and edit colors in 6 color spaces with sliders
- **Multiple copy formats** — Hex, CSS RGB, CSS HSL, OKLCH
- **Color harmony** — complementary and triadic colors displayed in the editor
- **Color history** — recent colors saved as clickable swatches
- **Undo/Redo** — up to 50 undo steps in the editor
- **Direct copy mode** — pick a color and copy to clipboard without opening the editor
- **Daemon mode** — Unix socket daemon for remote picking from compositor keybinds
- **Settings** — theme, accent color, magnifier, sampling defaults, and more persisted to `~/.config/picker/settings.toml`

## Usage

```
picker                    # Launch the picker
picker --color FF0080     # Open editor with a specific color
picker --daemon           # Start the Unix socket daemon
picker --pick-remote      # Trigger a pick via a running daemon; prints hex to stdout
picker --ping             # Check if the daemon is running
```

### Picker Controls

| Input | Action |
|---|---|
| **Click** | Pick color (Single Pixel / Radius mode) |
| **Click + Drag** | Define rectangle region (Rectangle mode) |
| **Shift + Click** | Toggle pixel selection (Multi-Pixel mode) |
| **Enter** | Confirm pick |
| **Escape** | Clear selection / cancel picker |
| **Tab** | Cycle sampling mode |
| **+ / -** | Adjust radius (Radius mode, 1–20) |
| **Arrow keys** | Nudge cursor 1px |
| **Shift + Arrow** | Nudge cursor 10px |

### Editor Controls

| Input | Action |
|---|---|
| **Enter / Escape** | Close editor |
| **Ctrl+Z** | Undo |
| **Ctrl+Y / Ctrl+Shift+Z** | Redo |

### Color Spaces

RGB, HSL, HSV, OKLCH, CIELAB (LAB), and CMYK — selectable as tabs in the editor.

### Copy Formats

| Button | Output |
|---|---|
| Hex | `#FF0080` |
| RGB | `rgb(255, 0, 128)` |
| HSL | `hsl(320, 100%, 50%)` |
| OKLCH | `oklch(0.637 0.258 328)` |

### Compositor Integration

The daemon allows picking colors from compositor keybinds without keeping the GUI running:

```bash
# Sway
bindsym $mod+c exec picker --pick-remote

# Hyprland
bind = SUPER, c, exec, picker --pick-remote
```

Floating window rules are recommended for tiling compositors:

```bash
# Sway
for_window [app_id="picker"] floating enable

# Hyprland
windowrulev2 = float, class:^picker$
```

## Settings

Config is stored at `~/.config/picker/settings.toml`. Available options:

| Setting | Default | Description |
|---|---|---|
| `theme` | System | UI theme (System / Dark / Light) |
| `accent_color` | None | Custom accent color (hex RGB) |
| `default_color_space` | Rgb | Default editor color space tab |
| `magnifier_zoom` | 10.0 | Zoom level (2.0–20.0) |
| `magnifier_size` | 21 | Grid size in pixels (5–51, odd) |
| `sampling_mode` | SinglePixel | Default picker sampling mode |
| `sample_radius` | 1 | Default radius for Radius mode (1–20) |
| `direct_copy_format` | None | Copy format for pick-and-close (None opens editor) |
| `max_history` | 10 | Maximum color history entries (0–50) |
| `restore_editor_geometry` | true | Remember editor window position and size |

## Building

```bash
cargo build --release
```

A running Wayland compositor is required — the app cannot start in headless or X11 environments.

## Development

```bash
cargo test                  # 46 inline tests
cargo clippy -- -D warnings # lint (warnings are errors)
cargo fmt -- --check        # format check
```

## Dependencies

| Crate | Purpose |
|---|---|
| `eframe` / `egui` | GUI framework |
| `libwayshot` | Wayland screen capture |
| `palette` | Color space conversions |
| `clap` | CLI argument parsing |
| `serde` + `toml` | Settings serialization |
| `dirs` | Config directory resolution |

## License

GNU General Public License v3.0 — see [LICENSE](LICENSE) for details.