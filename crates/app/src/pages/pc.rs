use crate::{
    Page, Window,
    side::verdict_color,
    theme::{self, icons},
    widgets::{self, Look, paragraph},
};
use egui::{OpenUrl, Ui, vec2};
use skald_hub_core::{
    Command, SYSTEM,
    card::{MAKERS, Report, Runs, Verdict},
};

pub fn show(w: &mut Window, ui: &mut Ui) {
    let asking = w.work.find(|c| *c == Command::Doctor).is_some();
    widgets::head(ui, w.say.t("app.pc"), "", |ui| {
        ui.add_enabled_ui(!asking, |ui| {
            if widgets::button(ui, Look::Plain, Some(icons::ARROW_CLOCKWISE), w.say.t("pc.again")).clicked() {
                w.data.report = None;
                w.start(ui.ctx(), Command::Doctor);
            }
        });
    });
    match w.data.report.clone() {
        None => {
            widgets::text(ui, w.say.t("pc.checking"), theme::soft());
            widgets::bar(ui, None, 5.0);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }
        Some(Err(e)) => drop(paragraph(ui, &e.say(w.say.0), theme::bad())),
        Some(Ok(r)) => report(w, ui, &r),
    }
}

fn report(w: &mut Window, ui: &mut Ui, r: &Report) {
    let lang = w.say.0;
    widgets::card(ui, |ui| verdict(w, ui, r));
    ui.add_space(4.0);
    widgets::card(ui, |ui| {
        answer(ui, w.say.t("pc.games_2d"), &r.flat, &Report::answer(lang, &r.flat));
        ui.separator();
        answer(ui, w.say.t("pc.games_3d"), &r.solid, &Report::answer(lang, &r.solid));
    });
    ui.add_space(4.0);
    widgets::card(ui, |ui| facts(w, ui, r));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if widgets::button(ui, Look::Plain, Some(icons::COPY), w.say.t("pc.copy")).clicked() {
            ui.ctx().copy_text(r.details());
            w.tell(ui.ctx(), w.say.t("pc.copied").into(), None);
        }
        widgets::text(ui, w.say.f("pc.checked", &[("by", &r.checked_by)]), theme::soft());
    });
}

fn verdict(w: &mut Window, ui: &mut Ui, r: &Report) {
    let sign = match r.verdict {
        Verdict::Solid | Verdict::Flat => icons::CHECK_CIRCLE,
        Verdict::Later => icons::CLOCK,
        Verdict::TooOld => icons::X_CIRCLE,
        _ => icons::WARNING_CIRCLE,
    };
    let lang = w.say.0;
    ui.horizontal_top(|ui| {
        widgets::icon(ui, sign, theme::solid(38.0), verdict_color(r.verdict));
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.add_space(3.0);
            ui.label(theme::big(&r.word(lang, "title"), 19.0, theme::bright(), ui.available_width()));
            paragraph(ui, &r.word(lang, "about"), theme::soft());
            if r.verdict.needs_driver() {
                let windows = SYSTEM.starts_with("windows");
                ui.add_space(4.0);
                let place = w.say.t(if windows { "pc.where_windows" } else { "pc.where_linux" });
                paragraph(ui, place, theme::soft());
            }
            let install = r.flat.to_install().or(r.solid.to_install()).is_some();
            if install || r.driver_page.is_some() || r.verdict.needs_driver() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| helps(w, ui, r));
            }
        });
    });
}

fn answer(ui: &mut Ui, title: &str, runs: &Runs, words: &str) {
    let (sign, color) = match runs {
        _ if runs.here() => (icons::CHECK_CIRCLE, theme::good()),
        Runs::Never => (icons::X_CIRCLE, theme::bad()),
        Runs::Driver => (icons::WARNING_CIRCLE, theme::warn()),
        _ => (icons::CLOCK, theme::warn()),
    };
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        widgets::icon(ui, sign, theme::solid(20.0), color);
        ui.allocate_ui(vec2(110.0, 20.0), |ui| {
            ui.set_width(110.0);
            widgets::line(ui, title, theme::bold(14.5), theme::bright());
        });
        paragraph(ui, words, theme::bright());
    });
}

fn facts(w: &Window, ui: &mut Ui, r: &Report) {
    let card = r.card.clone().unwrap_or_default();
    let known = |t: &str| if t.is_empty() { w.say.t("pc.unknown").to_string() } else { t.to_string() };
    let memory = |mb: u64| if mb > 0 { w.say.memory(mb) } else { String::new() };
    let join = |all: Vec<String>| all.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
    let lacks = |key: &str| w.say.f(key, &[("version", &r.judged_for)]);
    let vulkan = format!("Vulkan {}", known(&card.vulkan));
    let computer = join(vec![r.computer.processor.clone(), memory(r.computer.memory_mb), r.computer.system.clone()]);
    for (name, value) in [
        (w.say.t("pc.card").to_string(), join(vec![known(&card.name), memory(card.memory_mb)])),
        (w.say.t("pc.driver").into(), join(vec![known(&card.driver), vulkan])),
        (w.say.t("pc.system").into(), computer),
        (w.say.t("pc.others").into(), r.others.join(", ")),
        (lacks("pc.missing_2d"), card.missing_for_2d.join(", ")),
        (lacks("pc.missing_3d"), r.missing_for_3d().join(", ")),
    ] {
        if !value.is_empty() {
            widgets::fact(ui, &name, &value);
        }
    }
}

pub fn helps(w: &mut Window, ui: &mut Ui, r: &Report) {
    let sign = Some(icons::ARROW_SQUARE_OUT);
    if r.flat.to_install().or(r.solid.to_install()).is_some() {
        if widgets::button(ui, Look::Main, None, w.say.t("new.to_versions")).clicked() {
            w.go(Page::Versions);
        }
    } else if let Some(page) = r.driver_page {
        let look = if r.verdict.needs_driver() { Look::Main } else { Look::Plain };
        if widgets::button(ui, look, sign, w.say.t("pc.get_driver")).clicked() {
            ui.ctx().open_url(OpenUrl::new_tab(page));
        }
    } else if r.verdict.needs_driver() {
        widgets::text(ui, w.say.t("pc.which_maker"), theme::soft());
        for (name, page) in MAKERS {
            if widgets::button(ui, Look::Plain, sign, name).clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(page));
            }
        }
    }
}
