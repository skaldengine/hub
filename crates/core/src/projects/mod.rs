mod backup;
mod game;
mod list;

pub use backup::Backup;
pub use list::{Project, add, find, forget, list};

use crate::{
    Hub, Job, Stage, busy,
    engine::{Engine, Kind, last_words},
    fail::{At, Fail, Result},
    files, settings, versions,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const WATCH: Duration = Duration::from_millis(2500);

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Changed {
    pub project: Project,
    pub before: Option<String>,
    pub backup: Option<PathBuf>,
    pub converted: bool,
}

pub struct New {
    pub name: String,
    pub kind: Option<String>,
    pub folder: Option<PathBuf>,
    pub version: Option<String>,
}

pub fn kinds(hub: &Hub, version: Option<&str>) -> Result<Vec<Kind>> {
    Engine::of(&version_or_newest(hub, version)?).kinds()
}

fn version_or_newest(hub: &Hub, id: Option<&str>) -> Result<versions::Installed> {
    id.map_or_else(|| versions::newest(hub), |id| versions::find(hub, id))
}

pub fn name_is_good(name: &str) -> bool {
    let first = name.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
    let rest = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    first && rest && crate::unpack::safe(name).is_some()
}

pub fn create(hub: &Hub, new: &New, job: &Job) -> Result<Project> {
    job.stage(Stage::Create, 0);
    if !name_is_good(&new.name) {
        return Err(Fail::new("bad_name").with("name", &new.name));
    }
    let v = version_or_newest(hub, new.version.as_deref())?;
    let folder = new.folder.clone().unwrap_or_else(|| settings::read(hub).projects(hub));
    let folder = std::path::absolute(&folder).at(&folder)?;
    fs::create_dir_all(&folder).at(&folder)?;
    let to = folder.join(&new.name);
    if fs::symlink_metadata(&to).is_ok() {
        return Err(Fail::new("exists").with("path", to.display()));
    }
    hub.needs_room(&folder, 100_000_000)?;
    let made = Engine::of(&v).create(&folder, &new.name, new.kind.as_deref())?;
    list::note(hub, &made, Some(&v.id), true)
}

pub fn open(hub: &Hub, wish: &str) -> Result<Project> {
    let project = find(hub, wish)?;
    if !project.here {
        return Err(Fail::new("project_gone").with("path", project.path.display()));
    }
    let v = version_or_newest(hub, project.version.as_deref())?;
    let name = project.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let log = hub.logs().join(format!("{name}.log"));
    let mut child = Engine::of(&v).edit(&project.path, &log)?;
    let started = Instant::now();
    while started.elapsed() < WATCH {
        if let Ok(Some(status)) = child.try_wait() {
            if status.success() {
                break;
            }
            let text = fs::read(&log).unwrap_or_default();
            let detail = last_words(&String::from_utf8_lossy(&text));
            return Err(Fail::new("editor_ended").with("version", &v.id).with("detail", detail));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::spawn(move || child.wait());
    list::note(hub, &project.path, Some(&v.id), true)
}

pub fn change(hub: &Hub, wish: &str, version: &str, job: &Job) -> Result<Changed> {
    let project = find(hub, wish)?;
    if !project.here {
        return Err(Fail::new("project_gone").with("path", project.path.display()));
    }
    let v = versions::find(hub, version)?;
    let before = project.version.clone();
    if before.as_ref() == Some(&v.id) {
        return Ok(Changed { project, before, backup: None, converted: false });
    }
    let old = before.as_ref().and_then(|b| versions::find(hub, b).ok());
    if let Some(old) = old.filter(|o| busy::runs(&versions::program(&o.folder))) {
        return Err(Fail::new("still_runs").with("version", old.id));
    }
    let backup = backup::make(hub, &project, job)?;
    job.stage(Stage::Convert, 0);
    let engine = Engine::of(&v);
    let converted = engine.can_upgrade();
    if converted {
        let after = |e: Fail| Fail::new("not_converted").with("detail", e).with("backup", backup.file.display());
        engine.upgrade(&project.path).map_err(after)?;
    }
    game::write_engine(&project.path, &v.id)?;
    let project = list::note(hub, &project.path, Some(&v.id), false)?;
    Ok(Changed { project, before, backup: Some(backup.file), converted })
}

pub fn back_up(hub: &Hub, wish: &str, job: &Job) -> Result<Backup> {
    let project = find(hub, wish)?;
    if !project.here {
        return Err(Fail::new("project_gone").with("path", project.path.display()));
    }
    backup::make(hub, &project, job)
}

fn same(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

pub fn free_name(folder: &Path, wish: &str) -> String {
    let free = |n: &String| fs::symlink_metadata(folder.join(n)).is_err();
    let more = (2..1000).map(|n| format!("{wish}{n}"));
    std::iter::once(wish.to_string()).chain(more).find(free).unwrap_or_else(|| format!("{wish}{}", files::now()))
}
