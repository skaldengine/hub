use super::{Installed, aside, hold, own, parts, places, still};
use crate::{
    Hub, Job, Stage,
    fail::{At, Fail, Result},
    files,
};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

pub fn shift(hub: &Hub, id: &str, to: &Path, job: &Job) -> Result<Installed> {
    job.stage(Stage::Prepare, 0);
    let v = own(hub, id)?;
    let root = std::path::absolute(to).at(to)?;
    let folder = root.join(&v.id);
    if folder == v.folder {
        return Ok(v);
    }
    if root.starts_with(&v.folder) {
        return Err(Fail::new("inside_itself").with("path", root.display()));
    }
    if fs::symlink_metadata(&folder).is_ok() {
        return Err(Fail::new("exists").with("path", folder.display()));
    }
    let _lock = hold(hub, &v.id)?;
    still(&v.folder, &v.id)?;
    fs::create_dir_all(&root).at(&root)?;
    if fs::rename(&v.folder, &folder).is_err() {
        over(hub, &v, &root, &folder, job)?;
    }
    places::keep(hub, &root)?;
    places::tidy(hub)?;
    Ok(Installed { parts: parts::here(&folder), folder, ..v })
}

fn over(hub: &Hub, v: &Installed, root: &Path, folder: &Path, job: &Job) -> Result<()> {
    let size = files::weigh(&v.folder);
    hub.needs_room(root, size)?;
    job.stage(Stage::Move, size);
    let new = root.join(format!(".new-{}", v.id));
    files::remove(&new)?;
    let done = copy(&v.folder, &new, job).and_then(|()| {
        still(&v.folder, &v.id)?;
        files::patient(|| fs::rename(&new, folder)).at(folder)
    });
    if done.is_err() {
        files::remove(&new).ok();
        return done;
    }
    match aside(&v.folder) {
        Ok(old) => old.iter().for_each(|o| drop(files::remove(o))),
        Err(e) => {
            files::remove(folder).ok();
            return Err(e);
        }
    }
    Ok(())
}

fn copy(from: &Path, to: &Path, job: &Job) -> Result<()> {
    fs::create_dir_all(to).at(to)?;
    for f in fs::read_dir(from).at(from)?.flatten() {
        let (path, new) = (f.path(), to.join(f.file_name()));
        if f.file_type().at(&path)?.is_dir() {
            copy(&path, &new, job)?;
            continue;
        }
        let mut source = fs::File::open(&path).at(&path)?;
        let mut file = fs::File::create(&new).at(&new)?;
        let mut buffer = vec![0; 1 << 20];
        loop {
            job.go_on()?;
            match source.read(&mut buffer).at(&path)? {
                0 => break,
                n => {
                    file.write_all(&buffer[..n]).at(&new)?;
                    job.add(n as u64);
                }
            }
        }
        let rights = source.metadata().at(&path)?.permissions();
        fs::set_permissions(&new, rights).at(&new)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onto_another_drive_everything_is_copied_before_the_old_goes() {
        let dir = std::env::temp_dir().join(format!("skald-hub-over-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let (hub, root) = (Hub::at(dir.join("home"), None), dir.join("other drive"));
        let v = Installed { id: "0.3.0".into(), folder: dir.join("here/0.3.0"), ..Installed::default() };
        let (one, two) = (v.folder.join("assets/a.bin"), v.folder.join("b.txt"));
        fs::create_dir_all(one.parent().unwrap()).unwrap();
        fs::create_dir_all(&root).unwrap();
        fs::write(&one, vec![7; 3_000_000]).unwrap();
        fs::write(&two, "b").unwrap();
        let to = root.join("0.3.0");
        let stopped = Job::default();
        stopped.stop();
        assert_eq!(over(&hub, &v, &root, &to, &stopped).unwrap_err().code, "stopped");
        assert!(one.is_file() && fs::read_dir(&root).unwrap().count() == 0, "nothing half stays behind");
        let job = Job::default();
        over(&hub, &v, &root, &to, &job).unwrap();
        assert_eq!(fs::read(to.join("assets/a.bin")).unwrap(), vec![7; 3_000_000]);
        assert_eq!(fs::read_to_string(to.join("b.txt")).unwrap(), "b");
        assert!(!v.folder.exists() && job.look().share() == Some(1.0));
        fs::remove_dir_all(&dir).ok();
    }
}
