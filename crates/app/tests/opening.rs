mod help;

use egui::vec2;
use egui_kittest::kittest::Queryable;
use help::{click, open, settle, with};
use skald_hub_core::{Hub, Job, editor::Eyes, projects, versions::Installed};
use skald_hub_trial::{
    Release, Stage,
    stage::{FOR_2D, FOR_3D, laptop},
};
use std::{
    fs,
    time::{Duration, Instant},
};

fn window(s: &Stage, window: fn(u32) -> Option<bool>) -> help::Test<'static> {
    let hub = Stage::hub_at(&s.hub.home, &s.server);
    let eyes = Eyes { window, ..hub.eyes };
    with(Hub { eyes, ..hub }, vec2(1080.0, 720.0))
}

fn one(name: &str, mark: &str, seconds: &str) -> (Stage, Installed) {
    let s = Stage::with(name, &["v0.2.1"]);
    let v = s.install("0.2.1");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    fs::write(v.folder.join(mark), seconds).unwrap();
    (s, v)
}

fn until(h: &mut help::Test, words: &str) {
    let started = Instant::now();
    while h.query_by_label_contains(words).is_none() {
        assert!(started.elapsed() < Duration::from_secs(20), "'{words}' never came");
        h.step();
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_start_that_fails_late_is_told_with_the_log_and_another_version() {
    let (s, v) = one("late", "editor-fails", "1.5");
    let mut h = window(&s, |_| Some(false));
    h.get_by_label("Skald 0.2.1");
    h.get_by_label("Open").click();
    until(&mut h, "Is starting …");
    assert!(h.query_by_label_contains("is open in the editor").is_none());
    settle(&mut h);
    h.get_by_label_contains("The a did not open. Skald 0.2.1 ended before its window was there (exit code 1)");
    h.get_by_label_contains("no graphics card for 3D");
    h.get_by_label("Show the log");
    let (top, end) =
        (h.get_by_label_contains("did not open").rect().top(), h.get_by_label("Show the log").rect().bottom());
    assert!(end - top < 200.0 && end < 720.0, "news takes only the room that it needs: {top} {end}");
    click(&mut h, "Change version …");
    h.get_by_label("Another version for The a");
    click(&mut h, "Cancel");
    fs::remove_file(v.folder.join("editor-fails")).unwrap();
}

#[test]
fn an_editor_that_falls_after_its_window_was_there_is_told_too() {
    let (s, _) = one("falls", "editor-crashes", "2");
    let mut h = window(&s, |_| Some(true));
    click(&mut h, "Open");
    h.get_by_label("The a is open in the editor");
    until(&mut h, "The editor with The a crashed (Skald 0.2.1");
    h.get_by_label("Show the log");
    assert!(h.query_by_label("The a is open in the editor").is_none());
}

#[test]
fn a_version_that_cannot_run_here_offers_the_one_that_can() {
    let mut s = Stage::new("misfit");
    s.publish(Release::on("v0.2.1", &laptop("1.3.267", &FOR_3D, &FOR_2D)));
    s.publish(Release::on("v0.3.0", &laptop("1.3.267", &FOR_3D, &[])));
    s.install("0.2.1");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    s.install("0.3.0");
    let new = projects::New { name: "b".into(), kind: Some("racing".into()), ..Default::default() };
    projects::create(&s.hub, &new, &Job::default()).unwrap();
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.get_by_label("Open anyway");
    click(&mut h, "Open with Skald 0.3.0");
    let edited = fs::read_to_string(a.join("edited.txt")).unwrap();
    assert!(edited.ends_with("0.3.0"), "{edited}");
    assert_eq!(projects::find(&s.hub, "a").unwrap().version.as_deref(), Some("0.3.0"));
    assert_eq!(fs::read_dir(s.hub.backups()).unwrap().count(), 1);
    h.get_by_label("Skald 0.3.0");
    assert!(h.query_by_label("Open with Skald 0.3.0").is_none());
}
