# Picker

A simple Wayland color picker built with Rust and egui.

## Features

- **Screen Capture**: Click anywhere on your screen to pick a color
- **Color Editor**: View and edit the picked color in multiple color spaces
- **Clipboard Support**: Copy color values to clipboard
- **Settings Persistence**: Window position and preferences saved to `~/.config/picker/settings.toml`

## Usage

```bash
# Run the picker
picker

# Show help
picker --help
```

- Click anywhere to pick a color
- Press `Escape` to cancel
- In the editor, press `Enter` or click **Done** to confirm

## Building

```bash
cargo build --release
```

## Dependencies

- `eframe` / `egui` — GUI framework
- `libwayshot` — Wayland screen capture
- `arboard` — Clipboard access
- `palette` — Color space conversions

## License

This project is licensed under the GNU General Public License v3.0.
See [LICENSE](LICENSE) for details.
