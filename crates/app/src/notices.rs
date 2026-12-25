use crate::{
    Dialog, Window,
    say::Say,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Align2, Area, Context, Frame, Id, Layout, OpenUrl, Order, RichText, Shadow, Ui, vec2};
use skald_hub_core::Command;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Again(Command, Option<Command>),
    Show(PathBuf),
    Log(PathBuf),
    Change(PathBuf),
    Page(String),
}

impl Act {
    fn key(&self) -> &'static str {
        match self {
            Act::Again(..) => "app.again",
            Act::Show(_) => "projects.backup_show",
            Act::Log(_) => "projects.show_log",
            Act::Change(_) => "projects.use",
            Act::Page(_) => "update.by_hand",
        }
    }
    fn icon(&self) -> &'static str {
        match self {
            Act::Again(..) => icons::ARROW_CLOCKWISE,
            Act::Show(_) | Act::Page(_) => icons::FOLDER_OPEN,
            Act::Log(_) => icons::FILE_TEXT,
            Act::Change(_) => icons::SWAP,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub good: bool,
    pub text: String,
    pub acts: Vec<Act>,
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
    pub fn trouble(&self) -> bool {
        self.0.iter().any(|n| !n.good)
    }
    pub fn forget_editor(&mut self) {
        self.0.retain(|n| !n.acts.iter().any(|a| matches!(a, Act::Log(_))));
    }
    pub fn forget_news(&mut self) {
        self.0.retain(|n| !n.good);
    }
    pub fn close_last(&mut self) -> bool {
        self.0.pop().is_some()
    }
}

pub fn trouble(w: &mut Window, ui: &mut Ui) {
    draw(w, ui, false);
    ui.add_space(14.0);
}

pub fn news(w: &mut Window, ctx: &Context) {
    let now = ctx.input(|i| i.time);
    w.notices.0.retain(|n| n.until.is_none_or(|t| t > now));
    if let Some(next) = w.notices.0.iter().filter_map(|n| n.until).min_by(f64::total_cmp) {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64((next - now).max(0.05)));
    }
    if !w.notices.0.iter().any(|n| n.good) {
        return;
    }
    let middle = vec2(crate::side::WIDE / 2.0, -20.0);
    let area = Area::new(Id::unique("news")).order(Order::Middle).anchor(Align2::CENTER_BOTTOM, middle);
    area.show(ctx, |ui| {
        ui.set_width(520.0);
        let shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: theme::shade(130) };
        Frame::new().corner_radius(8).shadow(shadow).show(ui, |ui| draw(w, ui, true));
    });
}

fn draw(w: &mut Window, ui: &mut Ui, good: bool) {
    let (mut close, mut act) = (None, None);
    for (i, n) in w.notices.0.iter().enumerate().filter(|(_, n)| n.good == good) {
        let (sign, color) =
            if good { (icons::CHECK_CIRCLE, theme::good()) } else { (icons::WARNING_CIRCLE, theme::bad()) };
        let first = |ui: &mut Ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, icons::X, w.say.t("app.close")).clicked() {
                    close = Some(i);
                }
                if let [one] = n.acts.as_slice()
                    && widgets::button(ui, Look::Plain, None, w.say.t(one.key())).clicked()
                {
                    (act, close) = (Some(one.clone()), Some(i));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&n.text).color(theme::bright())).wrap().selectable(!n.good));
                });
            });
        };
        let more = widgets::note_with(ui, sign, color, first, |ui| buttons(w.say, ui, &n.acts));
        act = act.or(more);
    }
    if let Some(i) = close {
        w.notices.0.remove(i);
    }
    match act {
        Some(Act::Again(command, then)) => w.then(ui.ctx(), command, then),
        Some(Act::Show(file)) => reveal(&file),
        Some(Act::Log(file)) => drop(open::that_detached(file)),
        Some(Act::Change(path)) => {
            let project = w.data.projects.iter().flatten().find(|p| p.path == path);
            w.dialog = project.map(|p| Dialog::change(p, &w.data));
        }
        Some(Act::Page(url)) => ui.ctx().open_url(OpenUrl::new_tab(url)),
        None => {}
    }
}

fn buttons(say: Say, ui: &mut Ui, acts: &[Act]) -> Option<Act> {
    if acts.len() < 2 {
        return None;
    }
    ui.add_space(4.0);
    let pressed = ui.horizontal(|ui| {
        ui.add_space(26.0);
        let mut pressed = None;
        for a in acts {
            if widgets::button(ui, Look::Plain, Some(a.icon()), say.t(a.key())).clicked() {
                pressed = Some(a.clone());
            }
        }
        pressed
    });
    pressed.inner
}

pub fn reveal(path: &std::path::Path) {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    open::that_detached(folder).ok();
}
