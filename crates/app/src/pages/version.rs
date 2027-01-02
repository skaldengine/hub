use super::versions::limit;
use crate::{
    Dialog, Window, motion,
    notices::reveal,
    pick::For,
    say::capital,
    theme::{self, icons, logo},
    widgets::{self, Act, Look},
};
use egui::{Align, CursorIcon, Id, Layout, Rect, Sense, Ui, UiBuilder, vec2};
use skald_hub_core::{
    Change, Command,
    projects::Project,
    versions::{Installed, parts},
};
use std::f32::consts::PI;

const SIDE: f32 = 46.0;

pub fn emblem(ui: &Ui, r: Rect, sign: Option<&str>) {
    ui.painter().rect_filled(r, r.width() * 0.26, theme::night());
    match sign {
        Some(sign) => {
            let font = theme::solid(r.width() * 0.46);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, sign, font, theme::DARK.gold);
        }
        None => logo::raven_in(ui, r.shrink(r.width() * 0.2), theme::DARK.gold),
    }
}

pub fn sign_of(nightly: bool, linked: bool) -> Option<&'static str> {
    if linked { Some(icons::HAMMER) } else { nightly.then_some(icons::MOON_STARS) }
}

pub fn coming(w: &mut Window, ui: &mut Ui, id: &str) {
    let Some(job) = w.installing(id).map(|t| t.job.clone()) else { return };
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(SIDE, SIDE), Sense::hover());
            emblem(ui, r, sign_of(id == "nightly", false));
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(theme::big(&w.say.version(id), 16.0, theme::bright(), ui.available_width()));
                if widgets::progress(ui, w.say, &job) {
                    job.stop();
                }
            });
        });
    });
}

pub fn show(w: &mut Window, ui: &mut Ui, v: &Installed) {
    let job = w.work.on(&v.id).map(|t| t.job.clone());
    let open = w.view.open.as_deref() == Some(v.id.as_str());
    widgets::card(ui, |ui| {
        if head(w, ui, v, open, job.is_some()) {
            w.view.open = (!open).then(|| v.id.clone());
        }
        if let Some(job) = &job {
            ui.add_space(4.0);
            if widgets::progress(ui, w.say, job) {
                job.stop();
            }
        }
        motion::unfold(ui, ("details", &v.id), open, |ui| {
            ui.add_space(6.0);
            ui.separator();
            details(w, ui, v, job.is_some());
        });
    });
}

fn users<'a>(w: &'a Window, v: &Installed) -> Vec<&'a Project> {
    let all = w.data.projects.iter().flatten();
    all.filter(|p| p.version.as_deref() == Some(v.id.as_str())).collect()
}

fn about(w: &Window, v: &Installed) -> String {
    let mut all = vec![w.say.f("versions.date", &[("date", &w.say.date(&v.date))])];
    if v.size > 0 {
        all.push(w.say.size(v.size));
    }
    match users(w, v).as_slice() {
        [] => all.push(w.say.t("versions.unused").into()),
        [one] => all.push(w.say.f("versions.use_one", &[("title", &one.title)])),
        more => all.push(w.say.f("versions.uses", &[("n", &more.len())])),
    }
    capital(&all.join(" · "))
}

fn head(w: &mut Window, ui: &mut Ui, v: &Installed, open: bool, busy: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), SIDE), Sense::empty());
    let click = ui.interact(r.expand2(vec2(18.0, 13.0)), resp.id.with("head"), Sense::CLICK);
    emblem(ui, Rect::from_min_size(r.min, vec2(SIDE, SIDE)), sign_of(v.nightly, v.linked));
    let right = Rect::from_min_max(r.min + vec2(r.width() * 0.45, 0.0), r.max);
    let mut right = ui.new_child(UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center)));
    more(w, &mut right, v, busy);
    let name = format!("{}: {}", w.say.version(&v.id), w.say.t("versions.details"));
    let half = motion::mix(&right, Id::unique(("caret", &v.id)), open, 1.9) * PI;
    let pressed = widgets::turned_button(&mut right, icons::CARET_DOWN, &name, |_| half).clicked();
    if v.newer && !busy {
        let words = w.say.t("versions.update");
        if widgets::button(&mut right, Look::Main, Some(icons::ARROW_CIRCLE_UP), words).clicked() {
            w.start(ui.ctx(), Command::install(&v.id));
        }
    }
    if w.data.versions.release(&v.id).is_some() && !v.linked {
        right.add_space(6.0);
        if widgets::link(&mut right, w.say.t("versions.notes")).clicked() {
            w.notes(ui.ctx(), &v.id);
        }
    }
    let end = right.min_rect().left() - 12.0;
    let left = Rect::from_min_max(r.min + vec2(SIDE + 16.0, 2.0), egui::pos2(end, r.max.y));
    let mut left = ui.new_child(UiBuilder::new().max_rect(left).layout(Layout::top_down(Align::Min)));
    left.spacing_mut().item_spacing.y = 0.0;
    left.spacing_mut().interact_size.y = 24.0;
    left.horizontal(|ui| {
        ui.label(theme::big(&w.say.version(&v.id), 16.0, theme::bright(), ui.available_width()));
        if w.data.versions.installed.len() > 1 && w.data.usual() == Some(v.id.as_str()) {
            widgets::badge(ui, w.say.t("versions.usual"), theme::amber());
        }
        if v.linked {
            widgets::badge(ui, w.say.t("versions.linked"), theme::soft());
        }
        if let Some((words, color)) = limit(w, &v.id) {
            widgets::badge(ui, words, color);
        }
    });
    widgets::line(&mut left, &about(w, v), theme::body(14.0), theme::soft());
    if click.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    pressed || click.clicked()
}

