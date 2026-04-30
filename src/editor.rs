// editor.rs — color editor module

use crate::color::{AppColor, ColorSpace};

type CopyFn = fn(&AppColor) -> String;

const COPY_ACTIONS: &[(&str, CopyFn)] = &[
    ("Copy Hex", AppColor::to_hex as CopyFn),
    ("Copy CSS RGB", AppColor::to_css_rgb as CopyFn),
    ("Copy CSS HSL", AppColor::to_css_hsl as CopyFn),
    ("Copy OKLCH", AppColor::to_css_oklch as CopyFn),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    None,
    Done,
    OpenSettings,
}

struct SliderSpec {
    label: &'static str,
    value: f32,
    min: f32,
    max: f32,
}

pub struct EditorState {
    color: AppColor,
    active_tab: ColorSpace,
    hex_input: String,
    cached_rgb: (u8, u8, u8),
    cached_hex: String,
    color_history: Vec<String>,
}

impl EditorState {
    pub fn new(
        color: AppColor,
        default_color_space: ColorSpace,
        color_history: Vec<String>,
    ) -> Self {
        let active_tab = default_color_space;
        let hex_input = color.to_hex_without_hash();
        let mut state = Self {
            color,
            active_tab,
            hex_input,
            cached_rgb: (0, 0, 0),
            cached_hex: String::new(),
            color_history,
        };
        state.update_cache();
        state
    }

    pub fn color(&self) -> AppColor {
        self.color
    }

