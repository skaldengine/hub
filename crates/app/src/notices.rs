use crate::{
    Window,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Layout, OpenUrl, RichText, Ui};
use skald_hub_core::Command;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Again(Command, Option<Command>),
    Show(PathBuf),
    Page(String),
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub good: bool,
    pub text: String,
    pub act: Option<Act>,
    pub until: Option<f64>,
}

#[derive(Default)]
pub struct Notices(Vec<Notice>);

impl Notices {
    pub fn add(&mut self, new: Notice) {
        self.0.retain(|n| n.text != new.text && !(n.good && new.good));
        self.0.push(new);
        if self.0.len() > 3 {
            self.0.remove(0);
        }
    }
    pub fn none(&self) -> bool {
        self.0.is_empty()
    }
    pub fn close_last(&mut self) -> bool {
        self.0.pop().is_some()
    }
}

pub fn show(w: &mut Window, ui: &mut Ui) {
    let now = ui.input(|i| i.time);
    w.notices.0.retain(|n| n.until.is_none_or(|t| t > now));
    if let Some(next) = w.notices.0.iter().filter_map(|n| n.until).min_by(f64::total_cmp) {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((next - now).max(0.05)));
    }
    let (mut close, mut act) = (None, None);
    let some = !w.notices.0.is_empty();
    for (i, n) in w.notices.0.iter().enumerate() {
        let (sign, color) =
            if n.good { (icons::CHECK_CIRCLE, theme::GOOD) } else { (icons::WARNING_CIRCLE, theme::BAD) };
        widgets::note(ui, sign, color, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, icons::X, w.say.t("app.close")).clicked() {
                    close = Some(i);
                }
                if let Some(a) = &n.act {
                    let key = match a {
                        Act::Again(..) => "app.again",
                        Act::Show(_) => "projects.backup_show",
                        Act::Page(_) => "update.by_hand",
                    };
                    if widgets::button(ui, Look::Plain, None, w.say.t(key)).clicked() {
                        (act, close) = (Some(a.clone()), Some(i));
                    }
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&n.text).color(theme::BRIGHT)).wrap().selectable(!n.good));
                });
            });
        });
        ui.add_space(2.0);
    }
    if some {
        ui.add_space(14.0);
    }
    if let Some(i) = close {
        w.notices.0.remove(i);
    }
    match act {
        Some(Act::Again(command, then)) => w.then(ui.ctx(), command, then),
        Some(Act::Show(file)) => reveal(&file),
        Some(Act::Page(url)) => ui.ctx().open_url(OpenUrl::new_tab(url)),
        None => {}
    }
}

pub fn reveal(path: &std::path::Path) {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    open::that_detached(folder).ok();
}
