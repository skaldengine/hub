mod backups;
mod news;
mod versions;

use crate::{
    Data, Window, motion, theme,
    widgets::{self, Look},
};
use egui::{Align, Context, Frame, Id, Layout, Modal, Ui, vec2};
use skald_hub_core::{
    projects::{Backup, Project},
    versions::Installed,
};

#[derive(Clone, Debug)]
pub enum Dialog {
    Remove(Installed),
    Change(Project, Option<String>),
    Notes(String),
    Backups(Project),
    Restore(Project, Backup),
    Clean(Vec<Installed>),
}

impl Dialog {
    pub fn change(p: &Project, data: &Data) -> Self {
        let newer = || data.newer(p).filter(|n| n.1).map(|n| n.0);
        let other = || data.versions.installed.iter().find(|v| p.version.as_ref() != Some(&v.id));
        let fits = data.runs(p).then(newer).flatten();
        let choice = fits.or_else(|| data.better(p)).or_else(|| other().map(|v| v.id.clone()));
        Dialog::Change(p.clone(), choice)
    }
}

pub fn show(w: &mut Window, ctx: &Context) {
    let Some(mut dialog) = w.dialog.take() else { return };
    let frame = Frame::new().fill(theme::panel()).corner_radius(18).shadow(ctx.global_style().visuals.window_shadow);
    let frame = frame.inner_margin(26);
    let modal = Modal::new(Id::unique("dialog")).frame(Frame::NONE).backdrop_color(theme::veil());
    let name = ("dialog", std::mem::discriminant(&dialog));
    let mut inside = |ui: &mut Ui| {
        ui.set_width(if matches!(dialog, Dialog::Notes(_)) { 640.0 } else { 460.0 });
        match &mut dialog {
            Dialog::Remove(v) => versions::remove(w, ui, v),
            Dialog::Change(p, choice) => versions::change(w, ui, p, choice),
            Dialog::Notes(id) => news::show(w, ui, id),
            Dialog::Backups(p) => backups::show(w, ui, p),
            Dialog::Restore(p, b) => backups::restore(w, ui, p, b),
            Dialog::Clean(old) => versions::clean(w, ui, old),
        }
    };
    let shown = modal.show(ctx, |ui| motion::lift(ui, name, 22.0, |ui| frame.show(ui, &mut inside).inner));
    if !shown.inner && !shown.should_close() && w.dialog.is_none() {
        w.dialog = Some(dialog);
    }
}

fn title(ui: &mut Ui, words: &str) {
    ui.add(egui::Label::new(theme::big(words, 21.0, theme::bright(), ui.available_width())).wrap());
    ui.add_space(4.0);
}

fn end(ui: &mut Ui, cancel: &str, main: impl FnOnce(&mut Ui) -> bool) -> (bool, bool) {
    ui.add_space(16.0);
    let size = vec2(ui.available_width(), 36.0);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        let yes = main(ui);
        let no = widgets::button(ui, Look::Plain, None, cancel).clicked();
        (yes, no)
    })
    .inner
}
