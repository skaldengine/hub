use crate::{
    Dialog, Form, Order, bar, keys,
    notices::{self, Notices},
    pages,
    pick::For,
    pictures::Pictures,
    say::Say,
    side,
    size::Size,
    theme,
    work::{Task, Work},
};
use clap::ValueEnum;
use egui::{CentralPanel, Context, Frame, Margin, Panel, Ui};
use skald_hub_core::{
    Change, Command, Fail, Hub,
    card::{Able, Report},
    engine::Kind,
    projects::{Backup, Project},
    releases::Release,
    settings::{Appearance, Settings},
    storage::{self, Storage},
    update::Update,
    versions::{self, Versions, newer},
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, mpsc::Receiver},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, ValueEnum)]
pub enum Page {
    Projects,
    New,
    Versions,
    Install,
    Pc,
    Settings,
}

#[derive(Default)]
pub struct Data {
    pub versions: Versions,
    pub asked: bool,
    pub projects: Option<Vec<Project>>,
    pub report: Option<Result<Report, Fail>>,
    pub kinds: HashMap<String, Vec<Kind>>,
    pub backups: HashMap<String, Vec<Backup>>,
    pub plans: HashMap<(String, String), Vec<String>>,
    pub update: Option<Update>,
    pub settings: Settings,
    pub storage: Option<Storage>,
}

impl Data {
    fn able(&self, version: &str) -> Able {
        match &self.report {
            Some(Ok(r)) => r.able(version),
            _ => Able { flat: true, solid: true },
        }
    }
    fn fits(&self, p: &Project, version: &str) -> bool {
        let able = self.able(version);
        if p.flat == Some(false) { able.solid } else { able.flat }
    }
    pub fn own(&self, p: &Project) -> Option<String> {
        p.version.clone().or_else(|| self.usual().map(String::from))
    }
    pub fn usual(&self) -> Option<&str> {
        versions::usual(&self.versions.installed, self.settings.version.as_deref()).map(|v| v.id.as_str())
    }
    pub fn runs(&self, p: &Project) -> bool {
        self.own(p).is_none_or(|v| self.fits(p, &v))
    }
    pub fn better(&self, p: &Project) -> Option<String> {
        let own = self.own(p);
        let mut others = self.versions.installed.iter().filter(|v| own.as_ref() != Some(&v.id));
        others.find(|v| self.fits(p, &v.id)).map(|v| v.id.clone())
    }
    pub fn newer(&self, p: &Project) -> Option<(String, bool)> {
        let own = p.version.as_deref()?;
        let fits = |id: &str| newer(id, own) && self.fits(p, id);
        let here = self.versions.installed.iter().filter(|v| !v.linked).map(|v| &v.id).find(|id| fits(id));
        let there = || self.versions.newest().map(|r| &r.id).filter(|id| fits(id));
        here.map(|id| (id.clone(), true)).or_else(|| there().map(|id| (id.clone(), false)))
    }
    pub fn fresh(&self) -> Option<&Release> {
        let mut have = self.versions.installed.iter().filter(|v| !v.nightly && !v.linked);
        let first = have.next()?;
        self.versions.newest().filter(|r| newer(&r.id, &first.id))
    }
    pub fn forget_checks(&mut self) {
        self.backups.clear();
        self.plans.clear();
    }
}

#[derive(Default)]
pub struct View {
    pub open: Option<String>,
    pub jump: Option<f32>,
}

pub struct Window {
    pub hub: Arc<Hub>,
    pub data: Data,
    pub page: Page,
    pub dialog: Option<Dialog>,
    pub form: Form,
    pub order: Order,
    pub search: String,
    pub view: View,
    pub own_bar: bool,
    pub look: Option<Appearance>,
    pub(crate) say: Say,
    pub(crate) work: Work,
    pub(crate) notices: Notices,
    pub(crate) pictures: Pictures,
    pub(crate) by_hand: bool,
    pub(crate) size: Size,
    pub(crate) picker: Option<(For, Receiver<Option<PathBuf>>)>,
    began: bool,
    pub(crate) fresh: bool,
    focused: bool,
}

