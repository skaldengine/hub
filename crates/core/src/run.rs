use crate::{
    Answer, Change, Command, Hub, Job, card, clean,
    fail::{At, Result},
    projects::{self, New},
    settings, storage, terminal, update,
    versions::{self, Order, parts},
};

pub fn run(hub: &Hub, command: &Command, job: &Job) -> Result<Answer> {
    Ok(match command {
        Command::List { refresh } => Answer::Versions(Box::new(versions::list(hub, *refresh))),
        Command::Install { version, parts, folder } => {
            let (version, parts, folder) = (version.clone(), parts.clone(), folder.clone());
            let order = Order { version, parts, folder, again: false };
            Answer::Installed(versions::install_with(hub, &order, job)?)
        }
        Command::Part { version, part, remove } => Answer::Parts(parts::change(hub, version, part, *remove, job)?),
        Command::Repair { version } => Answer::Repaired(Box::new(versions::repair(hub, version, job)?)),
        Command::Move { version, folder } => Answer::Moved(versions::shift(hub, version, folder, job)?),
        Command::Discard { version } => Answer::Discarded(versions::discard(hub, version)?),
        Command::Link { folder } => Answer::Linked(versions::link(hub, folder)?),
        Command::Unlink { folder } => Answer::Unlinked(versions::unlink(hub, folder)?),
        Command::Terminal { project, version } => {
            Answer::Terminal(terminal::open(hub, project.as_deref(), version.as_deref())?)
        }
        Command::Storage => Answer::Storage(storage::look(hub)),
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
            change(hub, new)?;
            Answer::Settings(settings::show(hub))
        }
    })
}

fn change(hub: &Hub, new: &Change) -> Result<()> {
    const NEWEST: &str = "newest";
    let before = settings::read(hub);
    let mut s = before.clone();
    s.language = new.language.or(s.language);
    s.appearance = new.appearance.unwrap_or(s.appearance);
    for (to, from) in [(&mut s.projects, &new.projects), (&mut s.versions, &new.versions)] {
        if let Some(folder) = from {
            *to = Some(std::path::absolute(folder).at(folder)?);
        }
    }
    match new.version.as_deref() {
        Some(NEWEST) => s.version = None,
        Some(id) => s.version = Some(versions::find(hub, id)?.id),
        None => {}
    }
    s.check_updates = new.check_updates.unwrap_or(s.check_updates);
    s.fresh_nightly = new.fresh_nightly.unwrap_or(s.fresh_nightly);
    if s == before { Ok(()) } else { settings::write(hub, &s) }
}
