use crate::{
    Lang,
    card::Report,
    clean::Cleaned,
    engine::Kind,
    projects::{Backup, Changed, Plan, Project, Restored},
    settings::{Appearance, Shown},
    storage::Storage,
    terminal::Opened,
    update::Update,
    versions::{Installed, Link, Repaired, Versions},
};
use clap::{Args, Subcommand};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Subcommand, Clone, Debug, PartialEq)]
pub enum Command {
    /// List the versions of Skald: installed ones and those that can be downloaded
    List {
        /// Ask GitHub now instead of using an answer of the last ten minutes
        #[arg(long)]
        refresh: bool,
    },
    /// Download a version, check it and install it. A download that was interrupted goes on where it stopped
    Install {
        /// For example 0.2.1, or latest, or nightly
        #[arg(default_value = "latest")]
        version: String,
        /// Programs for servers that belong to it, separated by commas, or none. Otherwise all in the package
        #[arg(long, value_name = "PARTS", value_parser = parts)]
        parts: Option<Parts>,
        /// Folder that will hold the folder of the version, for example on another drive
        #[arg(long = "in", value_name = "FOLDER")]
        folder: Option<PathBuf>,
    },
    /// Load one of the programs for servers of an installed version, or remove it
    Part {
        /// For example 0.3.23 or nightly
        version: String,
        /// server-linux-x86_64, server-linux-aarch64 or server-windows-x86_64
        part: String,
        #[arg(long)]
        remove: bool,
    },
    /// Compare every file of an installed version with what was installed, and load it again if something is wrong
    Repair {
        /// For example 0.3.23 or nightly
        version: String,
    },
    /// Move an installed version into another folder, also on another drive
    Move {
        /// For example 0.3.23 or nightly
        version: String,
        /// Folder that will hold the folder of the version
        folder: PathBuf,
    },
    /// Delete what was loaded of a version whose download did not end
    Discard {
        /// For example 0.3.23 or nightly
        version: String,
    },
    /// Put a Skald that is already on this computer on the list, for example one you built yourself
    Link {
        /// Folder with the program skald in it, or one with versions of the Hub
        folder: PathBuf,
    },
    /// Take such a folder off the list. Its files stay as they are
    Unlink {
        /// The folder that was linked
        folder: PathBuf,
    },
    /// Open a terminal in which the command skald is a version of the Hub
    Terminal {
        /// Folder or title of a project. The terminal opens there, with the version of the project
        project: Option<String>,
        /// Installed version, otherwise the one for new projects
        #[arg(long)]
        version: Option<String>,
    },
    /// Say how much room versions, downloads and backups take
    Storage,
    /// Remove an installed version. Projects stay as they are
    Remove {
        /// For example 0.2.1 or nightly
        version: String,
    },
    /// List the projects
    Projects,
    /// Put an existing project on the list
    Add {
        /// Folder with a game.toml
        folder: PathBuf,
    },
    /// Take a project off the list. Its folder stays as it is
    Forget {
        /// Folder or title
        project: String,
    },
    /// List the templates for new projects that a version offers
    Kinds {
        /// Installed version, otherwise the one for new projects
        #[arg(long)]
        version: Option<String>,
    },
    /// Make a new project from a template
    New {
        /// Letters a to z, digits, _ and -. The folder of the project gets this name too
        name: String,
        /// What the game is called, if that is not the name of its folder
        #[arg(long)]
        title: Option<String>,
        /// Template, see 'skald-hub kinds'
        #[arg(long)]
        kind: Option<String>,
        /// Folder that will hold the folder of the project
        #[arg(long = "in", value_name = "FOLDER")]
        folder: Option<PathBuf>,
        /// Installed version, otherwise the one of the settings, otherwise the newest
        #[arg(long)]
        version: Option<String>,
        /// Open it in the editor afterwards
        #[arg(long)]
        open: bool,
    },
    /// Open a project in the editor, with the version that belongs to it. Waits until the window is there
    Open {
        /// Folder or title
        project: String,
    },
    /// Give a project another version. A backup is made first
    Use {
        /// Folder or title
        project: String,
        /// Installed version
        version: String,
        /// Only say which files of the project would be changed
        #[arg(long)]
        dry: bool,
    },
    /// Pack a project into a ZIP file, without what Skald can make again
    Backup {
        /// Folder or title
        project: String,
    },
    /// List the backups of a project, the newest first
    Backups {
        /// Folder or title
        project: String,
    },
    /// Bring a project back to one of its backups. What is there now is backed up first
    Restore {
        /// Folder or title
        project: String,
        /// Backup, see 'skald-hub backups', the newest if none is given
        backup: Option<PathBuf>,
    },
    /// Remove versions that no project on the list uses, except the newest, and what is left of downloads
    Clean {
        /// Only say what would be removed
        #[arg(long)]
        dry: bool,
    },
    /// Say whether this computer can run Skald: graphics card, driver, 2D and 3D, with which version
    Doctor,
    /// Update the Hub itself
    Update {
        /// Only say whether there is something new
        #[arg(long)]
        check: bool,
    },
    /// Show the settings, or change those that are given
    Settings(Change),
}

pub type Parts = Vec<String>;

fn parts(text: &str) -> Result<Parts, String> {
    let all = text.split(',').map(str::trim).filter(|p| !p.is_empty() && *p != "none");
    Ok(all.map(String::from).collect())
}

impl Command {
    pub fn install(version: impl Into<String>) -> Self {
        Command::Install { version: version.into(), parts: None, folder: None }
    }
}

#[derive(Args, Clone, Debug, Default, PartialEq)]
pub struct Change {
    #[arg(long)]
    pub language: Option<Lang>,
    /// Light, dark, or like the rest of the system
    #[arg(long)]
    pub appearance: Option<Appearance>,
    /// Folder for new projects
    #[arg(long, value_name = "FOLDER")]
    pub projects: Option<PathBuf>,
    /// Folder for versions that are installed from now on. Those that are there stay where they are
    #[arg(long, value_name = "FOLDER")]
    pub versions: Option<PathBuf>,
    /// Version for new projects, for example 0.3.23, or newest
    #[arg(long, value_name = "VERSION")]
    pub version: Option<String>,
    /// Look for a new Hub at every start
    #[arg(long, value_name = "true|false")]
    pub check_updates: Option<bool>,
    /// Update an installed nightly whenever the window opens
    #[arg(long, value_name = "true|false")]
    pub fresh_nightly: Option<bool>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Installed(Installed),
    Removed(Installed),
    Parts(Installed),
    Repaired(Box<Repaired>),
    Moved(Installed),
    Discarded(u64),
    Linked(Link),
    Unlinked(Link),
    Terminal(Opened),
    Storage(Storage),
    Projects(Vec<Project>),
    Added(Project),
    Forgotten(Project),
    Kinds(Vec<Kind>),
    Created(Project),
    Opened(Project),
    Changed(Box<Changed>),
    Plan(Box<Plan>),
    Backup(Backup),
    Backups(Vec<Backup>),
    Restored(Box<Restored>),
    Cleaned(Cleaned),
    #[serde(untagged)]
    Versions(Box<Versions>),
    #[serde(untagged)]
    Report(Box<Report>),
    #[serde(untagged)]
    Update(Box<Update>),
    #[serde(untagged)]
    Settings(Shown),
}
