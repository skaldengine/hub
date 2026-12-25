use crate::{
    Hub, Job,
    fail::{At, Fail, Result},
    files,
    net::{good, of_net},
    sums,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const TRIES: u32 = 4;

pub struct Wish<'a> {
    pub url: &'a str,
    pub to: &'a Path,
    pub size: u64,
    pub sum: &'a str,
}

enum End {
    Whole(u64, String),
    Again,
}

pub fn part(to: &Path) -> PathBuf {
    files::beside(to, ".part")
}

pub fn have(to: &Path) -> u64 {
    [to.to_path_buf(), part(to)].iter().filter_map(|p| Some(fs::metadata(p).ok()?.len())).max().unwrap_or(0)
}

pub fn fetch(hub: &Hub, wish: &Wish, job: &Job) -> Result<()> {
    if fs::metadata(wish.to).is_ok_and(|m| m.len() == wish.size) && sums::of_file(wish.to).at(wish.to)? == wish.sum {
        job.set(wish.size);
        return Ok(());
    }
    files::remove(wish.to)?;
    let part = part(wish.to);
    let (mut lost, mut spoiled, mut again) = (0, 0, 0);
    let mut resume = true;
    loop {
        job.go_on()?;
        match attempt(hub, wish, &part, resume, job) {
            Ok(End::Whole(size, sum)) if size == wish.size && sum == wish.sum => {
                return files::patient(|| fs::rename(&part, wish.to)).at(wish.to);
            }
            Ok(End::Whole(..)) => {
                files::remove(&part)?;
                spoiled += 1;
                resume = false;
                if spoiled > 1 {
                    return Err(Fail::new("spoiled"));
                }
            }
            Ok(End::Again) => {
                files::remove(&part)?;
                again += 1;
                resume = false;
                if again > 2 {
                    return Err(Fail::new("bad_answer").with("detail", "Range"));
                }
            }
            Err(e) if e.passes() && lost + 1 < TRIES => {
                lost += 1;
                resume = true;
                wait(hub.pause * (1 << (lost - 1)), job)?;
            }
            Err(e) => return Err(e),
        }
    }
}

fn wait(time: Duration, job: &Job) -> Result<()> {
    let end = std::time::Instant::now() + time;
    while std::time::Instant::now() < end {
        job.go_on()?;
        std::thread::sleep(time.min(Duration::from_millis(50)));
    }
    Ok(())
}

fn attempt(hub: &Hub, wish: &Wish, part: &Path, resume: bool, job: &Job) -> Result<End> {
    let mut start = fs::metadata(part).map_or(0, |m| m.len());
    if !resume || start > wish.size {
        start = 0;
    }
    let mut hash = Sha256::new();
    if start > 0 {
        take_in(part, start, &mut hash, job)?;
    }
    job.set(start);
    if start == wish.size {
        return Ok(End::Whole(start, sums::hex(&hash.finalize())));
    }
    let range = format!("bytes={start}-");
    let headers = [("Range", range.as_str())];
    let mut answer = hub.http.get(wish.url, &headers[..usize::from(start > 0)])?;
    let status = answer.status().as_u16();
    match status {
        206 if start > 0 => {
            let given = answer.headers().get("content-range").and_then(|v| v.to_str().ok()).and_then(range_start);
            if given != Some(start) {
                return Ok(End::Again);
            }
        }
        200 => {
            start = 0;
            hash = Sha256::new();
            job.set(0);
        }
        416 => return Ok(End::Again),
        s => {
            good(s)?;
            return Err(Fail::new("server_says").with("status", s));
        }
    }
    let mut open = fs::OpenOptions::new();
    let file = if start > 0 { open.append(true) } else { open.create(true).write(true).truncate(true) }.open(part);
    let file = file.at(part)?;
    let mut from = answer.body_mut().with_config().limit(u64::MAX).reader();
    copy(&mut from, file, part, start, wish.size, hash, job)
}

fn copy(
    from: &mut dyn Read,
    mut file: fs::File,
    part: &Path,
    start: u64,
    size: u64,
    mut hash: Sha256,
    job: &Job,
) -> Result<End> {
    let mut written = start;
    let mut buffer = vec![0; 128 << 10];
    loop {
        job.go_on()?;
        let n = match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(of_net(&ureq::Error::Io(e))),
        };
        written += n as u64;
        if written > size {
            return Ok(End::Whole(written, String::new()));
        }
        file.write_all(&buffer[..n]).at(part)?;
        hash.update(&buffer[..n]);
        job.add(n as u64);
    }
    if written < size {
        return Err(Fail::new("offline").with("detail", format!("{written} of {size} bytes")));
    }
    file.sync_all().at(part)?;
    Ok(End::Whole(written, sums::hex(&hash.finalize())))
}

fn take_in(part: &Path, length: u64, hash: &mut Sha256, job: &Job) -> Result<()> {
    let mut file = fs::File::open(part).at(part)?.take(length);
    let mut buffer = vec![0; 1 << 20];
    loop {
        job.go_on()?;
        match file.read(&mut buffer).at(part)? {
            0 => return Ok(()),
            n => hash.update(&buffer[..n]),
        }
    }
}

fn range_start(text: &str) -> Option<u64> {
    let (range, _) = text.trim().strip_prefix("bytes")?.trim_start().split_once('/')?;
    range.split_once('-')?.0.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::range_start;

    #[test]
    fn a_range_has_a_start() {
        assert_eq!(range_start("bytes 100-199/200"), Some(100));
        assert_eq!(range_start("bytes 0-0/1"), Some(0));
        assert_eq!(range_start("bytes */200"), None);
        assert_eq!(range_start("items 1-2/3"), None);
    }
}
