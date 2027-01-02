use crate::{
    Window,
    notices::reveal,
    pick::For,
    widgets::{self, Look, setting},
};
use egui::{OpenUrl, Ui};
use skald_hub_core::{Change, Command, Lang, VERSION, settings::Appearance};
use std::path::PathBuf;

const SOURCE: &str = "https://github.com/skaldengine/hub";
const GUIDE: &str = "https://skaldengine.dev/docs/getting-started.html";

fn group(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    widgets::heading(ui, title);
    widgets::card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        add(ui);
    });
}

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("settings.title"), "", |_| {});
    widgets::card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        looks(w, ui);
    });
    group(ui, w.say.t("app.versions"), |ui| versions(w, ui));
    group(ui, w.say.t("settings.folders"), |ui| places(w, ui));
    group(ui, w.say.t("settings.about"), |ui| about(w, ui));
}

fn looks(w: &mut Window, ui: &mut Ui) {
    setting(ui, w.say.t("settings.language"), "", |ui| {
        for (lang, name) in [(Lang::En, "English"), (Lang::De, "Deutsch")] {
            if widgets::choice(ui, w.say.0 == lang, name) {
                w.set(ui.ctx(), Change { language: Some(lang), ..Change::default() });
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
                w.set(ui.ctx(), Change { appearance: Some(look), ..Change::default() });
            }
        }
    });
}

fn switch(w: &mut Window, ui: &mut Ui, title: &str, about: &str, on: bool, change: Change) {
    setting(ui, title, about, |ui| {
        if widgets::switch(ui, on, title) {
            w.set(ui.ctx(), change);
        }
    });
}

fn versions(w: &mut Window, ui: &mut Ui) {
    let (title, about) = (w.say.t("settings.new_version"), w.say.t("settings.new_version_tip"));
    setting(ui, title, about, |ui| {
        let now = w.data.settings.version.clone().filter(|v| w.data.versions.have(v).is_some());
        let name = |v: &Option<String>| v.as_ref().map_or(w.say.t("settings.newest").into(), |v| w.say.version(v));
        let mut chosen = now.clone();
        widgets::chooser(ui, "usual", 190.0, &name(&now), |ui| {
            let all = w.data.versions.installed.iter().map(|v| Some(v.id.clone()));
            for v in std::iter::once(None).chain(all) {
                let words = name(&v);
                ui.selectable_value(&mut chosen, v, words);
            }
        });
        if chosen != now {
            let version = Some(chosen.unwrap_or_else(|| "newest".into()));
            w.set(ui.ctx(), Change { version, ..Change::default() });
        }
    });
    ui.separator();
    let on = w.data.settings.fresh_nightly;
    let change = Change { fresh_nightly: Some(!on), ..Change::default() };
    let (title, about) = (w.say.t("settings.nightly"), w.say.t("settings.nightly_tip"));
    switch(w, ui, title, about, on, change);
}

fn places(w: &mut Window, ui: &mut Ui) {
    let projects = w.data.settings.projects(&w.hub);
    let versions = w.data.settings.versions(&w.hub);
    place(w, ui, "settings.projects", projects, Some(For::Settings));
    ui.separator();
    place(w, ui, "settings.versions", versions, Some(For::Versions));
    ui.separator();
    let home = w.hub.home.clone();
    place(w, ui, "settings.home", home, None);
}

fn place(w: &mut Window, ui: &mut Ui, key: &str, folder: PathBuf, change: Option<For>) {
    setting(ui, w.say.t(key), &folder.display().to_string(), |ui| {
        if widgets::button(ui, Look::Plain, None, w.say.t("settings.show")).clicked() {
            reveal(folder.ancestors().find(|f| f.is_dir()).unwrap_or(&folder));
        }
        if let Some(what) = change
            && widgets::button(ui, Look::Plain, None, w.say.t("settings.change")).clicked()
        {
            w.pick(ui.ctx(), what);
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
    ui.separator();
    let on = w.data.settings.check_updates;
    let change = Change { check_updates: Some(!on), ..Change::default() };
    let (title, about) = (w.say.t("settings.updates"), w.say.t("settings.updates_tip"));
    switch(w, ui, title, about, on, change);
}
