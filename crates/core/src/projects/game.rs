use crate::{
    fail::{At, Fail, Result},
    files,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, value};

#[derive(Default)]
pub struct Game {
    pub title: Option<String>,
    pub engine: Option<String>,
}

pub fn read(project: &Path) -> Game {
    let text = fs::read_to_string(project.join("game.toml")).unwrap_or_default();
    let Ok(table) = text.parse::<toml::Table>() else { return Game::default() };
    let word = |key: &str| table.get(key)?.as_str().map(String::from).filter(|t| !t.is_empty());
    Game { title: word("title"), engine: word("engine") }
}

pub fn write_engine(project: &Path, version: &str) -> Result<()> {
    let file = project.join("game.toml");
    let text = fs::read_to_string(&file).at(&file)?;
    let Ok(mut doc) = text.parse::<DocumentMut>() else {
        return Err(Fail::new("bad_game").with("path", file.display()));
    };
    let Some(old) = doc.get("engine").and_then(|i| i.as_value()).cloned() else { return Ok(()) };
    let mut new = value(version);
    if let Some(v) = new.as_value_mut() {
        *v.decor_mut() = old.decor().clone();
    }
    doc["engine"] = new;
    files::write(&file, doc.to_string().as_bytes())
}

pub fn picture(project: &Path) -> Option<PathBuf> {
    let name = project.file_name()?;
    let shelf = project.parent().filter(|p| p.ends_with("games") || p.ends_with("examples")).and_then(Path::parent);
    let root = shelf.filter(|s| s.join("skald.toml").is_file()).unwrap_or(project);
    let taken = fs::read_dir(root.join("cache/editor").join(name).join("scenes")).into_iter().flatten().flatten();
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
        write("title = \"A\"\n");
        write_engine(&dir, "0.3.0").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "title = \"A\"\n");
        write("title = ");
        assert_eq!(write_engine(&dir, "0.3.0").unwrap_err().code, "bad_game");
        fs::remove_dir_all(dir).ok();
    }
}
