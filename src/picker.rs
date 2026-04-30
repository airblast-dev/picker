use crate::capture::CaptureBuffer;
use crate::color::AppColor;
use crate::settings::SamplingMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerAction {
    None,
    Picked,
    Cancel,
}

pub struct PickerState {
    buffer: CaptureBuffer,
    bg_texture: Option<egui::TextureHandle>,
    cursor: egui::Pos2,
    mag_texture: Option<egui::TextureHandle>,
    mag_pixels: Vec<u8>,
    last_cursor_px: Option<(u32, u32)>,
    current_color: AppColor,
    sampling_mode: SamplingMode,
    sample_radius: u32,
    selected_pixels: Vec<(u32, u32)>,
    drag_start: Option<egui::Pos2>,
    drag_end: Option<egui::Pos2>,
    magnifier_zoom: f32,
    magnifier_size: usize,
}

impl PickerState {
    pub fn new(
        buffer: CaptureBuffer,
        sampling_mode: SamplingMode,
        sample_radius: u32,
        magnifier_zoom: f32,
        magnifier_size: usize,
    ) -> Self {
        let cursor = egui::Pos2::new(buffer.width as f32 / 2.0, buffer.height as f32 / 2.0);
        let [r, g, b, _] = buffer.get_pixel(cursor.x.round() as u32, cursor.y.round() as u32);
        let current_color = AppColor::from_rgb(r, g, b);
        Self {
            buffer,
            bg_texture: None,
            cursor,
            mag_texture: None,
            mag_pixels: Vec::new(),
            last_cursor_px: None,
            current_color,
            sampling_mode,
            sample_radius,
            selected_pixels: Vec::new(),
            drag_start: None,
            drag_end: None,
            magnifier_zoom,
            magnifier_size,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> PickerAction {
        if self.buffer.width == 0 || self.buffer.height == 0 {
            return PickerAction::Cancel;
        }

        let action = self.handle_input(ctx);
        if action == PickerAction::Cancel {
            return action;
        }

        // Update drag_end for Rectangle mode
        if matches!(self.sampling_mode, SamplingMode::Rectangle) && self.drag_start.is_some() {
            self.drag_end = Some(self.cursor);
        }

        self.ensure_bg_texture(ctx);

        let screen_rect = ctx.content_rect();
        let pps = ctx.pixels_per_point();

        self.render_background(ctx, screen_rect, pps);
        let (mag_pos, mag_size) = self.render_magnifier(ctx, screen_rect, pps);
        self.render_hex_label(ctx, mag_pos, mag_size);
        self.render_cursor_indicator(ctx, pps);
        self.render_hud(ctx, screen_rect);
        self.render_overlays(ctx, pps);

        action
    }

    fn handle_input(&mut self, ctx: &egui::Context) -> PickerAction {
        let mut action = PickerAction::None;
        let pps = ctx.pixels_per_point();

        ctx.input(|i| {
            // Tab cycles sampling mode
            if i.key_pressed(egui::Key::Tab) {
                self.sampling_mode = match self.sampling_mode {
                    SamplingMode::SinglePixel => SamplingMode::Radius,
                    SamplingMode::Radius => SamplingMode::Rectangle,
                    SamplingMode::Rectangle => SamplingMode::MultiPixel,
                    SamplingMode::MultiPixel => SamplingMode::SinglePixel,
                };
                self.selected_pixels.clear();
                self.drag_start = None;
                self.drag_end = None;
            }

            // +/- adjust radius in Radius mode
            if matches!(self.sampling_mode, SamplingMode::Radius) {
                if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                    self.sample_radius = (self.sample_radius + 1).min(20);
                }
                if i.key_pressed(egui::Key::Minus) {
                    self.sample_radius = self.sample_radius.saturating_sub(1).max(1);
                }
            }

            // Escape handling: clear MultiPixel selection or cancel
            if i.key_pressed(egui::Key::Escape) {
                if matches!(self.sampling_mode, SamplingMode::MultiPixel)
                    && !self.selected_pixels.is_empty()
                {
                    self.selected_pixels.clear();
                } else {
                    action = PickerAction::Cancel;
                    return;
                }
            }

            // Arrow key nudging with Shift for 10px
            let speed = if i.modifiers.shift { 10.0 } else { 1.0 };
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            if i.key_pressed(egui::Key::ArrowLeft) {
                dx -= speed;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                dx += speed;
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                dy -= speed;
            }
            if i.key_pressed(egui::Key::ArrowDown) {
                dy += speed;
            }

            if dx != 0.0 || dy != 0.0 {
                self.update_cursor(egui::Pos2::new(self.cursor.x + dx, self.cursor.y + dy));
            }

            // Pointer movement
            if i.pointer.delta() != egui::Vec2::ZERO
                && let Some(pos) = i.pointer.latest_pos()
            {
                self.update_cursor(egui::Pos2::new(pos.x * pps, pos.y * pps));
            }

            // Mode-specific click handling
            match self.sampling_mode {
                SamplingMode::SinglePixel | SamplingMode::Radius => {
                    if i.pointer.primary_clicked() || i.key_pressed(egui::Key::Enter) {
                        action = PickerAction::Picked;
                    }
                }
                SamplingMode::Rectangle => {
                    if i.pointer.primary_pressed()
                        && let Some(pos) = i.pointer.latest_pos()
                    {
                        self.drag_start = Some(egui::Pos2::new(pos.x * pps, pos.y * pps));
                        self.drag_end = self.drag_start;
                    }
                    if i.pointer.primary_released()
                        && let Some(start) = self.drag_start
                    {
                        let end = self.drag_end.unwrap_or(self.cursor);
                        let x = start.x.min(end.x).round() as u32;
                        let y = start.y.min(end.y).round() as u32;
                        let x2 = start.x.max(end.x).round() as u32;
                        let y2 = start.y.max(end.y).round() as u32;
                        let w = x2.saturating_sub(x) + 1;
                        let h = y2.saturating_sub(y) + 1;
                        if w > 0 && h > 0 {
                            let [r, g, b, _] = self.buffer.average_rect(x, y, w, h);
                            self.current_color = AppColor::from_rgb(r, g, b);
                        }
                        self.drag_start = None;
                        self.drag_end = None;
                        action = PickerAction::Picked;
                    }
                }
                SamplingMode::MultiPixel => {
                    // Shift+Click toggles pixel selection
                    if i.pointer.primary_clicked() && i.modifiers.shift {
                        let px = self.cursor.x.round() as u32;
                        let py = self.cursor.y.round() as u32;
                        if let Some(idx) = self.selected_pixels.iter().position(|&p| p == (px, py))
                        {
                            self.selected_pixels.remove(idx);
                        } else {
                            self.selected_pixels.push((px, py));
                        }
                    }
                    // Enter confirms selection
                    if i.key_pressed(egui::Key::Enter) && !self.selected_pixels.is_empty() {
                        let [r, g, b, _] = self.buffer.average_pixels(&self.selected_pixels);
                        self.current_color = AppColor::from_rgb(r, g, b);
                        action = PickerAction::Picked;
                    }
                }
            }
        });

        // Only update preview color if we haven't already computed a final
        // color (e.g. Rectangle average or MultiPixel average on confirm).
        if action != PickerAction::Picked {
            self.current_color = self.sample_color_at_cursor();
        }
        action
    }

    fn sample_color_at_cursor(&self) -> AppColor {
        match self.sampling_mode {
            SamplingMode::SinglePixel => {
                let [r, g, b, _] = self
                    .buffer
                    .get_pixel(self.cursor.x.round() as u32, self.cursor.y.round() as u32);
                AppColor::from_rgb(r, g, b)
            }
            SamplingMode::Radius => {
                let r = self.sample_radius;
                let cx = self.cursor.x.round() as u32;
                let cy = self.cursor.y.round() as u32;
                let [r_val, g, b, _] = self.buffer.average_rect(
                    cx.saturating_sub(r),
                    cy.saturating_sub(r),
                    r * 2 + 1,
                    r * 2 + 1,
                );
                AppColor::from_rgb(r_val, g, b)
            }
            SamplingMode::Rectangle | SamplingMode::MultiPixel => {
                // For these modes, sample at cursor for live preview
                let [r, g, b, _] = self
                    .buffer
                    .get_pixel(self.cursor.x.round() as u32, self.cursor.y.round() as u32);
                AppColor::from_rgb(r, g, b)
            }
        }
    }

    fn update_cursor(&mut self, pos: egui::Pos2) {
        self.cursor.x = pos.x.clamp(0.0, self.buffer.width.saturating_sub(1) as f32);
        self.cursor.y = pos
            .y
            .clamp(0.0, self.buffer.height.saturating_sub(1) as f32);
    }

    fn ensure_bg_texture(&mut self, ctx: &egui::Context) {
        if self.bg_texture.is_none() {
            let color_image = self.buffer.to_egui_color_image();
            let texture =
                ctx.load_texture("screenshot", color_image, egui::TextureOptions::NEAREST);
            self.bg_texture = Some(texture);
        }
    }

    fn render_background(&self, ctx: &egui::Context, screen_rect: egui::Rect, pps: f32) {
        let img_logical_w = self.buffer.width as f32 / pps;
        let img_logical_h = self.buffer.height as f32 / pps;

        egui::Area::new(egui::Id::new("screenshot_bg"))
            .fixed_pos(screen_rect.min)
            .order(egui::Order::Background)
            .interactable(true)
            .show(ctx, |ui| {
                ui.add(
                    egui::Image::new(self.bg_texture.as_ref().unwrap())
                        .fit_to_exact_size(egui::Vec2::new(img_logical_w, img_logical_h)),
                );
            });
    }

    fn render_magnifier(
        &mut self,
        ctx: &egui::Context,
        screen_rect: egui::Rect,
        pps: f32,
    ) -> (egui::Pos2, egui::Vec2) {
        let mg = self.magnifier_size;
        let half = mg / 2;
        let zoom = self.magnifier_zoom;
        let cx = self.cursor.x.round() as u32;
        let cy = self.cursor.y.round() as u32;

        if self.last_cursor_px != Some((cx, cy)) {
            self.mag_pixels.clear();
            for row in 0..mg {
                for col in 0..mg {
                    let px = (cx as i32 - half as i32 + col as i32)
                        .clamp(0, self.buffer.width.saturating_sub(1) as i32)
                        as u32;
                    let py = (cy as i32 - half as i32 + row as i32)
                        .clamp(0, self.buffer.height.saturating_sub(1) as i32)
                        as u32;
                    let [r, g, b, a] = self.buffer.get_pixel(px, py);
                    self.mag_pixels.push(r);
                    self.mag_pixels.push(g);
                    self.mag_pixels.push(b);
                    self.mag_pixels.push(a);
                }
            }

            let mag_image = egui::ColorImage::from_rgba_unmultiplied([mg, mg], &self.mag_pixels);
            let texture = ctx.load_texture("magnifier", mag_image, egui::TextureOptions::NEAREST);
            self.mag_texture = Some(texture);
            self.last_cursor_px = Some((cx, cy));
        }

        let cursor_logical = egui::Pos2::new(self.cursor.x / pps, self.cursor.y / pps);
        let mag_logical_size = egui::Vec2::new(mg as f32 * zoom, mg as f32 * zoom);

        let offset_x = if cursor_logical.x + 20.0 + mag_logical_size.x > screen_rect.max.x {
            -(mag_logical_size.x + 20.0)
        } else {
            20.0
        };
        let offset_y = if cursor_logical.y - 20.0 - mag_logical_size.y < screen_rect.min.y {
            20.0
        } else {
            -(mag_logical_size.y + 20.0)
        };

        let mag_pos = cursor_logical + egui::Vec2::new(offset_x, offset_y);

        let shadow_offset = 3.0;
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("magnifier_shadow"),
        ));
        painter.rect_filled(
            egui::Rect::from_min_size(
                mag_pos + egui::Vec2::new(shadow_offset, shadow_offset),
                mag_logical_size,
            ),
            crate::style::CARD_ROUNDING,
            egui::Color32::from_black_alpha(80),
        );

