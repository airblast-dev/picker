use crate::color::{AppColor, ColorSpace};
use crate::style;

type CopyFn = fn(&AppColor) -> String;

const COPY_ACTIONS: &[(&str, CopyFn)] = &[
    ("Hex", AppColor::to_hex as CopyFn),
    ("RGB", AppColor::to_css_rgb as CopyFn),
    ("HSL", AppColor::to_css_hsl as CopyFn),
    ("OKLCH", AppColor::to_css_oklch as CopyFn),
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
    undo_stack: Vec<AppColor>,
    redo_stack: Vec<AppColor>,
    color_at_frame_start: AppColor,
    is_undo_redo: bool,
}

const MAX_UNDO: usize = 50;

impl EditorState {
    pub fn new(
        color: AppColor,
        default_color_space: ColorSpace,
        color_history: Vec<String>,
    ) -> Self {
        let active_tab = default_color_space;
        let hex_input = color.to_hex_without_hash();
        let color_at_frame_start = color;
        let mut state = Self {
            color,
            active_tab,
            hex_input,
            cached_rgb: (0, 0, 0),
            cached_hex: String::new(),
            color_history,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            color_at_frame_start,
            is_undo_redo: false,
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

        self.color_at_frame_start = self.color;

        ui.ctx().input(|i| {
            if i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter) {
                done = true;
            }
            if i.key_pressed(egui::Key::Z) && i.modifiers.ctrl && !i.modifiers.shift {
                self.undo();
            }
            if i.key_pressed(egui::Key::Y) && i.modifiers.ctrl
                || (i.key_pressed(egui::Key::Z) && i.modifiers.ctrl && i.modifiers.shift)
            {
                self.redo();
            }
        });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let available_height = ui.available_height();
                    let swatch_height = (available_height * 0.18).clamp(40.0, 80.0);

                    self.show_swatch(ui, swatch_height);
                    ui.add_space(4.0);

                    self.show_harmony(ui);
                    ui.add_space(4.0);

                    self.show_hex_input(ui);
                    ui.add_space(4.0);

                    self.show_tabs(ui);
                    ui.add_space(2.0);

                    match self.active_tab {
                        ColorSpace::Rgb => self.show_rgb_sliders(ui),
                        ColorSpace::Hsl => self.show_hsl_sliders(ui),
                        ColorSpace::Hsv => self.show_hsv_sliders(ui),
                        ColorSpace::Oklch => self.show_oklch_sliders(ui),
                        ColorSpace::Lab => self.show_lab_sliders(ui),
                        ColorSpace::Cmyk => self.show_cmyk_sliders(ui),
                    }

                    ui.add_space(4.0);
                    self.show_copy_grid(ui);

                    if !self.color_history.is_empty() {
                        self.show_history(ui);
                    }

                    ui.add_space(8.0);
                    self.show_action_buttons(ui, &mut done, &mut action);
                });
        });

        if self.color != self.color_at_frame_start && !self.is_undo_redo {
            self.undo_stack.push(self.color_at_frame_start);
            if self.undo_stack.len() > MAX_UNDO {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }
        self.is_undo_redo = false;

        if done { EditorAction::Done } else { action }
    }

    fn show_swatch(&mut self, ui: &mut egui::Ui, height: f32) {
        let (rect, _response) = ui.allocate_exact_size(
            egui::Vec2::new(ui.available_width(), height),
            egui::Sense::hover(),
        );
        let (r, g, b) = self.cached_rgb;
        let color = egui::Color32::from_rgb(r, g, b);
        ui.painter().rect_filled(rect, style::CARD_ROUNDING, color);
        let border_color = if r > 128 || g > 128 || b > 128 {
            egui::Color32::from_black_alpha(40)
        } else {
            egui::Color32::from_white_alpha(40)
        };
        ui.painter().rect_stroke(
            rect,
            style::CARD_ROUNDING,
            egui::Stroke::new(1.0, border_color),
            egui::StrokeKind::Outside,
        );

        let grad_h = 4.0;
        let grad_rect =
            egui::Rect::from_min_max(egui::Pos2::new(rect.min.x, rect.max.y - grad_h), rect.max);
        for i in 0..rect.width() as usize {
            let t = i as f32 / rect.width();
            let l_val = t * 100.0;
            let _grad_color = AppColor::from_hsl(0.0, 0.0, l_val).to_color32();
            let (h, s, _) = self.color.to_hsl();
            let tinted = AppColor::from_hsl(h, s, l_val).to_color32();
            let x = grad_rect.min.x + i as f32;
            ui.painter().line_segment(
                [
                    egui::Pos2::new(x, grad_rect.min.y),
                    egui::Pos2::new(x, grad_rect.max.y),
                ],
                egui::Stroke::new(1.0, tinted),
            );
        }
    }

    fn show_harmony(&self, ui: &mut egui::Ui) {
        let comp = self.color.complementary();
        let [tri1, tri2] = self.color.triadic();
        let colors = [("Complement", comp), ("Triad 1", tri1), ("Triad 2", tri2)];

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Harmony").monospace().small().weak());
            for (label, col) in colors {
                let response = style::color_swatch(ui, col.to_color32(), 20.0, 3);
                response.on_hover_text(format!("{}: {}", label, col.to_hex()));
            }
        });
    }

    fn show_hex_input(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("#").monospace().strong());
            let is_valid =
                self.hex_input.is_empty() || AppColor::from_hex(&self.hex_input).is_some();
            let mut text_edit = egui::TextEdit::singleline(&mut self.hex_input)
                .desired_width(ui.available_width() - 80.0)
                .font(egui::TextStyle::Monospace);
            if !is_valid {
                text_edit = text_edit.text_color(egui::Color32::from_rgb(255, 80, 80));
            }
            let hex_response = ui.add(text_edit);
            if hex_response.changed()
                && let Some(new_color) = AppColor::from_hex(&self.hex_input)
            {
                self.color = new_color;
                self.update_cache();
            }
            let accent = style::accent_color_or(ui.ctx(), self.color.to_color32());
            if style::accent_button(ui, "Copy", accent) {
                ui.ctx().copy_text(self.cached_hex.clone());
            }
        });
    }

    fn show_tabs(&mut self, ui: &mut egui::Ui) {
        let tabs = [
            (ColorSpace::Rgb, "RGB"),
            (ColorSpace::Hsl, "HSL"),
            (ColorSpace::Hsv, "HSV"),
            (ColorSpace::Oklch, "OKLCH"),
            (ColorSpace::Lab, "LAB"),
            (ColorSpace::Cmyk, "CMYK"),
        ];

        ui.horizontal(|ui| {
            for (space, label) in tabs {
                let is_active = self.active_tab == space;
                let (rect, response) = ui.allocate_exact_size(
                    egui::Vec2::new(ui.available_width() / tabs.len() as f32, 24.0),
                    egui::Sense::click(),
                );

                if response.clicked() {
                    self.active_tab = space;
                }
                let visuals = ui.visuals();
                let fill = if is_active {
                    style::accent_color_or(ui.ctx(), visuals.selection.bg_fill)
                } else if response.hovered() {
                    visuals.widgets.hovered.bg_fill
                } else {
                    visuals.widgets.inactive.bg_fill
                };
                ui.painter()
                    .rect_filled(rect, egui::CornerRadius::same(4), fill);
                if is_active {
                    let bar_rect = egui::Rect::from_min_max(
                        egui::Pos2::new(rect.min.x + 4.0, rect.max.y - 2.0),
                        egui::Pos2::new(rect.max.x - 4.0, rect.max.y),
                    );
                    ui.painter().rect_filled(
                        bar_rect,
                        egui::CornerRadius::same(1),
                        egui::Color32::WHITE,
                    );
                }
                let text_color = if is_active {
                    egui::Color32::WHITE
                } else {
                    visuals.widgets.inactive.fg_stroke.color
                };
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::TextStyle::Monospace.resolve(ui.style()),
                    text_color,
                );
            }
        });
    }

    fn show_slider_group(
        &mut self,
        ui: &mut egui::Ui,
        specs: &mut [SliderSpec],
        rebuild: impl FnOnce(&[f32]) -> AppColor,
    ) {
        let mut changed = false;
        for spec in specs.iter_mut() {
            let slider = egui::Slider::new(&mut spec.value, spec.min..=spec.max).text(spec.label);
            if ui.add(slider).changed() {
                changed = true;
            }
        }
        if changed {
            let values: Vec<f32> = specs.iter().map(|s| s.value).collect();
            self.color = rebuild(&values);
            self.sync_hex();
        }
    }

    fn show_copy_grid(&self, ui: &mut egui::Ui) {
        let cols = 2;
        egui::Grid::new("copy_grid")
            .num_columns(cols)
            .spacing(egui::Vec2::new(6.0, 4.0))
            .show(ui, |ui| {
                for chunk in COPY_ACTIONS.chunks(cols) {
                    for (label, fmt) in chunk {
                        let text = fmt(&self.color);
                        if style::accent_button(
                            ui,
                            label,
                            style::accent_color_or(ui.ctx(), self.color.to_color32()),
                        ) {
                            ui.ctx().copy_text(text);
                        }
                    }
                    for _ in 0..(cols - chunk.len()) {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
    }

    fn show_history(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.label(egui::RichText::new("History").monospace().small().weak());
        let history = self.color_history.clone();
        egui::Grid::new("history_grid")
            .num_columns(8)
            .spacing(egui::Vec2::new(4.0, 4.0))
            .show(ui, |ui| {
                for (i, hex) in history.iter().rev().enumerate() {
                    let color = AppColor::from_hex(hex).unwrap_or_default();
                    let response = style::color_swatch(ui, color.to_color32(), 28.0, 3);
                    if response.clicked() {
                        self.color = color;
                        self.update_cache();
                        self.sync_hex();
                    }
                    response.on_hover_text(hex);
                    if (i + 1) % 8 == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    fn show_action_buttons(&self, ui: &mut egui::Ui, done: &mut bool, action: &mut EditorAction) {
        ui.horizontal(|ui| {
            let accent = style::accent_color_or(ui.ctx(), self.color.to_color32());
            if style::accent_button(ui, "Done", accent) {
                *done = true;
            }
            if style::secondary_button(ui, "Settings") {
                *action = EditorAction::OpenSettings;
            }
        });
    }

    fn sync_hex(&mut self) {
        self.hex_input = self.color.to_hex().trim_start_matches('#').to_string();
        self.update_cache();
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.color);
            self.color = prev;
            self.sync_hex();
            self.is_undo_redo = true;
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.color);
            self.color = next;
            self.sync_hex();
            self.is_undo_redo = true;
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
