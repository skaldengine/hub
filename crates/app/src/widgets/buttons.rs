use crate::theme;
use egui::{
    Align2, Color32, CursorIcon, FontId, Galley, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2,
    vec2,
};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Main,
    Plain,
    Quiet,
    Bad,
}

#[derive(Clone, Copy)]
struct Size {
    high: f32,
    font: f32,
    round: f32,
    pad: f32,
}

const SMALL: Size = Size { high: 36.0, font: 14.5, round: 10.0, pad: 14.0 };
const BIG: Size = Size { high: 44.0, font: 16.0, round: 12.0, pad: 20.0 };

pub fn ring(ui: &Ui, resp: &Response, r: Rect, round: f32) {
    if resp.has_focus() {
        let line = Stroke::new(2.0, theme::gold());
        ui.painter().rect_stroke(r.expand(3.0), round + 3.0, line, StrokeKind::Outside);
        resp.scroll_to_me(None);
    }
}

fn colors(ui: &Ui, look: Look, resp: &Response) -> (Color32, Color32) {
    let on = ui.is_enabled();
    let hot = on && (resp.hovered() || resp.is_pointer_button_down_on());
    let pick = |a, b| if hot { b } else { a };
    match look {
        Look::Main => (pick(theme::ink(), theme::ink_hover()), theme::on_ink()),
        Look::Plain => (pick(theme::calm(), theme::calm_hover()), theme::bright()),
        Look::Quiet => (pick(Color32::TRANSPARENT, theme::calm()), theme::bright()),
        Look::Bad => (pick(theme::bad(), theme::bad_hover()), theme::on_bad()),
    }
}

struct Inside {
    sign: Option<Arc<Galley>>,
    words: Arc<Galley>,
    wide: f32,
}

fn lay(ui: &Ui, size: Size, icon: Option<&str>, text: &str) -> Inside {
    let one = |t: &str, f: FontId| ui.painter().layout_no_wrap(t.into(), f, Color32::PLACEHOLDER);
    let words = one(text, theme::bold(size.font));
    let sign = icon.map(|i| one(i, theme::body(size.font + 2.5)));
    let wide = size.pad * 2.0 + words.size().x + sign.as_ref().map_or(0.0, |s| s.size().x + 8.0);
    Inside { sign, words, wide: wide.ceil() }
}

fn sized(ui: &mut Ui, look: Look, size: Size, icon: Option<&str>, text: &str, least: f32) -> Response {
    let inside = lay(ui, size, icon, text);
    let (r, resp) = ui.allocate_exact_size(vec2(inside.wide.max(least), size.high), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    if ui.is_rect_visible(r) {
        let (fill, ink) = colors(ui, look, &resp);
        ui.painter().rect_filled(r, size.round, fill);
        let mut at = r.left_center() + vec2(size.pad + (r.width() - inside.wide) / 2.0, 0.0);
        if let Some(s) = inside.sign {
            let wide = s.size().x;
            ui.painter().galley(at - vec2(0.0, s.size().y / 2.0), s, ink);
            at.x += wide + 8.0;
        }
        let high = inside.words.size().y;
        ui.painter().galley(at - vec2(0.0, high / 2.0), inside.words, ink);
        ring(ui, &resp, r, size.round);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn button(ui: &mut Ui, look: Look, icon: Option<&str>, text: &str) -> Response {
    sized(ui, look, SMALL, icon, text, 0.0)
}

pub fn big(ui: &mut Ui, icon: Option<&str>, text: &str) -> Response {
    sized(ui, Look::Main, BIG, icon, text, 0.0)
}

pub fn full(ui: &mut Ui, icon: Option<&str>, text: &str) -> Response {
    let wide = ui.available_width();
    sized(ui, Look::Main, BIG, icon, text, wide)
}

pub fn icon_button(ui: &mut Ui, icon: &str, tip: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tip));
    if ui.is_rect_visible(r) {
        let (fill, ink) = colors(ui, Look::Quiet, &resp);
        ui.painter().rect_filled(r, 10.0, fill);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, icon, theme::body(18.0), ink);
        ring(ui, &resp, r, 10.0);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip)
}

