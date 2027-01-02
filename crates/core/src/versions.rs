use crate::{
    Hub, Job, SYSTEM, Stage, busy,
    fail::{At, Fail, Result},
    fetch::{self, Wish},
    files,
    releases::{self, Release},
    unpack::{self, Order},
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
    pub newer: bool,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Versions {
    pub system: &'static str,
    pub installed: Vec<Installed>,
    pub available: Vec<Release>,
    pub nightly: Option<Release>,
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
    for v in installed.iter_mut().filter(|v| v.nightly) {
        v.newer = latest.as_ref().is_some_and(|sum| *sum != v.sum);
    }
    let trouble = known.trouble.as_ref().map(ToString::to_string);
    Versions { system: SYSTEM, installed, available, nightly, trouble, fail: known.trouble }
}

pub fn installed(hub: &Hub) -> Vec<Installed> {
    let folders = fs::read_dir(hub.versions()).into_iter().flatten().flatten().map(|f| f.path());
    let mut all: Vec<Installed> = folders.filter_map(|f| read(&f)).collect();
    let order = |v: &Installed| (!v.nightly, Version::parse(&v.id).ok());
    all.sort_by_key(|v| std::cmp::Reverse(order(v)));
    all
}

fn read(folder: &Path) -> Option<Installed> {
    let name = folder.file_name()?.to_str()?;
    let text = fs::read(folder.join(MARK)).ok()?;
    let mark: Installed = serde_json::from_slice(&text).ok()?;
    let whole = mark.id == name && program(folder).is_file();
    whole.then(|| Installed { folder: folder.into(), ..mark })
}

pub fn find(hub: &Hub, id: &str) -> Result<Installed> {
    let id = id.trim().trim_start_matches('v');
    let all = installed(hub);
    let found = if id == "latest" { all.first() } else { all.iter().find(|v| v.id == id) };
    found.cloned().ok_or_else(|| Fail::new("not_installed").with("version", id))
}

pub fn newest(hub: &Hub) -> Result<Installed> {
    installed(hub).into_iter().next().ok_or_else(|| Fail::new("nothing_installed"))
}

pub fn install(hub: &Hub, wish: &str, job: &Job) -> Result<Installed> {
    job.stage(Stage::Prepare, 0);
    let release = releases::choose(hub, wish)?;
    let package = release.package.clone().ok_or_else(|| Fail::new("no_such_version").with("version", wish))?;
    let folder = hub.versions().join(&release.id);
    let _lock = files::lock(&hub.lock_file(&format!("version-{}", release.id)), Duration::ZERO)?;
    let have = read(&folder);
    if let Some(v) = have.as_ref().filter(|v| !v.nightly || Some(&v.sum) == package.digest.as_ref()) {
        return Ok(v.clone());
    }
    still(&folder, &release.id)?;
    let sum = releases::sum(hub, &package)?;
    let archive = releases::archive(hub, &package);
    hub.needs_room(&hub.downloads(), package.size.saturating_sub(fetch::have(&archive)))?;
    job.stage(Stage::Download, package.size);
    fetch::fetch(hub, &Wish { url: &package.url, to: &archive, size: package.size, sum: &sum }, job)?;
    let new = hub.versions().join(format!(".new-{}", release.id));
    files::remove(&new)?;
    let made = build(hub, &archive, &new, &release, sum, job).and_then(|v| {
        still(&folder, &release.id)?;
        put(hub, &new, &folder)?;
        Ok(Installed { folder: folder.clone(), ..v })
    });
    if made.is_err() {
        files::remove(&new).ok();
    }
    let useless = |e: &Fail| matches!(e.code, "bad_archive" | "unsafe_archive" | "no_engine_inside");
    if made.as_ref().map_or_else(useless, |_| true) {
        files::remove(&archive).ok();
    }
    tidy(hub);
    made
}

fn still(folder: &Path, id: &str) -> Result<()> {
    if busy::any_runs(folder) { Err(Fail::new("still_runs").with("version", id)) } else { Ok(()) }
}

fn build(hub: &Hub, archive: &Path, new: &Path, r: &Release, sum: String, job: &Job) -> Result<Installed> {
    let most = unpack::limit(fs::metadata(archive).at(archive)?.len());
    unpack::unpack(&Order { hub, archive, to: new, most, job })?;
    if !program(new).is_file() {
        lift(new)?;
    }
    let about = fs::read_to_string(new.join("COMMIT.txt")).unwrap_or_default();
    let mark = Installed {
        id: r.id.clone(),
        nightly: r.nightly,
        date: r.date.clone(),
        about: about.lines().next().unwrap_or_default().trim().into(),
        sum,
        size: files::weigh(new),
        installed: files::now(),
        ..Installed::default()
    };
    files::write_json(&new.join(MARK), &mark)?;
    Ok(mark)
}

fn lift(new: &Path) -> Result<()> {
    let inside: Vec<PathBuf> = fs::read_dir(new).at(new)?.flatten().map(|f| f.path()).collect();
    let [one] = inside.as_slice() else { return Err(Fail::new("no_engine_inside")) };
    if !program(one).is_file() {
        return Err(Fail::new("no_engine_inside"));
    }
    let aside = files::beside(new, ".inner");
    files::remove(&aside)?;
    files::patient(|| fs::rename(one, &aside)).at(one)?;
    files::remove(new)?;
    files::patient(|| fs::rename(&aside, new)).at(new)
}

fn put(hub: &Hub, new: &Path, folder: &Path) -> Result<()> {
    let old = aside(hub, folder)?;
    let moved = files::patient(|| fs::rename(new, folder)).at(folder);
    match (&moved, &old) {
        (Err(_), Some(old)) => drop(fs::rename(old, folder)),
        (Ok(()), Some(old)) => drop(files::remove(old)),
        _ => {}
    }
    moved
}

fn aside(hub: &Hub, folder: &Path) -> Result<Option<PathBuf>> {
    if fs::symlink_metadata(folder).is_err() {
        return Ok(None);
    }
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let old = hub.versions().join(format!(".old-{name}-{}-{}", files::now(), std::process::id()));
    files::patient(|| fs::rename(folder, &old)).at(folder)?;
    Ok(Some(old))
}

pub fn remove(hub: &Hub, id: &str, job: &Job) -> Result<Installed> {
    job.stage(Stage::Remove, 0);
    let v = find(hub, id)?;
    let _lock = files::lock(&hub.lock_file(&format!("version-{}", v.id)), Duration::ZERO)?;
    still(&v.folder, &v.id)?;
    if let Some(old) = aside(hub, &v.folder)? {
        files::remove(&old).ok();
    }
    Ok(v)
}

pub fn tidy(hub: &Hub) {
    let old = |f: &fs::DirEntry| {
        let age = f.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok());
        age.is_some_and(|a| a.as_secs() > OLD_DOWNLOAD)
    };
    let leftovers = fs::read_dir(hub.versions()).into_iter().flatten().flatten();
    let leftovers = leftovers.filter(|f| f.file_name().to_string_lossy().starts_with(".old-"));
    let downloads = fs::read_dir(hub.downloads()).into_iter().flatten().flatten().filter(old);
    leftovers.chain(downloads).for_each(|f| drop(fs::metadata(f.path()).map(|_| files::remove(&f.path()))));
}
