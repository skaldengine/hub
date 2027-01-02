use super::buttons::ring;
use crate::{motion, theme};
use egui::{
    Align2, Color32, CursorIcon, Id, Response, Role, Sense, Shape, Ui, WidgetInfo, epaint::RectShape, pos2, vec2,
};

pub fn choices<T: Copy + PartialEq>(ui: &mut Ui, name: &str, now: T, all: &[(T, &str)]) -> Option<T> {
    let values = all.iter().map(|a| a.0);
    slide(ui, name, theme::ink(), now, values, |ui, i, on| choice(ui, on, all[i].1))
}

pub fn icon_choices<T: Copy + PartialEq>(ui: &mut Ui, name: &str, now: T, all: &[(T, &str, &str)]) -> Option<T> {
    let values = all.iter().map(|a| a.0);
    slide(ui, name, theme::calm(), now, values, |ui, i, on| icon_choice(ui, on, all[i].1, all[i].2))
}

fn slide<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    fill: Color32,
    now: T,
    all: impl Iterator<Item = T>,
    one: impl Fn(&mut Ui, usize, bool) -> Response,
) -> Option<T> {
    let under = ui.painter().add(Shape::Noop);
    let mut new = None;
    for (i, value) in all.enumerate() {
        let resp = one(ui, i, value == now);
        if value == now {
            let at = motion::glide(ui.ctx(), Id::unique(("choices", name)), i, resp.rect);
            ui.painter().set(under, RectShape::filled(at, 10.0, fill));
        }
        if resp.clicked() {
            new = Some(value);
        }
    }
    new
}

fn choice(ui: &mut Ui, on: bool, text: &str) -> Response {
    let words = ui.painter().layout_no_wrap(text.into(), theme::medium(14.5), Color32::PLACEHOLDER);
    let (r, resp) = ui.allocate_exact_size(vec2(words.size().x + 24.0, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, text));
    let hot = motion::mix(ui, resp.id.with("hot"), resp.hovered() && !on, 1.0);
    let chosen = motion::mix(ui, resp.id.with("on"), on, 1.6);
    ui.painter().rect_filled(r, 10.0, theme::calm().gamma_multiply(hot));
    let ink = theme::soft().lerp_to_gamma(theme::bright(), hot).lerp_to_gamma(theme::on_ink(), chosen);
    ui.painter().galley(r.center() - words.size() / 2.0, words, ink);
    ring(ui, &resp, r, 10.0);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn icon_choice(ui: &mut Ui, on: bool, icon: &str, name: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, name));
    let hot = motion::mix(ui, resp.id.with("hot"), resp.hovered() && !on, 1.0);
    let ink = theme::soft().lerp_to_gamma(theme::bright(), if on { 1.0 } else { hot });
    ui.painter().rect_filled(r, 10.0, theme::calm().gamma_multiply(hot));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon, theme::body(18.0), ink);
    ring(ui, &resp, r, 10.0);
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name)
}

pub fn switch(ui: &mut Ui, on: bool, name: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, name));
    let t = motion::mix(ui, resp.id.with("on"), on, 1.5);
    let fill = theme::edge().lerp_to_gamma(theme::gold(), t);
    ui.painter().rect_filled(r, 13.0, fill);
    let x = egui::lerp(r.left() + 13.0..=r.right() - 13.0, t);
    ui.painter().circle_filled(pos2(x, r.center().y), 9.5, Color32::WHITE);
    ring(ui, &resp, r, 13.0);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
