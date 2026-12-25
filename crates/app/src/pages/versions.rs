use crate::{
    Dialog, Window,
    notices::reveal,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Layout, OpenUrl, RichText, Ui};
use skald_hub_core::{Command, releases::Release, versions::Installed};

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("versions.title"), w.say.t("versions.about"), |ui| {
        if w.work.find(|c| matches!(c, Command::List { .. })).is_some() {
            ui.spinner();
        } else if widgets::icon_button(ui, icons::ARROW_CLOCKWISE, w.say.t("versions.refresh")).clicked() {
            w.look_again(ui.ctx());
        }
    });
    let all = w.data.versions.clone();
    if let Some(e) = &all.fail {
        widgets::note(ui, icons::WARNING_CIRCLE, theme::WARN, |ui| {
            let words = if e.passes() { w.say.t("app.offline").into() } else { e.say(w.say.0) };
            ui.add(egui::Label::new(RichText::new(words).color(theme::BRIGHT)).wrap());
        });
    }
    widgets::heading(ui, w.say.t("versions.installed"));
    let newest = all.installed.iter().find(|v| !v.nightly).map(|v| v.id.clone());
    if all.installed.is_empty() {
        widgets::text(ui, w.say.t("versions.none"), theme::WEAK);
    }
    for v in &all.installed {
        installed(w, ui, v, newest.as_ref() == Some(&v.id));
    }
    let have = |r: &Release| all.installed.iter().any(|v| v.id == r.id);
    let open: Vec<&Release> = all.available.iter().filter(|r| !have(r)).collect();
    widgets::heading(ui, w.say.t("versions.available"));
    if open.is_empty() && !all.available.is_empty() {
        widgets::text(ui, w.say.t("versions.all"), theme::WEAK);
    } else if open.is_empty() && w.data.asked && all.fail.is_none() {
        let system = skald_hub_core::SYSTEM;
        widgets::text(ui, w.say.f("welcome.none", &[("system", &system)]), theme::WEAK);
    }
    let first = all.installed.is_empty();
    for (i, r) in open.iter().enumerate() {
        available(w, ui, r, first && i == 0);
    }
    widgets::heading(ui, w.say.t("versions.nightly"));
    widgets::text(ui, w.say.t("versions.nightly_about"), theme::WEAK);
    ui.add_space(4.0);
    match &all.nightly {
        None if w.data.asked => drop(widgets::text(ui, w.say.t("versions.nightly_none"), theme::WEAK)),
        Some(r) if !have(r) => available(w, ui, r, false),
        _ => {}
    }
}

fn name(w: &Window, id: &str, nightly: bool) -> String {
    if nightly { w.say.t("versions.nightly_name").into() } else { format!("Skald {id}") }
}

fn title(ui: &mut Ui, words: String) {
    ui.label(RichText::new(words).font(theme::bold(15.0)).color(theme::BRIGHT));
}

fn installed(w: &mut Window, ui: &mut Ui, v: &Installed, newest: bool) {
    let job = w.installing(&v.id).map(|t| t.job.clone());
    let uses = w.data.projects.iter().flatten().filter(|p| p.version.as_deref() == Some(v.id.as_str())).count();
    let uses = match uses {
        0 => String::new(),
        1 => format!(" · {}", w.say.t("versions.use_one")),
        n => format!(" · {}", w.say.f("versions.uses", &[("n", &n)])),
    };
    let date = w.say.f("versions.date", &[("date", &w.say.date(&v.date))]);
    let about = format!("{date} · {}{uses}", w.say.size(v.size));
    widgets::card(ui, theme::STRIPE, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    title(ui, name(w, &v.id, v.nightly));
                    if newest {
                        widgets::badge(ui, w.say.t("versions.newest"), theme::GOOD);
                    }
                });
                widgets::text(ui, about, theme::WEAK);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, icons::TRASH, w.say.t("versions.remove_tip")).clicked() {
                    w.dialog = Some(Dialog::Remove(v.clone()));
                }
                if widgets::icon_button(ui, icons::FOLDER_OPEN, w.say.t("versions.show")).clicked() {
                    reveal(&v.folder);
                }
                if v.newer && job.is_none() {
                    let words = w.say.t("versions.update");
                    if widgets::button(ui, Look::Plain, Some(icons::ARROW_CIRCLE_UP), words).clicked() {
                        w.start(ui.ctx(), Command::Install { version: v.id.clone() });
                    }
                }
            });
        });
        if let Some(job) = job
            && widgets::progress(ui, w.say, &job)
        {
            job.stop();
        }
    });
    ui.add_space(2.0);
}

fn available(w: &mut Window, ui: &mut Ui, r: &Release, main: bool) {
    let job = w.installing(&r.id).map(|t| t.job.clone());
    let size = r.package.as_ref().map_or(0, |p| p.size);
    let part = r.downloaded > 0 && r.downloaded < size;
    let date = w.say.f("versions.date", &[("date", &w.say.date(&r.date))]);
    let about = match (&r.package, part) {
        (None, _) => format!("{date} · {}", w.say.t("versions.not_here")),
        (_, true) => {
            let (done, total) = (w.say.size(r.downloaded), w.say.size(size));
            format!("{date} · {}", w.say.f("versions.partly", &[("done", &done), ("total", &total)]))
        }
        _ => format!("{date} · {}", w.say.size(size)),
    };
    widgets::card(ui, theme::STRIPE, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                title(ui, name(w, &r.id, r.nightly));
                widgets::text(ui, about, theme::WEAK);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if r.package.is_some() && job.is_none() {
                    let words = w.say.t(if part { "versions.go_on" } else { "versions.install" });
                    let look = if main { Look::Main } else { Look::Plain };
                    if widgets::button(ui, look, Some(icons::DOWNLOAD_SIMPLE), words).clicked() {
                        w.start(ui.ctx(), Command::Install { version: r.id.clone() });
                    }
                }
                let notes = r.notes.starts_with("https://");
                if notes && widgets::button(ui, Look::Quiet, None, w.say.t("versions.notes")).clicked() {
                    ui.ctx().open_url(OpenUrl::new_tab(&r.notes));
                }
            });
        });
        if let Some(job) = job
            && widgets::progress(ui, w.say, &job)
        {
            job.stop();
        }
    });
    ui.add_space(2.0);
}
