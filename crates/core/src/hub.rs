use crate::{
    editor::Eyes,
    fail::{At, Fail, Result},
    files,
    net::Http,
    terminal,
};
use std::{fs, io, path::Path, path::PathBuf, time::Duration};

pub const HOME: &str = "SKALD_HUB_HOME";
pub const SERVER: &str = "SKALD_HUB_SERVER";
const ENGINE: &str = "skaldengine/skald";
const HUB: &str = "skaldengine/hub";
const LISTS: &str = "https://raw.githubusercontent.com/skaldengine/hub/main";
const FRESH: u64 = 86400;

pub struct Hub {
    pub home: PathBuf,
    pub own_home: bool,
    pub http: Http,
    pub free: fn(&Path) -> io::Result<u64>,
    pub pause: Duration,
    pub eyes: Eyes,
    pub terminal: fn(&mut std::process::Command) -> bool,
    pub server: Option<String>,
}

impl Hub {
    pub fn open(home: Option<PathBuf>) -> Result<Self> {
        let given = home.or_else(|| std::env::var_os(HOME).filter(|h| !h.is_empty()).map(PathBuf::from));
        let own = given.is_some();
        let home = given.or_else(usual_home).ok_or_else(|| Fail::new("no_home"))?;
        let home = std::path::absolute(&home).at(&home)?;
        let server = std::env::var(SERVER).ok().filter(|s| !s.is_empty());
        let hub = Self { own_home: own, ..Self::at(home, server) };
        fs::create_dir_all(&hub.home).at(&hub.home)?;
        Ok(hub)
    }
    pub fn at(home: PathBuf, server: Option<String>) -> Self {
        let server = server.map(|s| s.trim_end_matches('/').to_string());
        let http = Http::new(server.clone());
        let (pause, eyes) = (Duration::from_millis(1000), Eyes::default());
        Self { home, own_home: true, http, free: space, pause, eyes, terminal: terminal::start, server }
    }
    pub fn versions(&self) -> PathBuf {
        self.home.join("versions")
    }
    pub fn downloads(&self) -> PathBuf {
        self.home.join("downloads")
    }
    pub fn backups(&self) -> PathBuf {
        self.home.join("backups")
    }
    pub fn logs(&self) -> PathBuf {
        self.home.join("logs")
    }
    pub fn cache(&self) -> PathBuf {
        self.home.join("cache")
    }
    pub fn lock_file(&self, name: &str) -> PathBuf {
        self.home.join("locks").join(format!("{name}.lock"))
    }
    pub fn usual_projects(&self) -> PathBuf {
        if self.own_home {
            return self.home.join("projects");
        }
        let home = || std::env::home_dir().unwrap_or_else(|| ".".into()).join("Documents");
        documents().unwrap_or_else(home).join("Skald")
    }
    pub fn editor_notes(&self) -> Option<PathBuf> {
        if self.own_home {
            return None;
        }
        let home = || std::env::home_dir().filter(|_| cfg!(unix)).map(|h| h.join(".local/share").into_os_string());
        let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME")).or_else(home)?;
        Some(PathBuf::from(base).join("Skald/projects.json"))
    }
    pub fn engine_api(&self) -> String {
        self.api(ENGINE)
    }
    pub fn hub_api(&self) -> String {
        self.api(HUB)
    }
    fn api(&self, repository: &str) -> String {
        format!("{}/repos/{repository}", self.server.as_deref().unwrap_or("https://api.github.com"))
    }
    pub fn daily(&self, name: &str, fits: impl Fn(&str) -> bool) -> Option<String> {
        let file = self.cache().join(name);
        let age = fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if age.is_none_or(|a| a.as_secs() > FRESH) {
            let url = format!("{}/{name}", self.server.as_deref().unwrap_or(LISTS));
            let page = self.http.text(&url, None).ok().filter(|p| p.status == 200 && fits(&p.text));
            if let Some(p) = page {
                files::write(&file, p.text.as_bytes()).ok();
            }
        }
        fs::read_to_string(&file).ok()
    }
    pub fn needs_room(&self, folder: &Path, bytes: u64) -> Result<()> {
        const RESERVE: u64 = 64_000_000;
        fs::create_dir_all(folder).at(folder)?;
        match (self.free)(folder) {
            Ok(free) if free < bytes.saturating_add(RESERVE) => Err(Fail::new("no_room")
                .with("need", megabytes(bytes + RESERVE))
                .with("free", megabytes(free))
                .with("path", folder.display())),
            _ => Ok(()),
        }
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{} MB", bytes.div_ceil(1_000_000))
}

fn space(path: &Path) -> io::Result<u64> {
    fs4::available_space(path)
}

fn usual_home() -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Skald Hub"));
    }
    let base = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    Some(base.or_else(|| Some(std::env::home_dir()?.join(".local/share")))?.join("skald-hub"))
}

#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath},
    };
    let mut text: *mut u16 = null_mut();
    // SAFETY: the text ends with a zero, is read before it is freed, and is freed after an error too
    unsafe {
        let good = SHGetKnownFolderPath(&FOLDERID_Documents, 0, null_mut(), &mut text) == 0 && !text.is_null();
        let path = good.then(|| {
            let length = (0..).take_while(|i| *text.add(*i) != 0).count();
            OsString::from_wide(std::slice::from_raw_parts(text, length))
        });
        CoTaskMemFree(text.cast());
        path.map(PathBuf::from)
    }
}

#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let text = fs::read_to_string(home.join(".config/user-dirs.dirs")).ok()?;
    let line = text.lines().find_map(|l| l.trim().strip_prefix("XDG_DOCUMENTS_DIR="))?.trim_matches('"').to_string();
    Some(line.strip_prefix("$HOME/").map_or_else(|| PathBuf::from(&line), |rest| home.join(rest)))
}
