use crate::{
    Page, Window,
    notices::{Act, Notice},
    say::Say,
    work::Done,
};
use egui::{Context, UserAttentionType, ViewportCommand};
use skald_hub_core::{
    Answer, Command, Fail,
    update::Update,
    versions::{self, Versions},
};

impl Window {
    pub(crate) fn take(&mut self, ctx: &Context, done: Done) {
        match done.answer {
            Ok(answer) => {
                self.good(ctx, &done.command, answer);
                if let Some(next) = done.then {
                    self.start(ctx, next);
                }
            }
            Err(e) => self.bad(ctx, done.command, done.then, e),
        }
    }
    fn again(&mut self, ctx: &Context) {
        let (trouble, fail) = (self.data.versions.trouble.take(), self.data.versions.fail.take());
        self.know(Versions { trouble, fail, ..versions::kept(&self.hub) });
        self.data.forget_checks();
        self.start(ctx, Command::Projects);
    }
    fn good(&mut self, ctx: &Context, command: &Command, answer: Answer) {
        let say = self.say;
        match answer {
            Answer::Versions(all) => {
                self.know(*all);
                self.data.asked = true;
                self.keep_nightly_fresh(ctx);
            }
            Answer::Installed(v) => {
                self.again(ctx);
                self.data.kinds.remove(&v.id);
                self.data.report = None;
                self.start(ctx, Command::Doctor);
                self.tell(ctx, say.f("versions.installed_now", &[("version", &v.id)]), None);
            }
            Answer::Parts(v) => {
                self.again(ctx);
                if let Command::Part { part, remove, .. } = command {
                    let key = if *remove { "versions.part_off" } else { "versions.part_on" };
                    self.tell(ctx, say.f(key, &[("part", &say.part(part)), ("version", &v.id)]), None);
                }
            }
            Answer::Repaired(r) => {
                self.again(ctx);
                let key = if r.again { "versions.repaired" } else { "versions.sound" };
                self.tell(ctx, say.f(key, &[("version", &r.version.id), ("files", &r.files)]), None);
            }
            Answer::Moved(v) => {
                self.again(ctx);
                let words = say.f("versions.moved", &[("version", &v.id), ("path", &v.folder.display())]);
                self.tell(ctx, words, None);
            }
            Answer::Discarded(size) => {
                self.start(ctx, Command::List { refresh: false });
                self.tell(ctx, say.f("clean.done", &[("size", &say.size(size))]), None);
            }
            Answer::Linked(l) => {
                self.again(ctx);
                let words = say.f("versions.linked_now", &[("version", &l.versions.join(", "))]);
                self.tell(ctx, words, None);
            }
            Answer::Unlinked(_) => {
                self.again(ctx);
                self.tell(ctx, say.t("versions.unlinked").into(), None);
            }
            Answer::Terminal(_) => {}
            Answer::Storage(s) => self.data.storage = Some(s),
            Answer::Removed(v) => {
                self.again(ctx);
                self.tell(ctx, say.f("versions.removed", &[("version", &v.id)]), None);
            }
            Answer::Projects(all) => self.data.projects = Some(all),
            Answer::Added(p) => {
                self.again(ctx);
                self.go(Page::Projects);
                self.tell(ctx, say.f("projects.added", &[("title", &p.title)]), None);
            }
            Answer::Forgotten(p) => {
                self.again(ctx);
                self.tell(ctx, say.f("projects.forgotten", &[("title", &p.title)]), None);
            }
            Answer::Created(p) => {
                self.again(ctx);
                self.go(Page::Projects);
                self.tell(ctx, say.f("projects.created", &[("title", &p.title)]), None);
            }
            Answer::Opened(p) => {
                self.again(ctx);
                self.tell(ctx, say.f("projects.opened", &[("title", &p.title)]), None);
            }
            Answer::Changed(c) => {
                self.again(ctx);
                let version = c.project.version.clone().unwrap_or_default();
                let key = if c.backup.is_some() { "use.done_backup" } else { "use.done" };
                let text = say.f(key, &[("title", &c.project.title), ("version", &version)]);
                self.tell(ctx, text, c.backup.map(Act::Show));
            }
            Answer::Backup(b) => {
                let title = title_of(self, command);
                let size = say.size(b.size);
                let text = say.f("projects.backup_done", &[("title", &title), ("files", &b.files), ("size", &size)]);
                self.data.backups.clear();
                self.tell(ctx, text, Some(Act::Show(b.file)));
            }
            Answer::Plan(plan) => {
                if let Command::Use { project, version, .. } = command {
                    self.data.plans.insert((project.clone(), version.clone()), plan.changes);
                }
            }
            Answer::Backups(all) => {
                if let Command::Backups { project } = command {
                    self.data.backups.insert(project.clone(), all);
                }
            }
            Answer::Restored(r) => {
                self.pictures.forget();
                self.again(ctx);
                self.tell(ctx, say.f("backup.done", &[("title", &r.project.title)]), None);
            }
            Answer::Cleaned(c) => {
                self.again(ctx);
                self.tell(ctx, say.f("clean.done", &[("size", &say.size(c.size))]), None);
            }
            Answer::Kinds(mut all) => {
                crate::pages::easy_first(&mut all);
                let id = if let Command::Kinds { version: Some(v) } = command { v.clone() } else { String::new() };
                self.data.kinds.insert(id, all);
            }
            Answer::Report(mut r) => {
                let known = &self.data.versions;
                if !known.installed.is_empty() || !known.available.is_empty() {
                    r.look(known);
                }
                self.data.report = Some(Ok(*r));
                self.suggest();
                self.keep_nightly_fresh(ctx);
            }
            Answer::Update(u) => self.updated(ctx, command, *u),
            Answer::Settings(_) => {
                self.data.settings = skald_hub_core::settings::read(&self.hub);
                self.say = Say(self.data.settings.lang());
                self.know(versions::kept(&self.hub));
            }
        }
    }
    fn updated(&mut self, ctx: &Context, command: &Command, u: Update) {
        if u.ended {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if *command == (Command::Update { check: false }) {
            let key = if u.newest.is_some() { "update.applied" } else { "update.done" };
            self.tell(ctx, self.say.t(key).into(), None);
            self.data.update = None;
        } else {
            if std::mem::take(&mut self.by_hand) && u.newest.is_none() {
                self.tell(ctx, self.say.t("update.done").into(), None);
            }
            self.data.update = Some(u);
        }
    }
    fn bad(&mut self, ctx: &Context, mut command: Command, then: Option<Command>, e: Fail) {
        self.again(ctx);
        if e.code == "stopped" {
            self.tell(ctx, self.say.t("app.stopped").into(), None);
            return;
        }
        match &command {
            Command::Update { check: true } if !std::mem::take(&mut self.by_hand) => return,
            Command::Doctor => {
                self.data.report = Some(Err(e));
                return;
            }
            Command::Projects => return,
            Command::Backups { project } => {
                self.data.backups.insert(project.clone(), vec![]);
                return;
            }
            Command::Use { project, version, dry: true } => {
                self.data.plans.insert((project.clone(), version.clone()), vec![]);
            }
            Command::Open { .. } if e.code == "already_open" => {
                self.tell(ctx, e.say(self.say.0), None);
                return;
            }
            Command::New { name, folder: Some(folder), .. } if folder.join(name).join("game.toml").is_file() => {
                self.go(Page::Projects);
                command = Command::Open { project: folder.join(name).to_string_lossy().into_owned() };
            }
            Command::Update { check: false } if e.code == "no_setup_here" => {
                let page = self.data.update.as_ref().and_then(|u| u.notes.clone());
                let acts = page.map(Act::Page).into_iter().collect();
                self.notices.add(Notice { good: false, text: e.say(self.say.0), acts, until: None });
                return;
            }
            _ => {}
        }
        if e.code.starts_with("editor_") {
            self.fell(ctx, &e);
            return;
        }
        let acts = vec![Act::Again(Box::new((command, then)))];
        self.notices.add(Notice { good: false, text: e.say(self.say.0), acts, until: None });
    }
    pub(crate) fn fell(&mut self, ctx: &Context, e: &Fail) {
        let log = e.value("log").map(|l| Act::Log(l.into()));
        let change = e.value("project").map(|p| Act::Change(p.into()));
        let acts = log.into_iter().chain(change).collect();
        self.notices.forget_news();
        self.notices.add(Notice { good: false, text: e.say(self.say.0), acts, until: None });
        ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
    }
    pub(crate) fn tell(&mut self, ctx: &Context, text: String, act: Option<Act>) {
        let long = if act.is_some() { 14.0 } else { 6.0 };
        let until = Some(ctx.input(|i| i.time) + long);
        self.notices.add(Notice { good: true, text, acts: act.into_iter().collect(), until });
    }
}

fn title_of(w: &Window, command: &Command) -> String {
    let Command::Backup { project } = command else { return String::new() };
    let all = w.data.projects.iter().flatten();
    let known = all.into_iter().find(|p| p.path.to_string_lossy() == *project);
    known.map_or_else(|| project.clone(), |p| p.title.clone())
}
