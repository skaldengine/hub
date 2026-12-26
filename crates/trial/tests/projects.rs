use skald_hub_core::{Fail, Job, projects, versions};
use skald_hub_trial::{Running, Stage};
use std::{fs, io::Read, path::Path, time::Duration};

fn new(s: &Stage, name: &str, kind: Option<&str>) -> Result<projects::Project, Fail> {
    let new = projects::New { name: name.into(), kind: kind.map(String::from), folder: None, version: None };
    projects::create(&s.hub, &new, &Job::default())
}

fn wish(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn waits(file: &Path) -> String {
    for _ in 0..200 {
        let text = fs::read_to_string(file).unwrap_or_default();
        if !text.is_empty() {
            return text;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("{} never came", file.display());
}

#[test]
fn a_new_project_remembers_its_version_and_opens_with_it() {
    let s = Stage::with("new", &["v0.2.0", "v0.2.1"]);
    assert_eq!(new(&s, "first", None).unwrap_err().code, "nothing_installed");
    s.install("0.2.0");
    let kinds = projects::kinds(&s.hub, None).unwrap();
    assert!(kinds.iter().any(|k| k.name == "platformer2d" && k.flat) && kinds.iter().any(|k| k.name == "newkind"));
    let p = new(&s, "first", Some("racing")).unwrap();
    assert_eq!((p.version.as_deref(), p.path.clone()), (Some("0.2.0"), s.hub.home.join("projects/first")));
    assert_eq!(fs::read_to_string(p.path.join("kind.txt")).unwrap(), "racing");
    s.install("0.2.1");
    projects::open(&s.hub, "first", &Job::default()).unwrap();
    assert!(waits(&p.path.join("edited.txt")).ends_with("0.2.0"));
    assert_eq!(new(&s, "first", None).unwrap_err().code, "exists");
    for bad in ["", "../x", "a b", "con", "ä", "-x", "a/b"] {
        assert_eq!(new(&s, bad, None).unwrap_err().code, "bad_name", "{bad}");
    }
    let e = new(&s, "second", Some("nonsense")).unwrap_err();
    assert_eq!(e.code, "engine_says");
    assert!(e.to_string().contains("there is no kind 'nonsense'") && !e.to_string().contains("line before"), "{e}");
}

#[test]
fn a_project_is_added_found_and_taken_off() {
    let s = Stage::with("list", &["v0.2.1"]);
    s.install("0.2.1");
    let (a, b) = (s.game("a", ""), s.game("b", "engine = \"0.3.0\"\n"));
    assert_eq!(projects::add(&s.hub, &s.dir).unwrap_err().code, "no_game");
    projects::add(&s.hub, &a).unwrap();
    projects::add(&s.hub, &b).unwrap();
    projects::add(&s.hub, &a.join(".")).unwrap();
    let all = projects::list(&s.hub);
    assert_eq!(all.len(), 2);
    let get = |n: &str| all.iter().find(|p| p.title == n).unwrap();
    assert_eq!((get("The a").version.as_deref(), get("The a").ready), (Some("0.2.1"), true));
    assert_eq!((get("The b").version.as_deref(), get("The b").ready), (Some("0.3.0"), false));
    assert_eq!(projects::open(&s.hub, "The b", &Job::default()).unwrap_err().code, "not_installed");
    projects::forget(&s.hub, "b").unwrap();
    assert!(b.join("game.toml").is_file());
    assert_eq!(projects::find(&s.hub, "The b").unwrap_err().code, "no_such_project");
}

#[test]
fn a_folder_that_is_gone_stays_on_the_list_and_says_so() {
    let s = Stage::with("gone", &["v0.2.1"]);
    s.install("0.2.1");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    fs::remove_dir_all(&a).unwrap();
    assert!(!projects::list(&s.hub)[0].here);
    let wish = wish(&a);
    assert_eq!(projects::open(&s.hub, &wish, &Job::default()).unwrap_err().code, "project_gone");
    assert_eq!(projects::change(&s.hub, &wish, "0.2.1", &Job::default()).unwrap_err().code, "project_gone");
    assert_eq!(projects::back_up(&s.hub, &wish, &Job::default()).unwrap_err().code, "project_gone");
    projects::forget(&s.hub, &wish).unwrap();
    assert!(projects::list(&s.hub).is_empty());
}

fn names(zip: &Path) -> Vec<String> {
    let mut z = zip::ZipArchive::new(fs::File::open(zip).unwrap()).unwrap();
    let mut all: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().into_owned()).collect();
    all.sort();
    all
}

#[test]
fn another_version_makes_a_backup_first() {
    let s = Stage::with("change", &["v0.3.0", "v0.3.1"]);
    let old = s.install("0.3.0");
    let a = s.game("a", "engine = \"0.3.0\" # mine\n");
    projects::add(&s.hub, &a).unwrap();
    let change = |id: &str| projects::change(&s.hub, "a", id, &Job::default());
    assert_eq!(change("0.3.1").unwrap_err().code, "not_installed");
    let new = s.install("0.3.1");

    let running = Running::of(&old);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(change("0.3.1").unwrap_err().code, "still_runs");
    drop(running);

    let c = change("0.3.1").unwrap();
    assert_eq!((c.before.as_deref(), c.project.version.as_deref(), c.converted), (Some("0.3.0"), Some("0.3.1"), false));
    let zip = c.backup.unwrap();
    assert_eq!(names(&zip), ["cache/saves/slot1.json", "game.toml", "scenes/first.toml"]);
    let mut text = String::new();
    let mut z = zip::ZipArchive::new(fs::File::open(&zip).unwrap()).unwrap();
    z.by_name("game.toml").unwrap().read_to_string(&mut text).unwrap();
    assert!(text.contains("engine = \"0.3.0\" # mine"));
    assert!(fs::read_to_string(a.join("game.toml")).unwrap().contains("engine = \"0.3.1\" # mine"));
    assert!(change("0.3.1").unwrap().backup.is_none());

    fs::write(old.folder.join("can-upgrade"), "").unwrap();
    assert!(change("0.3.0").unwrap().converted);
    assert_eq!(fs::read_to_string(a.join("upgraded.txt")).unwrap(), "--packages");

    fs::write(new.folder.join("can-upgrade"), "").unwrap();
    fs::write(new.folder.join("upgrade-fails"), "").unwrap();
    let e = change("0.3.1").unwrap_err();
    assert_eq!(e.code, "not_converted");
    assert!(e.to_string().contains("is too odd") && e.to_string().contains(".zip"), "{e}");
    assert_eq!(projects::find(&s.hub, "a").unwrap().version.as_deref(), Some("0.3.0"));
    assert_eq!(fs::read_dir(s.hub.backups()).unwrap().count(), 3);
}

#[test]
fn a_project_that_goes_back_to_an_older_version_is_as_it_was() {
    let s = Stage::with("back", &["v0.2.2", "v0.3.0"]);
    s.install("0.2.2");
    let new = s.install("0.3.0");
    fs::write(new.folder.join("can-upgrade"), "").unwrap();
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    projects::change(&s.hub, "a", "0.2.2", &Job::default()).unwrap();
    let change = |id: &str| projects::change(&s.hub, "a", id, &Job::default());
    assert!(change("0.3.0").unwrap().converted);
    assert!(a.join("upgraded.txt").is_file());
    let back = change("0.2.2").unwrap();
    assert!(back.converted && !a.join("upgraded.txt").exists());
    assert_eq!(back.project.version.as_deref(), Some("0.2.2"));

    change("0.3.0").unwrap();
    fs::write(new.folder.join("upgrade-fails"), "").unwrap();
    let e = change("0.2.2").unwrap_err();
    assert!(e.code == "not_converted" && e.to_string().contains("is too odd"), "{e}");
    assert_eq!(projects::find(&s.hub, "a").unwrap().version.as_deref(), Some("0.3.0"));

    fs::remove_file(new.folder.join("upgrade-fails")).unwrap();
    fs::remove_file(a.join("upgraded.txt")).unwrap();
    assert!(!change("0.2.2").unwrap().converted);
}

#[test]
fn a_backup_without_room_changes_nothing() {
    let mut s = Stage::with("backup-room", &["v0.2.0", "v0.2.1"]);
    s.install("0.2.0");
    s.install("0.2.1");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    projects::change(&s.hub, "a", "0.2.0", &Job::default()).unwrap();
    s.hub.free = |_| Ok(10);
    assert_eq!(projects::change(&s.hub, "a", "0.2.1", &Job::default()).unwrap_err().code, "no_room");
    assert_eq!(projects::find(&s.hub, "a").unwrap().version.as_deref(), Some("0.2.0"));
    assert_eq!(fs::read_dir(s.hub.backups()).unwrap().count(), 1);
}

#[test]
fn an_editor_that_closes_at_once_says_why() {
    let s = Stage::with("editor", &["v0.2.1"]);
    let v = s.install("0.2.1");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    fs::write(v.folder.join("editor-fails"), "").unwrap();
    let e = projects::open(&s.hub, "a", &Job::default()).unwrap_err();
    assert_eq!(e.code, "editor_ended");
    assert!(e.to_string().contains("no graphics card for 3D"), "{e}");
    fs::write(versions::program(&v.folder), "no program").unwrap();
    let code = projects::open(&s.hub, "a", &Job::default()).unwrap_err().code;
    assert!(["engine_dead", "editor_ended"].contains(&code), "{code}");
}

#[test]
fn a_broken_game_file_and_a_broken_list_do_not_stop_the_hub() {
    let s = Stage::with("broken", &["v0.2.0", "v0.2.1"]);
    s.install("0.2.1");
    let a = s.game("a", "");
    fs::write(a.join("game.toml"), "title = ").unwrap();
    projects::add(&s.hub, &a).unwrap();
    assert_eq!(projects::list(&s.hub)[0].title, "a");
    fs::write(s.hub.home.join("projects.json"), "[{").unwrap();
    assert!(projects::list(&s.hub).is_empty());
    assert!(s.hub.home.join("projects.broken.json").is_file());
    projects::add(&s.hub, &a).unwrap();
    assert_eq!(projects::list(&s.hub).len(), 1);
}
