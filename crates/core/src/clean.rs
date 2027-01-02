use crate::{
    Hub, Job,
    fail::Result,
    files,
    projects::{self, Project},
    versions::{self, Installed},
};
use serde::Serialize;
use std::{
    fs::{self, Metadata},
    path::PathBuf,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Cleaned {
    pub versions: Vec<String>,
    pub downloads: u64,
    pub size: u64,
    pub dry: bool,
}

pub fn unused(installed: &[Installed], projects: &[Project]) -> Vec<Installed> {
    let newest = installed.iter().find(|v| !v.nightly && !v.linked).map(|v| &v.id);
    let needed = |v: &Installed| {
        v.nightly || v.linked || Some(&v.id) == newest || projects.iter().any(|p| p.version.as_ref() == Some(&v.id))
    };
    installed.iter().filter(|v| !needed(v)).cloned().collect()
}

fn leftovers(hub: &Hub) -> Vec<PathBuf> {
    const STILL_COMING: Duration = Duration::from_secs(60);
    let all = fs::read_dir(hub.downloads()).into_iter().flatten().flatten();
    let old = |m: Metadata| m.modified().is_ok_and(|t| t.elapsed().is_ok_and(|e| e > STILL_COMING));
    all.filter(|f| f.metadata().is_ok_and(old)).map(|f| f.path()).collect()
}

pub fn clean(hub: &Hub, dry: bool, job: &Job) -> Result<Cleaned> {
    let old = unused(&versions::installed(hub), &projects::list(hub));
    let left = leftovers(hub);
    let downloads = left.iter().filter_map(|f| fs::metadata(f).ok()).map(|m| m.len()).sum();
    if !dry {
        for v in &old {
            versions::remove(hub, &v.id, job)?;
        }
        left.iter().try_for_each(|f| files::remove(f))?;
    }
    let size = old.iter().map(|v| v.size).sum::<u64>() + downloads;
    Ok(Cleaned { versions: old.into_iter().map(|v| v.id).collect(), downloads, size, dry })
}
