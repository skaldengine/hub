use super::buttons::ring;
use crate::{
    motion,
    theme::{self, icons},
};
use egui::{
    Align, Align2, ComboBox, CursorIcon, Frame, Layout, Popup, Rect, Response, Role, Sense, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, WidgetInfo, style::WidgetVisuals, vec2,
};

pub fn field(ui: &mut Ui, sign: Option<&str>, words: &mut String, hint: &str, name: &str) -> Response {
    let id = egui::Id::unique(("field", name));
    let focus = ui.memory(|m| m.has_focus(id));
    let line = if focus { Stroke::new(2.0, theme::gold()) } else { Stroke::new(1.0, theme::line()) };
    let (r, around) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::CLICK);
    ui.painter().rect(r, 10.0, theme::panel(), line, StrokeKind::Inside);
    let mut inside = r.shrink2(vec2(13.0, 0.0));
    if let Some(sign) = sign {
        let at = r.left_center() + vec2(22.0, 0.0);
        ui.painter().text(at, Align2::CENTER_CENTER, sign, theme::body(17.0), theme::soft());
        inside.min.x += 24.0;
    }
    let font = theme::body(15.0);
    let high = ui.fonts_mut(|f| f.row_height(&font)) + ui.spacing().extra_text_line_spacing;
    let inside = Rect::from_center_size(inside.center(), vec2(inside.width(), high));
    let layout = Layout::left_to_right(Align::Min);
    let edit = TextEdit::singleline(words).id(id).font(font).hint_text(hint).frame(Frame::NONE);
    let edit = edit.desired_width(inside.width()).char_limit(80).text_color(theme::bright());
    let resp = ui.new_child(UiBuilder::new().max_rect(inside).layout(layout)).add(edit);
    if around.on_hover_cursor(CursorIcon::Text).clicked() {
        resp.request_focus();
    }
    let label = name.to_string();
    ui.ctx().accesskit_node_builder(id, |node| node.set_label(label));
    resp
}

pub fn entry(ui: &mut Ui, sign: &str, words: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), words));
    let hot = motion::mix(ui, resp.id.with("hot"), resp.hovered(), 0.7);
    ui.painter().rect_filled(r, 9.0, theme::quiet().gamma_multiply(hot));
    let at = r.left_center();
    let middle = Align2::LEFT_CENTER;
    ui.painter().text(at + vec2(12.0, 0.0), middle, sign, theme::body(17.5), theme::soft());
    ui.painter().text(at + vec2(38.0, 0.0), middle, words, theme::medium(14.5), theme::bright());
    ring(ui, &resp, r.shrink(4.0), 7.0);
    let pressed = resp.on_hover_cursor(CursorIcon::PointingHand).clicked();
    if pressed {
        ui.close();
    }
    pressed
}

pub fn chooser(ui: &mut Ui, name: &str, wide: f32, shown: &str, add: impl FnOnce(&mut Ui)) {
    let arrow = |ui: &Ui, r: Rect, _: &WidgetVisuals, _: bool| {
        ui.painter().text(r.center(), Align2::CENTER_CENTER, icons::CARET_DOWN, theme::body(15.0), theme::bright());
    };
    let chosen = ComboBox::from_id_salt(name).width(wide).icon(arrow).selected_text(shown).show_ui(ui, add);
    ui.ctx().accesskit_node_builder(chosen.response.id, |node| node.set_label(name));
}

pub fn menu(button: &Response, add: impl FnOnce(&mut Ui)) {
    Popup::menu(button).width(236.0).gap(6.0).show(|ui| {
        ui.set_min_width(224.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui);
    });
}