impl Window {
    pub fn new(hub: Hub) -> Self {
        let settings = skald_hub_core::settings::read(&hub);
        let versions = versions::kept(&hub);
        Self {
            say: Say(settings.lang()),
            data: Data { versions, settings, ..Data::default() },
            page: Page::Projects,
            dialog: None,
            form: Form::default(),
            order: Order::default(),
            search: String::new(),
            view: View::default(),
            own_bar: true,
            look: None,
            work: Work::default(),
            notices: Notices::default(),
            pictures: Pictures::default(),
            by_hand: false,
            size: Size::read(&hub),
            hub: Arc::new(hub),
            picker: None,
            began: false,
            fresh: false,
            focused: true,
        }
    }
    pub fn speak(&mut self, lang: skald_hub_core::Lang) {
        self.say = Say(lang);
    }
    pub fn start(&mut self, ctx: &Context, command: Command) {
        self.then(ctx, command, None);
    }
    pub fn then(&mut self, ctx: &Context, command: Command, then: Option<Command>) {
        if matches!(command, Command::Open { .. }) {
            self.notices.forget_editor();
        }
        self.work.start(ctx, &self.hub, command, then);
    }
    pub(crate) fn set(&mut self, ctx: &Context, change: Change) {
        self.start(ctx, Command::Settings(change));
    }
    pub fn able(&self, version: &str) -> Able {
        self.data.able(version)
    }
    pub(crate) fn know(&mut self, versions: Versions) {
        self.data.versions = versions;
        self.data.storage = Some(storage::look(&self.hub));
        if let Some(Ok(r)) = &mut self.data.report {
            r.look(&self.data.versions);
        }
    }
    pub(crate) fn notes(&mut self, ctx: &Context, id: &str) {
        self.dialog = Some(Dialog::Notes(id.into()));
        if self.data.versions.release(id).is_none_or(|r| r.text.is_none()) {
            self.start(ctx, Command::List { refresh: true });
        }
    }
    pub fn idle(&self) -> bool {
        self.began && self.work.idle() && self.pictures.idle()
    }
    pub(crate) fn installing(&self, id: &str) -> Option<&Task> {
        self.work.install(id)
    }
    fn begin(&mut self, ctx: &Context) {
        self.began = true;
        self.start(ctx, Command::Projects);
        self.start(ctx, Command::List { refresh: false });
        self.start(ctx, Command::Doctor);
        if self.data.settings.check_updates {
            self.start(ctx, Command::Update { check: true });
        }
    }
    pub fn look_again(&mut self, ctx: &Context) {
        self.pictures.forget();
        self.start(ctx, Command::Projects);
        self.start(ctx, Command::List { refresh: true });
        if self.page == Page::Pc {
            self.data.report = None;
            self.start(ctx, Command::Doctor);
        }
    }
    pub fn go(&mut self, page: Page) {
        match page {
            Page::New => self.open_form(),
            Page::Install if self.order.version.is_none() => self.order_first(),
            _ => {}
        }
        self.view.jump = Some(0.0);
        self.page = page;
    }
    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if theme::wear(&ctx, self.look.unwrap_or(self.data.settings.appearance)) {
            ui.reset_style();
            ctx.request_repaint();
        }
        if !self.began {
            self.begin(&ctx);
        }
        for done in self.work.done() {
            self.take(&ctx, done);
        }
        for late in self.work.late() {
            self.pictures.forget();
            self.start(&ctx, Command::Projects);
            if let Some(e) = late {
                self.fell(&ctx, &e);
            }
        }
        self.picked(&ctx);
        self.pictures.arrive(&ctx);
        let focused = ctx.input(|i| i.focused);
        if focused && !self.focused {
            self.start(&ctx, Command::Projects);
        }
        self.focused = focused;
        if self.dialog.is_none() {
            keys::handle(self, &ctx);
        }
        if self.own_bar {
            bar::under(ui);
        }
        let frame = Frame::new().fill(theme::side()).inner_margin(Margin::symmetric(12, 16));
        let panel = Panel::left("side").exact_size(side::WIDE).resizable(false).show_separator_line(false);
        panel.frame(frame).show(ui, |ui| side::show(self, ui));
        CentralPanel::default().frame(Frame::new().fill(theme::paper())).show(ui, |ui| pages::show(self, ui));
        notices::show(self, &ctx);
        crate::dialogs::show(self, &ctx);
        if self.own_bar {
            bar::over(self, &ctx);
        }
    }
    pub fn close(&self) {
        self.work.stop();
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.size.follow(ui.ctx());
        Window::ui(self, ui);
    }
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        theme::paper().to_normalized_gamma_f32()
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.size.write(&self.hub);
        self.close();
    }
}
