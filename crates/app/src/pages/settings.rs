use crate::{
    Window,
    notices::reveal,
    state::For,
    theme,
    widgets::{self, Look},
};
use egui::{Align, Layout, OpenUrl, RichText, Ui};
use skald_hub_core::{Change, Command, Lang, VERSION, settings::Appearance};
use std::path::Path;

const SOURCE: &str = "https://github.com/skaldengine/hub";
const GUIDE: &str = "https://skaldengine.github.io/skald/docs/getting-started.html";

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("settings.title"), "", |_| {});
    widgets::card(ui, theme::stripe(), |ui| {
        line(ui, w.say.t("settings.language"), |ui| {
            for (lang, name) in [(Lang::De, "Deutsch"), (Lang::En, "English")] {
                if choice(ui, w.say.0 == lang, name) {
                    let new = Change { language: Some(lang), ..Change::default() };
                    w.start(ui.ctx(), Command::Settings(new));
                }
            }
        });
        ui.separator();
        line(ui, w.say.t("settings.appearance"), |ui| {
            let now = w.data.settings.appearance;
            for (look, key) in [
                (Appearance::Dark, "settings.dark"),
                (Appearance::Light, "settings.light"),
                (Appearance::System, "settings.system"),
            ] {
                if choice(ui, now == look, w.say.t(key)) {
                    w.look = None;
                    w.data.settings.appearance = look;
                    let new = Change { appearance: Some(look), ..Change::default() };
                    w.start(ui.ctx(), Command::Settings(new));
                }
            }
        });
        ui.separator();
        let folder = w.data.settings.projects(&w.hub);
        place(w, ui, "settings.projects", &folder, |w, ui| {
            if widgets::button(ui, Look::Plain, None, w.say.t("settings.change")).clicked() {
                w.pick(ui.ctx(), For::Settings);
            }
        });
        ui.separator();
        let home = w.hub.home.clone();
        place(w, ui, "settings.home", &home, |w, ui| {
            let tip = w.say.t("settings.home_tip");
            if widgets::button(ui, Look::Plain, None, w.say.t("settings.show")).on_hover_text(tip).clicked() {
                reveal(&home);
            }
        });
        ui.separator();
        ui.add_space(4.0);
        widgets::marks(ui);
        let mut on = w.data.settings.check_updates;
        if ui.checkbox(&mut on, w.say.t("settings.updates")).changed() {
            let new = Change { check_updates: Some(on), ..Change::default() };
            w.start(ui.ctx(), Command::Settings(new));
        }
        ui.add_space(4.0);
    });

    widgets::heading(ui, w.say.t("settings.about"));
    widgets::card(ui, theme::stripe(), |ui| {
        line(ui, &w.say.f("settings.version", &[("version", &VERSION)]), |ui| {
            if w.work.find(|c| *c == Command::Update { check: true }).is_some() {
                ui.spinner();
            } else if widgets::button(ui, Look::Plain, None, w.say.t("settings.check")).clicked() {
                w.by_hand = true;
                w.start(ui.ctx(), Command::Update { check: true });
            }
        });
        ui.horizontal(|ui| {
            widgets::text(ui, w.say.t("settings.licence"), theme::weak());
            for (key, url) in [("settings.guide", GUIDE), ("settings.source", SOURCE)] {
                ui.add_space(6.0);
                if widgets::link(ui, w.say.t(key)).clicked() {
                    ui.ctx().open_url(OpenUrl::new_tab(url));
                }
            }
        });
    });
}

fn choice(ui: &mut Ui, on: bool, words: &str) -> bool {
    let ink = if on { theme::accent_ink() } else { theme::text() };
    ui.selectable_label(on, RichText::new(words).color(ink)).clicked()
}

fn line(ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        widgets::text(ui, title, theme::bright());
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
}

fn place(w: &mut Window, ui: &mut Ui, title: &str, path: &Path, button: impl FnOnce(&mut Window, &mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(44.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            button(w, ui);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                widgets::text(ui, w.say.t(title), theme::bright());
                widgets::line(ui, &path.display().to_string(), theme::weak());
            });
        });
    });
}
