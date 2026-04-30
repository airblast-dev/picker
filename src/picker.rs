use crate::capture::CaptureBuffer;
use crate::color::AppColor;

const MAGNIFIER_SIZE_PX: usize = 21;
const MAGNIFIER_ZOOM_FACTOR: f32 = 10.0;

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
}

impl PickerState {
    pub fn new(buffer: CaptureBuffer) -> Self {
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

        self.ensure_bg_texture(ctx);

        let screen_rect = ctx.content_rect();
        let pps = ctx.pixels_per_point();

        self.render_background(ctx, screen_rect, pps);
        let (mag_pos, mag_size) = self.render_magnifier(ctx, screen_rect, pps);
        self.render_hex_label(ctx, mag_pos, mag_size);
        self.render_cursor_indicator(ctx, pps);

        action
    }

    fn handle_input(&mut self, ctx: &egui::Context) -> PickerAction {
        let mut action = PickerAction::None;
        let pps = ctx.pixels_per_point();

        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                action = PickerAction::Cancel;
            }
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            if i.key_pressed(egui::Key::ArrowLeft) {
                dx -= 1.0;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                dx += 1.0;
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                dy -= 1.0;
            }
            if i.key_pressed(egui::Key::ArrowDown) {
                dy += 1.0;
            }

            if dx != 0.0 || dy != 0.0 {
                self.update_cursor(egui::Pos2::new(self.cursor.x + dx, self.cursor.y + dy));
            }

            if i.pointer.delta() != egui::Vec2::ZERO
                && let Some(pos) = i.pointer.latest_pos()
            {
                self.update_cursor(egui::Pos2::new(pos.x * pps, pos.y * pps));
            }

            if i.pointer.primary_clicked() {
                action = PickerAction::Picked;
            }
        });

        self.current_color = self.sample_color_at_cursor();

        action
    }

    fn sample_color_at_cursor(&self) -> AppColor {
        let [r, g, b, _] = self
            .buffer
            .get_pixel(self.cursor.x.round() as u32, self.cursor.y.round() as u32);
        AppColor::from_rgb(r, g, b)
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
        let mg = MAGNIFIER_SIZE_PX;
        let half = mg / 2;
        let zoom = MAGNIFIER_ZOOM_FACTOR;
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
        let mag_offset = egui::Vec2::new(20.0, -(mag_logical_size.y + 20.0));
        let mag_pos = (cursor_logical + mag_offset).max(screen_rect.min);

        egui::Area::new(egui::Id::new("magnifier"))
            .fixed_pos(mag_pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.add(
                    egui::Image::new(self.mag_texture.as_ref().unwrap())
                        .fit_to_exact_size(mag_logical_size),
                );
            });

        (mag_pos, mag_logical_size)
    }

    fn render_hex_label(&self, ctx: &egui::Context, mag_pos: egui::Pos2, mag_size: egui::Vec2) {
        let (r, g, b) = self.current_color.to_rgb_u8();
        let hex = self.current_color.to_hex();

        egui::Area::new(egui::Id::new("hex_label"))
            .fixed_pos(mag_pos + egui::Vec2::new(0.0, mag_size.y + 4.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::Vec2::new(24.0, 24.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, 2.0, egui::Color32::from_rgb(r, g, b));
                    ui.painter().rect_stroke(
                        rect,
                        2.0,
                        egui::Stroke::new(1.0, egui::Color32::WHITE),
                        egui::StrokeKind::Outside,
                    );
                    ui.label(
                        egui::RichText::new(&hex)
                            .monospace()
                            .color(egui::Color32::WHITE)
                            .background_color(egui::Color32::BLACK),
                    );
                });
            });
    }

    fn render_cursor_indicator(&self, ctx: &egui::Context, pps: f32) {
        let cursor_logical = egui::Pos2::new(self.cursor.x / pps, self.cursor.y / pps);

        egui::Area::new(egui::Id::new("cursor_indicator"))
            .fixed_pos(cursor_logical - egui::Vec2::new(12.0, 12.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::Vec2::new(24.0, 24.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.circle_stroke(
                    rect.center(),
                    10.0,
                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                );
                painter.circle_stroke(
                    rect.center(),
                    10.0,
                    egui::Stroke::new(1.0, egui::Color32::BLACK),
                );
            });
    }

    pub fn picked_color(&self) -> AppColor {
        self.current_color
    }
}
