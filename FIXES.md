# Improvement Plan for `picker`

> Generated from codebase audit focusing on: Unit tests, Optimization, Refactoring, and Redundancy reduction.
> Scope includes critical bug fixes, architectural cleanups, and performance improvements.

---

## Current State Summary

- **Test coverage: 0%** — no `#[cfg(test)]` modules or dev-dependencies.
- **Critical bugs found** (affecting correctness):
  - Keyboard arrow keys silently overridden by mouse pointer.
  - Window position save reads `(0.0, 0.0)` instead of actual monitor-space coordinates.
  - `dirs::config_dir().unwrap()` panics if `$HOME` is unset.
  - Potential `clamp` panic on zero-sized capture buffer in debug builds.
- **Heavy redundancy**: `editor.rs` contains ~96 lines of duplicated slider boilerplate across 6 color spaces.
- **Per-frame allocations**: `picker.rs` recreates magnifier texture + `Vec<u8>` on every frame at 60 FPS.

---

## Phase 1: Critical Correctness & Robustness

*Fix foundational bugs before building on top.*

| File | Lines | Issue | Action |
|------|-------|-------|--------|
| `src/picker.rs` | 37–55 | Arrow keys silently overridden by mouse pointer | Only apply `latest_pos()` when pointer actually moved, or separate input modes. |
| `src/main.rs` | 69 | Window position save reads `screen_rect.min` which is always `(0.0, 0.0)` | Use `ctx.input(|i| i.viewport().outer_rect)` for real monitor-space coordinates. |
| `src/settings.rs` | 29 | `dirs::config_dir().unwrap()` panics | Replace `.unwrap()` with `?` or graceful fallback (e.g., return error or use `$PWD`). |
| `src/picker.rs` | 100–101 | Potential `clamp` panic if buffer width/height is zero | Guard with `saturating_sub` or early-return when dimensions are zero. |

---

## Phase 2: Refactoring & Redundancy Reduction

*Clean architecture to make testing and optimization easier.*

### 2A — `src/editor.rs`: Collapse 6 Slider Functions

**Current**: `show_rgb_sliders`, `show_hsl_sliders`, `show_hsv_sliders`, `show_oklch_sliders`, `show_lab_sliders`, `show_cmyk_sliders` (~96 lines of identical mechanical pattern).

**Target**: A declarative `SliderGroup` descriptor + single render function, or a small macro. Example approach:

```rust
const RGB_SLIDERS: &[(&str, f32, f32)] = &[("R", 0.0, 255.0), ("G", 0.0, 255.0), ("B", 0.0, 255.0)];
```

### 2B — `src/picker.rs`: Decompose `show()` Monolith

**Current**: 150-line method mixing input handling, texture management, pixel sampling, and 4 separate UI renders.

**Target**: Extract private methods:
- `handle_input(ctx) -> PickerAction`
- `update_cursor(i: &egui::InputState, pps: f32)`
- `ensure_bg_texture(ctx)`
- `render_background(ctx, screen_rect, pps)`
- `render_magnifier(ctx, screen_rect, pps)`
- `render_hex_label(ctx, pps)`
- `render_cursor_indicator(ctx, pps)`

### 2C — `src/color.rs`: Extract Duplicated Patterns

- **`normalize_hue(h: f32) -> f32`** — replaces 3 identical `is_nan` + `rem_euclid(360.0)` blocks in `to_hsl`, `to_hsv`, `to_oklch`.
- **`to_hex_without_hash(&self) -> String`** — replaces 2 identical `trim_start_matches('#').to_string()` call sites in `EditorState::new` and `sync_hex`.

### 2D — `src/editor.rs`: Deduplicate Copy Buttons

**Current**: 4 hardcoded buttons repeating `copy_to_clipboard(&self.color.to_xxx())`.

**Target**: Iterate over a constant array:

```rust
const COPY_ACTIONS: &[(&str, fn(&AppColor) -> String)] = &[
    ("Copy Hex", AppColor::to_hex),
    ("Copy CSS RGB", AppColor::to_css_rgb),
    ("Copy CSS HSL", AppColor::to_css_hsl),
    ("Copy OKLCH", AppColor::to_css_oklch),
];
```

### 2E — `src/main.rs`: Batch Viewport Commands

**Current**: 4 separate `ctx.send_viewport_cmd(...)` calls.

**Target**: Extract a helper like `apply_editor_viewport(ctx, &settings)` that sends all commands at once.

### 2F — `src/picker.rs`: Extract Cursor Clamping Helper

**Current**: Same clamp expression repeated for keyboard and mouse input.

**Target**: `set_cursor_clamped(x: f32, y: f32)` method on `PickerState`.

---

## Phase 3: Optimization

*Eliminate per-frame waste.*

| File | Lines | Issue | Action |
|------|-------|-------|--------|
| `src/picker.rs` | 97–118 | Magnifier `Vec` + texture recreated every frame | Cache `TextureHandle` in `PickerState`; only regenerate when cursor pixel changes. Also reuse the `Vec<u8>` buffer. |
| `src/picker.rs` | 138, 178–183 | Pixel sampled twice per pick (in `show()` and `picked_color()`) | Cache current `AppColor` in `PickerState` when cursor moves; `picked_color()` reads from cache. |
| `src/editor.rs` | 19–23 | `arboard::Clipboard` conflicts with Wayland event loop | Use `ctx.copy_text()` from egui's built-in clipboard support |
| `src/editor.rs` | 53, 62–63, 71–74, 116–127 | Redundant color conversions per frame | Cache hex string and RGB components in `EditorState`; update only when `self.color` changes. |
| `src/picker.rs` | 91–93 | Magic numbers for magnifier size/zoom | Extract named constants (`MAGNIFIER_SIZE_PX`, `MAGNIFIER_ZOOM_FACTOR`). |

