use crate::color::AppColor;
use crate::settings::{CopyFormat, SamplingMode, Settings, Theme};
use crate::style;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigAction {
    None,
    Save,
    Cancel,
}

pub struct ConfigState {
    settings: Settings,
    accent_hex_input: String,
}

impl ConfigState {
    pub fn new(settings: Settings) -> Self {
        let accent_hex_input = settings
            .accent_color
            .map(|(r, g, b)| format!("{:02X}{:02X}{:02X}", r, g, b))
            .unwrap_or_default();
        Self {
            settings,
            accent_hex_input,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> ConfigAction {
        let mut action = ConfigAction::None;

        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.heading(egui::RichText::new("Settings").monospace().strong());
                    ui.add_space(8.0);

                    style::card_frame(ui).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.collapsing(egui::RichText::new("Appearance").monospace(), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Theme:").monospace());
                                let theme_variants = ["System", "Dark", "Light"];
                                let current_idx = match self.settings.theme {
                                    Theme::System => 0,
                                    Theme::Dark => 1,
                                    Theme::Light => 2,
                                };
                                egui::ComboBox::from_id_salt("theme_combo")
                                    .selected_text(theme_variants[current_idx])
                                    .show_ui(ui, |ui| {
                                        for (i, label) in theme_variants.iter().enumerate() {
                                            let value = match i {
                                                0 => Theme::System,
                                                1 => Theme::Dark,
                                                _ => Theme::Light,
                                            };
                                            if ui
                                                .selectable_label(current_idx == i, *label)
                                                .clicked()
                                            {
                                                self.settings.theme = value;
                                            }
                                        }
                                    });
                            });

                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Accent Color:").monospace());
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut self.accent_hex_input)
                                        .desired_width(80.0)
                                        .font(egui::TextStyle::Monospace),
                                );
                                if response.changed() {
                                    if self.accent_hex_input.is_empty() {
                                        self.settings.accent_color = None;
                                    } else if let Some(color) =
                                        AppColor::from_hex(&self.accent_hex_input)
                                    {
                                        let (r, g, b) = color.to_rgb_u8();
                                        self.settings.accent_color = Some((r, g, b));
                                    }
                                }
                                if let Some((r, g, b)) = self.settings.accent_color {
                                    let response = style::color_swatch(
                                        ui,
                                        egui::Color32::from_rgb(r, g, b),
                                        20.0,
                                        3,
                                    );
                                    response.on_hover_text(format!("#{:02X}{:02X}{:02X}", r, g, b));
                                }
                            });
                        });
                    });

                    ui.add_space(4.0);

                    style::card_frame(ui).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.collapsing(egui::RichText::new("Picker").monospace(), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Mode:").monospace());
                                let mode_variants =
                                    ["Single Pixel", "Radius", "Rectangle", "Multi-Pixel"];
                                let current_idx = match self.settings.sampling_mode {
                                    SamplingMode::SinglePixel => 0,
                                    SamplingMode::Radius => 1,
                                    SamplingMode::Rectangle => 2,
                                    SamplingMode::MultiPixel => 3,
                                };
                                egui::ComboBox::from_id_salt("sampling_mode_combo")
                                    .selected_text(mode_variants[current_idx])
                                    .show_ui(ui, |ui| {
                                        for (i, label) in mode_variants.iter().enumerate() {
                                            let value = match i {
                                                0 => SamplingMode::SinglePixel,
                                                1 => SamplingMode::Radius,
                                                2 => SamplingMode::Rectangle,
                                                _ => SamplingMode::MultiPixel,
                                            };
                                            if ui
                                                .selectable_label(current_idx == i, *label)
                                                .clicked()
                                            {
                                                self.settings.sampling_mode = value;
                                            }
                                        }
                                    });
                            });

                            if matches!(self.settings.sampling_mode, SamplingMode::Radius) {
                                ui.add(
                                    egui::Slider::new(&mut self.settings.sample_radius, 1..=20)
                                        .text("Sample Radius"),
                                );
                            }

                            ui.add(
                                egui::Slider::new(&mut self.settings.magnifier_zoom, 2.0..=20.0)
                                    .text("Magnifier Zoom"),
                            );

                            let mut size = self.settings.magnifier_size;
                            if size.is_multiple_of(2) {
                                size += 1;
                            }
                            ui.add(egui::Slider::new(&mut size, 5..=51).text("Magnifier Size"));
                            if size.is_multiple_of(2) {
                                size += 1;
                            }
                            self.settings.magnifier_size = size;
                        });
                    });

                    ui.add_space(4.0);

                    style::card_frame(ui).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.collapsing(egui::RichText::new("Behavior").monospace(), |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("After Picking:").monospace());
                                let after_variants = [
                                    "Open editor",
                                    "Copy Hex, close",
                                    "Copy CSS RGB, close",
                                    "Copy CSS HSL, close",
                                    "Copy OKLCH, close",
                                ];
                                let current_idx = match self.settings.direct_copy_format {
                                    None => 0,
                                    Some(CopyFormat::Hex) => 1,
                                    Some(CopyFormat::CssRgb) => 2,
                                    Some(CopyFormat::CssHsl) => 3,
                                    Some(CopyFormat::Oklch) => 4,
                                };
                                egui::ComboBox::from_id_salt("after_pick_combo")
                                    .selected_text(after_variants[current_idx])
                                    .show_ui(ui, |ui| {
                                        for (i, label) in after_variants.iter().enumerate() {
                                            let value = match i {
                                                0 => None,
                                                1 => Some(CopyFormat::Hex),
                                                2 => Some(CopyFormat::CssRgb),
                                                3 => Some(CopyFormat::CssHsl),
                                                _ => Some(CopyFormat::Oklch),
                                            };
                                            if ui
                                                .selectable_label(current_idx == i, *label)
                                                .clicked()
                                            {
                                                self.settings.direct_copy_format = value;
                                            }
                                        }
                                    });
                            });

                            ui.add(
                                egui::Slider::new(&mut self.settings.max_history, 0..=50)
                                    .text("Max History"),
                            );

                            ui.checkbox(
                                &mut self.settings.restore_editor_geometry,
                                egui::RichText::new("Restore Editor Geometry").monospace(),
                            );

                            ui.add_space(4.0);
                            if style::secondary_button(ui, "Clear History") {
                                self.settings.color_history.clear();
                            }
                        });
                    });

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        let accent = style::accent_color_or(
                            ui.ctx(),
                            egui::Color32::from_rgb(100, 149, 237),
                        );
                        if style::accent_button(ui, "Save", accent) {
                            action = ConfigAction::Save;
                        }
                        if style::secondary_button(ui, "Cancel") {
                            action = ConfigAction::Cancel;
                        }
                    });
                });
        });

        action
    }

    pub fn into_settings(self) -> Settings {
        self.settings
    }
}
