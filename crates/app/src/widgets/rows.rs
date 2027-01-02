use super::{
    buttons::{icon_button, ring},
    cut, paragraph, text,
};
use crate::{
    motion,
    theme::{self, icons},
};
use egui::{
    Align2, Color32, CursorIcon, Frame, Label, Margin, Rect, RichText, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder,
    WidgetInfo, vec2,
};

pub struct Pick<'a> {
    pub title: &'a str,
    pub about: &'a str,
    pub right: &'a str,
    pub good: bool,
    pub on: bool,
    pub may: bool,
}

pub struct Act<'a> {
    pub sign: &'a str,
    pub tip: &'a str,
    pub may: bool,
}

pub fn label(ui: &mut Ui, words: &str) {
    ui.add_space(10.0);
    text(ui, words, theme::soft());
}

pub fn small(ui: &mut Ui, words: &str) {
    ui.add_space(2.0);
    ui.add(Label::new(RichText::new(words).font(theme::body(13.0)).color(theme::soft())).wrap());
}

pub fn bright_card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let line = Stroke::new(1.5, theme::gold());
    let frame = Frame::new().fill(theme::panel()).stroke(line).corner_radius(14);
    let inside = frame.inner_margin(Margin::symmetric(18, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    inside.inner
}

pub fn sheet(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let frame = Frame::new().fill(theme::panel()).stroke(Stroke::new(1.0, theme::line())).corner_radius(14);
    frame.inner_margin(Margin::same(6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        add(ui);
    });
}

pub fn part(ui: &mut Ui, name: &str, right: &str, on: Option<bool>) -> bool {
    let sense = if on.is_some() { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), sense);
    let ticked = on.unwrap_or(true);
    let may = on.is_some() && ui.is_enabled();
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, may, ticked, name));
    let hot = motion::mix(ui, resp.id.with("hot"), on.is_some() && resp.hovered(), 1.0);
    ui.painter().rect_filled(r.expand2(vec2(8.0, 0.0)), 9.0, theme::quiet().gamma_multiply(hot));
    let tick = Rect::from_center_size(r.left_center() + vec2(10.0, 0.0), vec2(20.0, 20.0));
    let t = motion::mix(ui, resp.id.with("tick"), ticked, 1.5);
    let (fill, ink) = if on.is_some() { (theme::gold(), theme::night()) } else { (theme::calm(), theme::soft()) };
    if t < 1.0 {
        let line = Stroke::new(1.5, theme::edge());
        ui.painter().rect(tick, 6.0, Color32::TRANSPARENT, line, StrokeKind::Inside);
    }
    if t > 0.0 {
        ui.painter().rect_filled(tick.shrink(6.0 * (1.0 - t)), 6.0, fill.gamma_multiply(t));
        let font = theme::bold(13.0);
        ui.painter().text(tick.center(), Align2::CENTER_CENTER, icons::CHECK, font, ink.gamma_multiply(t));
    }
    let right = cut(ui, right, theme::body(13.5), theme::soft(), 120.0);
    let wide = right.size().x;
    ui.painter().galley(r.right_center() - vec2(wide, right.size().y / 2.0), right, theme::soft());
    let words = cut(ui, name, theme::medium(14.5), theme::bright(), r.width() - wide - 42.0);
    ui.painter().galley(r.left_center() + vec2(32.0, -words.size().y / 2.0), words, theme::bright());
    ring(ui, &resp, r.expand2(vec2(5.0, 0.0)), 8.0);
    on.is_some() && resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn piece(ui: &mut Ui, name: &str, right: &str, on: bool, act: Option<Act>) -> bool {
    const BUTTON: f32 = 34.0;
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), BUTTON), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, name));
    let (sign, font, color) = match on {
        true => (icons::CHECK_CIRCLE, theme::solid(18.0), theme::good()),
        false => (icons::CIRCLE, theme::body(18.0), theme::edge()),
    };
    ui.painter().text(r.left_center() + vec2(9.0, -1.5), Align2::CENTER_CENTER, sign, font, color);
    let right = cut(ui, right, theme::body(14.0), theme::soft(), 120.0);
    let wide = right.size().x + BUTTON + 10.0;
    ui.painter().galley(r.right_center() - vec2(wide, right.size().y / 2.0), right, theme::soft());
    let ink = if on { theme::bright() } else { theme::soft() };
    let words = cut(ui, name, theme::medium(14.5), ink, r.width() - wide - 38.0);
    ui.painter().galley(r.left_center() + vec2(28.0, -words.size().y / 2.0), words, ink);
    let Some(act) = act else { return false };
    let place = Rect::from_center_size(r.right_center() - vec2(BUTTON / 2.0, 0.0), vec2(BUTTON, BUTTON));
    let mut inside = ui.new_child(UiBuilder::new().max_rect(place));
    inside.add_enabled_ui(act.may, |ui| icon_button(ui, act.sign, act.tip).clicked()).inner
}

pub fn pick(ui: &mut Ui, p: &Pick) -> bool {
    let sense = if p.may { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), sense);
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, p.may, p.on, p.title));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_description(format!("{}, {}", p.about, p.right)));
    let hot = motion::mix(ui, resp.id.with("hot"), p.may && resp.hovered(), 1.0);
    let chosen = motion::mix(ui, resp.id.with("on"), p.on, 1.4);
    let fill = theme::quiet().gamma_multiply(0.7 * hot).lerp_to_gamma(theme::calm(), chosen);
    ui.painter().rect_filled(r, 10.0, fill);
    let ink = if p.good { theme::good() } else { theme::soft() };
    let right = cut(ui, p.right, theme::medium(13.5), ink, r.width() * 0.45);
    let wide = right.size().x;
    let sign = if p.good { 22.0 } else { 0.0 };
    ui.painter().galley(r.right_center() - vec2(wide + 14.0, right.size().y / 2.0), right, ink);
    if p.good {
        let at = r.right_center() - vec2(wide + 14.0 + sign / 2.0 + 2.0, 1.5);
        ui.painter().text(at, Align2::CENTER_CENTER, icons::CHECK_CIRCLE, theme::solid(16.0), ink);
    }
    let room = r.width() - wide - sign - 42.0;
    let name = if p.may { theme::bright() } else { theme::soft() };
    let title = cut(ui, p.title, theme::bold(15.0), name, room);
    let about = cut(ui, p.about, theme::body(13.0), theme::soft(), room);
    let (one, two) = (title.size().y, about.size().y);
    let top = r.center().y - (one + two) / 2.0;
    ui.painter().galley(egui::pos2(r.left() + 16.0, top), title, name);
    ui.painter().galley(egui::pos2(r.left() + 16.0, top + one), about, theme::soft());
    ring(ui, &resp, r.shrink(2.0), 8.0);
    p.may && resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

pub fn hint(ui: &mut Ui, sign: &str, words: &str, color: Color32) {
    ui.horizontal_top(|ui| {
        super::icon(ui, sign, theme::solid(17.0), color);
        paragraph(ui, words, color);
    });
}
