use crate::{
    pictures::Picture,
    theme::{self, icons},
    widgets::{self, Cover},
};
use egui::{Align, CursorIcon, Layout, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};

pub struct Row<'a> {
    pub title: &'a str,
    pub path: &'a str,
    pub about: &'a str,
    pub warns: bool,
    pub picture: Picture,
    pub opens: bool,
}

const HIGH: f32 = 88.0;
const PAD: f32 = 10.0;
const ROUND: f32 = 14.0;

pub fn show<T>(ui: &mut Ui, row: &Row, buttons: impl FnOnce(&mut Ui) -> Option<T>) -> (bool, Option<T>) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::empty());
    let click = ui.interact(r, resp.id.with("row"), Sense::CLICK);
    let hot = row.opens && click.hovered();
    let line = widgets::edge(ui, click.id, hot);
    ui.painter().rect(r, ROUND, theme::panel(), Stroke::new(1.0, line), StrokeKind::Inside);
    let high = HIGH - 2.0 * PAD;
    let picture = Rect::from_min_size(r.min + vec2(PAD, PAD), vec2((high * 16.0 / 9.0).round(), high));
    let cover = Cover { id: click.id, picture: &row.picture, icon: icons::CUBE, hot };
    widgets::cover(ui, &cover, picture, 8.0);

    let right = Rect::from_min_max(r.min + vec2(r.width() * 0.4, 0.0), r.max - vec2(14.0, 0.0));
    let builder = UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center));
    let mut inside = ui.new_child(builder);
    let hit = buttons(&mut inside);

    let at = picture.right_top() + vec2(16.0, 2.0);
    let wide = inside.min_rect().left() - at.x - 16.0;
    let ink = if row.warns { theme::warn() } else { theme::soft() };
    for (words, font, color, down) in [
        (row.title, theme::bold(16.0), theme::bright(), 0.0),
        (row.path, theme::body(13.0), theme::soft(), 24.0),
        (row.about, theme::body(13.0), ink, 44.0),
    ] {
        let galley = widgets::cut(ui, words, font, color, wide);
        ui.painter().galley(at + vec2(0.0, down), galley, color);
    }
    if hot {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (hit.is_none() && row.opens && click.clicked(), hit)
}
