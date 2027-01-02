use crate::{
    fail::{At, Fail, Result},
    files,
};
use semver::Version;
use std::{
    fs,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, value};

const READS_ENGINE: (u64, u64) = (0, 3);

#[derive(Default)]
pub struct Game {
    pub title: Option<String>,
    pub engine: Option<String>,
    pub flat: Option<bool>,
}

pub fn read(project: &Path) -> Game {
    let text = fs::read_to_string(project.join("game.toml")).unwrap_or_default();
    let Ok(table) = text.parse::<toml::Table>() else { return Game::default() };
    let word = |key: &str| table.get(key)?.as_str().map(String::from).filter(|t| !t.is_empty());
    Game { title: word("title"), engine: word("engine"), flat: word("start").and_then(|s| flat(project, &s)) }
}

fn flat(project: &Path, start: &str) -> Option<bool> {
    let scene = project.join("scenes").join(start);
    let parts = fs::read_dir(&scene).into_iter().flatten().flatten().map(|f| f.path());
    let parts = parts.filter(|p| p.extension().is_some_and(|e| e == "toml"));
    let whole = std::iter::once(project.join("scenes").join(format!("{start}.toml")));
    let texts: Vec<String> = whole.chain(parts).filter_map(|p| fs::read_to_string(p).ok()).collect();
    let canvas = |l: &str| l.trim_start().starts_with("[canvas]") || l.trim_start().starts_with("[canvas.");
    (!texts.is_empty()).then(|| texts.iter().any(|t| t.lines().any(canvas)))
}

pub fn refuses_engine(version: &str) -> bool {
    Version::parse(version).is_ok_and(|v| (v.major, v.minor) < READS_ENGINE)
}

pub fn write_engine(project: &Path, version: &str) -> Result<()> {
    let file = project.join("game.toml");
    let text = fs::read_to_string(&file).at(&file)?;
    let Ok(mut doc) = text.parse::<DocumentMut>() else {
        return Err(Fail::new("bad_game").with("path", file.display()));
    };
    let Some(old) = doc.get("engine").and_then(|i| i.as_value()).cloned() else { return Ok(()) };
    if refuses_engine(version) {
        doc.remove("engine");
        return files::write(&file, doc.to_string().as_bytes());
    }
    if old.as_str() == Some(version) {
        return Ok(());
    }
    let mut new = value(version);
    if let Some(v) = new.as_value_mut() {
        *v.decor_mut() = old.decor().clone();
    }
    doc["engine"] = new;
    files::write(&file, doc.to_string().as_bytes())
}

pub fn write_title(project: &Path, title: &str) -> Result<()> {
    let file = project.join("game.toml");
    let text = fs::read_to_string(&file).at(&file)?;
    let Ok(mut doc) = text.parse::<DocumentMut>() else {
        return Err(Fail::new("bad_game").with("path", file.display()));
    };
    let old = doc.get("title").and_then(|i| i.as_value()).cloned();
    if old.as_ref().and_then(|o| o.as_str()) == Some(title) {
        return Ok(());
    }
    let mut new = value(title);
    if let (Some(v), Some(old)) = (new.as_value_mut(), old) {
        *v.decor_mut() = old.decor().clone();
    }
    doc["title"] = new;
    files::write(&file, doc.to_string().as_bytes())
}

fn root(project: &Path) -> &Path {
    let shelf = project.parent().filter(|p| p.ends_with("games") || p.ends_with("examples")).and_then(Path::parent);
    shelf.filter(|s| s.join("skald.toml").is_file()).unwrap_or(project)
}

pub fn editor(project: &Path) -> Option<u32> {
    let text = fs::read(root(project).join("cache/dev.json")).ok()?;
    let told: serde_json::Value = serde_json::from_slice(&text).ok()?;
    let name = project.file_name()?.to_string_lossy();
    let here = told["by"] == "editor" && told["game"].as_str().is_none_or(|g| g == name);
    let process = told["pid"].as_u64().filter(|_| here)? as u32;
    crate::busy::alive(process).then_some(process)
}

pub fn picture(project: &Path) -> Option<PathBuf> {
    let name = project.file_name()?;
    let taken =
        fs::read_dir(root(project).join("cache/editor").join(name).join("scenes")).into_iter().flatten().flatten();
    let taken = taken.map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "png"));
    let newest = taken.max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
    newest.or_else(|| {
        let text = fs::read_to_string(project.join("pictures.toml")).ok()?;
        let table: toml::Table = text.parse().ok()?;
        let names = table.get("picture")?.as_array()?.iter().filter_map(|p| p.get("name")?.as_str());
        names.map(|n| project.join("pictures").join(format!("{n}.png"))).find(|p| p.is_file())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_version_before_0_3_refuses_the_key() {
        assert!(["0.1.0", "0.2.1", "0.2.2", "0.2.10"].into_iter().all(refuses_engine));
        assert!(!["0.3.0-beta.1", "0.3.0", "0.10.0", "1.0.0", "nightly"].into_iter().any(refuses_engine));
    }
    #[test]
    fn a_title_keeps_its_letters_and_the_rest_of_the_file() {
        let dir = std::env::temp_dir().join(format!("skald-hub-title-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("game.toml"), "title = \"Uebung\"   # shown in the window\nstart = \"start\"\n").unwrap();
        write_title(&dir, "Größte \"Übung\"").unwrap();
        assert_eq!(read(&dir).title.as_deref(), Some("Größte \"Übung\""));
        let text = fs::read_to_string(dir.join("game.toml")).unwrap();
        assert!(text.ends_with("   # shown in the window\nstart = \"start\"\n"), "{text}");
        fs::remove_dir_all(dir).ok();
    }
    #[test]
    fn the_version_is_changed_only_where_the_game_already_names_one() {
        let dir = std::env::temp_dir().join(format!("skald-hub-game-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("game.toml");
        let write = |t: &str| fs::write(&file, t).unwrap();
        write("# mine\ntitle = \"A\"\nengine = \"0.2.1\" # of the engine\n[save]\nversion = 1\n");
        assert_eq!(read(&dir).engine.as_deref(), Some("0.2.1"));
        write_engine(&dir, "0.3.0").unwrap();
        let text = fs::read_to_string(&file).unwrap();
        assert_eq!(text, "# mine\ntitle = \"A\"\nengine = \"0.3.0\" # of the engine\n[save]\nversion = 1\n");
        for old in ["0.2.1", "0.2.2"] {
            write("title = \"A\"\nengine = \"nightly\"\n");
            write_engine(&dir, old).unwrap();
            assert_eq!(read(&dir).engine, None, "{old} does not open a game with this key");
        }
        write("title = \"A\"\r\nengine = \"nightly\"\r\n");
        write_engine(&dir, "nightly").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "title = \"A\"\r\nengine = \"nightly\"\r\n");
        write("title = \"A\"\n");
        write_engine(&dir, "0.3.0").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "title = \"A\"\n");
        write("title = ");
        assert_eq!(write_engine(&dir, "0.3.0").unwrap_err().code, "bad_game");
        fs::remove_dir_all(dir).ok();
    }
}
