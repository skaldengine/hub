use skald_hub_core::{
    Fail, Hub, Job,
    editor::Eyes,
    projects::{self, New, Project},
    versions::Installed,
};
use skald_hub_trial::Stage;
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

const NEVER: fn(u32) -> Option<bool> = |_| Some(false);
const AT_ONCE: fn(u32) -> Option<bool> = |_| Some(true);

fn stage(name: &str, mark: &str, seconds: &str) -> (Stage, Installed) {
    let s = Stage::with(name, &["v0.2.1"]);
    let v = s.install("0.2.1");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    if !mark.is_empty() {
        fs::write(v.folder.join(mark), seconds).unwrap();
    }
    (s, v)
}

fn open(s: &Stage, window: fn(u32) -> Option<bool>, patience: u64) -> (Result<Project, Fail>, Job) {
    let eyes = Eyes { window, patience: Duration::from_millis(patience), ..s.hub.eyes };
    let hub = Hub { eyes, ..Stage::hub_at(&s.hub.home, &s.server) };
    let job = Job::default();
    (projects::open(&hub, "a", &job), job)
}

fn has(e: &Fail, name: &str) -> String {
    e.value(name).unwrap_or_else(|| panic!("{name} is missing in {e:?}")).to_string()
}

fn waits(file: &Path) -> String {
    let started = Instant::now();
    loop {
        match fs::read_to_string(file) {
            Ok(text) if !text.is_empty() => return text,
            _ => assert!(started.elapsed() < Duration::from_secs(20), "{} never came", file.display()),
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn an_editor_that_fails_after_six_seconds_is_still_told() {
    let (s, _) = stage("six", "editor-fails", "6");
    let started = Instant::now();
    let (answer, job) = open(&s, NEVER, 60_000);
    let e = answer.unwrap_err();
    assert!(started.elapsed() > Duration::from_secs(5));
    assert_eq!((e.code, has(&e, "code").as_str()), ("editor_ended", "1"));
    assert!(e.to_string().contains("no graphics card for 3D") && e.to_string().contains("The a"), "{e}");
    assert!(Path::new(&has(&e, "log")).is_file() && Path::new(&has(&e, "project")).is_dir());
    assert!(job.kept().is_none());
}

#[test]
fn an_editor_that_ends_well_but_never_had_a_window_did_not_open() {
    let (s, _) = stage("quits", "editor-quits", "0.5");
    let e = open(&s, NEVER, 60_000).0.unwrap_err();
    assert_eq!((e.code, has(&e, "code").as_str()), ("editor_ended", "0"));
}

#[test]
fn a_crash_is_called_a_crash() {
    let (s, _) = stage("crashes", "editor-crashes", "0.3");
    let e = open(&s, NEVER, 60_000).0.unwrap_err();
    assert_eq!(e.code, "editor_crashed");
    assert!(!cfg!(windows) || has(&e, "code") == "0xC0000005", "{e}");
}

#[test]
fn an_editor_that_falls_later_is_told_and_one_that_is_closed_is_not() {
    let (s, v) = stage("later", "editor-fails", "1.5");
    let (answer, job) = open(&s, AT_ONCE, 60_000);
    assert_eq!(answer.unwrap().title, "The a");
    let e = job.kept().unwrap().watch().unwrap();
    assert_eq!(e.code, "editor_ended_later");
    assert!(e.to_string().contains("no graphics card for 3D"), "{e}");

    fs::remove_file(v.folder.join("editor-fails")).unwrap();
    let (answer, job) = open(&s, AT_ONCE, 60_000);
    answer.unwrap();
    s.close(&v);
    assert!(job.kept().unwrap().watch().is_none());
}

#[test]
fn an_editor_without_a_window_for_too_long_is_told_and_watched_on() {
    let (s, v) = stage("slow", "", "");
    let (answer, job) = open(&s, NEVER, 400);
    assert_eq!(answer.unwrap_err().code, "editor_slow");
    let editor = job.kept().unwrap();
    s.close(&v);
    assert_eq!(editor.watch().unwrap().code, "editor_ended");
}

#[cfg(windows)]
#[test]
fn the_real_window_of_the_editor_is_found() {
    let (s, v) = stage("real", "editor-waits", "2");
    let started = Instant::now();
    let (answer, job) = open(&s, Eyes::default().window, 60_000);
    answer.unwrap();
    assert!(started.elapsed() > Duration::from_millis(1900), "it was called open before the window was there");
    s.close(&v);
    assert!(job.kept().unwrap().watch().is_none());
}

#[cfg(windows)]
#[test]
fn an_editor_that_shows_a_message_instead_of_its_window_is_told_at_once() {
    let (s, v) = stage("tells", "editor-tells", "0.5");
    let started = Instant::now();
    let e = open(&s, Eyes::default().window, 60_000).0.unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(20));
    assert_eq!(e.code, "editor_stopped");
    assert!(e.to_string().contains("no graphics card for 3D"), "{e}");
    s.close(&v);
}

#[test]
fn a_project_of_the_nightly_opens_with_the_nightly() {
    let s = Stage::with("mixed", &["v0.2.1", "nightly"]);
    s.install("0.2.1");
    let nightly = s.install("nightly");
    fs::write(nightly.folder.join("writes-engine"), "0.2.1").unwrap();
    let new = New { name: "a".into(), kind: None, folder: None, version: Some("nightly".into()) };
    let p = projects::create(&s.hub, &new, &Job::default()).unwrap();
    let game = p.path.join("game.toml");
    let text = || fs::read_to_string(&game).unwrap();
    assert_eq!(p.version.as_deref(), Some("nightly"));
    assert!(text().contains("engine = \"nightly\""), "{}", text());
    projects::open(&s.hub, "a", &Job::default()).unwrap();
    assert!(waits(&p.path.join("edited.txt")).ends_with("nightly"));
    s.close(&nightly);

    fs::write(&game, text().replace("nightly", "0.2.1")).unwrap();
    let file = s.hub.home.join("projects.json");
    fs::write(&file, fs::read_to_string(&file).unwrap().replace("nightly", "0.2.1")).unwrap();
    assert_eq!(projects::list(&s.hub)[0].version.as_deref(), Some("nightly"), "an older Hub had noted 0.2.1");
    let c = projects::change(&s.hub, "a", "0.2.1", &Job::default()).unwrap();
    assert_eq!((c.before.as_deref(), c.project.version.as_deref()), (Some("nightly"), Some("0.2.1")));
    assert!(!text().contains("engine"), "0.2.1 refuses a game with this key: {}", text());
}

#[test]
fn a_project_of_the_nightly_goes_to_0_2_2_without_the_key_it_refuses() {
    let s = Stage::with("patch", &["v0.2.2", "nightly"]);
    let (old, nightly) = (s.install("0.2.2"), s.install("nightly"));
    fs::write(nightly.folder.join("writes-engine"), "nightly").unwrap();
    let new = New { name: "a".into(), kind: None, folder: None, version: Some("nightly".into()) };
    let p = projects::create(&s.hub, &new, &Job::default()).unwrap();
    let game = p.path.join("game.toml");
    let text = || fs::read_to_string(&game).unwrap();
    let to_old = || projects::change(&s.hub, "a", "0.2.2", &Job::default()).unwrap();
    assert_eq!(to_old().project.version.as_deref(), Some("0.2.2"));
    assert!(!text().contains("engine"), "0.2.2 refuses a game with this key: {}", text());
    projects::open(&s.hub, "a", &Job::default()).unwrap();
    assert!(waits(&p.path.join("edited.txt")).ends_with("0.2.2"));
    s.close(&old);

    fs::write(&game, format!("engine = \"0.2.2\"\n{}", text())).unwrap();
    assert_eq!(projects::list(&s.hub)[0].version.as_deref(), Some("nightly"), "Hub 0.1.0 had written the key");
    assert_eq!(to_old().before.as_deref(), Some("nightly"));
    assert!(!text().contains("engine"), "{}", text());
}

#[test]
fn a_project_says_whether_it_is_in_2d() {
    let s = Stage::with("flat", &["v0.2.1"]);
    s.install("0.2.1");
    let make = |name: &str, kind: &str| {
        let new = New { name: name.into(), kind: Some(kind.into()), folder: None, version: None };
        projects::create(&s.hub, &new, &Job::default()).unwrap().flat
    };
    assert_eq!((make("a", "platformer2d"), make("b", "racing")), (Some(true), Some(false)));
    assert_eq!(projects::add(&s.hub, &s.game("c", "")).unwrap().flat, None);
}
