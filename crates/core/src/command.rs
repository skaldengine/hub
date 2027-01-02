use crate::{
    Hub, Job, Lang,
    card::{self, Report},
    clean::{self, Cleaned},
    engine::Kind,
    fail::{At, Result},
    projects::{self, Backup, Changed, New, Plan, Project, Restored},
    settings::{self, Appearance, Shown},
    update::{self, Update},
    versions::{self, Installed, Versions},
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
    },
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
        /// Installed version, the newest if none is given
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
        /// Installed version, the newest if none is given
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
    /// Look for a new Hub at every start
    #[arg(long, value_name = "true|false")]
    pub check_updates: Option<bool>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Installed(Installed),
    Removed(Installed),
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

pub fn run(hub: &Hub, command: &Command, job: &Job) -> Result<Answer> {
    Ok(match command {
        Command::List { refresh } => Answer::Versions(Box::new(versions::list(hub, *refresh))),
        Command::Install { version } => Answer::Installed(versions::install(hub, version, job)?),
        Command::Remove { version } => Answer::Removed(versions::remove(hub, version, job)?),
        Command::Projects => Answer::Projects(projects::list(hub)),
        Command::Add { folder } => Answer::Added(projects::add(hub, folder)?),
        Command::Forget { project } => Answer::Forgotten(projects::forget(hub, project)?),
        Command::Kinds { version } => Answer::Kinds(projects::kinds(hub, version.as_deref())?),
        Command::New { name, title, kind, folder, version, open } => {
            let (name, title, kind) = (name.clone(), title.clone(), kind.clone());
            let new = New { name, title, kind, folder: folder.clone(), version: version.clone() };
            let made = projects::create(hub, &new, job)?;
            if *open {
                Answer::Opened(projects::open(hub, &made.path.to_string_lossy(), job)?)
            } else {
                Answer::Created(made)
            }
        }
        Command::Open { project } => Answer::Opened(projects::open(hub, project, job)?),
        Command::Use { project, version, dry: true } => Answer::Plan(Box::new(projects::plan(hub, project, version)?)),
        Command::Use { project, version, dry: false } => {
            Answer::Changed(Box::new(projects::change(hub, project, version, job)?))
        }
        Command::Backup { project } => Answer::Backup(projects::back_up(hub, project, job)?),
        Command::Backups { project } => Answer::Backups(projects::backups(hub, project)?),
        Command::Restore { project, backup } => {
            Answer::Restored(Box::new(projects::restore(hub, project, backup.as_deref(), job)?))
        }
        Command::Clean { dry } => Answer::Cleaned(clean::clean(hub, *dry, job)?),
        Command::Doctor => Answer::Report(Box::new(card::report(hub))),
        Command::Update { check: true } => Answer::Update(Box::new(update::check(hub)?)),
        Command::Update { check: false } => Answer::Update(Box::new(update::apply(hub, job)?)),
        Command::Settings(new) => {
            let before = settings::read(hub);
            let mut s = before.clone();
            s.language = new.language.or(s.language);
            s.appearance = new.appearance.unwrap_or(s.appearance);
            if let Some(folder) = &new.projects {
                s.projects = Some(std::path::absolute(folder).at(folder)?);
            }
            s.check_updates = new.check_updates.unwrap_or(s.check_updates);
            if s != before {
                settings::write(hub, &s)?;
            }
            Answer::Settings(settings::show(hub))
        }
    })
}
