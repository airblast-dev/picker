# Step 7: Wire Everything Together

## Goal
Connect all modules in `main.rs` with a clean state machine.

## Tasks
- [ ] Define `AppState` enum:
  ```rust
  enum AppState {
      Capturing,
      Picker { buffer: CaptureBuffer, cursor: Pos2 },
      Editor { color: AppColor },
  }
  ```
- [ ] Implement `eframe::App` for the main application struct:
  - `update()` dispatches to the correct UI based on `AppState`
  - Handle state transitions cleanly
- [ ] App lifecycle:
  1. On startup: `AppState::Capturing`
  2. When capture completes: transition to `Picker`
  3. On click in picker: transition to `Editor`
  4. On close in editor: save settings and exit
- [ ] Handle the fullscreen picker window:
  - Use `eframe::NativeOptions` with fullscreen, no decorations
  - On state change to `Editor`, close the picker and open a normal window
- [ ] Error handling:
  - If capture fails, show a simple error dialog and exit
  - Log errors to stderr

## Deliverables
- `src/main.rs` as the orchestrator
- Clean state transitions with no crashes
- `cargo build` succeeds
