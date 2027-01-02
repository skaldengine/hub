use super::{storage, version};
use crate::{
    Window, motion,
    notices::reveal,
    pick::For,
    say::capital,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Color32, Layout, Response, Ui, vec2};
use skald_hub_core::{
    Command,
    card::{Able, Verdict},
    releases::Release,
};

pub fn show(w: &mut Window, ui: &mut Ui) {
    let (mut get, mut link) = (false, false);
    widgets::head(ui, w.say.t("app.versions"), w.say.t("versions.about"), |ui| {
        get = widgets::button(ui, Look::Main, Some(icons::PLUS), w.say.t("versions.get")).clicked();
        let words = w.say.t("versions.link");
        let add = match ui.available_width() < 400.0 {
            true => widgets::icon_button(ui, icons::FOLDER_PLUS, words),
            false => widgets::button(ui, Look::Plain, Some(icons::FOLDER_PLUS), words),
        };
        link = add.on_hover_text(w.say.t("versions.link_tip")).clicked();
        let asking = w.work.find(|c| matches!(c, Command::List { .. })).is_some();
        let (ctx, words) = (ui.ctx().clone(), w.say.t("versions.refresh"));
        let angle = |r: &Response| motion::turning(&ctx, r.id, asking);
        if widgets::turned_button(ui, icons::ARROW_CLOCKWISE, words, angle).clicked() && !asking {
            w.look_again(ui.ctx());
        }
    });
    if get {
        w.ask_order(None);
    }
    if link {
        w.pick(ui.ctx(), For::Link);
    }
    offline(w, ui);
    let coming: Vec<String> = w.work.installs().filter(|id| w.data.versions.have(id).is_none()).collect();
    for (i, id) in coming.iter().enumerate() {
        motion::item(ui, "versions", id, i, |ui| version::coming(w, ui, id));
        ui.add_space(4.0);
    }
    let slot = coming.len() + usize::from(w.data.fresh().is_some());
    fresh(w, ui);
    let all = w.data.versions.installed.clone();
    if all.is_empty() && coming.is_empty() {
        empty(w, ui);
    }
    for (i, v) in all.iter().enumerate() {
        motion::item(ui, "versions", &v.id, slot + i, |ui| version::show(w, ui, v));
        ui.add_space(4.0);
    }
    away(w, ui);
    motion::item(ui, "versions", "storage", slot + all.len(), |ui| storage::show(w, ui));
}

pub fn offline(w: &Window, ui: &mut Ui) {
    if let Some(e) = &w.data.versions.fail {
        let words = if e.passes() { w.say.t("app.offline").into() } else { e.say(w.say.0) };
        widgets::paragraph(ui, &words, theme::warn());
        ui.add_space(6.0);
    }
}

pub fn limit(w: &Window, id: &str) -> Option<(&'static str, Color32)> {
    let Some(Ok(r)) = &w.data.report else { return None };
    if r.verdict.needs_driver() || r.verdict == Verdict::TooOld {
        return None;
    }
    match r.able(id) {
        Able { solid: true, .. } => None,
        Able { flat: true, .. } => Some((w.say.t("versions.only_flat"), theme::soft())),
        _ => Some((w.say.t("versions.not_yet"), theme::warn())),
    }
}

pub fn about(w: &Window, r: &Release) -> String {
    let date = w.say.f("versions.date", &[("date", &w.say.date(&r.date))]);
    let size = r.package.as_ref().map_or_else(|| w.say.t("versions.not_here").into(), |p| w.say.size(p.size));
    capital(&format!("{date} · {size}"))
}

fn fresh(w: &mut Window, ui: &mut Ui) {
    let Some(r) = w.data.fresh().cloned().filter(|r| w.installing(&r.id).is_none()) else { return };
    let (mut now, mut more, mut notes) = (false, false, false);
    widgets::bright_card(ui, |ui| {
        let wide = ui.available_width() > 600.0;
        ui.horizontal(|ui| {
            widgets::icon(ui, icons::ARROW_CIRCLE_UP, theme::solid(28.0), theme::gold());
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let words = w.say.f("versions.fresh", &[("version", &r.id)]);
                ui.label(theme::big(&words, 16.0, theme::bright(), ui.available_width()));
                widgets::text(ui, about(w, &r), theme::soft());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let sign = Some(icons::DOWNLOAD_SIMPLE);
                now = widgets::button(ui, Look::Main, sign, w.say.t("versions.install")).clicked();
                more = widgets::button(ui, Look::Plain, None, w.say.t("versions.options")).clicked();
                if wide {
                    ui.add_space(6.0);
                    notes = widgets::link(ui, w.say.t("versions.notes")).clicked();
                }
            });
        });
    });
    ui.add_space(6.0);
    if now {
        w.start(ui.ctx(), w.install(&r.id));
    }
    if more {
        w.ask_order(Some(r.id.clone()));
    }
    if notes {
        w.notes(ui.ctx(), &r.id);
    }
}

fn empty(w: &mut Window, ui: &mut Ui) {
    let mut get = false;
    widgets::card(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(34.0);
            widgets::icon(ui, icons::STACK, theme::body(44.0), theme::edge());
            ui.add_space(6.0);
            ui.label(theme::big(w.say.t("versions.none"), 18.0, theme::bright(), ui.available_width()));
            let words = w.say.t("versions.none_about");
            widgets::text(ui, words, theme::soft());
            ui.add_space(10.0);
            get = widgets::button(ui, Look::Main, Some(icons::DOWNLOAD_SIMPLE), w.say.t("versions.pick")).clicked();
            ui.add_space(34.0);
        });
    });
    if get {
        w.ask_order(None);
    }
}

fn away(w: &mut Window, ui: &mut Ui) {
    for folder in w.data.versions.away.clone() {
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), Layout::right_to_left(Align::Center), |ui| {
            if widgets::link(ui, w.say.t("versions.forget")).clicked() {
                w.start(ui.ctx(), Command::Unlink { folder: folder.clone() });
            }
            if widgets::icon_button(ui, icons::FOLDER_OPEN, w.say.t("versions.show")).clicked() {
                reveal(&folder);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                widgets::icon(ui, icons::PLUGS, theme::body(18.0), theme::warn());
                let words = w.say.f("versions.away", &[("path", &folder.display())]);
                widgets::line(ui, &words, theme::body(14.0), theme::warn());
            });
        });
    }
}
