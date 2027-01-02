mod install;
pub mod parts;
mod places;
mod repair;
mod shift;

pub use install::{Order, discard, install, install_with};
pub use parts::Part;
pub use places::{Link, Linked, link, unlink};
pub use repair::{Repaired, repair};
pub use shift::shift;

use crate::{
    Hub, Job, SYSTEM, Stage, busy,
    fail::{At, Fail, Result},
    files,
    releases::{self, Release},
    settings,
};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const MARK: &str = "hub.json";
const OLD_DOWNLOAD: u64 = 14 * 86400;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Installed {
    pub id: String,
    pub nightly: bool,
    pub date: String,
    pub about: String,
    pub sum: String,
    pub size: u64,
    pub installed: u64,
    #[serde(skip_deserializing)]
    pub folder: PathBuf,
    #[serde(skip_deserializing)]
    pub parts: Vec<String>,
    #[serde(skip_deserializing)]
    pub linked: bool,
    #[serde(skip_deserializing)]
    pub newer: bool,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Versions {
    pub system: &'static str,
    pub installed: Vec<Installed>,
    pub available: Vec<Release>,
    pub nightly: Option<Release>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub away: Vec<PathBuf>,
    pub trouble: Option<String>,
    #[serde(skip)]
    pub fail: Option<Fail>,
}

impl Versions {
    pub fn newest(&self) -> Option<&Release> {
        self.available.iter().find(|r| r.package.is_some())
    }
    pub fn release(&self, id: &str) -> Option<&Release> {
        self.available.iter().chain(&self.nightly).find(|r| r.id == id)
    }
    pub fn have(&self, id: &str) -> Option<&Installed> {
        self.installed.iter().find(|v| v.id == id)
    }
}

pub fn newer(id: &str, than: &str) -> bool {
    matches!((Version::parse(id), Version::parse(than)), (Ok(a), Ok(b)) if a > b)
}

pub fn program(folder: &Path) -> PathBuf {
    folder.join(format!("skald{}", std::env::consts::EXE_SUFFIX))
}

pub fn list(hub: &Hub, refresh: bool) -> Versions {
    show(hub, releases::known(hub, refresh))
}

pub fn kept(hub: &Hub) -> Versions {
    show(hub, releases::kept(hub))
}

fn show(hub: &Hub, known: releases::Known) -> Versions {
    let (nightly, available): (Vec<_>, Vec<_>) = known.all.into_iter().partition(|r| r.nightly);
    let nightly = nightly.into_iter().next();
    let mut installed = installed(hub);
    let latest = nightly.as_ref().and_then(|r| r.package.as_ref()).and_then(|p| p.digest.clone());
    for v in installed.iter_mut().filter(|v| v.nightly && !v.linked) {
        v.newer = latest.as_ref().is_some_and(|sum| *sum != v.sum);
    }
    let trouble = known.trouble.as_ref().map(ToString::to_string);
    let away = places::away(hub);
    Versions { system: SYSTEM, installed, available, nightly, away, trouble, fail: known.trouble }
}

pub fn installed(hub: &Hub) -> Vec<Installed> {
    let mut all: Vec<Installed> = vec![];
    for v in places::roots(hub).iter().flat_map(|root| inside(root)).chain(places::linked(hub)) {
        if !all.iter().any(|a| a.id == v.id) {
            all.push(v);
        }
    }
    let order = |v: &Installed| (!v.nightly, Version::parse(&v.id).ok());
    all.sort_by_key(|v| std::cmp::Reverse(order(v)));
    all
}

fn inside(root: &Path) -> Vec<Installed> {
    let folders = fs::read_dir(root).into_iter().flatten().flatten().map(|f| f.path());
    folders.filter_map(|f| read(&f)).collect()
}

fn read(folder: &Path) -> Option<Installed> {
    let name = folder.file_name()?.to_str()?;
    let text = fs::read(folder.join(MARK)).ok()?;
    let mark: Installed = serde_json::from_slice(&text).ok()?;
    let whole = mark.id == name && program(folder).is_file();
    whole.then(|| Installed { folder: folder.into(), parts: parts::here(folder), ..mark })
}

fn weigh_again(v: &Installed) -> Result<Installed> {
    let v = Installed { size: files::weigh(&v.folder), parts: parts::here(&v.folder), ..v.clone() };
    files::write_json(&v.folder.join(MARK), &v)?;
    Ok(v)
}

pub fn find(hub: &Hub, id: &str) -> Result<Installed> {
    let id = id.trim().trim_start_matches('v');
    let all = installed(hub);
    let found = if id == "latest" { all.first() } else { all.iter().find(|v| v.id == id) };
    found.cloned().ok_or_else(|| Fail::new("not_installed").with("version", id))
}

fn own(hub: &Hub, id: &str) -> Result<Installed> {
    let v = find(hub, id)?;
    if v.linked { Err(Fail::new("not_from_hub").with("version", &v.id)) } else { Ok(v) }
}

pub fn usual<'a>(installed: &'a [Installed], wish: Option<&str>) -> Option<&'a Installed> {
    let find = |fits: &dyn Fn(&Installed) -> bool| installed.iter().find(|v| fits(v));
    find(&|v| Some(v.id.as_str()) == wish).or_else(|| find(&|v| !v.linked)).or(installed.first())
}

