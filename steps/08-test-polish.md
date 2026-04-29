# Step 8: Test, Iterate, and Polish

## Goal
Ensure the application works correctly on a real wlroots compositor and fix any issues.

## Tasks
- [ ] Test on actual Wayland compositor (Sway, Hyprland, etc.):
  - Verify screen capture works
  - Verify frozen image displays correctly
  - Verify pixel sampling accuracy
- [ ] Test color accuracy:
  - Pick known colors and verify the hex/RGB values match
  - Test round-trip conversions in the editor
- [ ] Test magnifier:
  - Verify it shows the correct region
  - Verify crosshair aligns with sampled pixel
- [ ] Test nudging:
  - Arrow keys should move selection by exactly 1 pixel
  - Verify magnifier updates correctly
- [ ] Test clipboard:
  - Copy various formats and paste them elsewhere
- [ ] Test persistence:
  - Close editor, reopen, verify window position/size remembered
- [ ] Polish:
  - Add keyboard shortcuts (Escape to cancel, Enter to confirm)
  - Ensure the teardrop/crosshair indicator is visible on all backgrounds
  - Add a simple `--help` flag explaining usage
  - Update `.gitignore` for Rust build artifacts

## Deliverables
- Bug-free, polished application
- Updated `README.md` with usage instructions
- Final `cargo build --release` artifact
