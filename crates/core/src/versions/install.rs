use super::{Installed, MARK, hold, parts, places, program, put, repair, still, tidy};
use crate::{
    Hub, Job, Stage,
    fail::{At, Fail, Result},
    fetch::{self, Wish},
    files,
    releases::{self, Release},
    settings,
    unpack::{self, Order as Archive},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default)]
pub struct Order {
    pub version: String,
    pub folder: Option<PathBuf>,
    pub parts: Option<Vec<String>>,
    pub again: bool,
}

struct Build<'a> {
    archive: &'a Path,
    new: &'a Path,
    release: &'a Release,
    sum: String,
    wanted: Option<Vec<String>>,
}

pub fn install(hub: &Hub, wish: &str, job: &Job) -> Result<Installed> {
    install_with(hub, &Order { version: wish.into(), ..Order::default() }, job)
}

pub fn install_with(hub: &Hub, order: &Order, job: &Job) -> Result<Installed> {
    job.stage(Stage::Prepare, 0);
    parts::check(order.parts.as_deref().unwrap_or_default())?;
    let release = releases::choose(hub, &order.version)?;
    let package = release.package.clone();
    let package = package.ok_or_else(|| Fail::new("no_such_version").with("version", &order.version))?;
    let _lock = hold(hub, &release.id)?;
    let have = super::find(hub, &release.id).ok();
    let fresh = |v: &&Installed| v.linked || !v.nightly || Some(&v.sum) == package.digest.as_ref();
    if let Some(v) = have.as_ref().filter(fresh).filter(|v| v.linked || !order.again) {
        return Ok(v.clone());
    }
    let root = match (&have, &order.folder) {
        (Some(v), _) => v.folder.parent().map_or_else(|| hub.versions(), PathBuf::from),
        (None, Some(folder)) => std::path::absolute(folder).at(folder)?,
        _ => settings::read(hub).versions(hub),
    };
    let wanted = order.parts.clone().or_else(|| have.map(|v| v.parts));
    let folder = root.join(&release.id);
    still(&folder, &release.id)?;
    let sum = releases::sum(hub, &package)?;
    let archive = releases::archive(hub, &package);
    hub.needs_room(&hub.downloads(), package.size.saturating_sub(fetch::have(&archive)))?;
    job.stage(Stage::Download, package.size);
    fetch::fetch(hub, &Wish { url: &package.url, to: &archive, size: package.size, sum: &sum }, job)?;
    let new = root.join(format!(".new-{}", release.id));
    files::remove(&new)?;
    let build = Build { archive: &archive, new: &new, release: &release, sum, wanted };
    let made = make(hub, &build, job).and_then(|v| {
        still(&folder, &release.id)?;
        put(&new, &folder)?;
        places::keep(hub, &root)?;
        Ok(Installed { folder: folder.clone(), parts: parts::here(&folder), ..v })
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

fn make(hub: &Hub, b: &Build, job: &Job) -> Result<Installed> {
    let (new, r) = (b.new, b.release);
    let most = unpack::limit(fs::metadata(b.archive).at(b.archive)?.len());
    let skip = b.wanted.as_deref().map(parts::skipped).unwrap_or_default();
    unpack::unpack(&Archive { hub, archive: b.archive, to: new, most, skip: &skip, job })?;
    if !program(new).is_file() {
        lift(new)?;
    }
    let here = parts::here(new);
    let offered = |id: &&String| r.parts.iter().any(|p| p.id == **id);
    for id in b.wanted.iter().flatten().filter(|id| !here.contains(id)).filter(offered) {
        parts::get(hub, r, new, id, job)?;
    }
    job.stage(Stage::Check, 0);
    repair::write(new, job)?;
    let about = fs::read_to_string(new.join("COMMIT.txt")).unwrap_or_default();
    let mark = Installed {
        id: r.id.clone(),
        nightly: r.nightly,
        date: r.date.clone(),
        about: about.lines().next().unwrap_or_default().trim().into(),
        sum: b.sum.clone(),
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

pub fn discard(hub: &Hub, wish: &str) -> Result<u64> {
    let all = releases::kept(hub).all;
    let release = all.into_iter().find(|r| r.id == wish);
    let Some(package) = release.and_then(|r| r.package) else {
        return Err(Fail::new("no_such_version").with("version", wish));
    };
    let _lock = hold(hub, wish)?;
    let archive = releases::archive(hub, &package);
    let size = fetch::have(&archive);
    files::remove(&archive)?;
    files::remove(&fetch::part(&archive))?;
    Ok(size)
}