    fn update_cache(&mut self) {
        self.cached_rgb = self.color.to_rgb_u8();
        self.cached_hex = self.color.to_hex();
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> EditorAction {
        let mut done = false;
        let mut action = EditorAction::None;

        ui.ctx().input(|i| {
            if i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter) {
                done = true;
            }
        });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let available_height = ui.available_height();
                    let swatch_height = (available_height * 0.2).clamp(30.0, 80.0);

                    // ── Color swatch ─────────────────────────────────────────
                    let (rect, _response) = ui.allocate_exact_size(
                        egui::Vec2::new(ui.available_width(), swatch_height),
                        egui::Sense::hover(),
                    );
                    let (r, g, b) = self.cached_rgb;
                    ui.painter()
                        .rect_filled(rect, 4.0, egui::Color32::from_rgb(r, g, b));

                    ui.add_space(6.0);

                    // ── Hex input with copy button ────────────────────────────────
                    ui.horizontal(|ui| {
                        ui.label("#");
                        let is_valid = self.hex_input.is_empty()
                            || AppColor::from_hex(&self.hex_input).is_some();
                        let mut text_edit = egui::TextEdit::singleline(&mut self.hex_input)
                            .desired_width(ui.available_width() - 80.0)
                            .font(egui::TextStyle::Monospace);
                        if !is_valid {
                            text_edit = text_edit.text_color(egui::Color32::RED);
                        }
                        let hex_response = ui.add(text_edit);
                        if hex_response.changed()
                            && let Some(new_color) = AppColor::from_hex(&self.hex_input)
                        {
                            self.color = new_color;
                            self.update_cache();
                        }
                        if ui.button("Copy").clicked() {
                            ui.ctx().copy_text(self.cached_hex.clone());
                        }
                    });

                    ui.add_space(4.0);

                    // ── Tab buttons ──────────────────────────────────────────────
                    ui.horizontal(|ui| {
                        let tabs = [
                            (ColorSpace::Rgb, "RGB"),
                            (ColorSpace::Hsl, "HSL"),
                            (ColorSpace::Hsv, "HSV"),
                            (ColorSpace::Oklch, "OKLCH"),
                            (ColorSpace::Lab, "LAB"),
                            (ColorSpace::Cmyk, "CMYK"),
                        ];
                        for (space, label) in tabs {
                            if ui
                                .selectable_label(self.active_tab == space, label)
                                .clicked()
                            {
                                self.active_tab = space;
                            }
                        }
                    });

                    ui.separator();

                    // ── Sliders ──────────────────────────────────────────────────
                    match self.active_tab {
                        ColorSpace::Rgb => self.show_rgb_sliders(ui),
                        ColorSpace::Hsl => self.show_hsl_sliders(ui),
                        ColorSpace::Hsv => self.show_hsv_sliders(ui),
                        ColorSpace::Oklch => self.show_oklch_sliders(ui),
                        ColorSpace::Lab => self.show_lab_sliders(ui),
                        ColorSpace::Cmyk => self.show_cmyk_sliders(ui),
                    }

                    ui.add_space(4.0);

                    // ── Copy format buttons ───────────────────────────────────────
                    ui.horizontal(|ui| {
                        for (label, fmt) in COPY_ACTIONS {
                            if ui.button(*label).clicked() {
                                ui.ctx().copy_text(fmt(&self.color));
                            }
                        }
                    });

                    // ── Color history swatches ──────────────────────────────────────
                    if !self.color_history.is_empty() {
                        ui.separator();
                        ui.label("History:");
                        let history = self.color_history.clone();
                        ui.horizontal(|ui| {
                            for hex in history.iter().rev() {
                                let color = AppColor::from_hex(hex).unwrap_or_default();
                                let (r, g, b) = color.to_rgb_u8();
                                let size = egui::Vec2::new(24.0, 24.0);
                                let (rect, response) =
                                    ui.allocate_exact_size(size, egui::Sense::click());
                                ui.painter().rect_filled(
                                    rect,
                                    2.0,
                                    egui::Color32::from_rgb(r, g, b),
                                );
                                ui.painter().rect_stroke(
                                    rect,
                                    2.0,
                                    egui::Stroke::new(1.0, ui.visuals().widgets.inactive.bg_fill),
                                    egui::StrokeKind::Outside,
                                );
                                if response.clicked() {
                                    self.color = color;
                                    self.update_cache();
                                    self.sync_hex();
                                }
                                response.on_hover_text(hex);
                            }
                        });
                    }

                    // ── Done & Settings buttons ────────────────────────────────────
                    ui.horizontal(|ui| {
                        if ui.button("Done").clicked() {
                            done = true;
                        }
                        if ui.button("⚙ Settings").clicked() {
                            action = EditorAction::OpenSettings;
                        }
                    });
                });
        });

        if done { EditorAction::Done } else { action }
    }

    // ── Slider helpers ─────────────────────────────────────────────────

    fn sync_hex(&mut self) {
        self.hex_input = self.color.to_hex().trim_start_matches('#').to_string();
        self.update_cache();
    }

    fn show_slider_group(
        &mut self,
        ui: &mut egui::Ui,
        specs: &mut [SliderSpec],
        rebuild: impl FnOnce(&[f32]) -> AppColor,
    ) {
        let mut changed = false;
        for spec in specs.iter_mut() {
            if ui
                .add(egui::Slider::new(&mut spec.value, spec.min..=spec.max).text(spec.label))
                .changed()
            {
                changed = true;
            }
        }
        if changed {
            let values: Vec<f32> = specs.iter().map(|s| s.value).collect();
            self.color = rebuild(&values);
            self.sync_hex();
        }
    }

    fn show_rgb_sliders(&mut self, ui: &mut egui::Ui) {
        let (r, g, b) = self.color.to_rgb_u8();
        let mut specs = vec![
            SliderSpec {
                label: "R",
                value: r as f32,
                min: 0.0,
                max: 255.0,
            },
            SliderSpec {
                label: "G",
                value: g as f32,
                min: 0.0,
                max: 255.0,
            },
            SliderSpec {
                label: "B",
                value: b as f32,
                min: 0.0,
                max: 255.0,
            },
        ];
        self.show_slider_group(ui, &mut specs, |v| {
            AppColor::from_rgb(v[0].round() as u8, v[1].round() as u8, v[2].round() as u8)
        });
    }

    fn show_hsl_sliders(&mut self, ui: &mut egui::Ui) {
        let (h, s, l) = self.color.to_hsl();
        let mut specs = vec![
            SliderSpec {
                label: "H",
                value: h,
                min: 0.0,
                max: 360.0,
            },
            SliderSpec {
                label: "S",
                value: s,
                min: 0.0,
                max: 100.0,
            },
            SliderSpec {
                label: "L",
                value: l,
                min: 0.0,
                max: 100.0,
            },
        ];
        self.show_slider_group(ui, &mut specs, |v| AppColor::from_hsl(v[0], v[1], v[2]));
    }

    fn show_hsv_sliders(&mut self, ui: &mut egui::Ui) {
        let (h, s, v) = self.color.to_hsv();
        let mut specs = vec![
            SliderSpec {
                label: "H",
                value: h,
                min: 0.0,
                max: 360.0,
            },
            SliderSpec {
                label: "S",
                value: s,
                min: 0.0,
                max: 100.0,
            },
            SliderSpec {
                label: "V",
                value: v,
                min: 0.0,
                max: 100.0,
            },
        ];
        self.show_slider_group(ui, &mut specs, |v| AppColor::from_hsv(v[0], v[1], v[2]));
    }

    fn show_oklch_sliders(&mut self, ui: &mut egui::Ui) {
        let (l, c, h) = self.color.to_oklch();
        let mut specs = vec![
            SliderSpec {
                label: "L",
                value: l,
                min: 0.0,
                max: 1.0,
            },
            SliderSpec {
                label: "C",
                value: c,
                min: 0.0,
                max: 0.4,
            },
            SliderSpec {
                label: "H",
                value: h,
                min: 0.0,
                max: 360.0,
            },
        ];
        self.show_slider_group(ui, &mut specs, |v| AppColor::from_oklch(v[0], v[1], v[2]));
    }

    fn show_lab_sliders(&mut self, ui: &mut egui::Ui) {
        let (l, a, b) = self.color.to_lab();
        let mut specs = vec![
            SliderSpec {
                label: "L",
                value: l,
                min: 0.0,
                max: 100.0,
            },
            SliderSpec {
                label: "a",
                value: a,
                min: -128.0,
                max: 128.0,
            },
            SliderSpec {
                label: "b",
                value: b,
                min: -128.0,
                max: 128.0,
            },
        ];
        self.show_slider_group(ui, &mut specs, |v| AppColor::from_lab(v[0], v[1], v[2]));
    }

    fn show_cmyk_sliders(&mut self, ui: &mut egui::Ui) {
        let (c, m, y, k) = self.color.to_cmyk();
        let mut specs = vec![
            SliderSpec {
                label: "C",
                value: c,
                min: 0.0,
                max: 100.0,
            },
            SliderSpec {
                label: "M",
                value: m,
                min: 0.0,
                max: 100.0,
            },
            SliderSpec {
                label: "Y",
                value: y,
                min: 0.0,
                max: 100.0,
            },
            SliderSpec {
                label: "K",
                value: k,
                min: 0.0,
                max: 100.0,
            },
        ];
        self.show_slider_group(ui, &mut specs, |v| {
            AppColor::from_cmyk(v[0], v[1], v[2], v[3])
        });
    }
}
