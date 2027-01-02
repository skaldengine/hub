use super::{
    version::{emblem, sign_of},
    versions::{limit, offline},
};
use crate::{
    Page, Window,
    pick::For,
    say::capital,
    theme::{self, icons},
    widgets::{self, Pick},
};
use egui::{Align, CentralPanel, Frame, Layout, Margin, Panel, ScrollArea, Sense, Ui, vec2};
use skald_hub_core::{
    Command, SYSTEM,
    releases::Release,
    versions::{newer, parts::PARTS},
};

const UNPACKED: f64 = 2.54;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let mut back = false;
    ui.horizontal(|ui| {
        back = widgets::icon_button(ui, icons::ARROW_LEFT, w.say.t("app.back")).clicked();
        ui.label(theme::big(w.say.t("versions.get"), 27.0, theme::bright(), ui.available_width()));
    });
    if back {
        w.go(Page::Versions);
    }
    ui.add_space(12.0);
    offline(w, ui);
    let all: Vec<Release> = w.data.versions.available.iter().chain(&w.data.versions.nightly).cloned().collect();
    if all.is_empty() {
        nothing(w, ui);
        return;
    }
    w.order_if_none();
    let chosen = all.iter().find(|r| Some(&r.id) == w.order.version.as_ref()).cloned();
    let frame = Frame::new().inner_margin(Margin { left: 28, right: 0, top: 0, bottom: 20 });
    let panel = Panel::right("order").exact_size(330.0).resizable(false).show_separator_line(false);
    panel.frame(frame).show(ui, |ui| side(w, ui, chosen.as_ref()));
    CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
        ScrollArea::vertical().id_salt("releases").auto_shrink([false, false]).show(ui, |ui| {
            widgets::wide(ui, ui.available_width() - 14.0, |ui| groups(w, ui, &all));
            ui.add_space(20.0);
        });
    });
}

fn nothing(w: &Window, ui: &mut Ui) {
    if !w.data.asked {
        widgets::text(ui, w.say.t("welcome.search"), theme::soft());
        widgets::bar(ui, None, 5.0);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    } else if w.data.versions.fail.is_none() {
        let words = w.say.f("welcome.none", &[("system", &skald_hub_core::SYSTEM)]);
        widgets::paragraph(ui, &words, theme::warn());
    }
}

fn series(id: &str) -> String {
    id.rsplit_once('.').map_or(id, |s| s.0).into()
}

fn groups(w: &mut Window, ui: &mut Ui, all: &[Release]) {
    let newest = w.data.versions.newest().map(|r| r.id.clone());
    let (now, old): (Vec<&Release>, Vec<&Release>) =
        all.iter().partition(|r| r.nightly || Some(&r.id) == newest.as_ref());
    group(w, ui, w.say.t("versions.newest"), &now);
    for part in old.chunk_by(|a, b| series(&a.id) == series(&b.id)) {
        group(w, ui, &w.say.f("versions.older", &[("version", &series(&part[0].id))]), part);
    }
}

fn group(w: &mut Window, ui: &mut Ui, title: &str, all: &[&Release]) {
    if all.is_empty() {
        return;
    }
    ui.label(theme::big(title, 16.0, theme::bright(), ui.available_width()));
    ui.add_space(4.0);
    widgets::sheet(ui, |ui| all.iter().for_each(|r| row(w, ui, r)));
    ui.add_space(14.0);
}

fn row(w: &mut Window, ui: &mut Ui, r: &Release) {
    let here = w.data.versions.have(&r.id).is_some();
    let size = r.package.as_ref().map_or(0, |p| p.size);
    let share = (r.downloaded * 100).checked_div(size).unwrap_or(0);
    let (right, good) = match &r.package {
        _ if here => (w.say.t("versions.here").to_string(), true),
        _ if w.installing(&r.id).is_some() => (w.say.t("app.working").into(), false),
        None => (w.say.t("versions.not_here").into(), false),
        Some(_) if share > 0 => (w.say.f("versions.begun", &[("n", &share)]), false),
        Some(p) => (w.say.size(p.size), false),
    };
    let about = if r.nightly { w.say.t("versions.nightly_about").into() } else { w.say.date(&r.date) };
    let pick = Pick {
        title: &w.say.version(&r.id),
        about: &about,
        right: &right,
        good,
        on: w.order.version.as_ref() == Some(&r.id),
        may: r.package.is_some(),
    };
    if widgets::pick(ui, &pick) {
        w.order.version = Some(r.id.clone());
    }
}

fn side(w: &mut Window, ui: &mut Ui, chosen: Option<&Release>) {
    let Some(r) = chosen else {
        ui.add_space(6.0);
        widgets::paragraph(ui, w.say.t("versions.have_newest"), theme::soft());
        return;
    };
    let size = r.package.as_ref().map(|p| p.size).filter(|_| w.data.versions.have(&r.id).is_none());
    let id = egui::Id::unique("order foot");
    let foot = if size.is_some() { ui.data(|d| d.get_temp(id)).unwrap_or(130.0) } else { 0.0 };
    let area = ScrollArea::vertical().id_salt("order").max_height(ui.available_height() - foot);
    area.show(ui, |ui| {
        ui.set_width(ui.available_width());
        title(w, ui, r);
        match size {
            Some(size) => {
                parts(w, ui, r, weigh(r, size, |_| false).need);
                place(w, ui);
            }
            None => here(w, ui, r),
        }
    });
    let Some(size) = size else { return };
    let high = ui.scope(|ui| {
        ui.add_space(14.0);
        sum(w, ui, r, &weigh(r, size, |id| w.order.parts.iter().any(|p| p == id)));
        button(w, ui, r);
        ui.add_space(4.0);
    });
    let high = high.response.rect.height() + ui.spacing().item_spacing.y;
    if high != foot {
        ui.data_mut(|d| d.insert_temp(id, high));
        ui.ctx().request_repaint();
    }
}

