mod capture;
mod color;
mod editor;
mod picker;
mod settings;

use color::AppColor;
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
    fn new_picker() -> Self {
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

    fn new_editor(color: AppColor) -> Self {
        let settings = Settings::load().unwrap_or_default();
        let editor = EditorState::new(color, settings.default_color_space);
        Self {
            state: AppState::Editor(editor),
            settings,
        }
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
                        let hex = color.to_hex_without_hash();

                        let exe = match std::env::current_exe() {
                            Ok(e) => e,
                            Err(_) => {
                                eprintln!("Failed to get executable path, falling back to in-app editor");
                                let editor = EditorState::new(color, self.settings.default_color_space);
                                self.state = AppState::Editor(editor);
                                return;
                            }
                        };

                        match std::process::Command::new(&exe)
                            .arg("--color")
                            .arg(&hex)
                            .spawn()
                        {
                            Ok(_) => {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(_) => {
                                let editor = EditorState::new(color, self.settings.default_color_space);
                                self.state = AppState::Editor(editor);
                                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
                                ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::Vec2::new(250.0, 300.0)));
                                let size = self.settings.editor_window_size;
                                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(size.0, size.1)));
                            }
                        }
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
        println!("    picker              Start in picker mode (default)");
        println!("    picker --color HEX  Start in editor mode with the given hex color");
        println!();
        println!("OPTIONS:");
        println!("    --color HEX         Open editor directly with the specified color (e.g. FF0080)");
        println!("    -h, --help          Show this help message");
        println!();
        println!("In picker mode, click to pick a color, Escape to cancel.");
        println!("In the editor, press Enter/Done to confirm, Escape to cancel.");
        println!();
        println!("Settings are saved to ~/.config/picker/settings.toml");
        println!();
        println!("To make the editor float on tiling compositors, add a window rule:");
        println!("  Hyprland: windowrulev2 = float, class:^picker$");
        println!("  Sway:     for_window [app_id=\"picker\"] floating enable");
        std::process::exit(0);
    }

    if let Some(color_idx) = args.iter().position(|a| a == "--color") {
        let hex = args.get(color_idx + 1).cloned().unwrap_or_default();
        let color = AppColor::from_hex(&hex).unwrap_or_else(|| AppColor::from_rgb(0, 0, 0));
        let settings = Settings::load().unwrap_or_default();
        let size = settings.editor_window_size;

        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([size.0, size.1])
                .with_min_inner_size([250.0, 300.0])
                .with_resizable(true)
                .with_decorations(true)
                .with_app_id("picker"),
            ..Default::default()
        };

        return eframe::run_native(
            "Color Picker",
            options,
            Box::new(move |_cc| Ok(Box::new(PickerApp::new_editor(color)))),
        );
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_fullscreen(true)
            .with_decorations(false)
            .with_app_id("picker"),
        ..Default::default()
    };

    eframe::run_native(
        "Color Picker",
        options,
        Box::new(|_cc| Ok(Box::new(PickerApp::new_picker()))),
    )
}