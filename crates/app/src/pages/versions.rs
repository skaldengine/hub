use crate::{
    Dialog, Window,
    notices::reveal,
    say::capital,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Layout, Ui};
use skald_hub_core::{
    Command,
    card::{Able, Verdict},
    clean,
    releases::Release,
    versions::Installed,
};

pub fn show(w: &mut Window, ui: &mut Ui) {
    widgets::head(ui, w.say.t("app.versions"), w.say.t("versions.about"), |ui| {
        if w.work.find(|c| matches!(c, Command::List { .. })).is_some() {
            ui.spinner();
        } else if widgets::icon_button(ui, icons::ARROW_CLOCKWISE, w.say.t("versions.refresh")).clicked() {
            w.look_again(ui.ctx());
        }
    });
    let all = w.data.versions.clone();
    if let Some(e) = &all.fail {
        let words = if e.passes() { w.say.t("app.offline").into() } else { e.say(w.say.0) };
        widgets::paragraph(ui, &words, theme::warn());
    }
    widgets::heading(ui, w.say.t("versions.installed"));
    if all.installed.is_empty() {
        widgets::text(ui, w.say.t("versions.none"), theme::soft());
    }
    for v in &all.installed {
        installed(w, ui, v);
    }
    unused(w, ui);
    available(w, ui, &all.available);
    nightly(w, ui);
}

fn have(w: &Window, id: &str) -> bool {
    w.data.versions.installed.iter().any(|v| v.id == id)
}

fn limits(w: &Window, ui: &mut Ui, id: &str) {
    let Some(Ok(r)) = &w.data.report else { return };
    if r.verdict.needs_driver() || r.verdict == Verdict::TooOld {
        return;
    }
    match r.able(id) {
        Able { solid: true, .. } => {}
        Able { flat: true, .. } => drop(widgets::badge(ui, w.say.t("versions.only_flat"), theme::soft())),
        _ => drop(widgets::badge(ui, w.say.t("versions.not_yet"), theme::warn())),
    }
}

