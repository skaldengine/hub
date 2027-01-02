use crate::{
    Dialog, Window, motion,
    say::Say,
    side,
    theme::{self, icons},
    widgets::{self, Look},
};
use egui::{Align, Align2, Area, Context, FontId, Frame, Id, Layout, Margin, OpenUrl, Order, RichText, Ui, vec2};
use skald_hub_core::Command;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    Again(Box<(Command, Option<Command>)>),
    Show(PathBuf),
    Log(PathBuf),
    Change(PathBuf),
    Page(String),
}

impl Act {
    fn key(&self) -> &'static str {
        match self {
            Act::Again(_) => "app.again",
            Act::Show(_) => "projects.backup_show",
            Act::Log(_) => "projects.show_log",
            Act::Change(_) => "projects.use",
            Act::Page(_) => "update.by_hand",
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

const LEAVE: f64 = 0.25;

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

pub fn show(w: &mut Window, ctx: &Context) {
    let now = ctx.input(|i| i.time);
    w.notices.0.retain(|n| n.until.is_none_or(|t| t > now));
    if let Some(next) = w.notices.0.iter().filter_map(|n| n.until).min_by(f64::total_cmp) {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64((next - now - LEAVE).max(0.016)));
    }
    if w.notices.0.is_empty() {
        return;
    }
    let wide = (ctx.content_rect().width() - side::WIDE - 48.0).min(540.0);
    let place = vec2(side::WIDE / 2.0, -20.0);
    let area = Area::new(Id::unique("news")).order(Order::Foreground).anchor(Align2::CENTER_BOTTOM, place);
    area.fade_in(false).show(ctx, |ui| {
        ui.set_width(wide);
        ui.spacing_mut().item_spacing.y = 10.0;
        draw(w, ui);
    });
}

fn sheet<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = Frame::new().fill(theme::panel()).corner_radius(14).shadow(theme::floating());
    let inside = frame.inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    inside.inner
}

fn draw(w: &mut Window, ui: &mut Ui) {
    let (mut close, mut act) = (None, None);
    let now = ui.input(|i| i.time);
    for (i, n) in w.notices.0.iter().enumerate() {
        let (sign, color) =
            if n.good { (icons::CHECK_CIRCLE, theme::good()) } else { (icons::WARNING_CIRCLE, theme::bad()) };
        let end = n.until.map_or(1.0, |t| ((t - now) / LEAVE).clamp(0.0, 1.0) as f32);
        let mut inside = |ui: &mut Ui| {
            ui.multiply_opacity(end);
            let size = vec2(ui.available_width(), high(ui, w.say, n));
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, icons::X, w.say.t("app.close")).clicked() {
                    close = Some(i);
                }
                if let [one] = n.acts.as_slice()
                    && widgets::button(ui, Look::Plain, None, w.say.t(one.key())).clicked()
                {
                    (act, close) = (Some(one.clone()), Some(i));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    widgets::icon(ui, sign, theme::solid(20.0), color);
                    let words = RichText::new(&n.text).color(theme::bright());
                    ui.add(egui::Label::new(words).wrap().selectable(!n.good));
                });
            });
            act = act.take().or_else(|| buttons(w.say, ui, &n.acts));
        };
        motion::rise(ui, ("notice", &n.text), 26.0, |ui| sheet(ui, &mut inside));
    }
    if let Some(i) = close {
        w.notices.0.remove(i);
    }
    match act {
        Some(Act::Again(both)) => w.then(ui.ctx(), both.0, both.1),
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

fn high(ui: &Ui, say: Say, n: &Notice) -> f32 {
    const AROUND: f32 = 84.0;
    let measure = |t: &str, f: FontId, wide: f32| ui.painter().layout(t.into(), f, theme::bright(), wide).size();
    let button = match n.acts.as_slice() {
        [one] => measure(say.t(one.key()), theme::bold(14.5), f32::INFINITY).x + 40.0,
        _ => 0.0,
    };
    let font = egui::TextStyle::Body.resolve(ui.style());
    measure(&n.text, font, ui.available_width() - AROUND - button).y.max(36.0)
}

fn buttons(say: Say, ui: &mut Ui, acts: &[Act]) -> Option<Act> {
    if acts.len() < 2 {
        return None;
    }
    let pressed = ui.horizontal_wrapped(|ui| {
        ui.add_space(30.0);
        acts.iter().find(|a| widgets::button(ui, Look::Plain, None, say.t(a.key())).clicked()).cloned()
    });
    pressed.inner
}

pub fn reveal(path: &std::path::Path) {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    open::that_detached(folder).ok();
}
