# Step 6: Implement Editor Mode

## Goal
Build the post-pick editor window with tabbed color space controls.

## Tasks
- [ ] In `editor.rs`, create the editor UI:
  - Large color swatch at the top
  - Hex input field with copy button
  - Tabbed interface for color spaces: RGB, HSL, HSV, OKLCH, LAB, CMYK
- [ ] For each color space tab:
  - **Sliders** for each component with live preview
  - **Numeric input fields** (drag values or type directly)
  - All controls bidirectionally bound to the canonical `AppColor`
- [ ] Copy buttons:
  - "Copy Hex"
  - "Copy CSS RGB"
  - "Copy CSS HSL"
  - "Copy OKLCH"
  - Use `arboard` to copy to system clipboard
- [ ] Window management:
  - Load saved position/size from `Settings`
  - Save position/size on close
  - Pressing `Enter` or clicking "Done" copies the preferred format and exits

## Key Considerations
- When the user types an invalid hex, show an error state but don't crash.
- Slider ranges must match the color space definitions (e.g., OKLCH C is 0-0.4).
- The swatch should update in real-time as any slider moves.

## Deliverables
- `src/editor.rs` with full tabbed editor
- Clipboard integration
- Persistent window geometry
