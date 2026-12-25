use crate::{
    Window, side,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{OpenUrl, RichText, Ui};
use skald_hub_core::{
    Command, SYSTEM, VERSION,
    card::{MAKERS, Report, Verdict},
};

pub fn show(w: &mut Window, ui: &mut Ui) {
    let asking = w.work.find(|c| *c == Command::Doctor).is_some();
    widgets::head(ui, w.say.t("pc.title"), w.say.t("pc.about"), |ui| {
        ui.add_enabled_ui(!asking, |ui| {
            if widgets::button(ui, Look::Plain, Some(icons::ARROW_CLOCKWISE), w.say.t("pc.again")).clicked() {
                w.data.report = None;
                w.start(ui.ctx(), Command::Doctor);
            }
        });
    });
    match w.data.report.clone() {
        None => {
            widgets::text(ui, w.say.t("pc.checking"), theme::WEAK);
            widgets::bar(ui, None, 5.0);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }
        Some(Err(e)) => drop(widgets::text(ui, e.say(w.say.0), theme::BAD)),
        Some(Ok(r)) => report(w, ui, &r),
    }
}

fn report(w: &mut Window, ui: &mut Ui, r: &Report) {
    let key = |what: &str| format!("pc.{}.{what}", r.verdict.key());
    let color = side::verdict_color(r.verdict);
    let sign = match r.verdict {
        Verdict::Solid | Verdict::Flat => icons::CHECK_CIRCLE,
        Verdict::TooOld => icons::X_CIRCLE,
        _ => icons::WARNING_CIRCLE,
    };
    widgets::card(ui, theme::RAISED, |ui| {
        ui.horizontal_top(|ui| {
            widgets::icon(ui, sign, theme::solid(40.0), color);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                let title = RichText::new(w.say.t(&key("title"))).font(theme::bold(18.0)).color(theme::BRIGHT);
                ui.add(egui::Label::new(title).wrap());
                ui.add(egui::Label::new(RichText::new(w.say.t(&key("about"))).color(theme::TEXT)).wrap());
                if matches!(r.verdict, Verdict::Software | Verdict::NoVulkan | Verdict::OldDriver) {
                    let windows = SYSTEM.starts_with("windows");
                    let place = w.say.t(if windows { "pc.where_windows" } else { "pc.where_linux" });
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(place).color(theme::TEXT)).wrap());
                }
                if r.verdict != Verdict::Solid {
                    ui.add_space(8.0);
                    drivers(w, ui, r);
                }
            });
        });
    });
    ui.add_space(12.0);
    let card = r.card.clone().unwrap_or_default();
    let known = |t: &str| if t.is_empty() { w.say.t("pc.unknown").to_string() } else { t.to_string() };
    widgets::fact(ui, w.say.t("pc.card"), &known(&card.name));
    widgets::fact(ui, w.say.t("pc.driver"), &known(&card.driver));
    widgets::fact(ui, w.say.t("pc.vulkan"), &known(&card.vulkan));
    if card.memory_mb > 0 {
        widgets::fact(ui, w.say.t("pc.memory"), &w.say.memory(card.memory_mb));
    }
    if !r.others.is_empty() {
        widgets::fact(ui, w.say.t("pc.others"), &r.others.join(", "));
    }
    if !card.missing.is_empty() {
        widgets::fact(ui, w.say.t("pc.missing"), &card.missing.join(", "));
    }
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        if widgets::button(ui, Look::Plain, Some(icons::COPY), w.say.t("pc.copy")).clicked() {
            ui.ctx().copy_text(details(r));
            w.tell(ui.ctx(), w.say.t("pc.copied").into(), None);
        }
        widgets::text(ui, w.say.f("pc.checked", &[("by", &r.checked_by)]), theme::FAINT);
    });
}

pub fn drivers(w: &Window, ui: &mut Ui, r: &Report) {
    let look = if r.verdict.runs_flat() { Look::Plain } else { Look::Main };
    let sign = Some(icons::ARROW_SQUARE_OUT);
    ui.horizontal(|ui| {
        if let Some(page) = r.driver_page {
            if widgets::button(ui, look, sign, w.say.t("pc.get_driver")).clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(page));
            }
        } else if !r.verdict.runs_flat() {
            widgets::text(ui, w.say.t("pc.which_maker"), theme::WEAK);
            for (name, page) in MAKERS {
                if widgets::button(ui, Look::Plain, sign, name).clicked() {
                    ui.ctx().open_url(OpenUrl::new_tab(page));
                }
            }
        }
    });
}

fn details(r: &Report) -> String {
    let c = r.card.clone().unwrap_or_default();
    let lines = [
        format!("Skald Hub {VERSION}, {SYSTEM}, {}", r.checked_by),
        r.says.clone(),
        format!("Card: {}", c.name),
        format!("Driver: {}", c.driver),
        format!("Vulkan: {}", c.vulkan),
        format!("Memory: {} MB", c.memory_mb),
        format!("Missing: {}", c.missing.join(", ")),
        format!("Others: {}", r.others.join(", ")),
    ];
    lines.join("\n")
}
