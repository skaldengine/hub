use crate::{Hub, settings, versions};
use serde::Serialize;
use std::{fs, path::Path, path::PathBuf};

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Storage {
    pub folder: PathBuf,
    pub versions: u64,
    pub downloads: u64,
    pub backups: u64,
    pub free: Option<u64>,
}

fn files_in(folder: &Path) -> u64 {
    let all = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|f| f.metadata().ok());
    all.filter(|m| m.is_file()).map(|m| m.len()).sum()
}

pub fn free(hub: &Hub, folder: &Path) -> Option<u64> {
    folder.ancestors().find(|f| f.is_dir()).and_then(|f| (hub.free)(f).ok())
}

pub fn look(hub: &Hub) -> Storage {
    let folder = settings::read(hub).versions(hub);
    Storage {
        versions: versions::installed(hub).iter().filter(|v| !v.linked).map(|v| v.size).sum(),
        downloads: files_in(&hub.downloads()),
        backups: files_in(&hub.backups()),
        free: free(hub, &folder),
        folder,
    }
}
