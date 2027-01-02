use super::{Installed, inside, program};
use crate::{
    Hub,
    engine::Engine,
    fail::{At, Fail, Result},
    files, settings,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Linked {
    pub id: String,
    pub folder: PathBuf,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Places {
    folders: Vec<PathBuf>,
    linked: Vec<Linked>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Link {
    pub folder: PathBuf,
    pub versions: Vec<String>,
}

fn file(hub: &Hub) -> PathBuf {
    hub.home.join("places.json")
}

fn read(hub: &Hub) -> Places {
    files::read_json(&file(hub))
}

fn edit<T>(hub: &Hub, change: impl FnOnce(&mut Places) -> T) -> Result<T> {
    let _lock = files::lock(&hub.lock_file("places"), Duration::from_secs(5))?;
    let before = read(hub);
    let mut all = before.clone();
    let answer = change(&mut all);
    if all != before {
        files::write_json(&file(hub), &all)?;
    }
    Ok(answer)
}

pub fn roots(hub: &Hub) -> Vec<PathBuf> {
    let mut all = vec![hub.versions()];
    all.extend(settings::read(hub).versions);
    all.extend(read(hub).folders);
    let mut seen = vec![];
    all.retain(|f| {
        let new = !seen.contains(f);
        seen.push(f.clone());
        new
    });
    all
}

pub fn linked(hub: &Hub) -> Vec<Installed> {
    let here = |l: &Linked| program(&l.folder).is_file();
    let show = |l: Linked| {
        let changed = fs::metadata(program(&l.folder)).and_then(|m| m.modified()).ok();
        let changed = changed.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        let date = files::stamp(changed)[..10].to_string();
        let parts = super::parts::here(&l.folder);
        Installed { id: l.id, date, installed: changed, parts, folder: l.folder, linked: true, ..Installed::default() }
    };
    read(hub).linked.into_iter().filter(here).map(show).collect()
}

pub fn away(hub: &Hub) -> Vec<PathBuf> {
    let all = read(hub);
    let gone = |f: &PathBuf| !f.exists();
    all.folders.into_iter().chain(all.linked.into_iter().map(|l| l.folder)).filter(gone).collect()
}

pub fn keep(hub: &Hub, root: &Path) -> Result<()> {
    if root == hub.versions() {
        return Ok(());
    }
    edit(hub, |all| {
        if !all.folders.iter().any(|f| f == root) {
            all.folders.push(root.into());
        }
    })
}

pub fn tidy(hub: &Hub) -> Result<()> {
    edit(hub, |all| all.folders.retain(|f| !f.exists() || !inside(f).is_empty()))
}

pub fn link(hub: &Hub, folder: &Path) -> Result<Link> {
    let folder = std::path::absolute(folder).at(folder)?;
    if program(&folder).is_file() {
        let id = Engine::at(&folder).version()?;
        if super::find(hub, &id).is_ok() {
            return Err(Fail::new("version_there").with("version", id));
        }
        let new = Linked { id: id.clone(), folder: folder.clone() };
        edit(hub, |all| {
            all.linked.retain(|l| l.folder != folder && l.id != id);
            all.linked.push(new);
        })?;
        return Ok(Link { folder, versions: vec![id] });
    }
    let versions: Vec<String> = inside(&folder).into_iter().map(|v| v.id).collect();
    if versions.is_empty() {
        return Err(Fail::new("no_engine_there").with("path", folder.display()));
    }
    keep(hub, &folder)?;
    Ok(Link { folder, versions })
}

pub fn unlink(hub: &Hub, folder: &Path) -> Result<Link> {
    let folder = std::path::absolute(folder).at(folder)?;
    let versions = edit(hub, |all| {
        let mut gone: Vec<String> = all.linked.iter().filter(|l| l.folder == folder).map(|l| l.id.clone()).collect();
        all.linked.retain(|l| l.folder != folder);
        if all.folders.contains(&folder) {
            all.folders.retain(|f| *f != folder);
            gone.extend(inside(&folder).into_iter().map(|v| v.id));
        }
        gone
    })?;
    Ok(Link { folder, versions })
}
