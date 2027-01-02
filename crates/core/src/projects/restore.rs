use super::{Project, backup, find, game, list};
use crate::{
    Hub, Job,
    fail::{At, Fail, Result},
    files,
    unpack::{self, Order},
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

const STAYS: [&str; 3] = ["dist", ".git", "cache"];
const SAVES: &str = "cache/saves";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Restored {
    pub project: Project,
    pub from: PathBuf,
    pub before: Option<PathBuf>,
}

pub fn restore(hub: &Hub, wish: &str, wanted: Option<&Path>, job: &Job) -> Result<Restored> {
    let project = find(hub, wish)?;
    if project.here && game::editor(&project.path).is_some() {
        return Err(Fail::new("is_open").with("title", &project.title));
    }
    let fits = |file: &Path| wanted.is_none_or(|w| file == w || file.file_name() == Some(w.as_os_str()));
    let found = backup::all(hub, &project.path).into_iter().find(|b| fits(&b.file));
    let from = found.ok_or_else(|| Fail::new("no_backup").with("title", &project.title))?;
    let before = if project.here { Some(backup::make(hub, &project, job)?.file) } else { None };

    let mark = format!(".hub-{}-{}", files::now(), std::process::id());
    let (new, old) = (files::beside(&project.path, &format!("{mark}-new")), files::beside(&project.path, &mark));
    let most = unpack::limit(from.size);
    let done = unpack::unpack(&Order { hub, archive: &from.file, to: &new, most, skip: &[], job }).and_then(|()| {
        if !new.join("game.toml").is_file() {
            return Err(Fail::new("bad_backup").with("path", from.file.display()));
        }
        exchange(&project.path, &new, &old)
    });
    files::remove(&new).ok();
    done?;
    files::remove(&old).ok();
    let project = list::note(hub, &project.path, from.version.as_deref(), false)?;
    Ok(Restored { project, from: from.file, before })
}

fn exchange(project: &Path, new: &Path, old: &Path) -> Result<()> {
    let mut moved: Vec<(PathBuf, PathBuf)> = vec![];
    let mut go = |from: PathBuf, to: PathBuf| -> Result<()> {
        let folder = to.parent().unwrap_or(&to);
        fs::create_dir_all(folder).at(folder)?;
        files::patient(|| fs::rename(&from, &to)).at(&from)?;
        moved.push((from, to));
        Ok(())
    };
    let mut all = || -> Result<()> {
        fs::create_dir_all(project).at(project)?;
        for (from, to) in [(project, old), (new, project)] {
            for name in names(from)? {
                go(from.join(&name), to.join(&name))?;
            }
            if from.join(SAVES).is_dir() {
                go(from.join(SAVES), to.join(SAVES))?;
            }
        }
        Ok(())
    };
    let done = all();
    if done.is_err() {
        for (from, to) in moved.iter().rev() {
            files::patient(|| fs::rename(to, from)).ok();
        }
        files::remove(old).ok();
    }
    done
}

fn names(folder: &Path) -> Result<Vec<PathBuf>> {
    let all = fs::read_dir(folder).at(folder)?.flatten().map(|f| PathBuf::from(f.file_name()));
    Ok(all.filter(|n| !STAYS.iter().any(|s| n.as_os_str() == *s)).collect())
}