---

## Phase 4: Unit Tests

*Highest ROI modules first.*

### Priority: High — `src/color.rs`

Pure mathematical logic with zero external dependencies. Target **>90% coverage**.

| Function | What to test |
|----------|--------------|
| `sanitize()` | NaN → `0.0`; non-NaN passes through |
| `clamp_inner()` | Out-of-range components clamped; NaN components become `0.0` |
| `from_rgb` / `to_rgb_u8` / `to_rgb_f32` | Round-trip identity |
| `from_hex` / `to_hex` | Round-trip for `#FF00AA`, `#ff00aa`; rejection of malformed strings (`#GGG`, `#FFF`, `FF00AAB`) |
| `from_hsl` / `to_hsl` | Round-trip; NaN hue for achromatic colors (white, black, gray) |
| `from_hsv` / `to_hsv` | Same round-trip and NaN-hue edge cases |
| `from_oklch` / `to_oklch` | NaN hue handling; clamping of L and C |
| `from_lab` / `to_lab` | Round-trip |
| `from_cmyk` / `to_cmyk` | Pure black (`k=1.0`) edge case; round-trip for arbitrary colors |
| `to_css_*` | Verify exact output strings |

**Dev-dependencies to add**: `approx` (for float assertions).

### Priority: Medium — `src/capture.rs`

| Function | What to test |
|----------|--------------|
| `CaptureBuffer::get_pixel()` | Out-of-bounds returns `[0, 0, 0, 255]`; in-bounds returns correct `[R, G, B, A]` |
| `CaptureBuffer::to_egui_color_image()` | Dimensions match `width`/`height`; pixel data preserved |

Consider changing `get_pixel` to return `Option<[u8; 4]>` instead of a magic value.

### Priority: Medium — `src/settings.rs`

| Function | What to test |
|----------|--------------|
| `Settings::default()` | All fields match expected defaults |
| `Settings::load()` / `save()` | Round-trip in a temporary directory |
| `Settings::load()` | Graceful fallback when file is missing or corrupt |

**Required refactor first**: Add `load_from(path: &Path)` / `save_to(&self, path: &Path)` so tests don't write to the developer's actual `~/.config/`.

**Dev-dependencies to add**: `tempfile`.

### Priority: Low — `src/editor.rs`, `src/picker.rs`

These are UI-heavy and tightly coupled to `egui`. After Phase 2 refactoring, the extracted pure helpers (cursor clamping, hex sync) become testable.

---

## Phase 5: Architectural Improvements (Optional)

*Nice-to-haves that improve long-term maintainability.*

| File | Issue | Action |
|------|-------|--------|
| `src/capture.rs` | Hardcoded `WayshotConnection`, no trait abstraction | Introduce `trait ScreenCapture` and `struct WayshotCapture` so callers can inject mocks |
| `src/color.rs` | `pub inner: Srgb<f32>` breaks encapsulation | Make field `pub(crate)` or private; expose only conversion methods |
| `src/editor.rs` | `copy_to_clipboard` fails silently | Switched to `ctx.copy_text()` which is handled by egui/Wayland integration |
| `src/main.rs` | Manual CLI parsing | Adopt `clap` (derive feature) for robust, self-documenting CLI handling |
| `src/picker.rs` | `take_buffer` is `#[allow(dead_code)]` | Remove dead code or document why it is retained |
| `src/color.rs` | `to_hex_alpha` is `#[allow(dead_code)]` | Either consume it in the UI or delete it |
| `Cargo.toml` | `image` dependency potentially unused | Verify if any `image` types are named directly; remove if redundant |

---

## Execution Order Recommendation

1. **Phase 1** — Fix bugs so the app is stable.
2. **Phase 2A + 2B** — Refactor the two largest modules (`editor.rs`, `picker.rs`).
3. **Phase 3** — Optimize the now-clean `picker.rs` and `editor.rs`.
4. **Phase 4** — Add tests to the now-extractable pure logic.
5. **Phase 5** — Architectural polish.

This ordering ensures we don't write tests against buggy or soon-to-be-refactored code.

---

## Files to Modify

- `Cargo.toml` — add dev-dependencies (`approx`, `tempfile`, optionally `clap`)
- `src/main.rs` — bug fixes, viewport batching, dependency injection for testability
- `src/picker.rs` — bug fixes, decomposition, optimization, constants extraction
- `src/editor.rs` — slider refactor, deduplication, clipboard caching
- `src/color.rs` — helper extractions, comprehensive unit tests
- `src/capture.rs` — unit tests, consider `Option` return type for `get_pixel`
- `src/settings.rs` — panic fix, injectable paths, unit tests

---

## New Dependencies

```toml
[dev-dependencies]
approx = "0.5"
tempfile = "3"
```

Optional:
```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

---

*End of plan.*
