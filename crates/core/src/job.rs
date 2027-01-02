use crate::{
    editor::Editor,
    fail::{Fail, Result},
};
use serde::Serialize;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Instant,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[default]
    Prepare,
    Download,
    Check,
    Unpack,
    Backup,
    Convert,
    Create,
    Start,
    Remove,
    Move,
}

impl Stage {
    pub fn key(self) -> &'static str {
        match self {
            Stage::Prepare => "stage.prepare",
            Stage::Download => "stage.download",
            Stage::Check => "stage.check",
            Stage::Unpack => "stage.unpack",
            Stage::Backup => "stage.backup",
            Stage::Convert => "stage.convert",
            Stage::Create => "stage.create",
            Stage::Start => "stage.start",
            Stage::Remove => "stage.remove",
            Stage::Move => "stage.move",
        }
    }
}

#[derive(Default)]
struct State {
    stage: Stage,
    total: u64,
    last: Option<(Instant, u64)>,
    speed: f64,
}

#[derive(Default)]
pub struct Job {
    state: Mutex<State>,
    done: AtomicU64,
    stop: AtomicBool,
    editor: Mutex<Option<Editor>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub stage: Stage,
    pub done: u64,
    pub total: u64,
    pub speed: u64,
    pub seconds: Option<u64>,
}

impl Look {
    pub fn share(&self) -> Option<f32> {
        (self.total > 0).then(|| (self.done as f64 / self.total as f64).min(1.0) as f32)
    }
}

impl Job {
    pub fn stage(&self, stage: Stage, total: u64) {
        let mut s = self.state.lock().unwrap();
        *s = State { stage, total, ..State::default() };
        self.done.store(0, Relaxed);
    }
    pub fn add(&self, bytes: u64) {
        self.done.fetch_add(bytes, Relaxed);
    }
    pub fn set(&self, bytes: u64) {
        self.done.store(bytes, Relaxed);
        self.state.lock().unwrap().last = None;
    }
    pub fn keep(&self, editor: Editor) {
        *self.editor.lock().unwrap() = Some(editor);
    }
    pub fn kept(&self) -> Option<Editor> {
        self.editor.lock().unwrap().take()
    }
    pub fn stop(&self) {
        self.stop.store(true, Relaxed);
    }
    pub fn stopped(&self) -> bool {
        self.stop.load(Relaxed)
    }
    pub fn go_on(&self) -> Result<()> {
        if self.stopped() { Err(Fail::new("stopped")) } else { Ok(()) }
    }
    pub fn look(&self) -> Look {
        let done = self.done.load(Relaxed);
        let mut s = self.state.lock().unwrap();
        let now = Instant::now();
        match s.last {
            None => s.last = Some((now, done)),
            Some((t, d)) => {
                let passed = now.duration_since(t).as_secs_f64();
                if passed >= 0.25 {
                    let speed = done.saturating_sub(d) as f64 / passed;
                    s.speed = if s.speed == 0.0 { speed } else { s.speed * 0.8 + speed * 0.2 };
                    s.last = Some((now, done));
                }
            }
        }
        let speed = s.speed as u64;
        let seconds = (speed > 0 && s.total > done).then(|| (s.total - done) / speed);
        Look { stage: s.stage, done, total: s.total, speed, seconds }
    }
}
