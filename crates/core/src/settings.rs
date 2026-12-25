use crate::{
    Hub, Lang,
    fail::{At, Result},
    files, text,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: Option<Lang>,
    pub projects: Option<PathBuf>,
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { language: None, projects: None, check_updates: true }
    }
}

impl Settings {
    pub fn lang(&self) -> Lang {
        self.language.unwrap_or_else(text::of_system)
    }
    pub fn projects(&self, hub: &Hub) -> PathBuf {
        self.projects.clone().unwrap_or_else(|| hub.usual_projects())
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Shown {
    pub language: Option<Lang>,
    pub projects: PathBuf,
    pub check_updates: bool,
    pub home: PathBuf,
}

pub fn read(hub: &Hub) -> Settings {
    files::read_json(&hub.home.join("settings.json"))
}

pub fn write(hub: &Hub, s: &Settings) -> Result<()> {
    if let Some(folder) = &s.projects {
        fs::create_dir_all(folder).at(folder)?;
    }
    files::write_json(&hub.home.join("settings.json"), s)
}

pub fn show(hub: &Hub) -> Shown {
    let s = read(hub);
    let projects = s.projects(hub);
    Shown { language: s.language, projects, check_updates: s.check_updates, home: hub.home.clone() }
}
