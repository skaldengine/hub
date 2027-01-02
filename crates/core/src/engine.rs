use crate::{
    fail::{At, Fail, Result},
    versions::{self, Installed},
};
use serde::Serialize;
use serde_json::Value;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const SHORT: Duration = Duration::from_secs(30);
const LONG: Duration = Duration::from_secs(1800);
const NOTHING_TO_UNDO: &str = "no upgrade of this game to take back";
const MOST_UPGRADES: usize = 50;
const FLAT: [&str; 6] = ["platformer2d", "topdown2d", "rpg2d", "metroidvania", "empty2d", "2d"];

pub struct Engine {
    pub id: String,
    program: PathBuf,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Kind {
    pub name: String,
    pub about: String,
    pub flat: bool,
    pub example: bool,
}

impl Engine {
    pub fn of(v: &Installed) -> Self {
        Self { id: v.id.clone(), program: versions::program(&v.folder) }
    }
    pub fn at(folder: &Path) -> Self {
        Self { id: "?".into(), program: versions::program(folder) }
    }
    pub fn version(&self) -> Result<String> {
        let said = self.call(|c| c.arg("--version"), SHORT)?;
        let id = said.split_whitespace().last().and_then(|w| semver::Version::parse(w).ok());
        id.map(|v| v.to_string()).ok_or_else(|| Fail::new("bad_answer").with("detail", said.trim()))
    }
    fn command(&self) -> Command {
        let mut c = quiet(Command::new(&self.program));
        c.env_remove("SKALD_HOME").env_remove(crate::hub::HOME).env_remove(crate::hub::SERVER).stdin(Stdio::null());
        c
    }
    fn call(&self, change: impl FnOnce(&mut Command) -> &mut Command, limit: Duration) -> Result<String> {
        let mut c = self.command();
        change(&mut c);
        let said = listen(c.stdout(Stdio::piped()).stderr(Stdio::piped()), limit).map_err(|e| self.dead(&e))?;
        match said {
            Said { good: true, out, .. } => Ok(out),
            Said { out, err, .. } => {
                let text = if err.trim().is_empty() { out } else { err };
                Err(Fail::new("engine_says").with("version", &self.id).with("detail", last_words(&text)))
            }
        }
    }
    fn dead(&self, e: &std::io::Error) -> Fail {
        Fail::new("engine_dead").with("version", &self.id).with("detail", e)
    }
    pub fn kinds(&self) -> Result<Vec<Kind>> {
        let help = self.call(|c| c.args(["new", "--help"]), SHORT)?;
        if help.contains("--list") {
            let list = self.call(|c| c.args(["new", "--list"]), SHORT).ok();
            if let Some(all) = list.and_then(|t| listed_kinds(&t)) {
                return Ok(all);
            }
        }
        Ok(read_kinds(&help))
    }
    pub fn create(&self, folder: &Path, name: &str, kind: Option<&str>) -> Result<PathBuf> {
        let kind = kind.map(|k| ["--kind", k]);
        let kind = kind.iter().flatten();
        self.call(|c| c.current_dir(folder).args(["new", name]).args(kind), LONG)?;
        let places = [folder.join(name), folder.join("games").join(name)];
        let made = places.into_iter().find(|p| p.join("game.toml").is_file());
        made.ok_or_else(|| Fail::new("not_created").with("path", folder.join(name).display()))
    }
    pub fn doctor(&self) -> Result<Value> {
        let text = self.call(|c| c.arg("doctor"), SHORT)?;
        serde_json::from_str(&text).map_err(|e| Fail::new("bad_answer").with("detail", e))
    }
    pub fn can_upgrade(&self) -> bool {
        let help = self.call(|c| c.arg("--help"), SHORT).unwrap_or_default();
        help.lines().any(|l| l.split_whitespace().next() == Some("upgrade"))
    }
    pub fn upgrade(&self, project: &Path) -> Result<()> {
        let help = self.call(|c| c.args(["upgrade", "--help"]), SHORT).unwrap_or_default();
        self.change(project, help.contains("--packages").then_some("--packages"))
    }
    pub fn plan(&self, project: &Path) -> Result<Vec<String>> {
        let args = ["upgrade", "--dry"];
        let text = self.call(|c| c.current_dir(project).arg("--game").arg(project).args(args), LONG)?;
        let said: Value = serde_json::from_str(&text).map_err(|e| Fail::new("bad_answer").with("detail", e))?;
        let words = |key: &str| said[key].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from));
        Ok(words("changed").chain(words("missing").map(|m| format!("packages/{m}"))).collect())
    }
    pub fn take_upgrades_back(&self, project: &Path) -> Result<usize> {
        let nothing_left = |e: &Fail| e.value("detail").is_some_and(|d| d.contains(NOTHING_TO_UNDO));
        for count in 0..MOST_UPGRADES {
            match self.change(project, Some("--undo")) {
                Err(e) if nothing_left(&e) => return Ok(count),
                done => done?,
            }
        }
        Ok(MOST_UPGRADES)
    }
    fn change(&self, project: &Path, how: Option<&str>) -> Result<()> {
        self.call(|c| c.current_dir(project).arg("--game").arg(project).arg("upgrade").args(how), LONG).map(drop)
    }
    pub fn edit(&self, project: &Path, log: &Path) -> Result<Child> {
        let folder = log.parent().unwrap_or(log);
        std::fs::create_dir_all(folder).at(folder)?;
        let out = File::create(log).at(log)?;
        let err = out.try_clone().at(log)?;
        let mut c = self.command();
        c.current_dir(project).arg("--game").arg(project).args(["edit", "--alone"]).stdout(out).stderr(err);
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut c, 0);
        c.spawn().map_err(|e| self.dead(&e))
    }
}

