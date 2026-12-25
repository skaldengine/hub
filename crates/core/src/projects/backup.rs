use super::Project;
use crate::{
    Hub, Job, Stage,
    fail::{At, Fail, Result},
    files,
};
use serde::Serialize;
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Backup {
    pub file: PathBuf,
    pub files: usize,
    pub size: u64,
}

pub fn make(hub: &Hub, project: &Project, job: &Job) -> Result<Backup> {
    let mut all = vec![];
    collect(&project.path, Path::new(""), &mut all)?;
    let total = all.iter().map(|f| f.1).sum();
    hub.needs_room(&hub.backups(), total)?;
    job.stage(Stage::Backup, total);
    let name = project.path.file_name().unwrap_or_default().to_string_lossy();
    let before = project.version.as_deref().unwrap_or("unknown");
    let stem = format!("{name}-{}-{before}", files::stamp(files::now()));
    let more = (2..).map(|n| format!("{stem}-{n}.zip"));
    let names = std::iter::once(format!("{stem}.zip")).chain(more).map(|n| hub.backups().join(n));
    let file = names.into_iter().find(|f| !f.exists()).unwrap_or_default();
    let new = files::beside(&file, ".part");
    let done = write(&project.path, &all, &new, job).and_then(|()| check(&new, all.len()));
    if let Err(e) = done {
        files::remove(&new).ok();
        return Err(e);
    }
    files::patient(|| fs::rename(&new, &file)).at(&file)?;
    let size = fs::metadata(&file).at(&file)?.len();
    Ok(Backup { file, files: all.len(), size })
}

fn collect(root: &Path, rel: &Path, all: &mut Vec<(PathBuf, u64)>) -> Result<()> {
    let folder = root.join(rel);
    for entry in fs::read_dir(&folder).at(&folder)? {
        let entry = entry.at(&folder)?;
        let kind = entry.file_type().at(&folder)?;
        let rel = rel.join(entry.file_name());
        if kind.is_dir() && wanted(&rel) {
            collect(root, &rel, all)?;
        } else if kind.is_file() && rel.parent() != Some(Path::new("cache")) {
            all.push((rel, entry.metadata().at(&folder)?.len()));
        }
    }
    Ok(())
}

fn wanted(rel: &Path) -> bool {
    let mut parts = rel.iter().filter_map(|p| p.to_str());
    match (parts.next(), parts.next()) {
        (Some("dist" | ".git"), _) => false,
        (Some("cache"), inside) => matches!(inside, None | Some("saves")),
        _ => true,
    }
}

fn write(root: &Path, all: &[(PathBuf, u64)], to: &Path, job: &Job) -> Result<()> {
    let mut zip = ZipWriter::new(BufWriter::new(File::create(to).at(to)?));
    let mut buffer = vec![0; 256 << 10];
    let broken = |e: zip::result::ZipError| match e {
        zip::result::ZipError::Io(e) => crate::fail::of_file(&e, to),
        e => Fail::new("file").with("path", to.display()).with("detail", e),
    };
    for (rel, size) in all {
        let from = root.join(rel);
        let name = rel.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join("/");
        let options = SimpleFileOptions::default().compression_level(Some(3)).large_file(*size > 3 << 30);
        zip.start_file(name, options).map_err(broken)?;
        let mut file = File::open(&from).at(&from)?;
        loop {
            job.go_on()?;
            let n = file.read(&mut buffer).at(&from)?;
            if n == 0 {
                break;
            }
            zip.write_all(&buffer[..n]).at(to)?;
            job.add(n as u64);
        }
    }
    let file = zip.finish().map_err(broken)?.into_inner().map_err(|e| crate::fail::of_file(e.error(), to))?;
    file.sync_all().at(to)
}

fn check(file: &Path, count: usize) -> Result<()> {
    let zip = ZipArchive::new(BufReader::new(File::open(file).at(file)?));
    match zip {
        Ok(z) if z.len() == count => Ok(()),
        _ => Err(Fail::new("bad_backup").with("path", file.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::wanted;
    use std::path::Path;

    #[test]
    fn a_backup_leaves_out_what_the_engine_makes_again() {
        let is = |p: &str| wanted(Path::new(p));
        assert!(is("scenes") && is("scenes/dist") && is("cache") && is("cache/saves") && is("cache/saves/a"));
        assert!(!is("cache/editor") && !is("dist") && !is(".git"));
    }
}
