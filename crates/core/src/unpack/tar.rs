use super::{Order, broken, name::plain, safe, unsafe_name};
use crate::fail::{At, Result};
use flate2::read::GzDecoder;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{BufReader, Read},
    path::{Path, PathBuf},
};
use tar::{Archive, Entry, EntryType};

enum What {
    File,
    Link(String),
    Copy(PathBuf),
    Skip,
}

type Stream = Archive<GzDecoder<BufReader<File>>>;

fn open(path: &Path) -> Result<Stream> {
    Ok(Archive::new(GzDecoder::new(BufReader::new(File::open(path).at(path)?))))
}

pub fn unpack(o: &Order) -> Result<()> {
    o.begin(survey(o)?)?;
    let mut links = vec![];
    for entry in open(o.archive)?.entries().map_err(broken)? {
        let mut entry = entry.map_err(broken)?;
        let (to, what) = look(&entry)?;
        match what {
            _ if o.skips(&to) => {}
            What::File => {
                let (size, mode) = (entry.size(), entry.header().mode().unwrap_or(0));
                o.write(&mut entry, &to, size, mode & 0o111 != 0)?;
            }
            What::Copy(from) => {
                let (from, to) = (o.to.join(from), o.to.join(to));
                fs::copy(&from, &to).map(drop).at(&to)?;
            }
            What::Link(target) => links.push((to, target)),
            What::Skip => {}
        }
    }
    links.iter().try_for_each(|(at, target)| link(&o.to.join(at), target))
}

fn survey(o: &Order) -> Result<u64> {
    let (mut total, mut seen) = (0u64, HashSet::new());
    for entry in open(o.archive)?.entries().map_err(broken)? {
        o.job.go_on()?;
        let entry = entry.map_err(broken)?;
        let (to, what) = look(&entry)?;
        if matches!(what, What::Skip) {
            continue;
        }
        let name = to.to_string_lossy().to_lowercase();
        if !seen.insert(name.clone()) {
            return Err(unsafe_name(&name));
        }
        total = total.saturating_add(if o.skips(&to) { 0 } else { entry.size() });
        if total > o.most {
            return Err(broken(format!("{total} bytes")));
        }
    }
    Ok(total)
}

fn look<R: Read>(entry: &Entry<R>) -> Result<(PathBuf, What)> {
    let kind = entry.header().entry_type();
    if matches!(kind, EntryType::XGlobalHeader) {
        return Ok((PathBuf::new(), What::Skip));
    }
    let name = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
    let to = safe(&name).ok_or_else(|| unsafe_name(&name))?;
    let target = || entry.link_name_bytes().map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let what = match kind {
        EntryType::Regular | EntryType::Continuous => What::File,
        EntryType::Directory => What::Skip,
        EntryType::Link => What::Copy(safe(&target()).ok_or_else(|| unsafe_name(&name))?),
        EntryType::Symlink if cfg!(unix) && plain(&target()) => What::Link(target()),
        _ => return Err(unsafe_name(&name)),
    };
    Ok((to, what))
}

#[cfg(unix)]
fn link(at: &Path, target: &str) -> Result<()> {
    let folder = at.parent().unwrap_or(at);
    fs::create_dir_all(folder).at(folder)?;
    std::os::unix::fs::symlink(target, at).at(at)
}

#[cfg(not(unix))]
fn link(at: &Path, _: &str) -> Result<()> {
    Err(unsafe_name(&at.to_string_lossy()))
}
