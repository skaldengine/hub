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
    pub versions: Option<PathBuf>,
    pub version: Option<String>,
    pub parts: Option<Vec<String>>,
    pub check_updates: bool,
    pub fresh_nightly: bool,
    pub tiles: bool,
    pub by_name: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            appearance: Appearance::System,
            projects: None,
            versions: None,
            version: None,
            parts: None,
            check_updates: true,
            fresh_nightly: false,
            tiles: false,
            by_name: false,
        }
    }
}

impl Settings {
    pub fn lang(&self) -> Lang {
        self.language.unwrap_or_else(text::of_system)
    }
    pub fn projects(&self, hub: &Hub) -> PathBuf {
        self.projects.clone().unwrap_or_else(|| hub.usual_projects())
    }
    pub fn versions(&self, hub: &Hub) -> PathBuf {
        self.versions.clone().unwrap_or_else(|| hub.versions())
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Shown {
    pub language: Option<Lang>,
    pub appearance: Appearance,
    pub projects: PathBuf,
    pub versions: PathBuf,
    pub version: Option<String>,
    pub check_updates: bool,
    pub fresh_nightly: bool,
    pub home: PathBuf,
}

pub fn read(hub: &Hub) -> Settings {
    files::read_json(&hub.home.join("settings.json"))
}

pub fn write(hub: &Hub, s: &Settings) -> Result<()> {
    for folder in s.projects.iter().chain(&s.versions) {
        fs::create_dir_all(folder).at(folder)?;
    }
    files::write_json(&hub.home.join("settings.json"), s)
}

pub fn show(hub: &Hub) -> Shown {
    let s = read(hub);
    Shown {
        language: s.language,
        appearance: s.appearance,
        projects: s.projects(hub),
        versions: s.versions(hub),
        version: s.version,
        check_updates: s.check_updates,
        fresh_nightly: s.fresh_nightly,
        home: hub.home.clone(),
    }
}
