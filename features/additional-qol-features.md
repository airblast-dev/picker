# Additional QOL Features

## Overview

A collection of smaller quality-of-life improvements that make the picker faster and more pleasant to use: color history, direct copy-to-clipboard mode, and enhanced keyboard navigation.

---

## Feature 1: Color History / Palette

### Motivation

Users often pick several related colors in a session (e.g., from a UI design). Remembering the last N picked colors avoids repeatedly opening the picker for similar shades.

### Design

- Every time a color is picked (regardless of whether the editor or direct-copy is used), its hex string is pushed to `settings.color_history`.
- The list is trimmed to `settings.max_history` (default 10).
- In the **editor**, render a horizontal row of clickable swatches below the copy buttons.
  - Swatch size: `24×24` px with `2` px spacing.
  - On hover: show a tooltip with the hex value.
  - On click: load that color into the editor (updates sliders, hex input, and swatch).
- In the **config window**, add a `Clear History` button that empties the list.

### Implementation Steps

1. **Add history fields to `Settings`** (already covered in `configuration-window.md`):
   ```rust
   pub color_history: Vec<String>,
   pub max_history: usize,
   ```

2. **Persist on pick** (`main.rs`):
   After `PickerAction::Picked` is handled, insert:
   ```rust
   let hex = color.to_hex();
   if !self.settings.color_history.contains(&hex) {
       self.settings.color_history.push(hex);
       if self.settings.color_history.len() > self.settings.max_history {
           self.settings.color_history.remove(0);
       }
       let _ = self.settings.save();
   }
   ```
   (Using `contains` avoids duplicates; oldest duplicates are not removed unless the list exceeds `max_history`.)

3. **Render swatches in editor** (`editor.rs`):
   After the copy buttons, add:
   ```rust
   if !history.is_empty() {
       ui.separator();
       ui.label("History:");
       ui.horizontal(|ui| {
           for hex in history.iter().rev() { // most recent first
               let color = AppColor::from_hex(hex).unwrap_or_default();
               let (r,g,b) = color.to_rgb_u8();
               let size = egui::Vec2::new(24.0, 24.0);
               let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
               ui.painter().rect_filled(rect, 2.0, egui::Color32::from_rgb(r,g,b));
               ui.painter().rect_stroke(rect, 2.0, egui::Stroke::new(1.0, ui.visuals().widgets.inactive.bg_color));
               if response.clicked() {
                   self.color = color;
                   self.update_cache();
                   self.sync_hex();
               }
               response.on_hover_text(hex);
           }
       });
   }
   ```

4. **Pass history into `EditorState`**:
   `EditorState::new` should accept `&[String]` (or clone the history from settings).

---

## Feature 2: Direct Copy Mode

### Motivation

Power users may want to skip the editor entirely and immediately copy the picked color to the system clipboard in their preferred format.

### Design

- Controlled by `Settings::direct_copy_format` (an `Option<CopyFormat>`).
- When `None`, current behavior is preserved: open the editor.
- When `Some(fmt)`:
  1. Sample the color.
  2. Format it according to `fmt`.
  3. Copy the string via `ctx.copy_text(...)`.
  4. Close the picker window immediately.

### Implementation Steps

1. **Define `CopyFormat`** (already covered in `configuration-window.md`):
   ```rust
   pub enum CopyFormat {
       Hex,
       CssRgb,
       CssHsl,
       Oklch,
   }
   ```

2. **Add formatting helper** (`color.rs`):
   ```rust
   impl AppColor {
       pub fn to_format(&self, fmt: CopyFormat) -> String {
           match fmt {
               CopyFormat::Hex => self.to_hex(),
               CopyFormat::CssRgb => self.to_css_rgb(),
               CopyFormat::CssHsl => self.to_css_hsl(),
               CopyFormat::Oklch => self.to_css_oklch(),
           }
       }
   }
   ```

3. **Branch in `main.rs` on pick**:
   Inside `PickerAction::Picked` handling:
   ```rust
   if let Some(fmt) = self.settings.direct_copy_format {
       let text = color.to_format(fmt);
       ctx.copy_text(text);
       // Also push to history
       ...
       ctx.send_viewport_cmd(egui::ViewportCommand::Close);
   } else {
       // Existing editor-spawning logic
   }
   ```

---

## Feature 3: Enhanced Keyboard Navigation

### Motivation

Using the mouse for fine-grained pixel selection is imprecise. Keyboard nudging with adjustable speed makes it much easier to land on the exact pixel.

### Design

- **Arrow Keys**: move cursor by **1 pixel**.
- **Shift + Arrow Keys**: move cursor by **10 pixels**.
- Applies to all sampling modes.

### Implementation Steps

1. **Modify `handle_input` in `picker.rs`**:
   Replace the hard-coded `1.0` increments with:
   ```rust
   let speed = if i.modifiers.shift { 10.0 } else { 1.0 };
   if i.key_pressed(egui::Key::ArrowLeft) { dx -= speed; }
   if i.key_pressed(egui::Key::ArrowRight) { dx += speed; }
   if i.key_pressed(egui::Key::ArrowUp) { dy -= speed; }
   if i.key_pressed(egui::Key::ArrowDown) { dy += speed; }
   ```

2. **Clamp cursor after nudge**:
   The existing `update_cursor` clamps to buffer bounds, so no extra work needed.

---

## Files to Modify

| File | Changes |
|---|---|
| `src/settings.rs` | Add `color_history`, `max_history`, `direct_copy_format`. |
| `src/color.rs` | Add `to_format` method + unit tests. |
| `src/editor.rs` | Accept and render `color_history` swatches; add `OpenSettings` action. |
| `src/main.rs` | Push to history on pick; branch to direct copy; handle `EditorAction::OpenSettings`. |
| `src/picker.rs` | Implement `Shift + Arrow` nudging. |

## Testing Checklist

- [ ] Picking a color appends it to history.
- [ ] History never exceeds `max_history`.
- [ ] Clicking a history swatch in the editor updates the color.
- [ ] Direct copy mode copies the correct string and closes the window.
- [ ] `Shift + Arrow` moves the cursor 10px; `Arrow` alone moves 1px.
- [ ] `cargo test` passes.
- [ ] `cargo clippy` reports zero warnings.
- [ ] `cargo fmt` produces no diff.

## Notes

- Color history is stored as hex strings for compactness and human readability in `settings.toml`.
- Direct copy mode still appends to history so users can review recent picks later in the editor if they switch modes.
- These features are intentionally kept simple (no undo, no persistent named palettes) to avoid scope creep.
