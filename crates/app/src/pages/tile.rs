use super::row::Row;
use crate::{
    theme::{self, icons},
    widgets::{self, Cover},
};
use egui::{Align, CornerRadius, CursorIcon, Layout, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};

const ROUND: u8 = 14;
const PAD: f32 = 14.0;
const BELOW: f32 = 112.0;

pub fn show<T>(ui: &mut Ui, wide: f32, row: &Row, buttons: impl FnOnce(&mut Ui) -> Option<T>) -> (bool, Option<T>) {
    let picture = vec2(wide, (wide * 9.0 / 16.0).round());
    let (r, resp) = ui.allocate_exact_size(picture + vec2(0.0, BELOW), Sense::empty());
    let click = ui.interact(r, resp.id.with("tile"), Sense::CLICK);
    let hot = row.opens && click.hovered();
    ui.painter().rect_filled(r, ROUND, theme::panel());
    let image = Rect::from_min_size(r.min, picture);
    let round = CornerRadius { nw: ROUND, ne: ROUND, sw: 0, se: 0 };
    let cover = Cover { id: click.id, picture: &row.picture, icon: icons::CUBE, hot };
    widgets::cover(ui, &cover, image, round);
    let line = widgets::edge(ui, click.id, hot);
    ui.painter().rect_stroke(r, ROUND, Stroke::new(1.0, line), StrokeKind::Inside);

    let at = image.left_bottom() + vec2(PAD, 11.0);
    let ink = if row.warns { theme::warn() } else { theme::soft() };
    for (words, font, color, down) in
        [(row.title, theme::bold(15.5), theme::bright(), 0.0), (row.about, theme::body(13.0), ink, 22.0)]
    {
        let galley = widgets::cut(ui, words, font, color, wide - 2.0 * PAD);
        ui.painter().galley(at + vec2(0.0, down), galley, color);
    }
    let foot = Rect::from_min_max(egui::pos2(r.left() + PAD, r.bottom() - 52.0), r.max - vec2(8.0, 8.0));
    let layout = Layout::right_to_left(Align::Center);
    let mut foot = ui.new_child(UiBuilder::new().max_rect(foot).layout(layout));
    foot.spacing_mut().item_spacing.x = 4.0;
    let hit = buttons(&mut foot);
    if hot {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (hit.is_none() && row.opens && click.clicked(), hit)
}
