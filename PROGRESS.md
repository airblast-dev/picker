# Picker Feature Implementation Progress

## Overview
Implementing 3 feature specs from `features/`:
1. **Configuration Window** — Settings UI, theme, accent color, magnifier config, direct copy, history
2. **Area Average Sampling** — SamplingMode (SinglePixel, Radius, Rectangle, MultiPixel), HUD, keyboard nudging
3. **Additional QOL Features** — Color history, direct copy mode, enhanced keyboard navigation

## Stages

- [x] **Stage 1**: Expand `Settings` struct with all new fields, enums (`Theme`, `CopyFormat`, `SamplingMode`), defaults, and tests
- [x] **Stage 2**: Add `CaptureBuffer::average_rect` and `average_pixels` with unit tests
- [x] **Stage 3**: Add `CopyFormat` enum and `AppColor::to_format` in `color.rs`
- [x] **Stage 4**: Implement `SamplingMode`, HUD, rectangle/multipixel modes, enhanced nudging in `picker.rs`
- [x] **Stage 5**: Create `config.rs` with `ConfigState`/`ConfigAction` and full settings UI
- [x] **Stage 6**: Update `editor.rs` with color history swatches and `OpenSettings` action
- [x] **Stage 7**: Update `main.rs` with `AppState::Config`, direct copy, theme setup, history persistence
- [x] **Stage 8**: Run `cargo test`, `cargo clippy`, `cargo fmt` — all pass

## Bug Fixes (from code review)

- [x] **P0**: Fixed `sample_color_at_cursor()` overwriting averaged colors on `PickerAction::Picked` — now guarded with `if action != PickerAction::Picked`
- [x] **P0**: Fixed `average_pixels()` counting out-of-bounds coordinates as opaque black instead of skipping them — added bounds check
- [x] **P1**: Added `#[serde(default)]` to `Settings` struct for forward-compatible config migration
- [x] **P1**: System theme detection — eframe 0.34 lacks `system_theme` on `IntegrationInfo`, so `Theme::System` defaults to dark (noted as limitation)

## Verification

- `cargo test` — 46 tests pass
- `cargo clippy -- -D warnings` — zero warnings
- `cargo fmt -- --check` — no diff