pub fn of_choice(hub: &Hub, id: Option<&str>) -> Result<Installed> {
    if let Some(id) = id {
        return find(hub, id);
    }
    let wish = settings::read(hub).version;
    usual(&installed(hub), wish.as_deref()).cloned().ok_or_else(|| Fail::new("nothing_installed"))
}

fn hold(hub: &Hub, id: &str) -> Result<files::Lock> {
    files::lock(&hub.lock_file(&format!("version-{id}")), Duration::ZERO)
}

fn still(folder: &Path, id: &str) -> Result<()> {
    if busy::any_runs(folder) { Err(Fail::new("still_runs").with("version", id)) } else { Ok(()) }
}

fn put(new: &Path, folder: &Path) -> Result<()> {
    let old = aside(folder)?;
    let moved = files::patient(|| fs::rename(new, folder)).at(folder);
    match (&moved, &old) {
        (Err(_), Some(old)) => drop(fs::rename(old, folder)),
        (Ok(()), Some(old)) => drop(files::remove(old)),
        _ => {}
    }
    moved
}

fn aside(folder: &Path) -> Result<Option<PathBuf>> {
    if fs::symlink_metadata(folder).is_err() {
        return Ok(None);
    }
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let old = folder.with_file_name(format!(".old-{name}-{}-{}", files::now(), std::process::id()));
    files::patient(|| fs::rename(folder, &old)).at(folder)?;
    Ok(Some(old))
}

pub fn remove(hub: &Hub, id: &str, job: &Job) -> Result<Installed> {
    job.stage(Stage::Remove, 0);
    let v = find(hub, id)?;
    if v.linked {
        unlink(hub, &v.folder)?;
        return Ok(v);
    }
    let _lock = hold(hub, &v.id)?;
    still(&v.folder, &v.id)?;
    if let Some(old) = aside(&v.folder)? {
        files::remove(&old).ok();
    }
    places::tidy(hub)?;
    Ok(v)
}

pub fn tidy(hub: &Hub) {
    let old = |f: &fs::DirEntry| {
        let age = f.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok());
        age.is_some_and(|a| a.as_secs() > OLD_DOWNLOAD)
    };
    let roots = places::roots(hub);
    let leftovers = roots.iter().filter_map(|r| fs::read_dir(r).ok()).flatten().flatten();
    let leftovers = leftovers.filter(|f| f.file_name().to_string_lossy().starts_with(".old-"));
    let downloads = fs::read_dir(hub.downloads()).into_iter().flatten().flatten().filter(old);
    leftovers.chain(downloads).for_each(|f| drop(fs::metadata(f.path()).map(|_| files::remove(&f.path()))));
}
