use crate::{
    Hub, Job, SYSTEM, Stage, VERSION,
    engine::quiet,
    fail::{At, Fail, Result},
    fetch::{self, Wish},
    files,
    releases::{self, Package, Published},
    unpack::{self, Order},
};
use semver::Version;
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const PROGRAMS: [&str; 2] = ["skald-hub", "skald-hub-app"];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Update {
    pub current: &'static str,
    pub newest: Option<String>,
    pub notes: Option<String>,
    pub package: Option<Package>,
    pub ended: bool,
}

pub fn check(hub: &Hub) -> Result<Update> {
    let none = Update { current: VERSION, newest: None, notes: None, package: None, ended: false };
    let page = hub.http.text(&format!("{}/releases/latest", hub.hub_api()), None)?;
    if page.status == 404 {
        return Ok(none);
    }
    let r: Published = serde_json::from_str(&page.text).map_err(|e| Fail::new("bad_answer").with("detail", e))?;
    let own = Version::parse(VERSION).ok();
    let Some(new) = r.version().filter(|v| Some(v) > own.as_ref()) else { return Ok(none) };
    let package = r.package(fits);
    Ok(Update { newest: Some(new.to_string()), notes: Some(r.html_url), package, ..none })
}

fn fits(name: &str) -> bool {
    let end = if cfg!(windows) { format!("-{SYSTEM}-setup.exe") } else { format!("-{SYSTEM}.tar.gz") };
    name.starts_with("skald-hub-") && name.ends_with(&end)
}

pub fn apply(hub: &Hub, job: &Job) -> Result<Update> {
    job.stage(Stage::Prepare, 0);
    let found = check(hub)?;
    let Some(new) = found.newest.clone() else { return Ok(found) };
    let package = found.package.clone();
    let package = package.ok_or_else(|| Fail::new("not_for_system").with("version", new).with("system", SYSTEM))?;
    let place = Place::here()?;
    let file = load(hub, &package, job)?;
    place.replace(hub, &file, job)?;
    Ok(Update { ended: cfg!(windows), ..found })
}

pub fn load(hub: &Hub, p: &Package, job: &Job) -> Result<PathBuf> {
    let sum = releases::sum(hub, p)?;
    let file = releases::archive(hub, p);
    hub.needs_room(&hub.downloads(), p.size)?;
    job.stage(Stage::Download, p.size);
    fetch::fetch(hub, &Wish { url: &p.url, to: &file, size: p.size, sum: &sum }, job)?;
    Ok(file)
}

pub struct Place(pub PathBuf);

impl Place {
    fn here() -> Result<Self> {
        let exe = std::env::current_exe().at(Path::new("skald-hub"))?;
        let folder = exe.parent().map(PathBuf::from).unwrap_or_default();
        if cfg!(windows) && !folder.join("unins000.exe").is_file() {
            return Err(Fail::new("no_setup_here"));
        }
        Ok(Self(folder))
    }
    fn replace(&self, hub: &Hub, file: &Path, job: &Job) -> Result<()> {
        if cfg!(windows) {
            let words = ["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/STARTHUB"];
            return quiet(Command::new(file)).args(words).spawn().map(drop).at(file);
        }
        self.swap(hub, file, job)
    }
    pub fn swap(&self, hub: &Hub, archive: &Path, job: &Job) -> Result<()> {
        let new = hub.downloads().join(".hub-new");
        files::remove(&new)?;
        let most = 1_000_000_000;
        unpack::unpack(&Order { hub, archive, to: &new, most, skip: &[], job })?;
        let inner = fs::read_dir(&new).at(&new)?.flatten().map(|f| f.path()).find(|p| p.is_dir());
        let from = inner.unwrap_or_else(|| new.clone());
        let names = PROGRAMS.map(|p| format!("{p}{}", std::env::consts::EXE_SUFFIX));
        if names.iter().any(|n| !from.join(n).is_file()) {
            return Err(Fail::new("bad_archive").with("detail", names.join(", ")));
        }
        for name in &names {
            let ready = self.0.join(format!(".{name}.new"));
            fs::copy(from.join(name), &ready).at(&ready)?;
        }
        for name in &names {
            let (to, ready) = (self.0.join(name), self.0.join(format!(".{name}.new")));
            files::patient(|| fs::rename(&ready, &to)).at(&to)?;
        }
        files::remove(&new)
    }
}
