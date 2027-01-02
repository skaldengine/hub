use skald_hub_core::{Job, clean, clock, files, projects, versions};
use skald_hub_trial::{Running, Stage};
use std::{fs, path::Path, time::Duration};

fn read(folder: &Path, file: &str) -> String {
    fs::read_to_string(folder.join(file)).unwrap_or_default()
}

fn restore(s: &Stage, from: Option<&Path>) -> Result<projects::Restored, skald_hub_core::Fail> {
    projects::restore(&s.hub, "a", from, &Job::default())
}

#[test]
fn a_backup_brings_the_project_back_and_keeps_what_was_there() {
    let s = Stage::with("restore", &["v0.3.0", "v0.3.1"]);
    s.install("0.3.0");
    s.install("0.3.1");
    let a = s.game("a", "engine = \"0.3.0\"\n");
    projects::add(&s.hub, &a).unwrap();
    assert_eq!(restore(&s, None).unwrap_err().code, "no_backup");
    let change = projects::change(&s.hub, "a", "0.3.1", &Job::default()).unwrap();
    fs::write(a.join("scenes/first.toml"), "a = 2\n").unwrap();
    fs::write(a.join("scenes/later.toml"), "b = 1\n").unwrap();
    fs::write(a.join("cache/saves/slot1.json"), "{\"far\": 1}").unwrap();

    let all = projects::backups(&s.hub, "a").unwrap();
    assert_eq!((all.len(), all[0].version.as_deref()), (1, Some("0.3.0")));
    assert!(files::now() - all[0].made < 60);
    let name = all[0].file.file_name().unwrap();
    let r = restore(&s, Some(Path::new(name))).unwrap();
    assert_eq!((Some(r.from), r.project.version.as_deref()), (change.backup, Some("0.3.0")));
    assert_eq!((read(&a, "scenes/first.toml"), read(&a, "cache/saves/slot1.json")), ("a = 1\n".into(), "{}".into()));
    assert!(!a.join("scenes/later.toml").exists());
    assert!(a.join("dist/out.txt").is_file() && a.join("cache/editor/big.bin").is_file());

    let all = projects::backups(&s.hub, "a").unwrap();
    assert_eq!((all.len(), all[0].version.as_deref()), (2, Some("0.3.1")));
    restore(&s, r.before.as_deref()).unwrap();
    assert_eq!(read(&a, "scenes/later.toml"), "b = 1\n");
    assert_eq!(fs::read_dir(a.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn a_backup_brings_back_a_folder_that_is_gone_and_a_bad_one_changes_nothing() {
    let s = Stage::with("restore-gone", &["v0.3.0"]);
    s.install("0.3.0");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    let made = projects::back_up(&s.hub, "a", &Job::default()).unwrap();
    fs::remove_dir_all(&a).unwrap();
    let wish = a.to_string_lossy().into_owned();
    let r = projects::restore(&s.hub, &wish, None, &Job::default()).unwrap();
    assert!(r.before.is_none() && r.project.here && a.join("game.toml").is_file());

    let whole = fs::read(&made.file).unwrap();
    let middle = whole.len() / 3;
    let spoiled = [&whole[..middle], &[0; 40], &whole[middle + 40..]].concat();
    fs::write(&made.file, spoiled).unwrap();
    fs::write(a.join("scenes/first.toml"), "a = 3\n").unwrap();
    assert!(restore(&s, Some(&made.file)).is_err());
    assert_eq!(read(&a, "scenes/first.toml"), "a = 3\n");
    assert_eq!(fs::read_dir(a.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn a_project_of_the_same_name_elsewhere_has_its_own_backups() {
    let s = Stage::with("restore-twins", &["v0.3.0"]);
    s.install("0.3.0");
    let (a, twin) = (s.game("a", ""), s.dir.join("elsewhere/a"));
    fs::create_dir_all(&twin).unwrap();
    fs::copy(a.join("game.toml"), twin.join("game.toml")).unwrap();
    for folder in [&a, &twin] {
        projects::add(&s.hub, folder).unwrap();
        projects::back_up(&s.hub, &folder.to_string_lossy(), &Job::default()).unwrap();
    }
    for (folder, files) in [(&a, 3), (&twin, 1)] {
        let all = projects::backups(&s.hub, &folder.to_string_lossy()).unwrap();
        assert_eq!((all.len(), all[0].files), (1, files));
    }
}

#[test]
fn an_open_project_says_so_and_is_left_alone() {
    let s = Stage::with("restore-open", &["v0.3.0"]);
    let v = s.install("0.3.0");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    projects::back_up(&s.hub, "a", &Job::default()).unwrap();
    let running = Running::of(&v);
    let note = |process: u32, by: &str| {
        fs::write(a.join("cache/dev.json"), format!(r#"{{"pid": {process}, "by": "{by}", "game": "a"}}"#)).unwrap();
        projects::find(&s.hub, "a").unwrap().open
    };
    assert!(note(running.id(), "editor") && !note(running.id(), "dev") && !note(std::process::id(), "editor"));
    assert!(note(running.id(), "editor"));
    assert_eq!(restore(&s, None).unwrap_err().code, "is_open");
    assert_eq!(projects::open(&s.hub, "a", &Job::default()).unwrap_err().code, "already_open");
    drop(running);
    std::thread::sleep(Duration::from_millis(200));
    assert!(!projects::find(&s.hub, "a").unwrap().open);
    restore(&s, None).unwrap();
}

#[test]
fn a_change_of_version_can_be_looked_at_first() {
    let s = Stage::with("plan", &["v0.3.0", "v0.3.1"]);
    s.install("0.3.0");
    let new = s.install("0.3.1");
    let a = s.game("a", "engine = \"0.3.0\"\n");
    projects::add(&s.hub, &a).unwrap();
    let plan = |id: &str| projects::plan(&s.hub, "a", id).unwrap();
    assert!(plan("0.3.1").changes.is_empty());
    fs::write(new.folder.join("can-upgrade"), "").unwrap();
    assert_eq!(plan("0.3.1").changes, ["game.toml", "scenes/first.toml", "packages/parts"]);
    assert!(plan("0.3.0").changes.is_empty() && !a.join("upgraded.txt").exists());
    assert!(projects::backups(&s.hub, "a").unwrap().is_empty());
}

#[test]
fn cleaning_removes_only_what_nobody_needs() {
    let s = Stage::with("clean", &["v0.2.0", "v0.3.0", "v0.3.1", "v0.3.2"]);
    for id in ["0.2.0", "0.3.0", "0.3.1", "0.3.2"] {
        s.install(id);
    }
    projects::add(&s.hub, &s.game("a", "engine = \"0.3.0\"\n")).unwrap();
    fs::create_dir_all(s.hub.downloads()).unwrap();
    fs::write(s.hub.downloads().join("skald-0.3.3.zip.part"), "half").unwrap();
    let old = s.hub.downloads().join("skald-0.1.0.zip.part");
    fs::write(&old, "quarter").unwrap();
    let file = fs::File::options().write(true).open(&old).unwrap();
    file.set_modified(std::time::SystemTime::now() - Duration::from_secs(600)).unwrap();
    drop(file);
    let told = clean::clean(&s.hub, true, &Job::default()).unwrap();
    assert_eq!((told.versions.clone(), told.downloads), (vec!["0.3.1".to_string(), "0.2.0".into()], 7));
    assert!(told.size > 2_000_000 && versions::installed(&s.hub).len() == 4 && old.exists());
    let done = clean::clean(&s.hub, false, &Job::default()).unwrap();
    assert_eq!((done.versions, done.size), (told.versions, told.size));
    let left: Vec<_> = versions::installed(&s.hub).into_iter().map(|v| v.id).collect();
    assert_eq!(left, ["0.3.2", "0.3.0"]);
    assert!(!old.exists() && fs::read_dir(s.hub.downloads()).unwrap().count() == 1);
}

#[test]
fn a_new_project_has_the_name_that_was_typed_and_knows_its_template() {
    let s = Stage::with("title", &["v0.3.0"]);
    let v = s.install("0.3.0");
    let new = projects::New {
        name: "Uebung".into(),
        title: Some(" Größte Übung ".into()),
        kind: Some("racing".into()),
        ..Default::default()
    };
    let p = projects::create(&s.hub, &new, &Job::default()).unwrap();
    assert_eq!((p.title.as_str(), p.kind.as_deref(), p.open), ("Größte Übung", Some("racing"), false));
    assert_eq!(projects::find(&s.hub, "Uebung").unwrap(), p);
    assert_eq!(clock::days_between(p.opened, files::now(), clock::offset()), 0);
    assert!(projects::kinds(&s.hub, None).unwrap().iter().all(|k| !k.example));
    fs::write(v.folder.join("lists-kinds"), "").unwrap();
    let kinds = projects::kinds(&s.hub, None).unwrap();
    assert_eq!(kinds.iter().filter(|k| k.example).map(|k| k.name.as_str()).collect::<Vec<_>>(), ["newkind"]);
}
