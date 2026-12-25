use crate::theme;
use egui::{Color32, CursorIcon, FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Main,
    Plain,
    Quiet,
    Bad,
}

pub fn ring(ui: &Ui, resp: &Response, r: Rect, round: f32) {
    if resp.has_focus() {
        let line = Stroke::new(1.5, theme::BRIGHT);
        ui.painter().rect_stroke(r.expand(2.5), round + 2.5, line, StrokeKind::Outside);
        resp.scroll_to_me(None);
    }
}

fn colors(ui: &Ui, look: Look, resp: &Response) -> (Color32, Color32, Color32) {
    let on = ui.is_enabled();
    let (hover, down) = (on && resp.hovered(), on && resp.is_pointer_button_down_on());
    let step = |a, b, c| {
        if down {
            c
        } else if hover {
            b
        } else {
            a
        }
    };
    match look {
        Look::Main => {
            let light = Color32::from_rgb(0xff, 0xc5, 0x80);
            (step(theme::ACCENT, light, theme::ACCENT_DIM), Color32::TRANSPARENT, theme::ON_ACCENT)
        }
        Look::Plain => {
            let line = if hover { theme::EDGE } else { theme::LINE };
            (step(theme::RAISED, theme::HOVER, theme::PRESSED), line, step(theme::TEXT, theme::BRIGHT, theme::BRIGHT))
        }
        Look::Quiet => {
            let fill = step(Color32::TRANSPARENT, theme::HOVER, theme::PRESSED);
            (fill, Color32::TRANSPARENT, step(theme::WEAK, theme::BRIGHT, theme::BRIGHT))
        }
        Look::Bad => (step(theme::BAD, Color32::from_rgb(0xff, 0x8b, 0x84), theme::BAD), theme::BAD, theme::ON_ACCENT),
    }
}

fn sized(ui: &mut Ui, look: Look, icon: Option<&str>, text: &str, high: f32, size: f32, least: f32) -> Response {
    let strong = matches!(look, Look::Main | Look::Bad);
    let font = if strong { theme::bold(size) } else { theme::body(size) };
    let lay = |t: &str, f: FontId| ui.painter().layout_no_wrap(t.into(), f, Color32::PLACEHOLDER);
    let words = lay(text, font);
    let sign = icon.map(|i| lay(i, theme::body(size + 2.5)));
    let gap = if sign.is_some() { 7.0 } else { 0.0 };
    let before = sign.as_ref().map_or(0.0, |s| s.size().x) + gap;
    let pad = (high * 0.42).round();
    let wide = pad * 2.0 + before + words.size().x;
    let (r, resp) = ui.allocate_exact_size(vec2(wide.max(least), high), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    if ui.is_rect_visible(r) {
        let (fill, line, ink) = colors(ui, look, &resp);
        ui.painter().rect(r, 5.0, fill, Stroke::new(1.0, line), StrokeKind::Inside);
        let mut at = r.left_center() + vec2(pad + (r.width() - wide) / 2.0, 0.0);
        if let Some(s) = sign {
            let high = s.size().y;
            ui.painter().galley(at - vec2(0.0, high / 2.0), s, ink);
            at.x += before;
        }
        let high = words.size().y;
        ui.painter().galley(at - vec2(0.0, high / 2.0), words, ink);
        ring(ui, &resp, r, 5.0);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn button(ui: &mut Ui, look: Look, icon: Option<&str>, text: &str) -> Response {
    sized(ui, look, icon, text, 32.0, 13.5, 0.0)
}

pub fn big(ui: &mut Ui, icon: Option<&str>, text: &str) -> Response {
    sized(ui, Look::Main, icon, text, 42.0, 15.5, 0.0)
}

pub fn full(ui: &mut Ui, icon: Option<&str>, text: &str) -> Response {
    let wide = ui.available_width();
    sized(ui, Look::Main, icon, text, 42.0, 15.5, wide)
}

pub fn icon_button(ui: &mut Ui, icon: &str, tip: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tip));
    if ui.is_rect_visible(r) {
        let (fill, _, ink) = colors(ui, Look::Quiet, &resp);
        ui.painter().rect_filled(r, 5.0, fill);
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, icon, theme::body(17.0), ink);
        ring(ui, &resp, r, 5.0);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip)
}

pub fn link(ui: &mut Ui, text: &str) -> Response {
    let words = ui.painter().layout_no_wrap(text.into(), theme::body(13.5), Color32::PLACEHOLDER);
    let (r, resp) = ui.allocate_exact_size(words.size() + vec2(0.0, 6.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), text));
    let ink = if resp.hovered() { theme::BRIGHT } else { theme::LINK };
    ui.painter().galley(r.min + vec2(0.0, 3.0), words, ink);
    ring(ui, &resp, r, 3.0);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn nav(ui: &mut Ui, icon: &str, text: &str, on: bool, tip: &str, dot: Option<Color32>) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, text));
    if ui.is_rect_visible(r) {
        let fill = match (on, resp.hovered()) {
            (true, _) => theme::RAISED,
            (_, true) => theme::STRIPE,
            _ => Color32::TRANSPARENT,
        };
        ui.painter().rect_filled(r, 6.0, fill);
        if on {
            let bar = Rect::from_min_size(r.min + vec2(0.0, 10.0), vec2(3.0, 18.0));
            ui.painter().rect_filled(bar, 1.5, theme::ACCENT);
        }
        let ink = if on || resp.hovered() { theme::BRIGHT } else { theme::TEXT };
        let sign = if on { theme::solid(18.0) } else { theme::body(18.0) };
        let shine = if on { theme::ACCENT } else { theme::WEAK };
        let middle = egui::Align2::LEFT_CENTER;
        ui.painter().text(r.left_center() + vec2(14.0, 0.0), middle, icon, sign, shine);
        ui.painter().text(r.left_center() + vec2(42.0, 0.0), middle, text, theme::body(14.0), ink);
        if let Some(color) = dot {
            ui.painter().circle_filled(r.right_center() - vec2(16.0, 0.0), 3.5, color);
        }
        ring(ui, &resp, r.shrink(3.0), 4.0);
    }
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}
