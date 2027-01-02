use crate::Window;
use egui::Context;
use skald_hub_core::{Change, Command};
use std::sync::mpsc::channel;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum For {
    Add,
    Form,
    Settings,
}

impl Window {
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
    pub(crate) fn picked(&mut self, ctx: &Context) {
        let Some((what, answer)) = &self.picker else { return };
        let what = *what;
        let Ok(folder) = answer.try_recv() else { return };
        self.picker = None;
        let Some(folder) = folder else { return };
        match what {
            For::Add => self.start(ctx, Command::Add { folder }),
            For::Form => self.form.folder = Some(folder),
            For::Settings => {
                let new = Change { projects: Some(folder), ..Change::default() };
                self.start(ctx, Command::Settings(new));
            }
        }
    }
}
