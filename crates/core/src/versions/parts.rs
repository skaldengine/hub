use super::{Installed, hold, own, repair, weigh_again};
use crate::{
    Hub, Job, Stage,
    fail::{At, Fail, Result},
    fetch::{self, Wish},
    files,
    releases::{self, Package, Release},
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const PARTS: [&str; 3] = ["server-linux-x86_64", "server-linux-aarch64", "server-windows-x86_64"];
const PLACE: &str = "player";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Part {
    pub id: String,
    pub size: u64,
    #[serde(skip)]
    pub package: Package,
}

pub fn file(id: &str) -> String {
    format!("skald-{id}{}", if id.contains("windows") { ".exe" } else { "" })
}

pub fn place(version: &Path, id: &str) -> PathBuf {
    version.join(PLACE).join(file(id))
}

pub fn here(version: &Path) -> Vec<String> {
    PARTS.iter().filter(|id| place(version, id).is_file()).map(ToString::to_string).collect()
}

pub fn skipped(wanted: &[String]) -> Vec<String> {
    PARTS.iter().filter(|id| !wanted.iter().any(|w| w == *id)).map(|id| format!("{PLACE}/{}", file(id))).collect()
}

pub fn check(ids: &[String]) -> Result<()> {
    match ids.iter().find(|id| !PARTS.contains(&id.as_str())) {
        Some(id) => Err(Fail::new("no_such_part").with("part", id).with("all", PARTS.join(", "))),
        None => Ok(()),
    }
}

pub fn get(hub: &Hub, release: &Release, version: &Path, id: &str, job: &Job) -> Result<()> {
    let part = release.parts.iter().find(|p| p.id == id);
    let part = part.ok_or_else(|| Fail::new("no_part").with("version", &release.id).with("part", id))?;
    let sum = releases::sum(hub, &part.package)?;
    let to = place(version, id);
    let loaded = releases::archive(hub, &part.package);
    hub.needs_room(&hub.downloads(), part.size.saturating_sub(fetch::have(&loaded)))?;
    hub.needs_room(version, part.size)?;
    job.stage(Stage::Download, part.size);
    fetch::fetch(hub, &Wish { url: &part.package.url, to: &loaded, size: part.size, sum: &sum }, job)?;
    let folder = version.join(PLACE);
    fs::create_dir_all(&folder).at(&folder)?;
    let new = files::beside(&to, ".new");
    fs::copy(&loaded, &new).at(&new)?;
    runnable(&new).at(&new)?;
    files::patient(|| fs::rename(&new, &to)).at(&to)?;
    files::remove(&loaded)
}

pub fn change(hub: &Hub, version: &str, id: &str, off: bool, job: &Job) -> Result<Installed> {
    job.stage(Stage::Prepare, 0);
    check(&[id.to_string()])?;
    let v = own(hub, version)?;
    let _lock = hold(hub, &v.id)?;
    let name = format!("{PLACE}/{}", file(id));
    if off {
        files::remove(&place(&v.folder, id))?;
        repair::note(&v.folder, &name, None)?;
    } else if !v.parts.iter().any(|p| p == id) {
        let release = releases::choose(hub, &v.id)?;
        let sum = release.package.as_ref().and_then(|p| p.digest.clone());
        if v.nightly && sum.is_some_and(|s| s != v.sum) {
            return Err(Fail::new("old_nightly"));
        }
        get(hub, &release, &v.folder, id, job)?;
        repair::note(&v.folder, &name, Some(&place(&v.folder, id)))?;
    }
    weigh_again(&v)
}

#[cfg(unix)]
fn runnable(file: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn runnable(_: &Path) -> std::io::Result<()> {
    Ok(())
}
