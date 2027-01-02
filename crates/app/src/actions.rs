use crate::{Dialog, Page, Window, notices::reveal};
use egui::Context;
use skald_hub_core::{Command, Job, files, projects::Project};
use std::sync::Arc;

#[derive(Clone)]
pub enum State {
    Ready,
    Open,
    Opening,
    Changing(&'static str),
    Installing(Arc<Job>),
    Gone,
    Lacks { version: String, offered: bool },
    Misfit { own: String, better: Option<String> },
}

#[derive(Clone, PartialEq, Debug)]
pub enum Want {
    Open,
    Switch(String),
    Install(String),
    Forget,
    Folder,
    Backups,
    Use,
    Versions,
    Terminal,
}

pub fn wish(p: &Project) -> String {
    p.path.to_string_lossy().into_owned()
}

impl Window {
    pub(crate) fn state_of(&self, p: &Project) -> State {
        let wish = wish(p);
        let named = |t: &str| p.path.file_name().is_some_and(|n| n.to_string_lossy() == *t);
        let mine = |t: &str| t == wish || named(t);
        if self.work.find(|c| matches!(c, Command::Open { project } if mine(project))).is_some() {
            return State::Opening;
        }
        let changes = |c: &Command| match c {
            Command::Use { project, dry: false, .. } => mine(project),
            _ => false,
        };
        if self.work.find(changes).is_some() {
            return State::Changing("stage.convert");
        }
        if self.work.find(|c| matches!(c, Command::Restore { project, .. } if mine(project))).is_some() {
            return State::Changing("stage.unpack");
        }
        if !p.here {
            return State::Gone;
        }
        if p.open {
            return State::Open;
        }
        if let Some(version) = p.version.clone().filter(|_| !p.ready) {
            if let Some(task) = self.installing(&version) {
                return State::Installing(task.job.clone());
            }
            let all = self.data.versions.available.iter().chain(&self.data.versions.nightly);
            let offered = all.into_iter().any(|r| r.id == version && r.package.is_some());
            return State::Lacks { version, offered };
        }
        if p.ready && !self.data.runs(p) {
            let own = self.data.own(p).unwrap_or_default();
            return State::Misfit { own, better: self.data.better(p) };
        }
        State::Ready
    }
    pub(crate) fn about(&self, p: &Project, state: &State) -> (String, bool) {
        let say = self.say;
        match state {
            State::Ready | State::Installing(_) => (say.ago(p.opened, files::now()), false),
            State::Open => (say.t("projects.is_open").into(), false),
            State::Opening => (say.t("projects.starting").into(), false),
            State::Changing(key) => (format!("{} …", say.t(key)), false),
            State::Gone => (say.t("projects.gone").into(), true),
            State::Lacks { version, .. } => (say.f("projects.needs", &[("version", version)]), true),
            State::Misfit { own, .. } => (say.f("projects.misfit", &[("version", own)]), true),
        }
    }
    pub(crate) fn first(&self, state: &State) -> Option<(String, Want)> {
        let say = self.say;
        match state {
            State::Ready => Some((say.t("projects.open").into(), Want::Open)),
            State::Open => Some((say.t("projects.to_editor").into(), Want::Open)),
            State::Gone => Some((say.t("projects.forget").into(), Want::Forget)),
            State::Lacks { version, offered: true } => {
                Some((say.f("projects.install_open", &[("version", version)]), Want::Install(version.clone())))
            }
            State::Lacks { .. } => Some((say.t("projects.use").into(), Want::Use)),
            State::Misfit { better: None, .. } => Some((say.t("projects.open_anyway").into(), Want::Open)),
            State::Misfit { better: Some(v), .. } => {
                Some((say.f("projects.open_with", &[("version", v)]), Want::Switch(v.clone())))
            }
            State::Opening | State::Changing(_) | State::Installing(_) => None,
        }
    }
    pub(crate) fn act(&mut self, ctx: &Context, p: &Project, want: Want) {
        let project = wish(p);
        let open = Command::Open { project: project.clone() };
        match want {
            Want::Open => self.start(ctx, open),
            Want::Switch(version) => self.then(ctx, Command::Use { project, version, dry: false }, Some(open)),
            Want::Install(version) => self.then(ctx, self.install(&version), Some(open)),
            Want::Forget => self.start(ctx, Command::Forget { project }),
            Want::Folder => reveal(&p.path),
            Want::Backups => self.dialog = Some(Dialog::Backups(p.clone())),
            Want::Use => self.dialog = Some(Dialog::change(p, &self.data)),
            Want::Versions => self.go(Page::Versions),
            Want::Terminal => self.start(ctx, Command::Terminal { project: Some(project), version: None }),
        }
    }
}
