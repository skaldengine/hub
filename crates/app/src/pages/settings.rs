use crate::{
    Window,
    notices::reveal,
    pick::For,
    widgets::{self, Look, setting},
};
use egui::{OpenUrl, Ui};
use skald_hub_core::{Change, Command, Lang, VERSION, settings::Appearance};

const SOURCE: &str = "https://github.com/skaldengine/hub";
const GUIDE: &str = "https://skaldengine.dev/docs/getting-started.html";

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("settings.title"), "", |_| {});
    widgets::card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        looks(w, ui);
        ui.separator();
        places(w, ui);
        ui.separator();
        let on = w.data.settings.check_updates;
        setting(ui, w.say.t("settings.updates"), w.say.t("settings.updates_tip"), |ui| {
            if widgets::switch(ui, on, w.say.t("settings.updates")) {
                w.start(ui.ctx(), Command::Settings(Change { check_updates: Some(!on), ..Change::default() }));
            }
        });
    });
    widgets::heading(ui, w.say.t("settings.about"));
    widgets::card(ui, |ui| about(w, ui));
}

fn looks(w: &mut Window, ui: &mut Ui) {
    setting(ui, w.say.t("settings.language"), "", |ui| {
        for (lang, name) in [(Lang::En, "English"), (Lang::De, "Deutsch")] {
            if widgets::choice(ui, w.say.0 == lang, name) {
                w.start(ui.ctx(), Command::Settings(Change { language: Some(lang), ..Change::default() }));
            }
        }
    });
    ui.separator();
    setting(ui, w.say.t("settings.appearance"), "", |ui| {
        let now = w.data.settings.appearance;
        for (look, key) in [
            (Appearance::System, "settings.system"),
            (Appearance::Dark, "settings.dark"),
            (Appearance::Light, "settings.light"),
        ] {
            if widgets::choice(ui, now == look, w.say.t(key)) {
                w.look = None;
                w.data.settings.appearance = look;
                w.start(ui.ctx(), Command::Settings(Change { appearance: Some(look), ..Change::default() }));
            }
        }
    });
}

fn places(w: &mut Window, ui: &mut Ui) {
    let folder = w.data.settings.projects(&w.hub).display().to_string();
    setting(ui, w.say.t("settings.projects"), &folder, |ui| {
        if widgets::button(ui, Look::Plain, None, w.say.t("settings.change")).clicked() {
            w.pick(ui.ctx(), For::Settings);
        }
    });
    ui.separator();
    let home = w.hub.home.clone();
    setting(ui, w.say.t("settings.home"), &home.display().to_string(), |ui| {
        let tip = w.say.t("settings.home_tip");
        if widgets::button(ui, Look::Plain, None, w.say.t("settings.show")).on_hover_text(tip).clicked() {
            reveal(&home);
        }
    });
}

fn about(w: &mut Window, ui: &mut Ui) {
    let name = w.say.f("settings.version", &[("version", &VERSION)]);
    setting(ui, &name, w.say.t("settings.licence"), |ui| {
        let asking = w.work.find(|c| *c == Command::Update { check: true }).is_some();
        let words = w.say.t("settings.check");
        if ui.add_enabled_ui(!asking, |ui| widgets::button(ui, Look::Plain, None, words).clicked()).inner {
            w.by_hand = true;
            w.start(ui.ctx(), Command::Update { check: true });
        }
        for (key, url) in [("settings.source", SOURCE), ("settings.guide", GUIDE)] {
            ui.add_space(8.0);
            if widgets::link(ui, w.say.t(key)).clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(url));
            }
        }
    });
}
