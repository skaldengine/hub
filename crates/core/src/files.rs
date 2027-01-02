use crate::{
    busy,
    fail::{At, Fail, Result},
};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn stamp(seconds: u64) -> String {
    let (days, rest) = ((seconds / 86400) as i64, seconds % 86400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}-{:02}{:02}{:02}", rest / 3600, rest % 3600 / 60, rest % 60)
}

pub fn seconds(stamp: &str) -> Option<u64> {
    let n = |from: usize, to: usize| stamp.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (year, turned) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let (era, yoe) = (year.div_euclid(400), year.rem_euclid(400));
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * turned + 2) / 5 + day - 1 - 719_468;
    u64::try_from(days * 86400 + n(11, 13)? * 3600 + n(13, 15)? * 60 + n(15, 17)?).ok()
}

pub fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(text) = fs::read(path) else { return T::default() };
    serde_json::from_slice(&text).unwrap_or_else(|_| {
        fs::rename(path, path.with_extension("broken.json")).ok();
        T::default()
    })
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let text = serde_json::to_vec_pretty(value).map_err(|e| Fail::new("file").with("detail", e))?;
    write(path, &text)
}

pub fn write(path: &Path, text: &[u8]) -> Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).at(folder)?;
    let new = beside(path, &format!(".{}.new", std::process::id()));
    let written = fs::write(&new, text).and_then(|()| patient(|| fs::rename(&new, path)));
    if written.is_err() {
        fs::remove_file(&new).ok();
    }
    written.at(path)
}

pub fn beside(path: &Path, more: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(more);
    name.into()
}

pub fn patient<T>(mut act: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let started = Instant::now();
    loop {
        match act() {
            Err(e) if cfg!(windows) && started.elapsed() < Duration::from_secs(3) && may_pass(&e) => {
                std::thread::sleep(Duration::from_millis(100));
            }
            r => return r,
        }
    }
}

fn may_pass(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied || busy::locked(e)
}

pub fn remove(path: &Path) -> Result<()> {
    let there = fs::symlink_metadata(path);
    let act = || match &there {
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(_) => Ok(()),
    };
    match patient(act) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e).at(path),
        _ => Ok(()),
    }
}

pub fn weigh(folder: &Path) -> u64 {
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    all.map(|f| match f.file_type() {
        Ok(t) if t.is_dir() => weigh(&f.path()),
        Ok(t) if t.is_file() => f.metadata().map_or(0, |m| m.len()),
        _ => 0,
    })
    .sum()
}

pub struct Lock(#[allow(dead_code)] fs::File);

pub fn lock(path: &Path, wait: Duration) -> Result<Lock> {
    let folder = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).at(folder)?;
    let file = fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).at(path)?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Lock(file)),
            Err(fs::TryLockError::Error(e)) => return Err(e).at(path),
            Err(fs::TryLockError::WouldBlock) if started.elapsed() >= wait => return Err(Fail::new("other_hub")),
            Err(fs::TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_is_a_date() {
        assert_eq!(stamp(0), "1970-01-01-000000");
        assert_eq!(stamp(1_798_210_800), "2026-12-25-150000");
        assert_eq!(stamp(951_782_399), "2000-02-28-235959");
        for t in [0, 951_782_399, 951_868_800, 1_798_210_800, 1_798_761_599] {
            assert_eq!(seconds(&stamp(t)), Some(t));
        }
        assert_eq!((seconds("nothing"), seconds("2026-12-ä5-150000")), (None, None));
    }

    #[test]
    fn a_broken_list_is_put_aside_instead_of_overwritten() {
        let dir = std::env::temp_dir().join(format!("skald-hub-json-{}", std::process::id()));
        let file = dir.join("list.json");
        write_json(&file, &vec![1, 2]).unwrap();
        assert_eq!(read_json::<Vec<i32>>(&file), [1, 2]);
        fs::write(&file, "[1, ").unwrap();
        assert!(read_json::<Vec<i32>>(&file).is_empty());
        assert_eq!(fs::read_to_string(dir.join("list.broken.json")).unwrap(), "[1, ");
        fs::remove_dir_all(dir).ok();
    }
}
