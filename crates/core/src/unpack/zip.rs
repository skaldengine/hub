use super::{Order, broken, safe, unsafe_name};
use crate::fail::{At, Result};
use std::{collections::HashSet, fs::File, io::BufReader, path::PathBuf};
use zip::ZipArchive;

struct Entry {
    index: usize,
    to: PathBuf,
    size: u64,
    runs: bool,
}

pub fn unpack(o: &Order) -> Result<()> {
    let file = File::open(o.archive).at(o.archive)?;
    let mut zip = ZipArchive::new(BufReader::new(file)).map_err(broken)?;
    let plan: Vec<Entry> = plan(&mut zip)?.into_iter().filter(|e| !o.skips(&e.to)).collect();
    o.begin(plan.iter().map(|e| e.size).fold(0, u64::saturating_add))?;
    for entry in plan {
        let mut from = zip.by_index(entry.index).map_err(broken)?;
        o.write(&mut from, &entry.to, entry.size, entry.runs)?;
    }
    Ok(())
}

fn plan(zip: &mut ZipArchive<BufReader<File>>) -> Result<Vec<Entry>> {
    let (mut all, mut seen) = (vec![], HashSet::new());
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(broken)?;
        let name = entry.name().map_err(broken)?.to_string();
        let to = safe(&name).ok_or_else(|| unsafe_name(&name))?;
        if entry.is_symlink() {
            return Err(unsafe_name(&name));
        }
        if entry.is_dir() || name.ends_with('/') {
            continue;
        }
        if !seen.insert(name.to_lowercase()) {
            return Err(unsafe_name(&name));
        }
        let runs = entry.unix_mode().is_some_and(|m| m & 0o111 != 0);
        all.push(Entry { index, to, size: entry.size(), runs });
    }
    Ok(all)
}