        egui::Area::new(egui::Id::new("magnifier"))
            .fixed_pos(mag_pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(mag_logical_size, egui::Sense::hover());
                ui.add(
                    egui::Image::new(self.mag_texture.as_ref().unwrap())
                        .fit_to_exact_size(mag_logical_size),
                );

                let center_px = egui::Pos2::new(
                    rect.min.x + (mg as f32 / 2.0) * zoom,
                    rect.min.y + (mg as f32 / 2.0) * zoom,
                );
                let half_cell = zoom / 2.0;
                let _cross_len = (mg as f32 / 2.0) * zoom;
                let p = ui.painter();
                p.line_segment(
                    [
                        egui::Pos2::new(center_px.x, rect.min.y),
                        egui::Pos2::new(center_px.x, center_px.y - half_cell),
                    ],
                    egui::Stroke::new(1.0, egui::Color32::from_white_alpha(120)),
                );
                p.line_segment(
                    [
                        egui::Pos2::new(center_px.x, center_px.y + half_cell),
                        egui::Pos2::new(center_px.x, rect.max.y),
                    ],
                    egui::Stroke::new(1.0, egui::Color32::from_white_alpha(120)),
                );
                p.line_segment(
                    [
                        egui::Pos2::new(rect.min.x, center_px.y),
                        egui::Pos2::new(center_px.x - half_cell, center_px.y),
                    ],
                    egui::Stroke::new(1.0, egui::Color32::from_white_alpha(120)),
                );
                p.line_segment(
                    [
                        egui::Pos2::new(center_px.x + half_cell, center_px.y),
                        egui::Pos2::new(rect.max.x, center_px.y),
                    ],
                    egui::Stroke::new(1.0, egui::Color32::from_white_alpha(120)),
                );

                p.rect_stroke(
                    egui::Rect::from_center_size(center_px, egui::Vec2::new(zoom, zoom)),
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                    egui::StrokeKind::Outside,
                );

                p.rect_stroke(
                    rect,
                    crate::style::CARD_ROUNDING,
                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                    egui::StrokeKind::Outside,
                );
            });

        (mag_pos, mag_logical_size)
    }

    fn render_hex_label(&self, ctx: &egui::Context, mag_pos: egui::Pos2, mag_size: egui::Vec2) {
        let (r, g, b) = self.current_color.to_rgb_u8();
        let hex = self.current_color.to_hex();

        crate::style::floating_card(
            ctx,
            egui::Id::new("hex_label"),
            mag_pos + egui::Vec2::new(0.0, mag_size.y + 4.0),
            |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::Vec2::new(28.0, 28.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, 3.0, egui::Color32::from_rgb(r, g, b));
                    ui.painter().rect_stroke(
                        rect,
                        3.0,
                        egui::Stroke::new(1.0, egui::Color32::WHITE),
                        egui::StrokeKind::Outside,
                    );
                    ui.label(
                        egui::RichText::new(&hex)
                            .monospace()
                            .size(14.0)
                            .color(egui::Color32::WHITE),
                    );
                });
            },
        );
    }

    fn render_cursor_indicator(&self, ctx: &egui::Context, pps: f32) {
        let cursor_logical = egui::Pos2::new(self.cursor.x / pps, self.cursor.y / pps);

        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("cursor_indicator"),
        ));

        let arm = 10.0;
        let gap = 2.0;
        let thickness = 1.5;

        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x - arm, cursor_logical.y),
                egui::Pos2::new(cursor_logical.x - gap, cursor_logical.y),
            ],
            egui::Stroke::new(thickness, egui::Color32::WHITE),
        );
        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x + gap, cursor_logical.y),
                egui::Pos2::new(cursor_logical.x + arm, cursor_logical.y),
            ],
            egui::Stroke::new(thickness, egui::Color32::WHITE),
        );
        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x, cursor_logical.y - arm),
                egui::Pos2::new(cursor_logical.x, cursor_logical.y - gap),
            ],
            egui::Stroke::new(thickness, egui::Color32::WHITE),
        );
        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x, cursor_logical.y + gap),
                egui::Pos2::new(cursor_logical.x, cursor_logical.y + arm),
            ],
            egui::Stroke::new(thickness, egui::Color32::WHITE),
        );

        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x - arm - 1.0, cursor_logical.y),
                egui::Pos2::new(cursor_logical.x - gap, cursor_logical.y),
            ],
            egui::Stroke::new(thickness + 1.0, egui::Color32::BLACK),
        );
        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x + gap, cursor_logical.y),
                egui::Pos2::new(cursor_logical.x + arm + 1.0, cursor_logical.y),
            ],
            egui::Stroke::new(thickness + 1.0, egui::Color32::BLACK),
        );
        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x, cursor_logical.y - arm - 1.0),
                egui::Pos2::new(cursor_logical.x, cursor_logical.y - gap),
            ],
            egui::Stroke::new(thickness + 1.0, egui::Color32::BLACK),
        );
        painter.line_segment(
            [
                egui::Pos2::new(cursor_logical.x, cursor_logical.y + gap),
                egui::Pos2::new(cursor_logical.x, cursor_logical.y + arm + 1.0),
            ],
            egui::Stroke::new(thickness + 1.0, egui::Color32::BLACK),
        );

        painter.circle_filled(cursor_logical, 1.5, egui::Color32::WHITE);
    }

    fn render_hud(&self, ctx: &egui::Context, screen_rect: egui::Rect) {
        let mode_str = match self.sampling_mode {
            SamplingMode::SinglePixel => "Single Pixel".to_string(),
            SamplingMode::Radius => format!("Radius ({})", self.sample_radius),
            SamplingMode::Rectangle => "Rectangle".to_string(),
            SamplingMode::MultiPixel => {
                format!("Multi-Pixel ({} selected)", self.selected_pixels.len())
            }
        };

        crate::style::floating_card(
            ctx,
            egui::Id::new("picker_hud"),
            screen_rect.min + egui::Vec2::new(10.0, 10.0),
            |ui| {
                ui.set_width(180.0);
                ui.label(
                    egui::RichText::new(format!("Mode: {mode_str}"))
                        .monospace()
                        .size(12.0)
                        .color(egui::Color32::WHITE),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "Pos: ({:.0}, {:.0})",
                        self.cursor.x, self.cursor.y
                    ))
                    .monospace()
                    .size(12.0)
                    .color(egui::Color32::WHITE),
                );
                let (r, g, b) = self.current_color.to_rgb_u8();
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::Vec2::new(12.0, 12.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, 2.0, egui::Color32::from_rgb(r, g, b));
                    ui.label(
                        egui::RichText::new(format!("Color: {}", self.current_color.to_hex()))
                            .monospace()
                            .size(12.0)
                            .color(egui::Color32::WHITE),
                    );
                });
            },
        );
    }

    fn render_overlays(&self, ctx: &egui::Context, pps: f32) {
        match self.sampling_mode {
            SamplingMode::Radius => {
                let r = self.sample_radius;
                let cx = self.cursor.x.round() as u32;
                let cy = self.cursor.y.round() as u32;
                let x1 = (cx.saturating_sub(r)) as f32 / pps;
                let y1 = (cy.saturating_sub(r)) as f32 / pps;
                let x2 = ((cx + r + 1).min(self.buffer.width)) as f32 / pps;
                let y2 = ((cy + r + 1).min(self.buffer.height)) as f32 / pps;
                let rect =
                    egui::Rect::from_min_max(egui::Pos2::new(x1, y1), egui::Pos2::new(x2, y2));
                let painter = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("radius_overlay"),
                ));
                painter.rect_filled(
                    rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 25),
                );
                painter.rect_stroke(
                    rect,
                    0.0,
                    egui::Stroke::new(
                        1.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 160),
                    ),
                    egui::StrokeKind::Outside,
                );
            }
            SamplingMode::Rectangle => {
                if let (Some(start), Some(end)) = (self.drag_start, self.drag_end) {
                    let start_logical = egui::Pos2::new(start.x / pps, start.y / pps);
                    let end_logical = egui::Pos2::new(end.x / pps, end.y / pps);
                    let rect = egui::Rect::from_min_max(start_logical, end_logical);
                    let painter = ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("rect_overlay"),
                    ));
                    painter.rect_stroke(
                        rect,
                        0.0,
                        egui::Stroke::new(
                            2.0,
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 180),
                        ),
                        egui::StrokeKind::Outside,
                    );
                    painter.rect_filled(
                        rect,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                    );
                }
            }
            SamplingMode::MultiPixel => {
                let painter = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("multipixel_overlay"),
                ));
                for &(px, py) in &self.selected_pixels {
                    let center = egui::Pos2::new(px as f32 / pps, py as f32 / pps);
                    painter.circle_filled(
                        center,
                        7.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 0, 60),
                    );
                    painter.circle_filled(
                        center,
                        4.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 0, 200),
                    );
                    painter.circle_stroke(
                        center,
                        4.0,
                        egui::Stroke::new(1.0, egui::Color32::BLACK),
                    );
                }
            }
            SamplingMode::SinglePixel => {}
        }
    }

    pub fn picked_color(&self) -> AppColor {
        self.current_color
    }
}
