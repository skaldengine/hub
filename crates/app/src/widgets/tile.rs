use super::{buttons::ring, cut};
use crate::theme;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Rect, Response, Role, Sense, Stroke, StrokeKind, TextureHandle, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

pub struct Tile<'a> {
    pub title: &'a str,
    pub about: &'a str,
    pub picture: Option<TextureHandle>,
    pub icon: &'a str,
    pub on: bool,
}

pub fn cover(ui: &Ui, picture: Option<&TextureHandle>, icon: &str, r: Rect, round: CornerRadius) {
    let Some(t) = picture else {
        ui.painter().rect_filled(r, round, theme::WELL);
        let font = theme::body(r.height() * 0.42);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, icon, font, theme::ACCENT_DIM);
        return;
    };
    let size = t.resolution_vec2();
    let k = (r.width() / size.x).max(r.height() / size.y);
    let part = r.size() / (size * k);
    let from = (Vec2::splat(1.0) - part) * 0.5;
    let uv = Rect::from_min_size(pos2(from.x, from.y), part);
    ui.painter().add(egui::epaint::RectShape::filled(r, round, Color32::WHITE).with_texture(t.id(), uv));
}

pub fn tile(ui: &mut Ui, wide: f32, t: &Tile) -> Response {
    let picture = vec2(wide, (wide * 9.0 / 16.0).round());
    let (r, resp) = ui.allocate_exact_size(picture + vec2(0.0, 66.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), t.on, t.title));
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let hot = ui.is_enabled() && resp.hovered();
    ui.painter().rect_filled(r, 7.0, if hot || t.on { theme::HOVER } else { theme::RAISED });
    let image = Rect::from_min_size(r.min, picture);
    cover(ui, t.picture.as_ref(), t.icon, image, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 });
    let (line, width) = match (t.on, hot) {
        (true, _) => (theme::ACCENT, 2.0),
        (_, true) => (theme::EDGE, 1.0),
        _ => (theme::LINE, 1.0),
    };
    ui.painter().rect_stroke(r, 7.0, Stroke::new(width, line), StrokeKind::Inside);
    let at = image.left_bottom() + vec2(12.0, 8.0);
    let title = cut(ui, t.title, theme::bold(13.5), theme::BRIGHT, wide - 24.0);
    ui.painter().galley(at, title, theme::BRIGHT);
    let font = theme::body(11.5);
    let mut job = egui::text::LayoutJob::simple(t.about.into(), font, theme::WEAK, wide - 24.0);
    job.wrap.max_rows = 2;
    let about = ui.painter().layout_job(job);
    ui.painter().galley(at + vec2(0.0, 20.0), about, theme::WEAK);
    ring(ui, &resp, r, 7.0);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
