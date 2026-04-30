# Picker — Agent Notes

## Build & Verify

```
cargo build
cargo test                  # 46 tests, all inline #[cfg(test)] modules
cargo clippy -- -D warnings # warnings treated as errors
cargo fmt -- --check
```

Run `cargo clippy -- -D warnings` (not just `cargo clippy`) — the `-D warnings` flag is required.

## Architecture

Single-crate Rust binary (edition 2024). Wayland-only color picker.

**App state machine** (in `main.rs`): `Picker → Editor → Config → Editor`. Each state is a separate module with a `show()` method returning an action enum.

| Module | Role |
|---|---|
| `main.rs` | `eframe::App` impl, state machine dispatch, CLI via `clap` |
| `picker.rs` | Fullscreen screen capture overlay, magnifier, sampling modes |
| `editor.rs` | Color editor with sliders across 6 color spaces, copy buttons |
| `config.rs` | Settings UI (theme, accent, magnifier, sampling, direct copy) |
| `color.rs` | `AppColor` type wrapping `palette::Srgb`, all color space conversions |
| `color_blind.rs` | Color blindness simulation (Viénot matrices) |
| `capture.rs` | `CaptureBuffer` wrapping `libwayshot` |
| `settings.rs` | Settings persistence at `~/.config/picker/settings.toml` |
| `style.rs` | Shared egui styling constants (`card_frame`, `accent_button`) |
| `daemon.rs` | Unix socket daemon (`--daemon`, `--pick-remote`, `--ping`) |

## Testing Quirks

- No `tests/` directory — all tests are `#[cfg(test)] mod tests` inline in source files.
- `capture.rs` tests use a synthetic `CaptureBuffer`; `capture_screen()` requires a running Wayland compositor and will fail headless.
- Settings tests use `load_from(path)` / `save_to(path)` with `tempfile::tempdir()` — never write to real config.
- `approx` crate for float assertions in color round-trip tests.

## Wayland Dependency

`libwayshot` requires a running Wayland compositor. The app cannot start in headless/X11 environments. Capture-related code cannot be manually tested without Wayland.

## Reference Docs

- `FIXES.md` — improvement plan (phased: bugs → refactor → optimize → test → arch)
- `PROGRESS.md` — feature implementation checklist (all stages complete)
- `features/` — feature specs (configuration window, area sampling, QOL features)