fn title(w: &mut Window, ui: &mut Ui, r: &Release) {
    ui.horizontal(|ui| {
        let (place, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
        emblem(ui, place, sign_of(r.nightly, false));
        ui.add_space(4.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(theme::big(&w.say.version(&r.id), 19.0, theme::bright(), ui.available_width()));
            let date = w.say.f("versions.date", &[("date", &w.say.date(&r.date))]);
            widgets::text(ui, capital(&date), theme::soft());
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::link(ui, w.say.t("versions.notes")).clicked() {
                w.notes(ui.ctx(), &r.id);
            }
        });
    });
    ui.add_space(4.0);
    if let Some((words, color)) = limit(w, &r.id) {
        widgets::hint(ui, icons::INFO, &capital(words), color);
    }
}

fn here(w: &mut Window, ui: &mut Ui, r: &Release) {
    ui.add_space(14.0);
    let Some(v) = w.data.versions.have(&r.id).cloned() else {
        widgets::paragraph(ui, w.say.t("versions.not_here"), theme::soft());
        return;
    };
    widgets::paragraph(ui, &w.say.f("versions.have", &[("path", &v.folder.display())]), theme::soft());
    ui.add_space(6.0);
    if widgets::full(ui, None, w.say.t("versions.to_it")).clicked() {
        w.view.open = Some(v.id);
        w.go(Page::Versions);
    }
}

struct Weight {
    load: u64,
    need: Option<u64>,
}

fn weigh(r: &Release, package: u64, wanted: impl Fn(&str) -> bool) -> Weight {
    let sizes = |take: &dyn Fn(&str) -> bool| r.parts.iter().filter(|p| take(&p.id)).map(|p| p.size).sum::<u64>();
    if r.nightly || newer(&r.id, "0.2.999") {
        let whole = (package as f64 * UNPACKED) as u64;
        return Weight { load: package, need: Some(whole.saturating_sub(sizes(&|id| !wanted(id)))) };
    }
    Weight { load: package + sizes(&|id| wanted(id) && !id.ends_with(SYSTEM)), need: None }
}

fn parts(w: &mut Window, ui: &mut Ui, r: &Release, engine: Option<u64>) {
    widgets::label(ui, w.say.t("versions.parts"));
    let much = engine.map(|s| w.say.f("versions.roughly", &[("size", &w.say.size(s))])).unwrap_or_default();
    widgets::part(ui, w.say.t("part.engine"), &much, None);
    for id in PARTS {
        let Some(part) = r.parts.iter().find(|p| p.id == id) else { continue };
        let on = w.order.parts.iter().any(|p| p == id);
        if widgets::part(ui, w.say.part(id), &w.say.size(part.size), Some(on)) {
            if on {
                w.order.parts.retain(|p| p != id);
            } else {
                w.order.parts.push(id.into());
            }
        }
    }
    if !r.parts.is_empty() {
        widgets::small(ui, w.say.t("part.about"));
    }
}

fn place(w: &mut Window, ui: &mut Ui) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        widgets::text(ui, w.say.t("new.path"), theme::soft());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::link(ui, w.say.t("new.change")).clicked() {
                w.pick(ui.ctx(), For::Place);
            }
        });
    });
    let folder = w.order_folder().display().to_string();
    widgets::line(ui, &folder, theme::body(14.5), theme::bright());
    if let Some(free) = w.order.free {
        widgets::small(ui, &w.say.f("storage.free", &[("size", &w.say.size(free))]));
    }
}

fn sum(w: &Window, ui: &mut Ui, r: &Release, all: &Weight) {
    let (load, done) = (w.say.size(all.load), w.say.size(r.downloaded));
    let words = match all.need {
        _ if begun(r) => w.say.f("versions.partly", &[("done", &done), ("total", &load)]),
        Some(need) => w.say.f("versions.sum", &[("load", &load), ("need", &w.say.size(need))]),
        None => w.say.f("versions.sum_old", &[("load", &load)]),
    };
    widgets::paragraph(ui, &words, theme::soft());
    if w.order.free.is_some_and(|f| f < all.need.unwrap_or(all.load)) {
        widgets::hint(ui, icons::WARNING_CIRCLE, w.say.t("versions.too_full"), theme::warn());
    }
    ui.add_space(6.0);
}

fn begun(r: &Release) -> bool {
    r.package.as_ref().is_some_and(|p| r.downloaded > 0 && r.downloaded < p.size)
}

fn button(w: &mut Window, ui: &mut Ui, r: &Release) {
    if w.installing(&r.id).is_some() {
        widgets::text(ui, w.say.t("app.working"), theme::bright());
        return;
    }
    let words = w.say.t(if begun(r) { "versions.go_on" } else { "versions.install" });
    if widgets::full(ui, Some(icons::DOWNLOAD_SIMPLE), words).clicked() {
        w.send_order(ui.ctx());
    }
    if begun(r) {
        ui.add_space(4.0);
        if widgets::link(ui, w.say.t("versions.discard")).clicked() {
            w.start(ui.ctx(), Command::Discard { version: r.id.clone() });
        }
    }
}
