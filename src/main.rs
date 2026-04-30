mod capture;
mod color;
mod config;
mod daemon;
mod editor;
mod picker;
mod settings;
mod style;

use clap::Parser;
use color::AppColor;
use config::{ConfigAction, ConfigState};
use editor::{EditorAction, EditorState};
use picker::{PickerAction, PickerState};
use settings::{Settings, Theme};

enum AppState {
    Picker(PickerState),
    Editor(EditorState),
    Config(ConfigState),
    Error(String),
}

struct PickerApp {
    state: AppState,
    settings: Settings,
    editor_color: Option<AppColor>,
    pick_output: bool,
}

fn setup_visuals(ctx: &egui::Context, theme: Theme) {
    let mut visuals = match theme {
        Theme::Dark => egui::Visuals::dark(),
        Theme::Light => egui::Visuals::light(),
        Theme::System => egui::Visuals::dark(),
    };
    visuals.window_corner_radius = egui::CornerRadius::same(style::CARD_ROUNDING);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [3, 3],
        blur: 12,
        spread: 4,
        color: egui::Color32::from_black_alpha(50),
    };
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(style::BUTTON_ROUNDING);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(style::BUTTON_ROUNDING);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(style::BUTTON_ROUNDING);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.global_style()).clone();
    style.spacing.item_spacing = egui::Vec2::new(8.0, 6.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::monospace(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::monospace(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::monospace(18.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::monospace(10.0));
    ctx.set_global_style(style);
}

fn apply_accent_color(ctx: &egui::Context, accent_color: Option<(u8, u8, u8)>) {
    if let Some((r, g, b)) = accent_color {
        let mut visuals = ctx.global_style().visuals.clone();
        let c = egui::Color32::from_rgb(r, g, b);
        visuals.selection.bg_fill = c;
        visuals.hyperlink_color = c;
        visuals.widgets.active.bg_fill = c;
        visuals.widgets.hovered.bg_fill = adjust_alpha(c, 0.5);
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        ctx.set_visuals(visuals);
    }
}

fn adjust_alpha(color: egui::Color32, alpha: f32) -> egui::Color32 {
    let a = (alpha * 255.0).round() as u8;
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

impl PickerApp {
    fn new_editor(color: AppColor) -> Self {
        let settings = Settings::load().unwrap_or_default();
        let editor = EditorState::new(
            color,
            settings.default_color_space,
            settings.color_history.clone(),
        );
        Self {
            state: AppState::Editor(editor),
            settings,
            editor_color: Some(color),
            pick_output: false,
        }
    }
}

impl eframe::App for PickerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        setup_visuals(ui.ctx(), self.settings.theme);
        apply_accent_color(ui.ctx(), self.settings.accent_color);

        match &mut self.state {
            AppState::Picker(picker) => {
                let action = picker.show(ui.ctx());
                match action {
                    PickerAction::None => {}
                    PickerAction::Picked => {
                        let color = picker.picked_color();
                        let hex = color.to_hex_without_hash();

                        // Push to color history
                        let hex_with_hash = color.to_hex();
                        if !self.settings.color_history.contains(&hex_with_hash) {
                            self.settings.color_history.push(hex_with_hash);
                            if self.settings.color_history.len() > self.settings.max_history {
                                self.settings.color_history.remove(0);
                            }
                            let _ = self.settings.save();
                        }

                        // pick-output mode: print hex to stdout and exit
                        if self.pick_output {
                            println!("{hex}");
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                            return;
                        }

                        // Direct copy mode
                        if let Some(fmt) = self.settings.direct_copy_format {
                            let text = color.to_format(fmt);
                            ui.ctx().copy_text(text);
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                            return;
                        }

                        // Normal mode: spawn editor
                        let exe = match std::env::current_exe() {
                            Ok(e) => e,
                            Err(_) => {
                                eprintln!(
                                    "Failed to get executable path, falling back to in-app editor"
                                );
                                let editor = EditorState::new(
                                    color,
                                    self.settings.default_color_space,
                                    self.settings.color_history.clone(),
                                );
                                self.state = AppState::Editor(editor);
                                self.editor_color = Some(color);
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
                                return;
                            }
                        };

                        match std::process::Command::new(&exe).arg("-c").arg(&hex).spawn() {
                            Ok(_) => {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(_) => {
                                let editor = EditorState::new(
                                    color,
                                    self.settings.default_color_space,
                                    self.settings.color_history.clone(),
                                );
                                self.state = AppState::Editor(editor);
                                self.editor_color = Some(color);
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
                match action {
                    EditorAction::Done => {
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
                    EditorAction::OpenSettings => {
                        self.editor_color = Some(editor.color());
                        let config = ConfigState::new(self.settings.clone());
                        self.state = AppState::Config(config);
                    }
                    EditorAction::None => {}
                }
            }
            AppState::Config(_) => {
                // Take ownership of ConfigState to allow consuming it
                let config =
                    match std::mem::replace(&mut self.state, AppState::Error(String::new())) {
                        AppState::Config(c) => c,
                        _ => unreachable!(),
                    };
                let mut config = config;
                let action = config.show(ui);
                match action {
                    ConfigAction::Save => {
                        self.settings = config.into_settings();
                        let _ = self.settings.save();
                        let color = self
                            .editor_color
                            .unwrap_or_else(|| AppColor::from_rgb(0, 0, 0));
                        let editor = EditorState::new(
                            color,
                            self.settings.default_color_space,
                            self.settings.color_history.clone(),
                        );
                        self.state = AppState::Editor(editor);
                    }
                    ConfigAction::Cancel => {
                        let _ = config.into_settings();
                        let color = self
                            .editor_color
                            .unwrap_or_else(|| AppColor::from_rgb(0, 0, 0));
                        let editor = EditorState::new(
                            color,
                            self.settings.default_color_space,
                            self.settings.color_history.clone(),
                        );
                        self.state = AppState::Editor(editor);
                    }
                    ConfigAction::None => {
                        self.state = AppState::Config(config);
                    }
                }
            }
            AppState::Error(msg) => {
                egui::CentralPanel::default().show_inside(ui, |ui| {
                    style::card_frame(ui).show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(8.0);
                            ui.heading(egui::RichText::new("Picker Error").monospace().strong());
                            ui.add_space(10.0);
                            ui.label(egui::RichText::new(msg.as_str()).monospace());
                            ui.add_space(10.0);
                            if style::accent_button(
                                ui,
                                "Close",
                                style::accent_color_or(
                                    ui.ctx(),
                                    egui::Color32::from_rgb(200, 60, 60),
                                ),
                            ) {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            ui.add_space(4.0);
                        });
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
    after_help = "In picker mode, click or Enter to pick a color, Escape to cancel.\n\
                  In the editor, press Enter/Done to confirm, Escape to cancel.\n\n\
                  Settings are saved to ~/.config/picker/settings.toml\n\n\
                  To make the editor float on tiling compositors, add a window rule:\n\
                    Hyprland: windowrulev2 = float, class:^picker$\n\
                    Sway:     for_window [app_id=\"picker\"] floating enable\n\n\
                  Daemon mode:\n\
                    picker --daemon              Start the daemon (listens on a Unix socket)\n\
                    picker --pick-remote         Trigger a pick via the running daemon\n\
                    picker --ping                Check if the daemon is running\n\n\
                  Compositor keybind examples:\n\
                    Sway:     bindsym $mod+c exec picker --pick-remote\n\
                    Hyprland: bind = SUPER, c, exec, picker --pick-remote"
)]
struct Cli {
    /// Open editor directly with the specified hex color (e.g. FF0080)
    #[arg(short, long)]
    color: Option<String>,

    /// Start as a daemon, listening for pick requests on a Unix socket
    #[arg(long)]
    daemon: bool,

    /// Trigger a pick via a running daemon and print the hex color to stdout
    #[arg(long)]
    pick_remote: bool,

    /// Check if the daemon is running
    #[arg(long)]
    ping: bool,

    /// Run picker and print hex result to stdout (used internally by daemon)
    #[arg(long, hide = true)]
    pick_output: bool,
}

fn main() -> eframe::Result<()> {
    let cli = Cli::parse();

    if cli.daemon {
        match daemon::run_daemon() {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("picker daemon error: {e}");
                std::process::exit(1);
            }
        }
    }

    if cli.ping {
        let socket = daemon::socket_path();
        match daemon::send_ping(&socket) {
            Ok(()) => {
                println!("daemon is running");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("daemon not reachable: {e}");
                std::process::exit(1);
            }
        }
    }

    if cli.pick_remote {
        let socket = daemon::socket_path();
        match daemon::send_pick(&socket) {
            Ok(hex) => {
                println!("{hex}");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("pick failed: {e}");
                std::process::exit(1);
            }
        }
    }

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

    let pick_output = cli.pick_output;

    match capture::capture_screen() {
        Ok(buffer) => {
            let settings = Settings::load().unwrap_or_default();
            let picker_state = PickerState::new(
                buffer,
                settings.sampling_mode,
                settings.sample_radius,
                settings.magnifier_zoom,
                settings.magnifier_size,
            );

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
                Box::new(move |_cc| {
                    Ok(Box::new(PickerApp {
                        state: AppState::Picker(picker_state),
                        settings,
                        editor_color: None,
                        pick_output,
                    }))
                }),
            )
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