pub fn link(ui: &mut Ui, text: &str) -> Response {
    let words = ui.painter().layout_no_wrap(text.into(), theme::medium(14.5), Color32::PLACEHOLDER);
    let (r, resp) = ui.allocate_exact_size(words.size() + vec2(0.0, 6.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), text));
    let line = if resp.hovered() { theme::bright() } else { theme::edge() };
    ui.painter().galley(r.min + vec2(0.0, 3.0), words, theme::bright());
    ui.painter().hline(r.x_range(), r.bottom() - 2.0, Stroke::new(1.0, line));
    ring(ui, &resp, r, 4.0);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn nav(ui: &mut Ui, icon: &str, text: &str, on: bool, dot: Option<Color32>) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, text));
    if ui.is_rect_visible(r) {
        let fill = match (on, resp.hovered()) {
            (true, _) => theme::panel(),
            (_, true) => theme::panel().gamma_multiply(0.5),
            _ => Color32::TRANSPARENT,
        };
        ui.painter().rect_filled(r, 10.0, fill);
        if on {
            let bar = Rect::from_min_size(r.min + vec2(0.0, 11.0), vec2(3.0, 18.0));
            ui.painter().rect_filled(bar, 1.5, theme::gold());
        }
        let ink = if on || resp.hovered() { theme::bright() } else { theme::soft() };
        let (sign, font) =
            if on { (theme::solid(19.0), theme::bold(15.0)) } else { (theme::body(19.0), theme::medium(15.0)) };
        let shine = if on { theme::gold() } else { theme::soft() };
        let middle = Align2::LEFT_CENTER;
        ui.painter().text(r.left_center() + vec2(14.0, if on { -2.0 } else { 0.0 }), middle, icon, sign, shine);
        ui.painter().text(r.left_center() + vec2(44.0, 0.0), middle, text, font, ink);
        if let Some(color) = dot {
            ui.painter().circle_filled(r.right_center() - vec2(16.0, 0.0), 3.5, color);
        }
        ring(ui, &resp, r.shrink(3.0), 7.0);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn choice(ui: &mut Ui, on: bool, text: &str) -> bool {
    let words = ui.painter().layout_no_wrap(text.into(), theme::medium(14.5), Color32::PLACEHOLDER);
    let (r, resp) = ui.allocate_exact_size(vec2(words.size().x + 24.0, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, text));
    let (fill, ink) = match (on, resp.hovered()) {
        (true, _) => (theme::ink(), theme::on_ink()),
        (_, true) => (theme::calm(), theme::bright()),
        _ => (Color32::TRANSPARENT, theme::soft()),
    };
    ui.painter().rect_filled(r, 10.0, fill);
    ui.painter().galley(r.center() - words.size() / 2.0, words, ink);
    ring(ui, &resp, r, 10.0);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn icon_choice(ui: &mut Ui, on: bool, icon: &str, name: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, name));
    let hot = on || resp.hovered();
    let (fill, ink) = if hot { (theme::calm(), theme::bright()) } else { (Color32::TRANSPARENT, theme::soft()) };
    ui.painter().rect_filled(r, 10.0, fill);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon, theme::body(18.0), ink);
    ring(ui, &resp, r, 10.0);
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name).clicked()
}

pub fn switch(ui: &mut Ui, on: bool, name: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, name));
    let t = ui.ctx().animate_bool(resp.id, on);
    let fill = if on { theme::gold() } else { theme::edge() };
    ui.painter().rect_filled(r, 13.0, fill);
    let x = egui::lerp(r.left() + 13.0..=r.right() - 13.0, t);
    ui.painter().circle_filled(pos2(x, r.center().y), 9.5, Color32::WHITE);
    ring(ui, &resp, r, 13.0);
    resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
