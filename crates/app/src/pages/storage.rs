use crate::{
    Dialog, Window,
    notices::reveal,
    theme::{self, icons},
    widgets,
};
use egui::{Align, Color32, Layout, Rect, Sense, Ui, vec2};
use skald_hub_core::clean;

type Share = (&'static str, u64, Color32);

pub fn show(w: &mut Window, ui: &mut Ui) {
    let Some(s) = w.data.storage.clone() else { return };
    let all = s.versions + s.backups + s.downloads;
    if all == 0 {
        return;
    }
    let shares: Vec<Share> = [
        ("app.versions", s.versions, theme::gold()),
        ("storage.backups", s.backups, theme::bright()),
        ("storage.downloads", s.downloads, theme::edge()),
    ]
    .into_iter()
    .filter(|s| s.1 > 0)
    .collect();
    ui.add_space(14.0);
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            widgets::icon(ui, icons::HARD_DRIVES, theme::body(20.0), theme::soft());
            let words = w.say.f("storage.used", &[("size", &w.say.size(all))]);
            ui.label(theme::big(&words, 15.5, theme::bright(), ui.available_width()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, icons::FOLDER_OPEN, w.say.t("versions.show")).clicked() {
                    reveal(&w.hub.home);
                }
                if let Some(free) = s.free {
                    widgets::text(ui, w.say.f("storage.free", &[("size", &w.say.size(free))]), theme::soft());
                }
            });
        });
        if shares.len() > 1 {
            bar(w, ui, &shares, all);
        }
        tidy(w, ui, s.downloads);
    });
}

fn bar(w: &Window, ui: &mut Ui, shares: &[Share], all: u64) {
    const GAP: f32 = 2.0;
    const LEAST: f32 = 4.0;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let room = r.width() - (GAP + LEAST) * shares.len() as f32;
    let mut x = r.left();
    for (_, size, color) in shares {
        let wide = LEAST + room * (*size as f64 / all as f64) as f32;
        ui.painter().rect_filled(Rect::from_min_size(egui::pos2(x, r.top()), vec2(wide, r.height())), 3.0, *color);
        x += wide + GAP;
    }
    ui.horizontal(|ui| {
        for (key, size, color) in shares {
            let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, *color);
            widgets::text(ui, format!("{} {}", w.say.t(key), w.say.size(*size)), theme::soft());
            ui.add_space(8.0);
        }
    });
}

fn tidy(w: &mut Window, ui: &mut Ui, downloads: u64) {
    let projects = w.data.projects.as_deref().unwrap_or_default();
    let old = clean::unused(&w.data.versions.installed, projects);
    let loading = w.work.installs().next().is_some();
    if loading || old.is_empty() && downloads == 0 {
        return;
    }
    let ids: Vec<&str> = old.iter().map(|v| v.id.as_str()).collect();
    let size = w.say.size(old.iter().map(|v| v.size).sum());
    let words = match ids.as_slice() {
        [] => w.say.t("storage.rest").into(),
        ids => w.say.f("clean.about", &[("versions", &ids.join(", ")), ("size", &size)]),
    };
    ui.add_space(2.0);
    ui.separator();
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), Layout::right_to_left(Align::Center), |ui| {
        if widgets::link(ui, w.say.t("clean.open")).clicked() {
            w.dialog = Some(Dialog::Clean(old));
        }
        ui.add_space(10.0);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            widgets::line(ui, &words, theme::body(14.0), theme::soft());
        });
    });
}
