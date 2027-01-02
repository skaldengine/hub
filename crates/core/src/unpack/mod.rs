mod name;
mod tar;
mod zip;

pub use name::safe;

use crate::{
    Hub, Job,
    fail::{At, Fail, Result},
};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

pub struct Order<'a> {
    pub hub: &'a Hub,
    pub archive: &'a Path,
    pub to: &'a Path,
    pub most: u64,
    pub skip: &'a [String],
    pub job: &'a Job,
}

pub fn unpack(o: &Order) -> Result<()> {
    let name = o.archive.to_string_lossy();
    if name.ends_with(".zip") {
        zip::unpack(o)
    } else if name.ends_with(".tar.gz") {
        tar::unpack(o)
    } else {
        Err(broken("?"))
    }
}

pub fn limit(archive: u64) -> u64 {
    archive.saturating_mul(30).max(2_000_000_000)
}

fn broken(detail: impl std::fmt::Display) -> Fail {
    Fail::new("bad_archive").with("detail", detail)
}

fn unsafe_name(name: &str) -> Fail {
    Fail::new("unsafe_archive").with("name", name)
}

impl Order<'_> {
    fn skips(&self, name: &Path) -> bool {
        !self.skip.is_empty() && self.skip.iter().any(|s| name.ends_with(s))
    }
    fn begin(&self, total: u64) -> Result<()> {
        if total > self.most {
            return Err(broken(format!("{total} bytes")));
        }
        self.hub.needs_room(self.to, total)?;
        self.job.stage(crate::Stage::Unpack, total);
        Ok(())
    }
    fn write(&self, from: &mut dyn Read, rel: &Path, size: u64, runs: bool) -> Result<()> {
        let to = self.to.join(rel);
        let folder = to.parent().unwrap_or(self.to);
        fs::create_dir_all(folder).at(folder)?;
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&to).at(&to)?;
        let mut buffer = vec![0; 256 << 10];
        let mut written = 0;
        loop {
            self.job.go_on()?;
            let n = from.read(&mut buffer).map_err(broken)?;
            if n == 0 {
                break;
            }
            written += n as u64;
            if written > size {
                return Err(broken(rel.display()));
            }
            file.write_all(&buffer[..n]).at(&to)?;
            self.job.add(n as u64);
        }
        if written != size {
            return Err(broken(rel.display()));
        }
        allow(&file, runs).at(&to)
    }
}

#[cfg(unix)]
fn allow(file: &fs::File, runs: bool) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(if runs { 0o755 } else { 0o644 }))
}

#[cfg(not(unix))]
fn allow(_: &fs::File, _: bool) -> std::io::Result<()> {
    Ok(())
}
