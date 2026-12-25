use crate::{
    theme::{self, icons},
    widgets,
};
use egui::{
    Align, CornerRadius, CursorIcon, Layout, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, vec2,
};

pub struct Row<'a> {
    pub title: &'a str,
    pub path: &'a str,
    pub when: String,
    pub version: Option<&'a str>,
    pub tip: String,
    pub picture: Option<TextureHandle>,
    pub trouble: Option<String>,
    pub opens: bool,
}

pub enum Hit<T> {
    Row,
    Inside(T),
}

const HIGH: f32 = 78.0;

pub fn show<T>(ui: &mut Ui, row: &Row, buttons: impl FnOnce(&mut Ui) -> Option<T>) -> Option<Hit<T>> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::empty());
    let click = ui.interact(r, resp.id.with("row"), Sense::CLICK);
    let hot = row.opens && click.hovered();
    let (fill, line) = if hot { (theme::raised(), theme::edge()) } else { (theme::stripe(), theme::line()) };
    ui.painter().rect(r, 8.0, fill, Stroke::new(1.0, line), StrokeKind::Inside);
    let picture = Rect::from_min_size(r.min + vec2(10.0, 10.0), vec2(103.0, HIGH - 20.0));
    widgets::cover(ui, row.picture.as_ref(), icons::GAME_CONTROLLER, picture, CornerRadius::same(5));

    let right = Rect::from_min_max(r.min + vec2(r.width() * 0.5, 0.0), r.max - vec2(14.0, 0.0));
    let builder = UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center));
    let mut inside = ui.new_child(builder);
    let hit = buttons(&mut inside);
    if let Some(v) = row.version.filter(|_| row.trouble.is_none()) {
        inside.add_space(4.0);
        widgets::badge(&mut inside, &format!("Skald {v}"), theme::weak()).on_hover_text(&row.tip);
    }

    let at = picture.right_top() + vec2(16.0, 0.0);
    let wide = inside.min_rect().left() - at.x - 16.0;
    let title = widgets::cut(ui, row.title, theme::bold(15.0), theme::bright(), wide);
    ui.painter().galley(at, title, theme::bright());
    let path = widgets::cut(ui, row.path, theme::body(12.0), theme::weak(), wide);
    ui.painter().galley(at + vec2(0.0, 22.0), path, theme::weak());
    let (words, color) = match &row.trouble {
        Some(t) => (t.as_str(), theme::warn()),
        None => (row.when.as_str(), theme::faint()),
    };
    let last = widgets::cut(ui, words, theme::body(12.0), color, wide);
    ui.painter().galley(at + vec2(0.0, 41.0), last, color);

    if hot {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    match hit {
        Some(t) => Some(Hit::Inside(t)),
        None => (row.opens && click.clicked()).then_some(Hit::Row),
    }
}
