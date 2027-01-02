use super::{end, title};
use crate::{
    Window, notes,
    say::capital,
    theme,
    widgets::{self, Look, paragraph},
};
use egui::{ScrollArea, Ui};
use skald_hub_core::Command;

pub fn show(w: &mut Window, ui: &mut Ui, id: &str) -> bool {
    let release = w.data.versions.release(id).cloned();
    title(ui, &w.say.f("notes.title", &[("version", &w.say.version(id))]));
    let date = release.as_ref().map(|r| r.date.clone()).filter(|d| !d.is_empty());
    if let Some(date) = date {
        paragraph(ui, &capital(&w.say.f("versions.date", &[("date", &w.say.date(&date))])), theme::soft());
    }
    ui.add_space(6.0);
    let high = (ui.ctx().content_rect().height() - 290.0).max(160.0);
    let asking = w.work.find(|c| matches!(c, Command::List { .. })).is_some();
    let mut again = false;
    match release.as_ref().and_then(|r| r.text.as_deref()) {
        Some(text) => {
            let area = ScrollArea::vertical().id_salt(("notes", id)).max_height(high).auto_shrink([false, true]);
            let area = area.min_scrolled_height(high);
            area.show(ui, |ui| {
                ui.set_width(ui.available_width() - 14.0);
                notes::show(ui, text);
            });
        }
        None if asking => drop(ui.spinner()),
        None => {
            let words = match &w.data.versions.fail {
                Some(e) => e.say(w.say.0),
                None => w.say.t("notes.none").into(),
            };
            paragraph(ui, &words, theme::bright());
            again = w.data.versions.fail.is_some();
        }
    }
    let have = w.data.versions.installed.iter().any(|v| v.id == id) || w.installing(id).is_some();
    let may = !have && release.is_some_and(|r| r.package.is_some());
    let (install, retry) = (w.say.t("versions.install"), w.say.t("app.again"));
    let (yes, no) = end(ui, w.say.t("app.close"), |ui| {
        if again {
            return widgets::button(ui, Look::Main, None, retry).clicked();
        }
        may && widgets::button(ui, Look::Main, None, install).clicked()
    });
    if yes && again {
        w.start(ui.ctx(), Command::List { refresh: true });
        return no;
    }
    if yes {
        w.ask_order(Some(id.into()));
    }
    yes || no
}
