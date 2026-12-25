use crate::{
    Window,
    theme::{self, icons},
    widgets,
};
use egui::{Align2, CursorIcon, Galley, OpenUrl, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, vec2};
use skald_hub_core::learn::Entry;
use std::sync::Arc;

const GROUPS: [&str; 4] = ["start", "make", "look", "help"];

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("learn.title"), w.say.t("learn.about"), |_| {});
    let other = |e: &&Entry| !GROUPS.contains(&e.group.as_str());
    for group in GROUPS {
        let all: Vec<&Entry> = w.data.learn.iter().filter(|e| e.group == group).collect();
        section(w, ui, w.say.t(&format!("learn.group.{group}")), &all);
    }
    let all: Vec<&Entry> = w.data.learn.iter().filter(other).collect();
    section(w, ui, w.say.t("learn.group.other"), &all);
}

fn section(w: &Window, ui: &mut Ui, title: &str, all: &[&Entry]) {
    if all.is_empty() {
        return;
    }
    widgets::heading(ui, title);
    let gap = 10.0;
    let count = if ui.available_width() > 620.0 { 2 } else { 1 };
    let wide = (ui.available_width() - gap * (count - 1) as f32) / count as f32;
    for line in all.chunks(count) {
        let about = |e: &&Entry| widgets::lines(ui, e.about(w.say.0), theme::body(12.0), theme::WEAK, wide - 74.0, 2);
        let line: Vec<_> = line.iter().map(|e| (*e, about(e))).collect();
        let high = line.iter().map(|(_, about)| about.size().y).fold(0.0, f32::max) + 47.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            line.into_iter().for_each(|(e, about)| entry(w, ui, e, about, vec2(wide, high)));
        });
    }
    ui.add_space(6.0);
}

fn entry(w: &Window, ui: &mut Ui, e: &Entry, about: Arc<Galley>, size: Vec2) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let title = e.title(w.say.0);
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, title));
    let hot = resp.hovered();
    let (fill, line) = if hot { (theme::RAISED, theme::EDGE) } else { (theme::STRIPE, theme::LINE) };
    ui.painter().rect(r, 8.0, fill, Stroke::new(1.0, line), StrokeKind::Inside);
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 8.0, Stroke::new(1.5, theme::BRIGHT), StrokeKind::Inside);
        resp.scroll_to_me(None);
    }
    let middle = r.left_center() + vec2(30.0, 0.0);
    ui.painter().text(middle, Align2::CENTER_CENTER, sign(&e.icon), theme::body(23.0), theme::ACCENT);
    let at = r.min + vec2(58.0, 12.0);
    let words = widgets::cut(ui, title, theme::bold(14.0), theme::BRIGHT, size.x - 96.0);
    ui.painter().galley(at, words, theme::BRIGHT);
    ui.painter().galley(at + vec2(0.0, 20.0), about, theme::WEAK);
    if hot {
        let corner = r.right_top() + vec2(-16.0, 16.0);
        ui.painter().text(corner, Align2::CENTER_CENTER, icons::ARROW_SQUARE_OUT, theme::body(13.0), theme::WEAK);
    }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        ui.ctx().open_url(OpenUrl::new_tab(&e.url));
    }
}

fn sign(name: &str) -> &'static str {
    match name {
        "rocket-launch" => icons::ROCKET_LAUNCH,
        "mouse-simple" => icons::MOUSE_SIMPLE,
        "squares-four" => icons::SQUARES_FOUR,
        "cube" => icons::CUBE,
        "image-square" => icons::IMAGE_SQUARE,
        "chat-circle-text" => icons::CHAT_CIRCLE_TEXT,
        "globe" => icons::GLOBE,
        "robot" => icons::ROBOT,
        "game-controller" => icons::GAME_CONTROLLER,
        "cooking-pot" => icons::COOKING_POT,
        "puzzle-piece" => icons::PUZZLE_PIECE,
        "code" => icons::CODE,
        "lifebuoy" => icons::LIFEBUOY,
        "bug" => icons::BUG,
        "play" => icons::PLAY,
        "video" => icons::VIDEO_CAMERA,
        "download" => icons::DOWNLOAD_SIMPLE,
        _ => icons::BOOK_OPEN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_has_its_own_icon_and_a_known_group() {
        for e in skald_hub_core::learn::built_in() {
            assert_ne!(sign(&e.icon), icons::BOOK_OPEN, "{}", e.icon);
            assert!(GROUPS.contains(&e.group.as_str()), "{}", e.group);
        }
    }
}
