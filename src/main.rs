mod capture;
mod color;
mod editor;
mod picker;
mod settings;

use clap::Parser;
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
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        match &mut self.state {
            AppState::Picker(picker) => {
                let action = picker.show(ui.ctx());
                match action {
                    PickerAction::None => {}
                    PickerAction::Picked => {
                        let color = picker.picked_color();
                        let hex = color.to_hex_without_hash();

                        let exe = match std::env::current_exe() {
                            Ok(e) => e,
                            Err(_) => {
                                eprintln!(
                                    "Failed to get executable path, falling back to in-app editor"
                                );
                                let editor =
                                    EditorState::new(color, self.settings.default_color_space);
                                self.state = AppState::Editor(editor);
                                return;
                            }
                        };

                        match std::process::Command::new(&exe).arg("-c").arg(&hex).spawn() {
                            Ok(_) => {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(_) => {
                                let editor =
                                    EditorState::new(color, self.settings.default_color_space);
                                self.state = AppState::Editor(editor);
                                ui.ctx()
                                    .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                                ui.ctx()
                                    .send_viewport_cmd(egui::ViewportCommand::Decorations(true));
                                ui.ctx()
                                    .send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                                ui.ctx()
                                    .send_viewport_cmd(egui::ViewportCommand::MinInnerSize(
                                        egui::Vec2::new(250.0, 300.0),
                                    ));
                                let size = self.settings.editor_window_size;
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(
                                    egui::Vec2::new(size.0, size.1),
                                ));
                            }
                        }
                    }
                    PickerAction::Cancel => {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
            AppState::Editor(editor) => {
                let action = editor.show(ui);
                if action == EditorAction::Done {
                    let (pos, size) = ui.ctx().input(|i| {
                        let outer = i.viewport().outer_rect;
                        let inner = i.viewport().inner_rect;
                        (outer.map(|r| r.min), inner.map(|r| r.size()))
                    });
                    self.settings.editor_window_pos = pos.map(|p| (p.x, p.y));
                    if let Some(s) = size {
                        self.settings.editor_window_size = (s.x, s.y);
                    }
                    let _ = self.settings.save();
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            AppState::Error(msg) => {
                egui::CentralPanel::default().show_inside(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Picker Error");
                        ui.add_space(10.0);
                        ui.label(msg.as_str());
                        ui.add_space(10.0);
                        if ui.button("Close").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
            }
        }
    }
}

#[derive(clap::Parser)]
#[command(
    name = "picker",
    about = "Wayland color picker",
    after_help = "In picker mode, click to pick a color, Escape to cancel.\n\
                  In the editor, press Enter/Done to confirm, Escape to cancel.\n\n\
                  Settings are saved to ~/.config/picker/settings.toml\n\n\
                  To make the editor float on tiling compositors, add a window rule:\n\
                    Hyprland: windowrulev2 = float, class:^picker$\n\
                    Sway:     for_window [app_id=\"picker\"] floating enable"
)]
struct Cli {
    /// Open editor directly with the specified hex color (e.g. FF0080)
    #[arg(short, long)]
    color: Option<String>,
}

fn main() -> eframe::Result<()> {
    let cli = Cli::parse();

    if let Some(hex) = cli.color {
        let color = AppColor::from_hex(&hex).unwrap_or_else(|| {
            eprintln!("Warning: invalid hex color '{hex}', defaulting to black");
            AppColor::from_rgb(0, 0, 0)
        });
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