fn one(w: &mut Window, ui: &mut Ui, id: &str, about: &str, right: impl FnOnce(&mut Window, &mut Ui)) {
    let job = w.installing(id).map(|t| t.job.clone());
    widgets::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.spacing_mut().interact_size.y = 24.0;
                ui.horizontal(|ui| {
                    let size = ui.available_width();
                    ui.label(theme::big(&w.say.version(id), 16.0, theme::bright(), size));
                    limits(w, ui, id);
                });
                widgets::text(ui, about, theme::soft());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                right(w, ui);
                if w.data.versions.release(id).is_some() {
                    ui.add_space(6.0);
                    if widgets::link(ui, w.say.t("versions.notes")).clicked() {
                        w.notes(ui.ctx(), id);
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
    ui.add_space(4.0);
}

fn installed(w: &mut Window, ui: &mut Ui, v: &Installed) {
    let uses: Vec<&str> = {
        let all = w.data.projects.iter().flatten();
        all.filter(|p| p.version.as_deref() == Some(v.id.as_str())).map(|p| p.title.as_str()).collect()
    };
    let mut all = vec![w.say.f("versions.date", &[("date", &w.say.date(&v.date))]), w.say.size(v.size)];
    match uses.as_slice() {
        [] => {}
        [one] => all.push(w.say.f("versions.use_one", &[("title", one)])),
        more => all.push(w.say.f("versions.uses", &[("n", &more.len())])),
    }
    one(w, ui, &v.id, &capital(&all.join(" · ")), |w, ui| {
        if widgets::icon_button(ui, icons::TRASH, w.say.t("versions.remove_tip")).clicked() {
            w.dialog = Some(Dialog::Remove(v.clone()));
        }
        if widgets::icon_button(ui, icons::FOLDER_OPEN, w.say.t("versions.show")).clicked() {
            reveal(&v.folder);
        }
        let words = w.say.t("versions.update");
        let may = v.newer && w.installing(&v.id).is_none();
        if may && widgets::button(ui, Look::Plain, Some(icons::ARROW_CIRCLE_UP), words).clicked() {
            w.start(ui.ctx(), Command::Install { version: v.id.clone() });
        }
    });
}

fn unused(w: &mut Window, ui: &mut Ui) {
    let Some(projects) = &w.data.projects else { return };
    let old = clean::unused(&w.data.versions.installed, projects);
    if old.is_empty() {
        return;
    }
    let size = old.iter().map(|v| v.size).sum();
    let names = old.iter().map(|v| v.id.as_str()).collect::<Vec<_>>().join(", ");
    let about = w.say.f("clean.about", &[("versions", &names), ("size", &w.say.size(size))]);
    ui.horizontal(|ui| {
        ui.add_space(18.0);
        widgets::text(ui, about, theme::soft());
        if widgets::link(ui, w.say.t("clean.open")).clicked() {
            w.dialog = Some(Dialog::Clean(old));
        }
    });
}

fn available(w: &mut Window, ui: &mut Ui, all: &[Release]) {
    let open: Vec<&Release> = all.iter().filter(|r| !have(w, &r.id)).collect();
    widgets::heading(ui, w.say.t("versions.available"));
    if open.is_empty() {
        let system = skald_hub_core::SYSTEM;
        if !all.is_empty() {
            widgets::text(ui, w.say.t("versions.all"), theme::soft());
        } else if w.data.asked && w.data.versions.fail.is_none() {
            widgets::text(ui, w.say.f("welcome.none", &[("system", &system)]), theme::warn());
        }
        return;
    }
    let wanted = match &w.data.report {
        Some(Ok(r)) => r.flat.to_install().or(r.solid.to_install()).map(String::from),
        _ => None,
    };
    let first = || w.data.versions.installed.is_empty().then(|| open[0].id.clone());
    let main = wanted.or_else(|| w.data.fresh().map(|r| r.id.clone())).or_else(first);
    let (now, old): (Vec<_>, Vec<_>) = open.iter().partition(|r| main.as_ref() == Some(&r.id) || w.view.older);
    for r in now {
        release(w, ui, r, main.as_ref() == Some(&r.id));
    }
    if !old.is_empty() {
        let words = w.say.f("versions.older", &[("n", &old.len())]);
        if widgets::link(ui, &words).clicked() {
            w.view.older = true;
        }
    }
}

fn nightly(w: &mut Window, ui: &mut Ui) {
    let Some(r) = w.data.versions.nightly.clone().filter(|r| !have(w, &r.id)) else { return };
    widgets::heading(ui, w.say.t("versions.nightly"));
    widgets::text(ui, w.say.t("versions.nightly_about"), theme::soft());
    ui.add_space(4.0);
    release(w, ui, &r, false);
}

fn release(w: &mut Window, ui: &mut Ui, r: &Release, main: bool) {
    let size = r.package.as_ref().map_or(0, |p| p.size);
    let partly = r.downloaded > 0 && r.downloaded < size;
    let date = w.say.f("versions.date", &[("date", &w.say.date(&r.date))]);
    let about = match &r.package {
        None => w.say.t("versions.not_here").into(),
        Some(_) if partly => {
            let (done, total) = (w.say.size(r.downloaded), w.say.size(size));
            w.say.f("versions.partly", &[("done", &done), ("total", &total)])
        }
        Some(_) => w.say.size(size),
    };
    one(w, ui, &r.id, &capital(&format!("{date} · {about}")), |w, ui| {
        let words = w.say.t(if partly { "versions.go_on" } else { "versions.install" });
        let look = if main { Look::Main } else { Look::Plain };
        let may = r.package.is_some() && w.installing(&r.id).is_none();
        if may && widgets::button(ui, look, Some(icons::DOWNLOAD_SIMPLE), words).clicked() {
            w.start(ui.ctx(), Command::Install { version: r.id.clone() });
        }
    });
}
