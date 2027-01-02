use crate::{
    Hub,
    fail::{Fail, Result},
    projects, versions,
};
use serde::Serialize;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Opened {
    pub version: String,
    pub folder: PathBuf,
}

pub fn path_with(version: &Path) -> OsString {
    let old = std::env::var_os("PATH").unwrap_or_default();
    let all = std::iter::once(version.to_path_buf()).chain(std::env::split_paths(&old));
    std::env::join_paths(all).unwrap_or(old)
}

fn places(hub: &Hub, project: Option<&str>, version: Option<&str>) -> Result<(versions::Installed, PathBuf)> {
    let Some(project) = project else {
        let v = versions::of_choice(hub, version)?;
        let home = std::env::home_dir().filter(|h| h.is_dir());
        return Ok((v.clone(), home.unwrap_or(v.folder)));
    };
    let p = projects::find(hub, project)?;
    if !p.here {
        return Err(Fail::new("project_gone").with("path", p.path.display()));
    }
    Ok((versions::of_choice(hub, version.or(p.version.as_deref()))?, p.path))
}

pub fn open(hub: &Hub, project: Option<&str>, version: Option<&str>) -> Result<Opened> {
    let (v, folder) = places(hub, project, version)?;
    for mut c in shells(&v.folder) {
        c.env("PATH", path_with(&v.folder)).current_dir(&folder);
        if (hub.terminal)(&mut c) {
            return Ok(Opened { version: v.id, folder });
        }
    }
    Err(Fail::new("no_terminal"))
}

pub fn start(c: &mut Command) -> bool {
    c.spawn().is_ok()
}

#[cfg(windows)]
fn shells(_: &Path) -> Vec<Command> {
    use std::os::windows::process::CommandExt;
    const NEW_CONSOLE: u32 = 0x0000_0010;
    let hello = ["-NoLogo", "-NoExit", "-Command", "skald --version"];
    let one = |name: &str, args: &[&str]| {
        let mut c = Command::new(name);
        c.args(args).creation_flags(NEW_CONSOLE);
        c
    };
    vec![one("pwsh", &hello), one("powershell", &hello), one("cmd", &["/K", "skald --version"])]
}

#[cfg(not(windows))]
fn shells(version: &Path) -> Vec<Command> {
    let folder = version.to_string_lossy().replace('\'', "'\\''");
    let line = format!("PATH='{folder}':\"$PATH\"; export PATH; skald --version; exec \"${{SHELL:-sh}}\"");
    let all: [(&str, &[&str]); 8] = [
        ("xdg-terminal-exec", &[]),
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("foot", &[]),
        ("xterm", &["-e"]),
    ];
    let one = |(name, before): &(&str, &[&str])| {
        let mut c = Command::new(name);
        c.args(*before).args(["sh", "-c", &line]);
        c
    };
    all.iter().map(one).collect()
}
