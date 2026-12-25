use super::{buttons, icon_button};
use crate::{
    say::Say,
    theme::{self, icons},
};
use egui::{
    Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Galley, Layout, Margin, Rect, Response, RichText,
    Role, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo,
    text::{LayoutJob, TextWrapping},
    vec2,
};
use skald_hub_core as core;
use std::sync::Arc;

pub fn head(ui: &mut Ui, title: &str, about: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.add_space(2.0);
            ui.label(RichText::new(title).font(theme::bold(24.0)).color(theme::bright()));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
    if !about.is_empty() {
        ui.label(RichText::new(about).color(theme::weak()));
    }
    ui.add_space(16.0);
}

pub fn heading(ui: &mut Ui, title: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(title).font(theme::bold(14.5)).color(theme::bright()));
    ui.add_space(4.0);
}

pub fn text(ui: &mut Ui, words: impl Into<String>, color: Color32) -> Response {
    ui.label(RichText::new(words).color(color))
}

pub fn icon(ui: &mut Ui, sign: &str, font: FontId, color: Color32) {
    ui.label(RichText::new(sign).font(font).color(color));
}

pub fn wide(ui: &mut Ui, most: f32, add: impl FnOnce(&mut Ui)) {
    let width = ui.available_width().min(most);
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

pub fn card<R>(ui: &mut Ui, fill: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = Frame::new().fill(fill).stroke(Stroke::new(1.0, theme::line())).corner_radius(8);
    let inside = frame.inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    inside.inner
}

pub fn badge(ui: &mut Ui, words: &str, color: Color32) -> Response {
    let name = words;
    let words = ui.painter().layout_no_wrap(words.into(), theme::body(11.5), color);
    let (r, resp) = ui.allocate_exact_size(words.size() + vec2(14.0, 6.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, name));
    ui.painter().rect_filled(r, 9.0, color.gamma_multiply(0.14));
    ui.painter().galley(r.min + vec2(7.0, 3.0), words, color);
    resp
}

pub fn bar(ui: &mut Ui, share: Option<f32>, high: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::hover());
    ui.painter().rect_filled(r, high / 2.0, theme::well());
    let (from, to) = match share {
        Some(s) => (0.0, s.max(0.012)),
        None => {
            let t = (ui.input(|i| i.time) * 0.7).fract() as f32 * 1.3;
            ((t - 0.3).max(0.0), t.min(1.0))
        }
    };
    let fill = Rect::from_x_y_ranges(r.left() + r.width() * from..=r.left() + r.width() * to, r.y_range());
    ui.painter().rect_filled(fill, high / 2.0, theme::accent());
}

pub fn progress(ui: &mut Ui, say: Say, job: &core::Job) -> bool {
    let look = job.look();
    let mut stop = false;
    ui.horizontal(|ui| {
        text(ui, say.t(look.stage.key()), theme::bright());
        if look.total > 0 {
            text(ui, format!("{} / {}", say.size(look.done), say.size(look.total)), theme::weak());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let may = matches!(look.stage, core::Stage::Download | core::Stage::Unpack | core::Stage::Backup);
            if may && !job.stopped() {
                stop = buttons::button(ui, buttons::Look::Quiet, None, say.t("app.cancel")).clicked();
            }
            if look.stage == core::Stage::Download && look.speed > 0 {
                let left = look.seconds.map(|s| format!(" · {}", say.left(s))).unwrap_or_default();
                text(ui, format!("{}/s{left}", say.size(look.speed)), theme::weak());
            }
        });
    });
    bar(ui, look.share(), 6.0);
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(if look.total > 0 { 100 } else { 33 }));
    stop
}

pub fn lines(ui: &Ui, words: &str, font: FontId, color: Color32, width: f32, most: usize) -> Arc<Galley> {
    let mut job = LayoutJob::simple(words.into(), font, color, width.max(10.0));
    job.wrap.max_rows = most;
    ui.painter().layout_job(job)
}

pub fn cut(ui: &Ui, words: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(words.into(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width.max(10.0));
    ui.painter().layout_job(job)
}

pub fn line(ui: &mut Ui, words: &str, color: Color32) -> Response {
    let galley = cut(ui, words, theme::body(12.5), color, ui.available_width());
    let short = galley.elided;
    let (r, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(r.min, galley, color);
    if short { resp.on_hover_text(words) } else { resp }
}

pub fn field_id(name: &str) -> egui::Id {
    egui::Id::unique(("field", name))
}

pub fn field(ui: &mut Ui, sign: Option<&str>, words: &mut String, hint: &str, name: &str) -> Response {
    let id = field_id(name);
    let focus = ui.memory(|m| m.has_focus(id));
    let line = if focus { theme::accent_ink() } else { theme::edge() };
    let (r, around) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::CLICK);
    ui.painter().rect(r, 5.0, theme::well(), Stroke::new(1.0, line), StrokeKind::Inside);
    let mut inside = r.shrink2(vec2(11.0, 0.0));
    if let Some(sign) = sign {
        ui.painter().text(
            r.left_center() + vec2(20.0, 0.0),
            Align2::CENTER_CENTER,
            sign,
            theme::body(15.0),
            theme::weak(),
        );
        inside.min.x += 23.0;
    }
    let font = theme::body(13.5);
    let high = ui.fonts_mut(|f| f.row_height(&font)) + ui.spacing().extra_text_line_spacing;
    let inside = Rect::from_center_size(inside.center(), vec2(inside.width(), high));
    let layout = Layout::left_to_right(Align::Min);
    let edit = TextEdit::singleline(words).id(id).font(font).hint_text(hint).frame(Frame::NONE);
    let edit = edit.desired_width(inside.width()).char_limit(80);
    let resp = ui.new_child(UiBuilder::new().max_rect(inside).layout(layout)).add(edit);
    if around.on_hover_cursor(CursorIcon::Text).clicked() {
        resp.request_focus();
    }
    let label = name.to_string();
    ui.ctx().accesskit_node_builder(id, |node| node.set_label(label));
    resp
}

pub fn marks(ui: &mut Ui) {
    let all = &mut ui.visuals_mut().widgets;
    for look in [&mut all.inactive, &mut all.hovered] {
        look.bg_fill = theme::well();
        look.bg_stroke = Stroke::new(1.0, theme::weak());
    }
}

pub fn fact(ui: &mut Ui, name: &str, value: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(130.0, 22.0), Sense::hover());
        let font = theme::body(13.5);
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, name, font, theme::weak());
        ui.add(egui::Label::new(RichText::new(value).color(theme::bright())).selectable(true).wrap());
    });
}

pub fn note(ui: &mut Ui, sign: &str, color: Color32, add: impl FnOnce(&mut Ui)) {
    note_with(ui, sign, color, add, |_| ());
}

pub fn note_with<R>(
    ui: &mut Ui,
    sign: &str,
    color: Color32,
    add: impl FnOnce(&mut Ui),
    below: impl FnOnce(&mut Ui) -> R,
) -> R {
    let frame = Frame::new().fill(theme::raised()).stroke(Stroke::new(1.0, theme::line()));
    let frame = frame.corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(14, 9));
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                icon(ui, sign, theme::solid(18.0), color);
                add(ui);
            });
            below(ui)
        })
        .inner
}

pub fn menu(ui: &mut Ui, tip: &str, add: impl FnOnce(&mut Ui)) {
    let button = icon_button(ui, icons::DOTS_THREE, tip);
    egui::Popup::menu(&button).width(220.0).show(|ui| {
        ui.set_min_width(210.0);
        add(ui);
    });
}
