use crate::{Dialog, Window};
use eframe::{App, Frame, glow};
use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Ui, ViewportCommand};
use skald_hub_core::{clean, projects};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub struct Shot {
    pub window: Window,
    pub file: PathBuf,
    pub after: Option<Duration>,
    pub dialog: Option<String>,
    pub down: Option<f32>,
    pub press: Option<Pos2>,
    events: Vec<Event>,
    began: Instant,
    calm: Option<Instant>,
    picture: Arc<Mutex<Option<bool>>>,
    asked: bool,
}

impl Shot {
    pub fn new(window: Window, file: PathBuf, after: Option<Duration>, dialog: Option<String>) -> Self {
        let began = Instant::now();
        let (down, press, events) = (None, None, vec![]);
        Self {
            window,
            file,
            after,
            dialog,
            down,
            press,
            events,
            began,
            calm: None,
            picture: Arc::default(),
            asked: false,
        }
    }
    fn ready(&mut self) -> bool {
        const LONGEST: Duration = Duration::from_secs(40);
        if let Some(after) = self.after {
            return self.began.elapsed() > after;
        }
        if !self.window.idle() {
            self.calm = None;
            return self.began.elapsed() > LONGEST;
        }
        self.calm.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(800)
    }
    fn open_dialog(&mut self) {
        let project = self.window.data.projects.as_ref().and_then(|p| p.first()).cloned();
        let version = self.window.data.versions.installed.first().cloned();
        let old =
            || clean::unused(&self.window.data.versions.installed, self.window.data.projects.as_deref().unwrap_or(&[]));
        if self.dialog.as_deref() == Some("open") {
            self.window.view.open = version.map(|v| v.id);
            (self.dialog, self.calm) = (None, None);
            return;
        }
        let dialog = match (self.dialog.as_deref(), project, version) {
            (Some("remove"), _, Some(v)) => Dialog::Remove(v),
            (Some("notes"), _, _) => Dialog::Notes("0.2.1".into()),
            (Some("use"), Some(p), _) => Dialog::change(&p, &self.window.data),
            (Some("clean"), _, _) => Dialog::Clean(old()),
            (Some("backups"), Some(p), _) => Dialog::Backups(p),
            (Some("restore"), Some(p), _) => {
                let kept = projects::backups(&self.window.hub, &p.path.to_string_lossy()).unwrap_or_default();
                let Some(b) = kept.into_iter().next() else { return };
                Dialog::Restore(p, b)
            }
            _ => return,
        };
        self.dialog = None;
        self.calm = None;
        self.window.dialog = Some(dialog);
    }
}

pub fn draw_unseen(ctx: &Context) {
    if ctx.input(|i| i.viewport().visible()) == Some(false) {
        ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
    }
}

impl App for Shot {
    fn logic(&mut self, ctx: &Context, _: &mut Frame) {
        draw_unseen(ctx);
    }
    fn raw_input_hook(&mut self, _: &Context, input: &mut RawInput) {
        let mouse =
            |e: &Event| matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::MouseMoved(_));
        input.events.retain(|e| !mouse(e));
        if !self.events.is_empty() {
            input.events.push(self.events.remove(0));
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut Frame) {
        self.window.ui(ui);
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(30));
        if !self.asked && self.ready() {
            if let Some(y) = self.down.take() {
                self.window.view.jump = Some(y);
                self.calm = None;
                return;
            }
            if let Some(pos) = self.press.take() {
                let button = |pressed| {
                    let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
                    Event::PointerButton { pos, button, pressed, modifiers }
                };
                self.events = vec![Event::PointerMoved(pos), button(true), button(false)];
                self.calm = None;
                return;
            }
            if self.dialog.is_some() {
                self.open_dialog();
                return;
            }
            self.asked = true;
            take(&ctx, self.file.clone(), self.picture.clone());
        }
        if self.picture.lock().unwrap().is_some() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
    fn on_exit(&mut self, _: Option<&glow::Context>) {
        self.window.close();
    }
}

fn take(ctx: &Context, file: PathBuf, done: Arc<Mutex<Option<bool>>>) {
    ctx.request_screenshot(move |image| {
        let [w, h] = image.resolution();
        let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
        let saved = save(&file, &bytes, w as u32, h as u32);
        *done.lock().unwrap() = Some(saved);
    });
}

fn save(file: &Path, bytes: &[u8], w: u32, h: u32) -> bool {
    let saved = image::save_buffer(file, bytes, w, h, image::ColorType::Rgb8);
    if let Err(e) = &saved {
        eprintln!("Error: {}: {e}", file.display());
    }
    saved.is_ok()
}
