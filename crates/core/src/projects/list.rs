use super::{game, same};
use crate::{
    Hub,
    fail::{At, Fail, Result},
    files,
    releases::NIGHTLY,
    versions,
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Entry {
    path: PathBuf,
    opened: u64,
    version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Project {
    pub title: String,
    pub path: PathBuf,
    pub version: Option<String>,
    pub ready: bool,
    #[serde(rename = "2d")]
    pub flat: Option<bool>,
    pub here: bool,
    pub opened: u64,
    pub picture: Option<PathBuf>,
    pub kind: Option<String>,
    pub open: bool,
}

fn file(hub: &Hub) -> PathBuf {
    hub.home.join("projects.json")
}

fn read(hub: &Hub) -> Vec<Entry> {
    let file = file(hub);
    if file.exists() {
        return files::read_json(&file);
    }
    let editor: Vec<Entry> = hub.editor_notes().filter(|f| f.is_file()).map(|f| peek(&f)).unwrap_or_default();
    editor.into_iter().filter(|e| e.path.join("game.toml").is_file()).collect()
}

fn peek(file: &Path) -> Vec<Entry> {
    std::fs::read(file).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

fn edit<T>(hub: &Hub, change: impl FnOnce(&mut Vec<Entry>) -> T) -> Result<T> {
    let _lock = files::lock(&hub.lock_file("projects"), Duration::from_secs(5))?;
    let mut all = read(hub);
    let answer = change(&mut all);
    files::write_json(&file(hub), &all)?;
    Ok(answer)
}

fn show(e: Entry, installed: &[versions::Installed]) -> Project {
    let here = e.path.join("game.toml").is_file();
    let game = game::read(&e.path);
    let folder = || e.path.file_name().map_or_else(|| "?".into(), |n| n.to_string_lossy().into_owned());
    let version = belongs(game.engine, e.version);
    let ready = version.as_ref().map_or(!installed.is_empty(), |v| installed.iter().any(|i| i.id == *v));
    let picture = if here { game::picture(&e.path) } else { None };
    let (title, flat) = (game.title.unwrap_or_else(folder), game.flat);
    let open = here && game::editor(&e.path).is_some();
    Project { title, version, ready, flat, here, opened: e.opened, picture, kind: e.kind, open, path: e.path }
}

fn belongs(told: Option<String>, noted: Option<String>) -> Option<String> {
    match told {
        Some(v) if game::refuses_engine(&v) => {
            noted.filter(|n| !game::refuses_engine(n)).or_else(|| Some(NIGHTLY.into()))
        }
        None => noted,
        told => told,
    }
}

pub fn list(hub: &Hub) -> Vec<Project> {
    let installed = versions::installed(hub);
    let mut all: Vec<Project> = read(hub).into_iter().map(|e| show(e, &installed)).collect();
    all.sort_by_key(|p| std::cmp::Reverse(p.opened));
    all
}

pub fn find(hub: &Hub, wish: &str) -> Result<Project> {
    let all = list(hub);
    let path = Path::new(wish);
    if let Some(p) = all.iter().find(|p| same(&p.path, path)) {
        return Ok(p.clone());
    }
    if path.join("game.toml").is_file() {
        let path = std::path::absolute(path).at(path)?;
        return Ok(show(Entry { path, ..Entry::default() }, &versions::installed(hub)));
    }
    let named = |p: &&Project| p.title == wish || p.path.file_name().is_some_and(|n| n.to_string_lossy() == wish);
    let hits: Vec<&Project> = all.iter().filter(named).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(Fail::new("no_such_project").with("name", wish)),
        _ => Err(Fail::new("many_projects").with("name", wish)),
    }
}

pub fn add(hub: &Hub, folder: &Path) -> Result<Project> {
    let folder = std::path::absolute(folder).at(folder)?;
    if !folder.join("game.toml").is_file() {
        return Err(Fail::new("no_game").with("path", folder.display()));
    }
    let known = list(hub).into_iter().find(|p| same(&p.path, &folder)).and_then(|p| p.version);
    let version = known.or_else(|| versions::of_choice(hub, None).ok().map(|v| v.id));
    note(hub, &folder, version.as_deref(), true)
}

pub fn note(hub: &Hub, folder: &Path, version: Option<&str>, touch: bool) -> Result<Project> {
    let entry = edit(hub, |all| {
        let old = all.iter().position(|e| same(&e.path, folder)).map(|i| all.remove(i));
        let mut e = old.unwrap_or_else(|| Entry { path: folder.into(), ..Entry::default() });
        e.version = version.map(String::from).or(e.version);
        if touch {
            e.opened = files::now();
        }
        all.insert(0, e.clone());
        e
    })?;
    Ok(show(entry, &versions::installed(hub)))
}

pub fn made_from(hub: &Hub, folder: &Path, kind: Option<&str>) -> Result<()> {
    edit(hub, |all| {
        let entry = all.iter_mut().find(|e| same(&e.path, folder));
        entry.into_iter().for_each(|e| e.kind = kind.map(String::from));
    })
}

pub fn forget(hub: &Hub, wish: &str) -> Result<Project> {
    let project = find(hub, wish)?;
    edit(hub, |all| all.retain(|e| e.path != project.path))?;
    Ok(project)
}
