use crate::{
    Hub, Job, Lang,
    card::{self, Report},
    engine::Kind,
    fail::{At, Result},
    learn,
    projects::{self, Backup, Changed, New, Project},
    settings::{self, Shown},
    update::{self, Update},
    versions::{self, Installed, Versions},
};
use clap::Subcommand;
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
    /// Open a project in the editor, with the version that belongs to it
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
    },
    /// Pack a project into a ZIP file, without what Skald can make again
    Backup {
        /// Folder or title
        project: String,
    },
    /// Say whether this computer can run Skald: graphics card, driver, 3D or only 2D
    Doctor,
    /// List documentation, tutorials and examples
    Learn,
    /// Update the Hub itself
    Update {
        /// Only say whether there is something new
        #[arg(long)]
        check: bool,
    },
    /// Show the settings, or change those that are given
    Settings {
        #[arg(long)]
        language: Option<Lang>,
        /// Folder for new projects
        #[arg(long, value_name = "FOLDER")]
        projects: Option<PathBuf>,
        /// Look for a new Hub at every start
        #[arg(long, value_name = "true|false")]
        check_updates: Option<bool>,
    },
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
    Backup(Backup),
    Learn(Vec<learn::Entry>),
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
        Command::New { name, kind, folder, version, open } => {
            let new = New { name: name.clone(), kind: kind.clone(), folder: folder.clone(), version: version.clone() };
            let made = projects::create(hub, &new, job)?;
            if *open {
                Answer::Opened(projects::open(hub, &made.path.to_string_lossy())?)
            } else {
                Answer::Created(made)
            }
        }
        Command::Open { project } => Answer::Opened(projects::open(hub, project)?),
        Command::Use { project, version } => Answer::Changed(Box::new(projects::change(hub, project, version, job)?)),
        Command::Backup { project } => Answer::Backup(projects::back_up(hub, project, job)?),
        Command::Doctor => Answer::Report(Box::new(card::report(hub)?)),
        Command::Learn => Answer::Learn(learn::list(hub)),
        Command::Update { check: true } => Answer::Update(Box::new(update::check(hub)?)),
        Command::Update { check: false } => Answer::Update(Box::new(update::apply(hub, job)?)),
        Command::Settings { language, projects, check_updates } => {
            let mut s = settings::read(hub);
            let before = s.clone();
            s.language = language.or(s.language);
            if let Some(folder) = projects {
                s.projects = Some(std::path::absolute(folder).at(folder)?);
            }
            s.check_updates = check_updates.unwrap_or(s.check_updates);
            if s != before {
                settings::write(hub, &s)?;
            }
            Answer::Settings(settings::show(hub))
        }
    })
}
