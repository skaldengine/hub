use super::{buttons::ring, lines};
use crate::{motion, pictures::Picture, theme};
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};

const ROUND: u8 = 14;

pub struct Tile<'a> {
    pub title: &'a str,
    pub about: &'a str,
    pub warns: bool,
    pub picture: Picture,
    pub icon: &'a str,
    pub on: bool,
}

pub struct Cover<'a> {
    pub id: Id,
    pub picture: &'a Picture,
    pub icon: &'a str,
    pub hot: bool,
}

pub fn cover(ui: &Ui, c: &Cover, r: Rect, round: impl Into<CornerRadius>) {
    let round = round.into();
    let zoom = 1.0 + 0.05 * motion::mix(ui, c.id.with("zoom"), c.hot, 2.4);
    let seen = motion::mix(ui, c.id.with("seen"), !matches!(c.picture, Picture::Coming), 2.2);
    ui.painter().rect_filled(r, round, theme::desk());
    let Picture::Here(t) = c.picture else {
        if matches!(c.picture, Picture::Coming) {
            return;
        }
        let font = theme::body((r.height() * 0.4).min(110.0));
        ui.painter().text(r.center(), Align2::CENTER_CENTER, c.icon, font, theme::edge().gamma_multiply(seen));
        return;
    };
    let size = t.resolution_vec2();
    let k = (r.width() / size.x).max(r.height() / size.y);
    let part = r.size() / (size * k * zoom);
    let from = (Vec2::splat(1.0) - part) * 0.5;
    let uv = Rect::from_min_size(pos2(from.x, from.y), part);
    ui.painter()
        .add(egui::epaint::RectShape::filled(r, round, Color32::WHITE.gamma_multiply(seen)).with_texture(t.id(), uv));
}

pub fn edge(ui: &Ui, id: Id, hot: bool) -> Color32 {
    theme::line().lerp_to_gamma(theme::edge(), motion::mix(ui, id.with("edge"), hot, 1.2))
}

pub fn tile(ui: &mut Ui, wide: f32, t: &Tile) -> Response {
    const PAD: f32 = 14.0;
    let picture = vec2(wide, (wide * 9.0 / 16.0).round());
    let ink = if t.warns { theme::warn() } else { theme::soft() };
    let mut job = theme::big(t.title, 15.5, theme::bright(), wide - 2.0 * PAD);
    (job.wrap.max_rows, job.wrap.break_anywhere) = (1, true);
    let title = ui.painter().layout_job(job);
    let about = lines(ui, t.about, theme::body(13.0), ink, wide - 2.0 * PAD, 2);
    let row = ui.fonts_mut(|f| f.row_height(&theme::body(13.0)));
    let (r, resp) = ui.allocate_exact_size(picture + vec2(0.0, 45.0 + 2.0 * row), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), t.on, t.title));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_description(t.about));
    if !ui.is_rect_visible(r) {
        return resp;
    }
    ui.painter().rect_filled(r, ROUND, theme::panel());
    let image = Rect::from_min_size(r.min, picture);
    let face = Cover { id: resp.id, picture: &t.picture, icon: t.icon, hot: resp.hovered() };
    cover(ui, &face, image, CornerRadius { nw: ROUND, ne: ROUND, sw: 0, se: 0 });
    let chosen = motion::mix(ui, resp.id.with("on"), t.on, 1.4);
    let line = edge(ui, resp.id, resp.hovered()).lerp_to_gamma(theme::gold(), chosen);
    let width = 1.0 + 1.5 * chosen;
    ui.painter().rect_stroke(r, ROUND, Stroke::new(width, line), StrokeKind::Inside);
    let at = image.left_bottom() + vec2(PAD, 11.0);
    let high = title.size().y;
    ui.painter().galley(at, title, theme::bright());
    ui.painter().galley(at + vec2(0.0, high + 2.0), about, ink);
    ring(ui, &resp, r, f32::from(ROUND));
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn grid(ui: &mut Ui, least: f32, gap: f32, count: usize, mut one: impl FnMut(&mut Ui, f32, usize)) {
    let all = ui.available_width();
    let fit = ((all + gap) / (least + gap)).floor().max(1.0) as usize;
    let wide = ((all + gap) / fit as f32 - gap).floor();
    for from in (0..count).step_by(fit) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            (from..count.min(from + fit)).for_each(|i| one(ui, wide, i));
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
}
