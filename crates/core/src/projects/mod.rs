mod backup;
mod game;
mod list;
mod restore;

pub use backup::Backup;
pub use list::{Project, add, find, forget, list};
pub use restore::{Restored, restore};

use crate::{
    Hub, Job, Stage, busy,
    editor::{self, Editor},
    engine::{Engine, Kind},
    fail::{At, Fail, Result},
    files, settings, versions,
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Changed {
    pub project: Project,
    pub before: Option<String>,
    pub backup: Option<PathBuf>,
    pub converted: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Plan {
    pub project: Project,
    pub to: String,
    pub changes: Vec<String>,
}

#[derive(Default)]
pub struct New {
    pub name: String,
    pub title: Option<String>,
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
    if v.nightly {
        game::write_engine(&made, &v.id)?;
    }
    if let Some(title) = new.title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        game::write_title(&made, title)?;
    }
    list::note(hub, &made, Some(&v.id), true)?;
    list::made_from(hub, &made, new.kind.as_deref())?;
    find(hub, &made.to_string_lossy())
}

pub fn open(hub: &Hub, wish: &str, job: &Job) -> Result<Project> {
    let project = find(hub, wish)?;
    if !project.here {
        return Err(Fail::new("project_gone").with("path", project.path.display()));
    }
    if let Some(process) = game::editor(&project.path) {
        let shown = editor::to_front(process);
        return if shown { Ok(project) } else { Err(Fail::new("already_open").with("title", &project.title)) };
    }
    let v = version_or_newest(hub, project.version.as_deref())?;
    job.stage(Stage::Start, 0);
    Editor::start(hub, &project, &v)?.appear(job)?;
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
    if let Some(old) = old.as_ref().filter(|o| busy::runs(&versions::program(&o.folder))) {
        return Err(Fail::new("still_runs").with("version", &old.id));
    }
    let backup = backup::make(hub, &project, job)?;
    job.stage(Stage::Convert, 0);
    let engine = Engine::of(&v);
    let old = old.as_ref().map(Engine::of);
    let after = |e: Fail| Fail::new("not_converted").with("detail", e).with("backup", backup.file.display());
    let converted = if engine.can_upgrade() {
        engine.upgrade(&project.path).map(|()| true)
    } else if let Some(old) = old.filter(Engine::can_upgrade) {
        old.take_upgrades_back(&project.path).map(|count| count > 0)
    } else {
        Ok(false)
    };
    let converted = converted.map_err(after)?;
    game::write_engine(&project.path, &v.id)?;
    let project = list::note(hub, &project.path, Some(&v.id), false)?;
    Ok(Changed { project, before, backup: Some(backup.file), converted })
}

pub fn plan(hub: &Hub, wish: &str, version: &str) -> Result<Plan> {
    let project = find(hub, wish)?;
    if !project.here {
        return Err(Fail::new("project_gone").with("path", project.path.display()));
    }
    let v = versions::find(hub, version)?;
    let engine = Engine::of(&v);
    let same = project.version.as_ref() == Some(&v.id);
    let changes = if !same && engine.can_upgrade() { engine.plan(&project.path)? } else { vec![] };
    Ok(Plan { project, to: v.id, changes })
}

pub fn backups(hub: &Hub, wish: &str) -> Result<Vec<Backup>> {
    Ok(backup::all(hub, &find(hub, wish)?.path))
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
