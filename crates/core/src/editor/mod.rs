mod window;

pub use window::to_front;

use crate::{
    Hub, Job,
    engine::{Engine, last_words},
    fail::{Fail, Result},
    projects::Project,
    versions::Installed,
};
use std::{
    fs,
    path::PathBuf,
    process::{Child, ExitStatus},
    time::{Duration, Instant},
};

const STEP: Duration = Duration::from_millis(100);

#[derive(Clone, Copy)]
pub struct Eyes {
    pub window: fn(u32) -> Option<bool>,
    pub message: fn(u32) -> bool,
    pub blind: Duration,
    pub patience: Duration,
}

impl Default for Eyes {
    fn default() -> Self {
        Self {
            window: window::of,
            message: window::message,
            blind: Duration::from_secs(5),
            patience: Duration::from_secs(180),
        }
    }
}

pub struct Editor {
    child: Child,
    started: Instant,
    seen: bool,
    eyes: Eyes,
    version: String,
    title: String,
    project: PathBuf,
    log: PathBuf,
}

impl Editor {
    pub fn start(hub: &Hub, project: &Project, v: &Installed) -> Result<Self> {
        let name = project.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let log = hub.logs().join(format!("{name}.log"));
        Ok(Self {
            child: Engine::of(v).edit(&project.path, &log)?,
            started: Instant::now(),
            seen: false,
            eyes: hub.eyes,
            version: v.id.clone(),
            title: project.title.clone(),
            project: project.path.clone(),
            log,
        })
    }
    fn look(&mut self) {
        let passed = self.started.elapsed();
        self.seen = self.seen || (self.eyes.window)(self.child.id()).unwrap_or(passed >= self.eyes.blind);
    }
    fn ended(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }
    pub fn appear(mut self, job: &Job) -> Result<()> {
        loop {
            let ended = self.ended();
            self.look();
            if self.seen && ended.is_none() {
                job.keep(self);
                return Ok(());
            }
            if let Some(status) = ended {
                return Err(self.fell(status));
            }
            if (self.eyes.message)(self.child.id()) {
                return Err(self.told("editor_stopped").with("detail", self.words()));
            }
            if self.started.elapsed() >= self.eyes.patience {
                let slow = self.told("editor_slow");
                job.keep(self);
                return Err(slow);
            }
            std::thread::sleep(STEP);
        }
    }
    pub fn watch(mut self) -> Option<Fail> {
        loop {
            if let Some(status) = self.ended() {
                return (!self.seen || !status.success()).then(|| self.fell(status));
            }
            self.look();
            std::thread::sleep(STEP * 2);
        }
    }
    fn told(&self, code: &'static str) -> Fail {
        let fail = Fail::new(code).with("version", &self.version).with("title", &self.title);
        fail.with("project", self.project.display()).with("log", self.log.display())
    }
    fn fell(&self, status: ExitStatus) -> Fail {
        let (crashed, code) = read(status);
        let fail = self.told(match (crashed, self.seen) {
            (false, false) => "editor_ended",
            (true, false) => "editor_crashed",
            (false, true) => "editor_ended_later",
            (true, true) => "editor_crashed_later",
        });
        fail.with("code", code).with("detail", self.words())
    }
    fn words(&self) -> String {
        last_words(&String::from_utf8_lossy(&fs::read(&self.log).unwrap_or_default()))
    }
}

fn read(status: ExitStatus) -> (bool, String) {
    match status.code() {
        Some(n) if cfg!(windows) && n as u32 >= 0x8000_0000 => (true, format!("0x{n:08X}")),
        Some(n) => (false, n.to_string()),
        None => (true, status.to_string()),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::read;
    use std::{os::windows::process::ExitStatusExt, process::ExitStatus};

    #[test]
    fn a_crash_is_told_from_an_error() {
        assert_eq!(read(ExitStatus::from_raw(0xC000_0005)), (true, "0xC0000005".into()));
        assert_eq!(read(ExitStatus::from_raw(1)), (false, "1".into()));
        assert_eq!(read(ExitStatus::from_raw(0)), (false, "0".into()));
    }
}
