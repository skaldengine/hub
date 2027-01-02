use super::{row, welcome};
use crate::{
    Page, Window,
    actions::{State, Want, wish},
    pick::For,
    pictures::Source,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::Ui;
use skald_hub_core::{Command, projects::Project};

const PICTURE: f32 = 128.0;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let Some(all) = w.data.projects.clone() else { return };
    if all.is_empty() {
        welcome::show(w, ui);
        return;
    }
    let mut new = false;
    widgets::head(ui, w.say.t("app.projects"), "", |ui| {
        new = widgets::button(ui, Look::Main, Some(icons::PLUS), w.say.t("projects.new")).clicked();
        let add = widgets::button(ui, Look::Plain, Some(icons::FOLDER_PLUS), w.say.t("projects.add"));
        if add.on_hover_text(w.say.t("projects.add_tip")).clicked() {
            w.pick(ui.ctx(), For::Add);
        }
    });
    if new {
        w.go(Page::New);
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
        widgets::text(ui, w.say.f("projects.none_found", &[("text", &w.search.trim())]), theme::soft());
    }
    for p in shown {
        one(w, ui, p);
        ui.add_space(4.0);
    }
}

fn nothing_installed(w: &mut Window, ui: &mut Ui) {
    if !w.data.versions.installed.is_empty() {
        return;
    }
    let running = w.work.find(|c| matches!(c, Command::Install { .. })).map(|t| t.job.clone());
    let newest = w.data.versions.newest().map(|r| r.id.clone());
    widgets::card(ui, |ui| {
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

fn one(w: &mut Window, ui: &mut Ui, p: &Project) {
    let state = w.state_of(p);
    let (about, warns) = w.about(p, &state);
    let first = w.first(&state);
    let path = wish(p);
    let look = row::Row {
        title: &p.title,
        path: &path,
        about: &about,
        warns,
        picture: w.pictures.of(ui.ctx(), Source::of(p).as_ref(), PICTURE),
        opens: p.here && first.is_some(),
    };
    let (row, inside) = row::show(ui, &look, |ui| {
        let more = more(w, ui, p, &state);
        let pressed = act(w, ui, &state, first.as_ref());
        ui.add_space(4.0);
        let other = version(w, ui, p, &state);
        more.or(pressed).or(other)
    });
    if let Some(want) = inside.or_else(|| first.filter(|_| row).map(|(_, want)| want)) {
        w.act(ui.ctx(), p, want);
    }
}

fn act(w: &Window, ui: &mut Ui, state: &State, first: Option<&(String, Want)>) -> Option<Want> {
    if let Some((words, want)) = first {
        let sign = match want {
            Want::Install(_) => Some(icons::DOWNLOAD_SIMPLE),
            Want::Switch(_) | Want::Use => Some(icons::SWAP),
            _ => None,
        };
        return widgets::button(ui, Look::Plain, sign, words).clicked().then(|| want.clone());
    }
    if let State::Installing(job) = state {
        let look = job.look();
        let part = look.share().map(|s| format!(" · {} %", (s * 100.0) as u32)).unwrap_or_default();
        widgets::text(ui, format!("{}{part}", w.say.t(look.stage.key())), theme::amber());
    } else {
        ui.spinner();
        let words = w.say.t(if matches!(state, State::Opening) { "projects.opening" } else { "app.working" });
        widgets::text(ui, words, theme::soft());
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
    None
}

fn version(w: &Window, ui: &mut Ui, p: &Project, state: &State) -> Option<Want> {
    let own = w.data.own(p).filter(|_| matches!(state, State::Ready | State::Open | State::Opening))?;
    let Some((new, here)) = w.data.newer(p) else {
        widgets::badge(ui, &w.say.version(&own), theme::soft());
        return None;
    };
    let words = w.say.f("projects.newer", &[("version", &new)]);
    let chip = widgets::chip(ui, &format!("{}  {}  {new}", w.say.version(&own), icons::ARROW_RIGHT), &words);
    chip.clicked().then_some(if here { Want::Use } else { Want::Versions })
}

fn more(w: &Window, ui: &mut Ui, p: &Project, state: &State) -> Option<Want> {
    let mut want = None;
    let say = w.say;
    let button = widgets::icon_button(ui, icons::DOTS_THREE, &format!("{}: {}", p.title, say.t("app.more")));
    widgets::menu(&button, |ui| {
        let mut entry = |ui: &mut Ui, sign: &str, key: &str, then: Want| {
            if widgets::entry(ui, sign, say.t(key)) {
                want = Some(then);
            }
        };
        if p.here {
            entry(ui, icons::FOLDER_OPEN, "projects.show", Want::Folder);
            entry(ui, icons::SWAP, "projects.use", Want::Use);
        }
        entry(ui, icons::ARCHIVE, "projects.backups", Want::Backups);
        if matches!(state, State::Misfit { .. }) {
            entry(ui, icons::PLAY, "projects.open_anyway", Want::Open);
        }
        entry(ui, icons::MINUS_CIRCLE, "projects.forget", Want::Forget);
    });
    want
}
