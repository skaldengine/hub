use crate::{
    Page, Window,
    state::For,
    theme::{self, icons, logo},
    widgets::{self, Look},
};
use egui::{Align2, Color32, RichText, Sense, Stroke, Ui, vec2};
use skald_hub_core::{Command, SYSTEM, card::Verdict};

#[derive(PartialEq, Clone, Copy)]
enum Step {
    Done,
    Now,
    Later,
}

pub fn show(w: &mut Window, ui: &mut Ui) {
    let ready = !w.data.versions.installed.is_empty();
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
        logo::paint(ui, r);
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.add_space(16.0);
            let title = RichText::new(w.say.t("welcome.title")).font(theme::bold(30.0)).color(theme::BRIGHT);
            ui.label(title);
            widgets::text(ui, w.say.t("welcome.about"), theme::WEAK);
        });
    });
    ui.add_space(22.0);
    computer(w, ui);
    let first = if ready { Step::Done } else { Step::Now };
    let title = match w.data.versions.installed.first() {
        Some(v) => w.say.f("welcome.get_done", &[("version", &v.id)]),
        None => w.say.t("welcome.get").into(),
    };
    step(ui, 1, first, &title, if ready { "" } else { w.say.t("welcome.get_about") }, |ui| get(w, ui));
    let second = if ready { Step::Now } else { Step::Later };
    step(ui, 2, second, w.say.t("welcome.make"), w.say.t("welcome.make_about"), |ui| {
        ui.horizontal(|ui| {
            if widgets::big(ui, Some(icons::PLUS), w.say.t("welcome.new")).clicked() {
                w.go(Page::New);
            }
            if widgets::button(ui, Look::Quiet, None, w.say.t("welcome.add")).clicked() {
                w.pick(ui.ctx(), For::Add);
            }
        });
    });
    step(ui, 3, Step::Later, w.say.t("welcome.start"), w.say.t("welcome.start_about"), |_| {});
    fine(w, ui);
}

fn step(ui: &mut Ui, number: usize, state: Step, title: &str, about: &str, add: impl FnOnce(&mut Ui)) {
    let fill = if state == Step::Now { theme::RAISED } else { theme::PANEL };
    widgets::card(ui, fill, |ui| {
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            let (back, ink) = match state {
                Step::Done => (theme::GOOD.gamma_multiply(0.18), theme::GOOD),
                Step::Now => (theme::ACCENT, theme::ON_ACCENT),
                Step::Later => (theme::RAISED, theme::WEAK),
            };
            ui.painter().circle(r.center(), 15.0, back, Stroke::new(0.0, Color32::TRANSPARENT));
            let sign = if state == Step::Done { icons::CHECK.to_string() } else { number.to_string() };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, sign, theme::bold(15.0), ink);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                let color = if state == Step::Later { theme::TEXT } else { theme::BRIGHT };
                ui.label(RichText::new(title).font(theme::bold(16.0)).color(color));
                if !about.is_empty() {
                    ui.label(RichText::new(about).color(theme::WEAK));
                }
                if state == Step::Now {
                    ui.add_space(8.0);
                    add(ui);
                }
                ui.add_space(4.0);
            });
        });
    });
    ui.add_space(4.0);
}

fn get(w: &mut Window, ui: &mut Ui) {
    let running = w.work.find(|c| matches!(c, Command::Install { .. }));
    if let Some(task) = running {
        if widgets::progress(ui, w.say, &task.job) {
            task.job.stop();
        }
        return;
    }
    let Some(new) = w.data.versions.newest().cloned() else {
        if !w.data.asked {
            widgets::text(ui, w.say.t("welcome.search"), theme::WEAK);
            widgets::bar(ui, None, 5.0);
        } else {
            let text = match &w.data.versions.fail {
                Some(e) => e.say(w.say.0),
                None => w.say.f("welcome.none", &[("system", &SYSTEM)]),
            };
            widgets::text(ui, text, theme::WARN);
            if widgets::button(ui, Look::Plain, Some(icons::ARROW_CLOCKWISE), w.say.t("app.again")).clicked() {
                w.data.asked = false;
                w.look_again(ui.ctx());
            }
        }
        return;
    };
    ui.horizontal(|ui| {
        let words = w.say.f("welcome.install", &[("version", &new.id)]);
        if widgets::big(ui, Some(icons::DOWNLOAD_SIMPLE), &words).clicked() {
            w.start(ui.ctx(), Command::Install { version: new.id.clone() });
        }
        let size = new.package.as_ref().map_or(0, |p| p.size);
        let text = if new.downloaded > 0 && new.downloaded < size {
            let (done, total) = (w.say.size(new.downloaded), w.say.size(size));
            w.say.f("versions.partly", &[("done", &done), ("total", &total)])
        } else {
            w.say.size(size)
        };
        widgets::text(ui, text, theme::WEAK);
    });
}

fn computer(w: &mut Window, ui: &mut Ui) {
    let Some(Ok(r)) = w.data.report.clone().filter(|r| r.as_ref().is_ok_and(|r| r.verdict != Verdict::Solid)) else {
        return;
    };
    let key = |what: &str| format!("pc.{}.{what}", r.verdict.key());
    widgets::card(ui, theme::STRIPE, |ui| {
        ui.horizontal_top(|ui| {
            let (sign, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            let color = crate::side::verdict_color(r.verdict);
            let font = theme::solid(26.0);
            ui.painter().text(sign.center(), Align2::CENTER_CENTER, icons::WARNING_CIRCLE, font, color);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(w.say.t(&key("here"))).font(theme::bold(16.0)).color(color));
                ui.label(RichText::new(w.say.t(&key("short"))).color(theme::TEXT));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    super::pc::drivers(w, ui, &r);
                    if widgets::link(ui, w.say.t("pc.more")).clicked() {
                        w.go(Page::Pc);
                    }
                });
            });
        });
    });
    ui.add_space(10.0);
}

fn fine(w: &mut Window, ui: &mut Ui) {
    if !matches!(&w.data.report, Some(Ok(r)) if r.verdict == Verdict::Solid) {
        return;
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (dot, _) = ui.allocate_exact_size(vec2(50.0, 24.0), Sense::hover());
        ui.painter().circle_filled(dot.center() + vec2(8.0, 0.0), 4.0, theme::GOOD);
        if widgets::link(ui, w.say.t("pc.good")).clicked() {
            w.go(Page::Pc);
        }
    });
}