fn more(w: &mut Window, ui: &mut Ui, v: &Installed, busy: bool) {
    let name = format!("{}: {}", w.say.version(&v.id), w.say.t("app.more"));
    let button = ui.add_enabled_ui(!busy, |ui| widgets::icon_button(ui, icons::DOTS_THREE, &name)).inner;
    let chosen = w.data.settings.version.as_deref() == Some(v.id.as_str());
    let usual = w.data.usual() == Some(v.id.as_str());
    let several = w.data.versions.installed.len() > 1;
    let ctx = ui.ctx().clone();
    widgets::menu(&button, |ui| {
        let version = v.id.clone();
        let set = |id: &str| Command::Settings(Change { version: Some(id.into()), ..Change::default() });
        if several && !usual && widgets::entry(ui, icons::STAR, w.say.t("versions.make_usual")) {
            w.start(&ctx, set(&v.id));
        }
        if several && chosen && widgets::entry(ui, icons::STAR_HALF, w.say.t("versions.always_newest")) {
            w.start(&ctx, set("newest"));
        }
        if widgets::entry(ui, icons::TERMINAL_WINDOW, w.say.t("versions.terminal")) {
            w.start(&ctx, Command::Terminal { project: None, version: Some(version.clone()) });
        }
        if widgets::entry(ui, icons::FOLDER_OPEN, w.say.t("versions.show")) {
            reveal(&v.folder);
        }
        if v.linked {
            if widgets::entry(ui, icons::MINUS_CIRCLE, w.say.t("projects.forget")) {
                w.start(&ctx, Command::Remove { version });
            }
            return;
        }
        if widgets::entry(ui, icons::SHIELD_CHECK, w.say.t("versions.repair")) {
            w.start(&ctx, Command::Repair { version: version.clone() });
        }
        if widgets::entry(ui, icons::FOLDER_SIMPLE_DASHED, w.say.t("versions.move")) {
            w.pick(&ctx, For::Move(version));
        }
        if widgets::entry(ui, icons::TRASH, w.say.t("versions.remove")) {
            w.dialog = Some(Dialog::Remove(v.clone()));
        }
    });
}

fn details(w: &mut Window, ui: &mut Ui, v: &Installed, busy: bool) {
    const TWO: f32 = 620.0;
    if ui.available_width() < TWO {
        inside(w, ui, v, busy);
        ui.add_space(10.0);
        around(w, ui, v);
        return;
    }
    ui.spacing_mut().item_spacing.x = 36.0;
    ui.columns(2, |c| {
        let [left, right] = c else { return };
        let plain = Layout::top_down(Align::Min);
        left.with_layout(plain, |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            inside(w, ui, v, busy);
        });
        right.with_layout(plain, |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            around(w, ui, v);
        });
    });
}

fn inside(w: &mut Window, ui: &mut Ui, v: &Installed, busy: bool) {
    widgets::label(ui, w.say.t(if v.linked { "versions.linked" } else { "versions.parts" }));
    if v.linked {
        widgets::paragraph(ui, w.say.t("versions.linked_about"), theme::bright());
        return;
    }
    let offered = w.data.versions.release(&v.id).map(|r| r.parts.clone()).unwrap_or_default();
    let size = |id: &str| offered.iter().find(|p| p.id == id).map(|p| p.size);
    let servers: u64 = v.parts.iter().filter_map(|id| size(id)).sum();
    widgets::piece(ui, w.say.t("part.engine"), &w.say.size(v.size.saturating_sub(servers)), true, None);
    for id in parts::PARTS {
        let on = v.parts.iter().any(|p| p == id);
        if !on && size(id).is_none() {
            continue;
        }
        let much = size(id).map(|s| w.say.size(s)).unwrap_or_default();
        let (sign, key) = if on { (icons::TRASH, "part.off") } else { (icons::DOWNLOAD_SIMPLE, "part.on") };
        let may = !busy && (on || !v.newer);
        let tip = w.say.f(key, &[("part", &w.say.part(id))]);
        if widgets::piece(ui, w.say.part(id), &much, on, Some(Act { sign, tip: &tip, may })) {
            w.start(ui.ctx(), Command::Part { version: v.id.clone(), part: id.into(), remove: on });
        }
    }
    widgets::small(ui, w.say.t("part.about"));
}

fn around(w: &mut Window, ui: &mut Ui, v: &Installed) {
    const MOST: usize = 5;
    widgets::label(ui, w.say.t("app.projects"));
    let names: Vec<String> = users(w, v).iter().map(|p| p.title.clone()).collect();
    for name in names.iter().take(MOST) {
        widgets::line(ui, name, theme::medium(14.5), theme::bright());
    }
    if names.len() > MOST {
        widgets::text(ui, w.say.f("versions.more", &[("n", &(names.len() - MOST))]), theme::soft());
    }
    if names.is_empty() {
        widgets::text(ui, w.say.t("versions.nobody"), theme::bright());
    }
    widgets::label(ui, w.say.t("new.path"));
    widgets::line(ui, &v.folder.display().to_string(), theme::body(14.5), theme::bright());
    if !v.about.is_empty() {
        widgets::label(ui, w.say.t("versions.build"));
        let commit = v.about.split_once("commit ").map_or(v.about.as_str(), |c| c.1);
        widgets::line(ui, &commit.chars().take(12).collect::<String>(), theme::body(14.5), theme::bright());
    }
}
