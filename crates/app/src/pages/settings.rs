use crate::{
    Window,
    notices::reveal,
    state::For,
    theme,
    widgets::{self, Look},
};
use egui::{Align, Layout, OpenUrl, RichText, Ui};
use skald_hub_core::{Command, Lang, VERSION};
use std::path::Path;

const SOURCE: &str = "https://github.com/skaldengine/hub";

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("settings.title"), "", |_| {});
    let change = |language, check_updates| Command::Settings { language, projects: None, check_updates };
    widgets::card(ui, theme::STRIPE, |ui| {
        line(ui, w.say.t("settings.language"), |ui| {
            for (lang, name) in [(Lang::De, "Deutsch"), (Lang::En, "English")] {
                let look = if w.say.0 == lang { theme::ACCENT } else { theme::TEXT };
                let words = RichText::new(name).color(look);
                if ui.selectable_label(w.say.0 == lang, words).clicked() {
                    w.start(ui.ctx(), change(Some(lang), None));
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
            w.start(ui.ctx(), change(None, Some(on)));
        }
        ui.add_space(4.0);
    });

    widgets::heading(ui, w.say.t("settings.keys"));
    widgets::card(ui, theme::STRIPE, |ui| {
        let ctrl = w.say.t("app.ctrl");
        for (keys, what) in [
            (&*format!("{ctrl}+1 … 5"), "settings.keys_pages"),
            (&*format!("{ctrl}+N"), "settings.keys_new"),
            (&*format!("{ctrl}+O"), "settings.keys_add"),
            ("F5", "settings.keys_refresh"),
            ("Esc", "settings.keys_back"),
            ("Tab", "settings.keys_move"),
            ("Enter", "settings.keys_press"),
        ] {
            widgets::fact(ui, keys, w.say.t(what));
        }
    });

    widgets::heading(ui, w.say.t("settings.about"));
    widgets::card(ui, theme::STRIPE, |ui| {
        line(ui, &w.say.f("settings.version", &[("version", &VERSION)]), |ui| {
            if w.work.find(|c| *c == Command::Update { check: true }).is_some() {
                ui.spinner();
            } else if widgets::button(ui, Look::Plain, None, w.say.t("settings.check")).clicked() {
                w.by_hand = true;
                w.start(ui.ctx(), Command::Update { check: true });
            }
        });
        ui.horizontal(|ui| {
            widgets::text(ui, w.say.t("settings.licence"), theme::WEAK);
            if widgets::link(ui, w.say.t("settings.source")).clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(SOURCE));
            }
        });
    });
}

fn line(ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(34.0);
        widgets::text(ui, title, theme::BRIGHT);
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
}

fn place(w: &mut Window, ui: &mut Ui, title: &str, path: &Path, button: impl FnOnce(&mut Window, &mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(44.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            button(w, ui);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                widgets::text(ui, w.say.t(title), theme::BRIGHT);
                widgets::line(ui, &path.display().to_string(), theme::WEAK);
            });
        });
    });
}
