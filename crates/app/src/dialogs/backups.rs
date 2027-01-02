use super::{end, title};
use crate::{
    Dialog, Window,
    actions::wish,
    notices::reveal,
    theme::{self, icons},
    widgets::{self, Look, paragraph},
};
use egui::{Align, Layout, ScrollArea, Ui};
use skald_hub_core::{
    Command, files,
    projects::{Backup, Project},
};

pub fn show(w: &mut Window, ui: &mut Ui, p: &Project) -> bool {
    let project = wish(p);
    let known = w.data.backups.get(&project).cloned();
    let ask = Command::Backups { project: project.clone() };
    if known.is_none() && w.work.find(|c| *c == ask).is_none() {
        w.start(ui.ctx(), ask);
    }
    title(ui, &w.say.f("backup.title", &[("title", &p.title)]));
    paragraph(ui, w.say.t("backup.about"), theme::soft());
    ui.add_space(8.0);
    let mut chosen = None;
    match known.as_deref() {
        None => drop(ui.spinner()),
        Some([]) => drop(widgets::text(ui, w.say.t("backup.none"), theme::bright())),
        Some(all) => {
            let high = (ui.ctx().content_rect().height() - 330.0).clamp(120.0, 320.0);
            let area = ScrollArea::vertical().id_salt("backups").max_height(high).min_scrolled_height(high);
            area.show(ui, |ui| {
                chosen = all.iter().filter(|b| one(w, ui, b)).last().cloned();
            });
        }
    }
    if let Some(b) = chosen {
        w.dialog = Some(Dialog::Restore(p.clone(), b));
        return true;
    }
    let making = w.work.find(|c| matches!(c, Command::Backup { project: q } if *q == project)).is_some();
    let words = w.say.t(if making { "app.working" } else { "projects.backup" });
    let (yes, no) = end(ui, w.say.t("app.close"), |ui| {
        let on = p.here && !making;
        ui.add_enabled_ui(on, |ui| widgets::button(ui, Look::Main, None, words).clicked()).inner
    });
    if yes {
        w.start(ui.ctx(), Command::Backup { project });
    }
    no
}

fn one(w: &Window, ui: &mut Ui, b: &Backup) -> bool {
    ui.horizontal(|ui| {
        ui.set_min_height(36.0);
        widgets::text(ui, w.say.moment(b.made, files::now()), theme::bright());
        let version = b.version.as_deref().map(|v| format!("{} · ", w.say.version(v))).unwrap_or_default();
        widgets::text(ui, format!("{version}{}", w.say.size(b.size)), theme::soft());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, icons::FOLDER_OPEN, w.say.t("projects.show")).clicked() {
                reveal(&b.file);
            }
            widgets::link(ui, w.say.t("backup.restore")).clicked()
        })
        .inner
    })
    .inner
}

pub fn restore(w: &mut Window, ui: &mut Ui, p: &Project, b: &Backup) -> bool {
    title(ui, &w.say.f("backup.ask", &[("title", &p.title)]));
    let when = w.say.moment(b.made, files::now());
    paragraph(ui, &w.say.f("backup.from", &[("when", &when)]), theme::bright());
    paragraph(ui, w.say.t(if p.here { "backup.safe" } else { "backup.whole" }), theme::soft());
    let words = w.say.t("backup.restore");
    let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Main, None, words).clicked());
    if yes {
        w.start(ui.ctx(), Command::Restore { project: wish(p), backup: Some(b.file.clone()) });
    }
    yes || no
}
