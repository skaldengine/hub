use super::{row, welcome};
use crate::{
    Dialog, Page, Window,
    notices::reveal,
    state::For,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::Ui;
use skald_hub_core::{Command, files, projects::Project};

pub fn show(w: &mut Window, ui: &mut Ui) {
    let Some(all) = w.data.projects.clone() else { return };
    if all.is_empty() {
        welcome::show(w, ui);
        return;
    }
    let mut to = None;
    widgets::head(ui, w.say.t("projects.title"), "", |ui| {
        if widgets::button(ui, Look::Main, Some(icons::PLUS), w.say.t("projects.new")).clicked() {
            to = Some(Page::New);
        }
        let add = widgets::button(ui, Look::Plain, Some(icons::FOLDER_PLUS), w.say.t("projects.add"));
        if add.on_hover_text(w.say.t("projects.add_tip")).clicked() {
            w.pick(ui.ctx(), For::Add);
        }
    });
    if let Some(page) = to {
        w.go(page);
    }
    nothing_installed(w, ui);
    if all.len() > 6 {
        let name = w.say.t("projects.search");
        widgets::field(ui, Some(icons::MAGNIFYING_GLASS), &mut w.search, name, name);
        ui.add_space(6.0);
    } else {
        w.search.clear();
    }
    let wish = w.search.trim().to_lowercase();
    let fits = |p: &&Project| {
        p.title.to_lowercase().contains(&wish) || p.path.to_string_lossy().to_lowercase().contains(&wish)
    };
    let shown: Vec<&Project> = all.iter().filter(fits).collect();
    if shown.is_empty() {
        widgets::text(ui, w.say.f("projects.none_found", &[("text", &w.search.trim())]), theme::weak());
    }
    for p in shown {
        one(w, ui, p);
    }
}

fn nothing_installed(w: &mut Window, ui: &mut Ui) {
    if !w.data.versions.installed.is_empty() {
        return;
    }
    let running = w.work.find(|c| matches!(c, Command::Install { .. })).map(|t| t.job.clone());
    let newest = w.data.versions.newest().map(|r| r.id.clone());
    widgets::card(ui, theme::raised(), |ui| {
        widgets::text(ui, w.say.t("projects.no_version"), theme::bright());
        ui.add_space(4.0);
        if let Some(job) = running {
            if widgets::progress(ui, w.say, &job) {
                job.stop();
            }
        } else if let Some(id) = newest {
            let words = w.say.f("welcome.install", &[("version", &id)]);
            if widgets::button(ui, Look::Main, Some(icons::DOWNLOAD_SIMPLE), &words).clicked() {
                w.start(ui.ctx(), Command::Install { version: id });
            }
        }
    });
    ui.add_space(8.0);
}

enum Want {
    Open,
    Switch(String),
    Install(String),
    Forget,
    Show,
    Backup,
    Use,
}

fn one(w: &mut Window, ui: &mut Ui, p: &Project) {
    let wish = p.path.to_string_lossy().into_owned();
    let mine = |project: &str| project == wish || p.path.file_name().is_some_and(|n| n.to_string_lossy() == *project);
    let opening = w.work.find(|c| matches!(c, Command::Open { project } if mine(project))).is_some();
    let changing = w.work.find(|c| matches!(c, Command::Use { project, .. } if mine(project))).is_some();
    let own = w.data.own(p);
    let misfit = p.here && p.ready && !w.data.runs(p);
    let better = w.data.better(p).filter(|_| misfit);
    let lacks = p.version.clone().filter(|_| !p.ready);
    let installing = lacks.as_deref().and_then(|v| w.installing(v)).map(|t| t.job.clone());
    let offered = lacks.clone().filter(|v| {
        let all = w.data.versions.available.iter().chain(&w.data.versions.nightly);
        all.into_iter().any(|r| r.id == *v && r.package.is_some())
    });
    let picture = p.picture.as_deref().and_then(|f| w.pictures.get(ui.ctx(), f));
    let look = row::Row {
        title: &p.title,
        path: &wish,
        when: if opening { w.say.t("projects.starting").into() } else { w.say.ago(p.opened, files::now()) },
        version: own.as_deref(),
        tip: own.as_ref().map(|v| w.say.f("projects.opens_with", &[("version", v)])).unwrap_or_default(),
        picture,
        trouble: match (&lacks, p.here) {
            (_, false) => Some(w.say.t("projects.gone").to_string()),
            (Some(v), _) => Some(w.say.f("projects.needs", &[("version", v)])),
            _ if misfit && !opening => own.as_ref().map(|v| w.say.f("projects.misfit", &[("version", v)])),
            _ => None,
        },
        opens: p.here && p.ready && !opening && !changing,
    };
    let say = w.say;
    let want = row::show(ui, &look, |ui| {
        let mut want = None;
        widgets::menu(ui, say.t("app.more"), |ui| {
            let mut entry = |ui: &mut Ui, sign: &str, key: &str, then: Want| {
                if ui.button(format!("{sign}   {}", say.t(key))).clicked() {
                    want = Some(then);
                }
            };
            if p.here {
                entry(ui, icons::FOLDER_OPEN, "projects.show", Want::Show);
                entry(ui, icons::ARCHIVE, "projects.backup", Want::Backup);
                entry(ui, icons::SWAP, "projects.use", Want::Use);
                if better.is_some() {
                    entry(ui, icons::PLAY, "projects.open_anyway", Want::Open);
                }
                ui.separator();
            }
            entry(ui, icons::MINUS_CIRCLE, "projects.forget", Want::Forget);
        });
        if opening {
            ui.spinner();
            widgets::text(ui, say.t("projects.opening"), theme::weak());
        } else if changing {
            ui.spinner();
            widgets::text(ui, say.t("stage.convert"), theme::weak());
        } else if let Some(job) = &installing {
            let part = job.look().share().map(|s| format!(" · {} %", (s * 100.0) as u32)).unwrap_or_default();
            widgets::text(ui, format!("{}{part}", say.t(job.look().stage.key())), theme::accent_ink());
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        } else if !p.here {
            if widgets::button(ui, Look::Plain, None, say.t("projects.forget")).clicked() {
                want = Some(Want::Forget);
            }
        } else if let Some(v) = &offered {
            let words = say.f("projects.install_open", &[("version", v)]);
            if widgets::button(ui, Look::Plain, Some(icons::DOWNLOAD_SIMPLE), &words).clicked() {
                want = Some(Want::Install(v.clone()));
            }
        } else if lacks.is_some() {
            if widgets::button(ui, Look::Plain, Some(icons::SWAP), say.t("projects.use")).clicked() {
                want = Some(Want::Use);
            }
        } else if let Some(v) = &better {
            let words = say.f("projects.open_with", &[("version", v)]);
            if widgets::button(ui, Look::Plain, Some(icons::SWAP), &words).clicked() {
                want = Some(Want::Switch(v.clone()));
            }
        } else {
            let on = p.ready;
            ui.add_enabled_ui(on, |ui| {
                if widgets::button(ui, Look::Plain, None, say.t("projects.open")).clicked() {
                    want = Some(Want::Open);
                }
            });
        }
        want
    });
    ui.add_space(4.0);
    let ctx = ui.ctx().clone();
    let open = Command::Open { project: wish.clone() };
    let switch = |v: String| Command::Use { project: wish.clone(), version: v };
    match want {
        Some(row::Hit::Row) => match better {
            Some(v) => w.then(&ctx, switch(v), Some(open)),
            None => w.start(&ctx, open),
        },
        Some(row::Hit::Inside(Want::Switch(v))) => w.then(&ctx, switch(v), Some(open)),
        Some(row::Hit::Inside(Want::Open)) => w.start(&ctx, open),
        Some(row::Hit::Inside(Want::Install(v))) => w.then(&ctx, Command::Install { version: v }, Some(open)),
        Some(row::Hit::Inside(Want::Forget)) => w.start(&ctx, Command::Forget { project: wish }),
        Some(row::Hit::Inside(Want::Show)) => reveal(&p.path),
        Some(row::Hit::Inside(Want::Backup)) => w.start(&ctx, Command::Backup { project: wish }),
        Some(row::Hit::Inside(Want::Use)) => w.dialog = Some(Dialog::change(p, &w.data)),
        None => {}
    }
}
