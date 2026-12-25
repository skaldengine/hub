use crate::{
    Data, Page, Window,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Context, Frame, Id, Layout, Modal, RichText, ScrollArea, Shadow, Stroke, Ui, vec2};
use skald_hub_core::{Command, projects::Project, versions::Installed};

#[derive(Clone, Debug)]
pub enum Dialog {
    Remove(Installed),
    Change(Project, Option<String>),
}

impl Dialog {
    pub fn change(p: &Project, data: &Data) -> Self {
        let other = data.versions.installed.iter().find(|v| p.version.as_ref() != Some(&v.id));
        Dialog::Change(p.clone(), other.map(|v| v.id.clone()))
    }
}

pub fn show(w: &mut Window, ctx: &Context) {
    let Some(mut dialog) = w.dialog.take() else { return };
    let shadow = Shadow { offset: [0, 14], blur: 36, spread: 0, color: theme::shade(130) };
    let frame = Frame::new().fill(theme::POPUP).stroke(Stroke::new(1.0, theme::EDGE)).corner_radius(10);
    let frame = frame.shadow(shadow).inner_margin(24);
    let shown = Modal::new(Id::unique("dialog")).frame(frame).show(ctx, |ui| {
        ui.set_width(440.0);
        match &mut dialog {
            Dialog::Remove(v) => remove(w, ui, v),
            Dialog::Change(p, choice) => change(w, ui, p, choice),
        }
    });
    if !shown.inner && !shown.should_close() {
        w.dialog = Some(dialog);
    }
}

fn title(ui: &mut Ui, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).font(theme::bold(18.0)).color(theme::BRIGHT)).wrap());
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
    paragraph(ui, &w.say.f("remove.about", &[("size", &w.say.size(v.size))]), theme::TEXT);
    let all = w.data.projects.iter().flatten();
    let used: Vec<&str> =
        all.filter(|p| p.here && p.version.as_ref() == Some(&v.id)).map(|p| p.title.as_str()).collect();
    if !used.is_empty() {
        ui.add_space(8.0);
        paragraph(ui, w.say.t("remove.used"), theme::WARN);
        ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
            used.iter().for_each(|t| drop(widgets::text(ui, format!("–  {t}"), theme::BRIGHT)));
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
        paragraph(ui, w.say.t("use.none"), theme::TEXT);
        let words = w.say.t("use.to_versions");
        let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Main, None, words).clicked());
        if yes {
            w.go(Page::Versions);
        }
        return yes || no;
    };
    paragraph(ui, w.say.t("use.about"), theme::TEXT);
    ui.add_space(8.0);
    ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
        widgets::marks(ui);
        for v in &w.data.versions.installed {
            let now = p.version.as_ref() == Some(&v.id);
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!now, |ui| ui.radio_value(chosen, v.id.clone(), format!("Skald {}", v.id)));
                if now {
                    widgets::badge(ui, w.say.t("use.now"), theme::WEAK);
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
