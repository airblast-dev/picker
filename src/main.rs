mod capture;
mod color;
mod editor;
mod picker;
mod settings;

use editor::{EditorAction, EditorState};
use picker::{PickerAction, PickerState};
use settings::Settings;

enum AppState {
    Picker(PickerState),
    Editor(EditorState),
    Error(String),
}

struct PickerApp {
    state: AppState,
    settings: Settings,
}

impl PickerApp {
    fn new() -> Self {
        let settings = Settings::load().unwrap_or_default();
        match capture::capture_screen() {
            Ok(buffer) => {
                let picker_state = PickerState::new(buffer);
                Self {
                    state: AppState::Picker(picker_state),
                    settings,
                }
            }
            Err(e) => Self {
                state: AppState::Error(e.to_string()),
                settings,
            },
        }
    }
}

fn apply_editor_viewport(ctx: &egui::Context, settings: &Settings) {
    let size = settings.editor_window_size;
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(size.0, size.1)));
    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::Vec2::new(250.0, 300.0)));
    if let Some(pos) = settings.editor_window_pos {
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::Pos2::new(pos.0, pos.1)));
    }
}

impl eframe::App for PickerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match &mut self.state {
            AppState::Picker(picker) => {
                let action = picker.show(ctx);
                match action {
                    PickerAction::None => {}
                    PickerAction::Picked => {
                        let color = picker.picked_color();
                        let editor = EditorState::new(color, self.settings.default_color_space);
                        self.state = AppState::Editor(editor);

                        apply_editor_viewport(ctx, &self.settings);
                    }
                    PickerAction::Cancel => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
            AppState::Editor(editor) => {
                let action = editor.show(ctx);
                if action == EditorAction::Done {
                    let (pos, size) = ctx.input(|i| {
                        let outer = i.viewport().outer_rect;
                        let inner = i.viewport().inner_rect;
                        (outer.map(|r| r.min), inner.map(|r| r.size()))
                    });
                    self.settings.editor_window_pos = pos.map(|p| (p.x, p.y));
                    if let Some(s) = size {
                        self.settings.editor_window_size = (s.x, s.y);
                    }
                    let _ = self.settings.save();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            AppState::Error(msg) => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Picker Error");
                        ui.add_space(10.0);
                        ui.label(msg.as_str());
                        ui.add_space(10.0);
                        if ui.button("Close").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("picker — Wayland color picker");
        println!();
        println!("USAGE:");
        println!("    picker");
        println!();
        println!("Starts in fullscreen picker mode.");
        println!("Click to pick a color, Escape to cancel.");
        println!("In the editor, press Enter/Done to confirm, Escape to cancel.");
        println!();
        println!("Settings are saved to ~/.config/picker/settings.toml");
        std::process::exit(0);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_fullscreen(true)
            .with_decorations(false),
        ..Default::default()
    };

    eframe::run_native(
        "Color Picker",
        options,
        Box::new(|_cc| Ok(Box::new(PickerApp::new()))),
    )
}