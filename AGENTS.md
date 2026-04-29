# Picker — Agent Notes

Wayland color picker (Rust + eframe/egui). Single binary, no sub-crates.

## Commands

- **Build**: `cargo build --release`
- **Test**: `cargo test` (35 tests; pure unit tests only, no Wayland compositor needed)
- **Lint**: `cargo clippy` — currently 15 warnings (all `wrong_self_convention` on `to_*` methods taking `&self` on `Copy` types; safe to ignore)
- **Format**: `cargo fmt` — codebase has uncommitted formatting drift

## Architecture

`src/main.rs` drives a state machine: `AppState::Picker → Editor | Error → close`.

| Module | Role |
|---|---|
| `main.rs` | App entry, `eframe::App` impl, state transitions |
| `picker.rs` | Fullscreen color picker — captures screen, shows magnifier, returns picked color |
| `editor.rs` | Color editor — sliders across 6 color spaces, copy buttons, hex input |
| `color.rs` | `AppColor` (wraps `palette::Srgb<f32>`) + `ColorSpace` enum; all conversions |
| `capture.rs` | Wayland screen capture via `libwayshot`; `CaptureBuffer` + `get_pixel` |
| `settings.rs` | TOML persistence at `~/.config/picker/settings.toml`; `load_from`/`save_to` for testable I/O |

## Key Conventions

- **`AppColor` is `Copy`** — methods use `&self` despite being `Copy` (clippy warns; deliberate for API consistency with `palette` crate).
- **Color spaces use mixed scales**: HSL/HSV hue 0–360, S/L/V 0–100; OKLCH L 0–1, C 0–0.4, H 0–360; CMYK all 0–100.
- **CMYK round-trips are inherently lossy** — same RGB can map to multiple CMYK values. Tests verify RGB stability instead.
- **Slider rendering** uses declarative `SliderSpec` + `show_slider_group()` — add new color spaces there.
- **`CaptureBuffer::get_pixel`** returns `[0,0,0,255]` (opaque black) for out-of-bounds; not an error.
- **`normalize_hue()`** converts NaN to 0.0 and wraps via `rem_euclid(360.0)` — achromatic colors produce NaN hues from `palette`.

## Testing Gotchas

- `settings` tests use `load_from`/`save_to` with `tempfile::tempdir()` to avoid writing to real config.
- `capture` module cannot be tested without a running Wayland compositor; only `CaptureBuffer` methods are unit-tested.
- `approx::assert_relative_eq!` is used for float comparisons (dev-dep `approx`).