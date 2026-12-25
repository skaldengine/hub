use crate::{
    Data, Page, Window, notes,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Context, Frame, Id, Layout, Modal, RichText, ScrollArea, Shadow, Stroke, Ui, vec2};
use skald_hub_core::{Command, projects::Project, versions::Installed};

#[derive(Clone, Debug)]
pub enum Dialog {
    Remove(Installed),
    Change(Project, Option<String>),
    Notes(String),
}

impl Dialog {
    pub fn change(p: &Project, data: &Data) -> Self {
        let other = || data.versions.installed.iter().find(|v| p.version.as_ref() != Some(&v.id));
        let choice = data.better(p).or_else(|| other().map(|v| v.id.clone()));
        Dialog::Change(p.clone(), choice)
    }
}

pub fn show(w: &mut Window, ctx: &Context) {
    let Some(mut dialog) = w.dialog.take() else { return };
    let shadow = Shadow { offset: [0, 14], blur: 36, spread: 0, color: theme::shade(130) };
    let frame = Frame::new().fill(theme::popup()).stroke(Stroke::new(1.0, theme::edge())).corner_radius(10);
    let frame = frame.shadow(shadow).inner_margin(24);
    let modal = Modal::new(Id::unique("dialog")).frame(frame).backdrop_color(theme::shade(150));
    let shown = modal.show(ctx, |ui| {
        ui.set_width(if matches!(dialog, Dialog::Notes(_)) { 640.0 } else { 440.0 });
        match &mut dialog {
            Dialog::Remove(v) => remove(w, ui, v),
            Dialog::Change(p, choice) => change(w, ui, p, choice),
            Dialog::Notes(id) => news(w, ui, id),
        }
    });
    if !shown.inner && !shown.should_close() {
        w.dialog = Some(dialog);
    }
}

fn title(ui: &mut Ui, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).font(theme::bold(18.0)).color(theme::bright())).wrap());
    ui.add_space(4.0);
}

fn paragraph(ui: &mut Ui, words: &str, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(words).color(color)).wrap());
}

fn end(ui: &mut Ui, cancel: &str, main: impl FnOnce(&mut Ui) -> bool) -> (bool, bool) {
    ui.add_space(14.0);
    let size = vec2(ui.available_width(), 36.0);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        let yes = main(ui);
        let no = widgets::button(ui, Look::Plain, None, cancel).clicked();
        (yes, no)
    })
    .inner
}

fn remove(w: &mut Window, ui: &mut Ui, v: &Installed) -> bool {
    title(ui, &w.say.f("remove.title", &[("version", &v.id)]));
    paragraph(ui, &w.say.f("remove.about", &[("size", &w.say.size(v.size))]), theme::text());
    let all = w.data.projects.iter().flatten();
    let used: Vec<&str> =
        all.filter(|p| p.here && p.version.as_ref() == Some(&v.id)).map(|p| p.title.as_str()).collect();
    if !used.is_empty() {
        ui.add_space(8.0);
        paragraph(ui, w.say.t("remove.used"), theme::warn());
        ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
            used.iter().for_each(|t| drop(widgets::text(ui, format!("–  {t}"), theme::bright())));
        });
    }
    let words = w.say.t("remove.yes");
    let (yes, no) =
        end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Bad, Some(icons::TRASH), words).clicked());
    if yes {
        w.start(ui.ctx(), Command::Remove { version: v.id.clone() });
    }
    yes || no
}

fn change(w: &mut Window, ui: &mut Ui, p: &Project, choice: &mut Option<String>) -> bool {
    title(ui, &w.say.f("use.title", &[("title", &p.title)]));
    let Some(chosen) = choice else {
        paragraph(ui, w.say.t("use.none"), theme::text());
        let words = w.say.t("use.to_versions");
        let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Main, None, words).clicked());
        if yes {
            w.go(Page::Versions);
        }
        return yes || no;
    };
    paragraph(ui, w.say.t("use.about"), theme::text());
    ui.add_space(8.0);
    ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
        widgets::marks(ui);
        for v in &w.data.versions.installed {
            let now = p.version.as_ref() == Some(&v.id);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!now, |ui| ui.radio_value(chosen, v.id.clone(), format!("Skald {}", v.id)));
                if now {
                    widgets::badge(ui, w.say.t("use.now"), theme::weak());
                }
            });
        }
    });
    let words = w.say.t("use.yes");
    let (yes, no) =
        end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Main, Some(icons::SWAP), words).clicked());
    if yes {
        let project = p.path.to_string_lossy().into_owned();
        w.start(ui.ctx(), Command::Use { project, version: chosen.clone() });
    }
    yes || no
}

fn news(w: &mut Window, ui: &mut Ui, id: &str) -> bool {
    let release = w.data.versions.release(id).cloned();
    title(ui, &w.say.f("notes.title", &[("version", &w.say.version(id))]));
    let date = release.as_ref().map(|r| r.date.clone()).filter(|d| !d.is_empty());
    if let Some(date) = date {
        paragraph(ui, &w.say.f("versions.date", &[("date", &w.say.date(&date))]), theme::weak());
    }
    ui.add_space(6.0);
    let high = (ui.ctx().content_rect().height() - 260.0).max(160.0);
    let asking = w.work.find(|c| matches!(c, Command::List { .. })).is_some();
    let mut again = false;
    match release.as_ref().and_then(|r| r.text.as_deref()) {
        Some(text) => {
            let area = ScrollArea::vertical().id_salt(("notes", id)).max_height(high).auto_shrink([false, true]);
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
            paragraph(ui, &words, theme::text());
            again = w.data.versions.fail.is_some();
        }
    }
    let have = w.data.versions.installed.iter().any(|v| v.id == id) || w.installing(id).is_some();
    let may = !have && release.is_some_and(|r| r.package.is_some());
    let (install, retry) = (w.say.t("versions.install"), w.say.t("app.again"));
    let (yes, no) = end(ui, w.say.t("app.close"), |ui| {
        if again {
            return widgets::button(ui, Look::Plain, Some(icons::ARROW_CLOCKWISE), retry).clicked();
        }
        may && widgets::button(ui, Look::Main, Some(icons::DOWNLOAD_SIMPLE), install).clicked()
    });
    if yes && again {
        w.start(ui.ctx(), Command::List { refresh: true });
        return no;
    }
    if yes {
        w.start(ui.ctx(), Command::Install { version: id.into() });
    }
    yes || no
}
