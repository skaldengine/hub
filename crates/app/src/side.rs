use crate::{
    Page, Window,
    theme::{self, icons, logo},
    widgets::{self, Look},
};
use egui::{Align, Color32, Layout, Rect, Sense, Ui, vec2};
use skald_hub_core::{Command, card::Verdict};

pub const WIDE: f32 = 224.0;
const LOGO: f32 = 34.0;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    logo::paint(ui, Rect::from_min_size(r.min + vec2(8.0, 3.0), vec2(LOGO * logo::WIDE, LOGO)));
    ui.add_space(18.0);
    ui.spacing_mut().item_spacing.y = 4.0;
    for (page, icon, key) in [
        (Page::Projects, icons::GAME_CONTROLLER, "app.projects"),
        (Page::Versions, icons::STACK, "app.versions"),
        (Page::Pc, icons::DESKTOP, "app.pc"),
    ] {
        entry(w, ui, page, icon, key);
    }
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        entry(w, ui, Page::Settings, icons::GEAR_SIX, "app.settings");
        update(w, ui);
        job(w, ui);
    });
}

fn entry(w: &mut Window, ui: &mut Ui, page: Page, icon: &str, key: &str) {
    let on = w.page == page || matches!((page, w.page), (Page::Projects, Page::New) | (Page::Versions, Page::Install));
    let dot = match (&w.data.report, page) {
        (Some(Ok(r)), Page::Pc) => Some(verdict_color(r.verdict)),
        (_, Page::Versions) if w.data.fresh().is_some() => Some(theme::gold()),
        _ => None,
    };
    if widgets::nav(ui, icon, w.say.t(key), on, dot).clicked() {
        w.go(page);
    }
}

pub fn verdict_color(v: Verdict) -> Color32 {
    match v {
        Verdict::Solid => theme::good(),
        Verdict::TooOld => theme::bad(),
        _ => theme::warn(),
    }
}

fn update(w: &mut Window, ui: &mut Ui) {
    let newest = w.data.update.as_ref().and_then(|u| u.newest.clone());
    let Some(version) = newest else { return };
    if w.work.find(|c| *c == Command::Update { check: false }).is_some() {
        return;
    }
    ui.add_space(8.0);
    let tip = w.say.t("update.tip");
    let button = widgets::button(ui, Look::Main, Some(icons::ARROW_CIRCLE_UP), w.say.t("update.install"));
    if button.on_hover_text(tip).clicked() {
        w.start(ui.ctx(), Command::Update { check: false });
    }
    ui.add_space(2.0);
    widgets::text(ui, w.say.f("update.ready", &[("version", &version)]), theme::bright());
    ui.add_space(4.0);
}

fn job(w: &mut Window, ui: &mut Ui) {
    let seen = |c: &Command| match c {
        Command::Install { .. } => matches!(w.page, Page::Versions | Page::Projects),
        Command::Part { .. } | Command::Repair { .. } | Command::Move { .. } => w.page == Page::Versions,
        Command::New { .. } => w.page == Page::New,
        Command::Use { .. } | Command::Restore { .. } => w.page == Page::Projects,
        _ => false,
    };
    let Some(task) = w.work.long().filter(|t| !seen(&t.command)) else { return };
    let look = task.job.look();
    ui.add_space(8.0);
    widgets::bar(ui, look.share(), 5.0);
    let part = look.share().map(|s| format!(" · {} %", (s * 100.0) as u32)).unwrap_or_default();
    widgets::text(ui, format!("{}{part}", w.say.t(look.stage.key())), theme::soft());
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
}
