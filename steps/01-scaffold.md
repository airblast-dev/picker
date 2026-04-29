# Step 1: Scaffold the Cargo Project

## Goal
Set up the Rust project structure with all required dependencies.

## Tasks
- [ ] Update `Cargo.toml` with all required crates:
  - `eframe = "0.29"`
  - `egui = "0.29"`
  - `palette = "0.7"`
  - `libwayshot = "0.3"`
  - `image = "0.25"`
  - `arboard = "3.4"`
  - `serde = { version = "1", features = ["derive"] }`
  - `toml = "0.8"`
  - `dirs = "5"`
- [ ] Create the `src/` file structure:
  - `main.rs`
  - `capture.rs`
  - `picker.rs`
  - `editor.rs`
  - `color.rs`
  - `settings.rs`
- [ ] Add module declarations to `main.rs`.
- [ ] Verify project compiles with `cargo check`.

## Deliverables
- `Cargo.toml` with dependencies
- Empty `src/*.rs` files with module declarations
- Successful `cargo check`
