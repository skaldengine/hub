use crate::Window;
use egui::Context;
use skald_hub_core::{Change, Command};
use std::sync::mpsc::channel;

#[derive(Clone, PartialEq, Debug)]
pub enum For {
    Add,
    Form,
    Settings,
    Versions,
    Place,
    Move(String),
    Link,
}

impl Window {
    pub(crate) fn pick(&mut self, ctx: &Context, what: For) {
        if self.picker.is_some() {
            return;
        }
        let title = match what {
            For::Add => "projects.pick",
            For::Form | For::Settings => "new.pick",
            For::Versions | For::Place | For::Move(_) => "versions.pick_place",
            For::Link => "versions.pick_link",
        };
        let from = match &what {
            For::Add | For::Form | For::Settings => self.data.settings.projects(&self.hub),
            For::Place => self.order_folder(),
            _ => self.data.settings.versions(&self.hub),
        };
        let dialog = rfd::FileDialog::new().set_title(self.say.t(title)).set_directory(from);
        let (send, answer) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            send.send(dialog.pick_folder()).ok();
            ctx.request_repaint();
        });
        self.picker = Some((what, answer));
    }
    pub(crate) fn picked(&mut self, ctx: &Context) {
        let Some((what, answer)) = &self.picker else { return };
        let what = what.clone();
        let Ok(folder) = answer.try_recv() else { return };
        self.picker = None;
        let Some(folder) = folder else { return };
        match what {
            For::Add => self.start(ctx, Command::Add { folder }),
            For::Form => self.form.folder = Some(folder),
            For::Settings => self.set(ctx, Change { projects: Some(folder), ..Change::default() }),
            For::Versions => self.set(ctx, Change { versions: Some(folder), ..Change::default() }),
            For::Place => self.order_into(Some(folder)),
            For::Move(version) => self.start(ctx, Command::Move { version, folder }),
            For::Link => self.start(ctx, Command::Link { folder }),
        }
    }
}