#[cfg(windows)]
pub fn quiet(mut c: Command) -> Command {
    const NO_WINDOW: u32 = 0x0800_0000;
    std::os::windows::process::CommandExt::creation_flags(&mut c, NO_WINDOW);
    c
}

#[cfg(not(windows))]
pub fn quiet(c: Command) -> Command {
    c
}

#[cfg(windows)]
pub fn keep_own_streams() {
    use windows_sys::Win32::{
        Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation},
        System::Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE},
    };
    for stream in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: a stream that is not there gives a handle that the second call refuses
        unsafe { SetHandleInformation(GetStdHandle(stream), HANDLE_FLAG_INHERIT, 0) };
    }
}

#[cfg(not(windows))]
pub fn keep_own_streams() {}

pub struct Said {
    pub good: bool,
    pub out: String,
    pub err: String,
}

pub fn listen(c: &mut Command, limit: Duration) -> std::io::Result<Said> {
    let mut child = c.spawn()?;
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let out = std::thread::spawn(move || hear(out));
    let err = std::thread::spawn(move || hear(err));
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() > limit {
            child.kill().ok();
            child.wait().ok();
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let text = |t: std::thread::JoinHandle<String>| t.join().unwrap_or_default();
    Ok(Said { good: status.success(), out: text(out), err: text(err) })
}

fn hear(from: Option<impl Read>) -> String {
    let mut bytes = vec![];
    if let Some(mut from) = from {
        from.read_to_end(&mut bytes).ok();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn last_words(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let told = lines.iter().rposition(|l| l.starts_with("Error:"));
    let from = told.unwrap_or(lines.len().saturating_sub(3));
    let words = lines[from..].join(" ");
    let words = words.strip_prefix("Error:").unwrap_or(&words).trim();
    if words.is_empty() { "–".into() } else { words.chars().take(600).collect() }
}

fn is_flat(name: &str, about: &str) -> bool {
    FLAT.contains(&name) || about.trim_start().starts_with("2D")
}

fn listed_kinds(text: &str) -> Option<Vec<Kind>> {
    let said: Value = serde_json::from_str(text).ok()?;
    let of = |key: &str, example: bool| -> Vec<Kind> {
        let all = said[key].as_array().into_iter().flatten().filter(|k| k["why_not"].is_null());
        let one = |k: &Value| {
            let (name, about) = (k["name"].as_str()?, k["about"].as_str().unwrap_or_default().trim());
            Some(Kind { name: name.into(), about: about.into(), flat: is_flat(name, about), example })
        };
        all.filter_map(one).collect()
    };
    let all = [of("kinds", false), of("examples", true)].concat();
    (!all.is_empty()).then_some(all)
}

fn read_kinds(help: &str) -> Vec<Kind> {
    let list = help.lines().skip_while(|l| !l.trim().eq_ignore_ascii_case("kinds of games:")).skip(1);
    let list = list.take_while(|l| l.starts_with("  ") && !l.trim().is_empty());
    list.filter_map(|l| {
        let (name, about) = l.trim().split_once(char::is_whitespace)?;
        Some(Kind { name: name.into(), about: about.trim().into(), flat: is_flat(name, about), example: false })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_come_from_the_help_of_the_engine() {
        let list =
            "  arena        two teams\n  platformer2d 2D, painted: run\n  empty        ground, sky, one cube\n\n";
        let help = format!("Create a new game\n\nOptions:\n  --kind <KIND>  which\n\nKinds of games:\n{list}");
        let all = read_kinds(&help);
        let names: Vec<_> = all.iter().map(|k| (k.name.as_str(), k.flat)).collect();
        assert_eq!(names, [("arena", false), ("platformer2d", true), ("empty", false)]);
        assert_eq!(all[2].about, "ground, sky, one cube");
        assert!(read_kinds("nothing here").is_empty());
    }

    #[test]
    fn a_newer_engine_lists_its_examples_too() {
        let text = r#"{"default": "a", "kinds": [{"name": "empty2d", "about": "2D, pixels"}],
            "examples": [{"name": "puzzle", "about": "Stones"}, {"name": "old", "why_not": "made for 0.2"}]}"#;
        let all = listed_kinds(text).unwrap();
        let names: Vec<_> = all.iter().map(|k| (k.name.as_str(), k.flat, k.example)).collect();
        assert_eq!(names, [("empty2d", true, false), ("puzzle", false, true)]);
        assert!(listed_kinds("no list").is_none() && listed_kinds("{}").is_none());
    }

    #[test]
    fn the_last_words_begin_at_the_error() {
        assert_eq!(last_words("a\nError: no card.\nInstall a driver.\n"), "no card. Install a driver.");
        assert_eq!(last_words("one\ntwo\nthree\nfour"), "two three four");
        assert_eq!(last_words(" \n"), "–");
    }
}
