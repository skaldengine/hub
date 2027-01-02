use super::{Installed, MARK, Order, install_with, own};
use crate::{
    Hub, Job, Stage,
    fail::{At, Result},
    files, sums,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const LIST: &str = "hub-files.json";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct One {
    size: u64,
    sum: String,
}

type List = BTreeMap<String, One>;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Repaired {
    pub version: Installed,
    pub files: usize,
    pub wrong: Vec<String>,
    pub again: bool,
}

fn all(folder: &Path, below: &Path, found: &mut Vec<(String, PathBuf, u64)>) -> Result<()> {
    let at = folder.join(below);
    for f in fs::read_dir(&at).at(&at)?.flatten() {
        let (kind, name) = (f.file_type().at(&f.path())?, below.join(f.file_name()));
        if kind.is_dir() {
            all(folder, &name, found)?;
        } else if kind.is_file() {
            let size = f.metadata().at(&f.path())?.len();
            found.push((name.to_string_lossy().replace('\\', "/"), f.path(), size));
        }
    }
    Ok(())
}

fn one(file: &Path) -> Result<One> {
    Ok(One { size: fs::metadata(file).at(file)?.len(), sum: sums::of_file(file).at(file)? })
}

pub fn write(folder: &Path, job: &Job) -> Result<()> {
    let mut found = vec![];
    all(folder, Path::new(""), &mut found)?;
    job.stage(Stage::Check, found.iter().map(|f| f.2).sum());
    let mut list = List::new();
    for (name, file, size) in found.into_iter().filter(|f| f.0 != MARK && f.0 != LIST) {
        job.go_on()?;
        list.insert(name, one(&file)?);
        job.add(size);
    }
    files::write_json(&folder.join(LIST), &list)
}

pub fn note(folder: &Path, name: &str, file: Option<&Path>) -> Result<()> {
    let mut list: List = files::read_json(&folder.join(LIST));
    if list.is_empty() {
        return Ok(());
    }
    match file {
        Some(file) => drop(list.insert(name.into(), one(file)?)),
        None => drop(list.remove(name)),
    }
    files::write_json(&folder.join(LIST), &list)
}

fn wrong(folder: &Path, list: &List, job: &Job) -> Result<Vec<String>> {
    job.stage(Stage::Check, list.values().map(|o| o.size).sum());
    let mut bad = vec![];
    for (name, told) in list {
        job.go_on()?;
        let file = folder.join(name);
        let same = fs::metadata(&file).is_ok_and(|m| m.len() == told.size);
        if !same || sums::of_file(&file).at(&file)? != told.sum {
            bad.push(name.clone());
        }
        job.add(told.size);
    }
    Ok(bad)
}

pub fn repair(hub: &Hub, id: &str, job: &Job) -> Result<Repaired> {
    let version = own(hub, id)?;
    let list: List = files::read_json(&version.folder.join(LIST));
    let wrong = wrong(&version.folder, &list, job)?;
    if !list.is_empty() && wrong.is_empty() {
        return Ok(Repaired { version, files: list.len(), wrong, again: false });
    }
    let order = Order { version: version.id.clone(), again: true, ..Order::default() };
    let version = install_with(hub, &order, job)?;
    let list: List = files::read_json(&version.folder.join(LIST));
    Ok(Repaired { version, files: list.len(), wrong, again: true })
}
