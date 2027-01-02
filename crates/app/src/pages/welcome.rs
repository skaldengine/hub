use super::pc;
use crate::{
    Page, Window,
    pick::For,
    side::verdict_color,
    theme::{self, icons},
    widgets::{self, Look, paragraph},
};
use egui::{Align2, Sense, Ui, vec2};
use skald_hub_core::{Command, SYSTEM, card::Verdict};

#[derive(PartialEq, Clone, Copy)]
enum Step {
    Done,
    Now,
    Later,
}

pub fn show(w: &mut Window, ui: &mut Ui) {
    let have = w.data.versions.installed.first().map(|v| v.id.clone());
    ui.add_space(4.0);
    ui.label(theme::big(w.say.t("welcome.title"), 32.0, theme::bright(), ui.available_width()));
    widgets::text(ui, w.say.t("welcome.about"), theme::soft());
    ui.add_space(18.0);
    computer(w, ui);
    let (first, second) = if have.is_some() { (Step::Done, Step::Now) } else { (Step::Now, Step::Later) };
    let (title, about) = match &have {
        Some(v) => (w.say.f("welcome.get_done", &[("version", v)]), ""),
        None => (w.say.t("welcome.get").into(), w.say.t("welcome.get_about")),
    };
    step(ui, 1, first, &title, about, |ui| get(w, ui));
    step(ui, 2, second, w.say.t("welcome.make"), w.say.t("welcome.make_about"), |ui| {
        ui.horizontal(|ui| {
            if widgets::big(ui, Some(icons::PLUS), w.say.t("projects.new")).clicked() {
                w.go(Page::New);
            }
            ui.add_space(8.0);
            if widgets::link(ui, w.say.t("welcome.add")).clicked() {
                w.pick(ui.ctx(), For::Add);
            }
        });
    });
    step(ui, 3, Step::Later, w.say.t("welcome.start"), w.say.t("welcome.start_about"), |_| {});
    fine(w, ui);
}

fn step(ui: &mut Ui, number: usize, state: Step, title: &str, about: &str, add: impl FnOnce(&mut Ui)) {
    widgets::card(ui, |ui| {
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            let (back, ink) = match state {
                Step::Done => (theme::good().gamma_multiply(0.18), theme::good()),
                Step::Now => (theme::ink(), theme::on_ink()),
                Step::Later => (theme::quiet(), theme::soft()),
            };
            ui.painter().circle_filled(r.center(), 16.0, back);
            let sign = if state == Step::Done { icons::CHECK.to_string() } else { number.to_string() };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, sign, theme::bold(15.0), ink);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(theme::big(title, 17.0, theme::bright(), ui.available_width()));
                if !about.is_empty() {
                    paragraph(ui, about, theme::soft());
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
    if let Some(job) = w.work.find(|c| matches!(c, Command::Install { .. })).map(|t| t.job.clone()) {
        if widgets::progress(ui, w.say, &job) {
            job.stop();
        }
        return;
    }
    let Some(new) = w.data.versions.newest().cloned() else {
        if !w.data.asked {
            widgets::text(ui, w.say.t("welcome.search"), theme::soft());
            widgets::bar(ui, None, 5.0);
            return;
        }
        let words = match &w.data.versions.fail {
            Some(e) => e.say(w.say.0),
            None => w.say.f("welcome.none", &[("system", &SYSTEM)]),
        };
        paragraph(ui, &words, theme::warn());
        ui.add_space(4.0);
        if widgets::button(ui, Look::Main, Some(icons::ARROW_CLOCKWISE), w.say.t("app.again")).clicked() {
            w.data.asked = false;
            w.look_again(ui.ctx());
        }
        return;
    };
    ui.horizontal(|ui| {
        let words = w.say.f("welcome.install", &[("version", &new.id)]);
        if widgets::big(ui, Some(icons::DOWNLOAD_SIMPLE), &words).clicked() {
            w.start(ui.ctx(), Command::Install { version: new.id.clone() });
        }
        let size = new.package.as_ref().map_or(0, |p| p.size);
        let words = if new.downloaded > 0 && new.downloaded < size {
            let (done, total) = (w.say.size(new.downloaded), w.say.size(size));
            w.say.f("versions.partly", &[("done", &done), ("total", &total)])
        } else {
            w.say.size(size)
        };
        ui.add_space(4.0);
        widgets::text(ui, words, theme::soft());
    });
}

fn computer(w: &mut Window, ui: &mut Ui) {
    let Some(Ok(r)) = w.data.report.clone().filter(|r| r.as_ref().is_ok_and(|r| r.verdict != Verdict::Solid)) else {
        return;
    };
    let sign = if r.verdict.needs_driver() { icons::WARNING_CIRCLE } else { icons::INFO };
    widgets::card(ui, |ui| {
        ui.horizontal_top(|ui| {
            let (place, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            let color = verdict_color(r.verdict);
            ui.painter().text(place.center(), Align2::CENTER_CENTER, sign, theme::solid(28.0), color);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(theme::big(&r.word(w.say.0, "here"), 17.0, color, ui.available_width()));
                paragraph(ui, &r.word(w.say.0, "short"), theme::soft());
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    pc::helps(w, ui, &r);
                    if widgets::link(ui, w.say.t("pc.more")).clicked() {
                        w.go(Page::Pc);
                    }
                });
                ui.add_space(4.0);
            });
        });
    });
    ui.add_space(8.0);
}

fn fine(w: &mut Window, ui: &mut Ui) {
    if !matches!(&w.data.report, Some(Ok(r)) if r.verdict == Verdict::Solid) {
        return;
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(18.0);
        let (dot, _) = ui.allocate_exact_size(vec2(34.0, 24.0), Sense::hover());
        ui.painter().circle_filled(dot.center(), 4.0, theme::good());
        ui.add_space(8.0);
        widgets::text(ui, w.say.t("pc.good"), theme::soft());
    });
}
