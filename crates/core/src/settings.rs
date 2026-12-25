use crate::{
    Hub, Lang,
    fail::{At, Result},
    files, text,
};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub language: Option<Lang>,
    pub appearance: Appearance,
    pub projects: Option<PathBuf>,
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { language: None, appearance: Appearance::System, projects: None, check_updates: true }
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
    pub appearance: Appearance,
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
    let home = hub.home.clone();
    Shown { language: s.language, appearance: s.appearance, projects, check_updates: s.check_updates, home }
}
