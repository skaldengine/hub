use super::buttons;
use crate::{motion, say::Say, theme};
use egui::{
    Align, Color32, CursorIcon, FontId, Galley, Label, Layout, Rect, Response, RichText, Role, Sense, Ui, WidgetInfo,
    text::{LayoutJob, TextWrapping},
    vec2,
};
use skald_hub_core as core;
use std::sync::Arc;

pub fn text(ui: &mut Ui, words: impl Into<String>, color: Color32) -> Response {
    ui.label(RichText::new(words).color(color))
}

pub fn paragraph(ui: &mut Ui, words: &str, color: Color32) -> Response {
    ui.add(Label::new(RichText::new(words).color(color)).wrap())
}

pub fn icon(ui: &mut Ui, sign: &str, font: FontId, color: Color32) {
    ui.label(RichText::new(sign).font(font).color(color));
}

pub fn badge(ui: &mut Ui, words: &str, color: Color32) -> Response {
    let name = words;
    let words = ui.painter().layout_no_wrap(words.into(), theme::medium(12.5), color);
    let (r, resp) = ui.allocate_exact_size(words.size() + vec2(18.0, 8.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, name));
    ui.painter().rect_filled(r, r.height() / 2.0, theme::quiet());
    ui.painter().galley(r.min + vec2(9.0, 4.0), words, color);
    resp
}

pub fn chip(ui: &mut Ui, words: &str, tip: &str) -> Response {
    let words = ui.painter().layout_no_wrap(words.into(), theme::medium(12.5), theme::amber());
    let (r, resp) = ui.allocate_exact_size(words.size() + vec2(18.0, 8.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), tip));
    let hot = motion::mix(ui, resp.id.with("hot"), resp.hovered(), 1.0);
    let fill = theme::gold().gamma_multiply(0.18 + 0.16 * hot);
    ui.painter().rect_filled(r, r.height() / 2.0, fill);
    ui.painter().galley(r.min + vec2(9.0, 4.0), words, theme::amber());
    buttons::ring(ui, &resp, r, r.height() / 2.0);
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip)
}

pub fn fact(ui: &mut Ui, name: &str, value: &str) {
    ui.horizontal_top(|ui| {
        ui.set_min_height(28.0);
        ui.allocate_ui(vec2(170.0, 20.0), |ui| {
            ui.set_width(170.0);
            paragraph(ui, name, theme::soft());
        });
        ui.add(Label::new(RichText::new(value).color(theme::bright())).selectable(true).wrap());
    });
}

pub fn bar(ui: &mut Ui, share: Option<f32>, high: f32) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::hover());
    ui.painter().rect_filled(r, high / 2.0, theme::calm());
    let (from, to) = match share {
        Some(s) => (0.0, motion::near(ui.ctx(), resp.id, s.max(0.012))),
        None => {
            let t = (ui.input(|i| i.time) * 0.7).fract() as f32 * 1.3;
            ((t - 0.3).max(0.0), t.min(1.0))
        }
    };
    let fill = Rect::from_x_y_ranges(r.left() + r.width() * from..=r.left() + r.width() * to, r.y_range());
    ui.painter().rect_filled(fill, high / 2.0, theme::gold());
}

pub fn progress(ui: &mut Ui, say: Say, job: &core::Job) -> bool {
    let look = job.look();
    let mut stop = false;
    bar(ui, look.share(), 6.0);
    ui.horizontal(|ui| {
        text(ui, say.t(look.stage.key()), theme::bright());
        if look.total > 0 {
            text(ui, format!("{} / {}", say.size(look.done), say.size(look.total)), theme::soft());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let may = matches!(
                look.stage,
                core::Stage::Download
                    | core::Stage::Unpack
                    | core::Stage::Backup
                    | core::Stage::Move
                    | core::Stage::Check
            );
            if may && !job.stopped() {
                stop = buttons::link(ui, say.t("app.cancel")).clicked();
                ui.add_space(6.0);
            }
            if look.stage == core::Stage::Download && look.speed > 0 {
                let left = look.seconds.map(|s| format!(" · {}", say.left(s))).unwrap_or_default();
                text(ui, format!("{}/s{left}", say.size(look.speed)), theme::soft());
            }
        });
    });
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

pub fn line(ui: &mut Ui, words: &str, font: FontId, color: Color32) -> Response {
    let galley = cut(ui, words, font, color, ui.available_width());
    let short = galley.elided;
    let (r, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
    ui.painter().galley(r.min, galley, color);
    if short { resp.on_hover_text(words) } else { resp }
}
