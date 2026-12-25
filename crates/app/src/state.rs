use crate::{
    Dialog, Form, keys,
    notices::{self, Notices},
    pages,
    pictures::Pictures,
    say::Say,
    side, theme,
    work::{Task, Work},
};
use clap::ValueEnum;
use egui::{CentralPanel, Context, Frame, Margin, Panel, Ui};
use skald_hub_core::{
    Command, Fail, Hub, card::Report, engine::Kind, learn::Entry, projects::Project, settings::Settings,
    update::Update, versions::Versions,
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{Receiver, channel},
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum)]
pub enum Page {
    Projects,
    New,
    Versions,
    Pc,
    Learn,
    Settings,
}

#[derive(Default)]
pub struct Data {
    pub versions: Versions,
    pub asked: bool,
    pub projects: Option<Vec<Project>>,
    pub report: Option<Result<Report, Fail>>,
    pub kinds: HashMap<String, Vec<Kind>>,
    pub learn: Vec<Entry>,
    pub update: Option<Update>,
    pub settings: Settings,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum For {
    Add,
    Form,
    Settings,
}

pub struct Window {
    pub hub: Arc<Hub>,
    pub data: Data,
    pub page: Page,
    pub dialog: Option<Dialog>,
    pub form: Form,
    pub search: String,
    pub(crate) say: Say,
    pub(crate) work: Work,
    pub(crate) notices: Notices,
    pub(crate) pictures: Pictures,
    pub(crate) by_hand: bool,
    picker: Option<(For, Receiver<Option<PathBuf>>)>,
    began: bool,
    focused: bool,
}

impl Window {
    pub fn new(hub: Hub) -> Self {
        let settings = skald_hub_core::settings::read(&hub);
        let versions = skald_hub_core::versions::kept(&hub);
        Self {
            say: Say(settings.lang()),
            data: Data { versions, settings, ..Data::default() },
            hub: Arc::new(hub),
            page: Page::Projects,
            dialog: None,
            form: Form::default(),
            search: String::new(),
            work: Work::default(),
            notices: Notices::default(),
            pictures: Pictures::default(),
            by_hand: false,
            picker: None,
            began: false,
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
        self.work.start(ctx, &self.hub, command, then);
    }
    pub fn idle(&self) -> bool {
        self.began && self.work.idle()
    }
    pub(crate) fn installing(&self, id: &str) -> Option<&Task> {
        self.work.install(id)
    }
    fn begin(&mut self, ctx: &Context) {
        self.began = true;
        self.start(ctx, Command::Projects);
        self.start(ctx, Command::List { refresh: false });
        self.start(ctx, Command::Doctor);
        self.start(ctx, Command::Learn);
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
        if page == Page::New {
            self.open_form();
        }
        self.page = page;
    }
    pub(crate) fn pick(&mut self, ctx: &Context, what: For) {
        if self.picker.is_some() {
            return;
        }
        let title = if what == For::Add { "projects.pick" } else { "new.pick" };
        let from = self.data.settings.projects(&self.hub);
        let dialog = rfd::FileDialog::new().set_title(self.say.t(title)).set_directory(from);
        let (send, answer) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            send.send(dialog.pick_folder()).ok();
            ctx.request_repaint();
        });
        self.picker = Some((what, answer));
    }
    fn picked(&mut self, ctx: &Context) {
        let Some((what, answer)) = &self.picker else { return };
        let what = *what;
        let Ok(folder) = answer.try_recv() else { return };
        self.picker = None;
        let Some(folder) = folder else { return };
        match what {
            For::Add => self.start(ctx, Command::Add { folder }),
            For::Form => self.form.folder = Some(folder),
            For::Settings => {
                let change = Command::Settings { language: None, projects: Some(folder), check_updates: None };
                self.start(ctx, change);
            }
        }
    }
    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !self.began {
            self.begin(&ctx);
        }
        for done in self.work.done() {
            self.take(&ctx, done);
        }
        self.picked(&ctx);
        let focused = ctx.input(|i| i.focused);
        if focused && !self.focused {
            self.start(&ctx, Command::Projects);
        }
        self.focused = focused;
        if self.dialog.is_none() {
            keys::handle(self, &ctx);
        }
        let frame = Frame::new().fill(theme::GAP).inner_margin(Margin::symmetric(12, 16));
        let panel = Panel::left("side").exact_size(side::WIDE).resizable(false).show_separator_line(false);
        panel.frame(frame).show(ui, |ui| side::show(self, ui));
        let frame = Frame::new().fill(theme::PANEL);
        CentralPanel::default().frame(frame).show(ui, |ui| {
            pages::show(self, ui);
        });
        notices::news(self, &ctx);
        crate::dialogs::show(self, &ctx);
    }
    pub fn close(&self) {
        self.work.stop();
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        Window::ui(self, ui);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.close();
    }
}
