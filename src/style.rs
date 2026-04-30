use egui::{Color32, CornerRadius, Pos2, Stroke, Vec2};

pub const CARD_ROUNDING: u8 = 8;
pub const BUTTON_ROUNDING: u8 = 6;

pub fn card_frame(ui: &mut egui::Ui) -> egui::Frame {
    let style = ui.style().clone();
    egui::Frame::group(&style)
        .corner_radius(CARD_ROUNDING)
        .inner_margin(egui::Margin::same(8))
        .outer_margin(egui::Margin::same(0))
        .stroke(Stroke::new(
            1.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
        .shadow(egui::epaint::Shadow {
            offset: [2, 2],
            blur: 8,
            spread: 2,
            color: Color32::from_black_alpha(40),
        })
}

pub fn accent_button(ui: &mut egui::Ui, label: &str, accent: Color32) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::Vec2::new(ui.available_width().min(100.0), 24.0),
        egui::Sense::click(),
    );
    let hovered = response.hovered();
    let clicked = response.clicked();
    let fill = if hovered {
        adjust_brightness(accent, 1.2)
    } else {
        accent
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(BUTTON_ROUNDING), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::TextStyle::Monospace.resolve(ui.style()),
        if is_dark(accent) {
            Color32::WHITE
        } else {
            Color32::BLACK
        },
    );
    clicked
}

pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::Vec2::new(ui.available_width().min(100.0), 24.0),
        egui::Sense::click(),
    );
    let hovered = response.hovered();
    let clicked = response.clicked();
    let visuals = ui.visuals();
    let fill = if hovered {
        visuals.widgets.hovered.bg_fill
    } else {
        visuals.widgets.inactive.bg_fill
    };
    let text_color = visuals.widgets.inactive.fg_stroke.color;
    ui.painter()
        .rect_filled(rect, CornerRadius::same(BUTTON_ROUNDING), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::TextStyle::Monospace.resolve(ui.style()),
        text_color,
    );
    clicked
}

pub fn color_swatch(ui: &mut egui::Ui, color: Color32, size: f32, radius: u8) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(size, size), egui::Sense::click());
    let hovered = response.hovered();
    let outline = if hovered {
        Stroke::new(2.0, Color32::WHITE)
    } else {
        Stroke::new(1.0, ui.visuals().widgets.inactive.bg_stroke.color)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius), color);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(radius),
        outline,
        egui::StrokeKind::Outside,
    );
    response
}

pub fn floating_card(
    ctx: &egui::Context,
    id: egui::Id,
    pos: Pos2,
    content: impl FnOnce(&mut egui::Ui),
) {
    egui::Area::new(id)
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .corner_radius(CARD_ROUNDING)
                .inner_margin(egui::Margin::same(10))
                .shadow(egui::epaint::Shadow {
                    offset: [2, 2],
                    blur: 12,
                    spread: 4,
                    color: Color32::from_black_alpha(60),
                })
                .show(ui, content);
        });
}

fn is_dark(color: Color32) -> bool {
    let r = color.r() as f32;
    let g = color.g() as f32;
    let b = color.b() as f32;
    (r * 0.299 + g * 0.587 + b * 0.114) < 128.0
}

fn adjust_brightness(color: Color32, factor: f32) -> Color32 {
    let r = (color.r() as f32 * factor).min(255.0) as u8;
    let g = (color.g() as f32 * factor).min(255.0) as u8;
    let b = (color.b() as f32 * factor).min(255.0) as u8;
    Color32::from_rgb(r, g, b)
}

pub fn accent_color_or(ctx: &egui::Context, fallback: Color32) -> Color32 {
    let visuals = ctx.global_style().visuals.clone();
    if visuals.selection.bg_fill != visuals.widgets.inactive.bg_fill {
        visuals.selection.bg_fill
    } else {
        fallback
    }
}
