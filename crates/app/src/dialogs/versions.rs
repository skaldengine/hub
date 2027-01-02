use super::{end, title};
use crate::{
    Page, Window,
    actions::wish,
    theme::{self, icons},
    widgets::{self, Look, paragraph},
};
use egui::{CursorIcon, Role, ScrollArea, Sense, Ui, WidgetInfo, vec2};
use skald_hub_core::{Command, projects::Project, versions::Installed};

pub fn remove(w: &mut Window, ui: &mut Ui, v: &Installed) -> bool {
    title(ui, &w.say.f("remove.title", &[("version", &v.id)]));
    paragraph(ui, &w.say.f("remove.about", &[("size", &w.say.size(v.size))]), theme::soft());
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
    let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Bad, None, words).clicked());
    if yes {
        w.start(ui.ctx(), Command::Remove { version: v.id.clone() });
    }
    yes || no
}

pub fn clean(w: &mut Window, ui: &mut Ui, old: &[Installed]) -> bool {
    title(ui, w.say.t("clean.ask"));
    let size = old.iter().map(|v| v.size).sum();
    paragraph(ui, &w.say.f("clean.free", &[("size", &w.say.size(size))]), theme::soft());
    ui.add_space(8.0);
    ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
        for v in old {
            widgets::text(ui, format!("{} · {}", w.say.version(&v.id), w.say.size(v.size)), theme::bright());
        }
    });
    let words = w.say.t("clean.yes");
    let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Bad, None, words).clicked());
    if yes {
        w.start(ui.ctx(), Command::Clean { dry: false });
    }
    yes || no
}

pub fn change(w: &mut Window, ui: &mut Ui, p: &Project, choice: &mut Option<String>) -> bool {
    title(ui, &w.say.f("use.title", &[("title", &p.title)]));
    let Some(chosen) = choice else {
        paragraph(ui, w.say.t("use.none"), theme::soft());
        let words = w.say.t("use.to_versions");
        let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Main, None, words).clicked());
        if yes {
            w.go(Page::Versions);
        }
        return yes || no;
    };
    paragraph(ui, w.say.t("use.about"), theme::soft());
    ui.add_space(10.0);
    ScrollArea::vertical().id_salt("versions").max_height(190.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for v in &w.data.versions.installed {
            let now = p.version.as_ref() == Some(&v.id);
            let words = w.say.version(&v.id);
            let words = if now { format!("{words} · {}", w.say.t("use.now")) } else { words };
            if line(ui, &words, *chosen == v.id, !now) {
                *chosen = v.id.clone();
            }
        }
    });
    ui.add_space(6.0);
    preview(w, ui, p, chosen);
    let words = w.say.t("use.yes");
    let (yes, no) = end(ui, w.say.t("app.cancel"), |ui| widgets::button(ui, Look::Main, None, words).clicked());
    if yes {
        w.start(ui.ctx(), Command::Use { project: wish(p), version: chosen.clone(), dry: false });
    }
    yes || no
}

fn line(ui: &mut Ui, words: &str, on: bool, may: bool) -> bool {
    let sense = if may { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), sense);
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, may, on, words));
    if on || may && resp.hovered() {
        ui.painter().rect_filled(r, 10.0, theme::quiet());
    }
    let ink = if may { theme::bright() } else { theme::soft() };
    let middle = egui::Align2::LEFT_CENTER;
    ui.painter().text(r.left_center() + vec2(14.0, 0.0), middle, words, theme::medium(15.0), ink);
    if on {
        let at = r.right_center() - vec2(22.0, 0.0);
        ui.painter().text(at, egui::Align2::CENTER_CENTER, icons::CHECK, theme::body(18.0), theme::bright());
    }
    widgets::ring(ui, &resp, r.shrink(3.0), 7.0);
    if may { resp.on_hover_cursor(CursorIcon::PointingHand).clicked() } else { false }
}

fn preview(w: &mut Window, ui: &mut Ui, p: &Project, version: &str) {
    let (project, version) = (wish(p), version.to_string());
    let ask = Command::Use { project: project.clone(), version: version.clone(), dry: true };
    let asking = w.work.find(|c| *c == ask).is_some();
    let Some(all) = w.data.plans.get(&(project, version)).cloned() else {
        if !asking {
            w.start(ui.ctx(), ask);
        }
        ui.horizontal(|ui| {
            ui.spinner();
            widgets::text(ui, w.say.t("use.looking"), theme::soft());
        });
        return;
    };
    if all.is_empty() {
        paragraph(ui, w.say.t("use.nothing"), theme::bright());
        return;
    }
    let words = if all.len() == 1 { w.say.t("use.one").into() } else { w.say.f("use.files", &[("n", &all.len())]) };
    paragraph(ui, &words, theme::bright());
    ScrollArea::vertical().id_salt("files").max_height(132.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        all.iter().for_each(|f| drop(widgets::line(ui, f, theme::body(13.5), theme::soft())));
    });
}
