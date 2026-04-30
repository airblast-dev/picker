use crate::color::AppColor;
use crate::settings::{CopyFormat, SamplingMode, Settings, Theme};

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
                    ui.heading("Settings");
                    ui.add_space(8.0);

                    // ── Appearance ──────────────────────────────────────────
                    ui.collapsing("Appearance", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Theme:");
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
                                        if ui.selectable_label(current_idx == i, *label).clicked() {
                                            self.settings.theme = value;
                                        }
                                    }
                                });
                        });

                        ui.horizontal(|ui| {
                            ui.label("Accent Color (hex, e.g. FF8800):");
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
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::Vec2::new(20.0, 20.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    rect,
                                    2.0,
                                    egui::Color32::from_rgb(r, g, b),
                                );
                            }
                        });
                    });

                    ui.add_space(4.0);

                    // ── Picker ──────────────────────────────────────────────
                    ui.collapsing("Picker", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Default Sampling Mode:");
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
                                        if ui.selectable_label(current_idx == i, *label).clicked() {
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

                        // Magnifier size: enforce odd numbers
                        let mut size = self.settings.magnifier_size;
                        if size.is_multiple_of(2) {
                            size += 1;
                        }
                        ui.add(egui::Slider::new(&mut size, 5..=51).text("Magnifier Size"));
                        // Enforce odd
                        if size.is_multiple_of(2) {
                            size += 1;
                        }
                        self.settings.magnifier_size = size;
                    });

                    ui.add_space(4.0);

                    // ── Behavior ────────────────────────────────────────────
                    ui.collapsing("Behavior", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("After Picking:");
                            let after_variants = [
                                "Open editor",
                                "Copy Hex and close",
                                "Copy CSS RGB and close",
                                "Copy CSS HSL and close",
                                "Copy OKLCH and close",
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
                                        if ui.selectable_label(current_idx == i, *label).clicked() {
                                            self.settings.direct_copy_format = value;
                                        }
                                    }
                                });
                        });

                        ui.add(
                            egui::Slider::new(&mut self.settings.max_history, 0..=50)
                                .text("Max Color History"),
                        );

                        ui.checkbox(
                            &mut self.settings.restore_editor_geometry,
                            "Restore Editor Geometry",
                        );

                        ui.add_space(4.0);
                        if ui.button("Clear History").clicked() {
                            self.settings.color_history.clear();
                        }
                    });

                    ui.add_space(8.0);

                    // ── Action buttons ──────────────────────────────────────
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            action = ConfigAction::Save;
                        }
                        if ui.button("Cancel").clicked() {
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
