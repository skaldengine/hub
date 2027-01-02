mod help;

use egui::{Key, Role, vec2};
use egui_kittest::kittest::Queryable;
use help::{click, open, settle};
use skald_hub_app::{Dialog, Page};
use skald_hub_core::{Job, projects, versions};
use skald_hub_trial::Stage;
use std::fs;

#[test]
fn another_version_shows_first_which_files_change() {
    let s = Stage::with("preview-window", &["v0.3.0", "v0.3.1"]);
    s.install("0.3.0");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    let new = s.install("0.3.1");
    fs::write(new.folder.join("can-upgrade"), "").unwrap();
    let mut h = open(&s, vec2(1100.0, 800.0));
    click(&mut h, "Skald 0.3.1 is newer. Have a look");
    h.get_by_label("Another version for The a");
    h.get_by_label("These 3 files change:");
    h.get_by_label("scenes/first.toml");
    assert_eq!(projects::list(&s.hub)[0].version.as_deref(), Some("0.3.0"));
    assert!(!s.hub.backups().exists() || fs::read_dir(s.hub.backups()).unwrap().count() == 0);
    click(&mut h, "Back up and change");
    assert!(h.state().dialog.is_none());
    assert_eq!(projects::list(&s.hub)[0].version.as_deref(), Some("0.3.1"));
    assert!(h.query_by_label("Skald 0.3.1 is newer. Have a look").is_none());
}

#[test]
fn a_backup_comes_back_from_the_menu_of_the_project() {
    let s = Stage::with("restore-window", &["v0.3.0"]);
    s.install("0.3.0");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    projects::back_up(&s.hub, "a", &Job::default()).unwrap();
    let scene = a.join("scenes/first.toml");
    let before = fs::read(&scene).unwrap();
    fs::write(&scene, "a = 2\n").unwrap();
    let mut h = open(&s, vec2(1100.0, 800.0));
    click(&mut h, "The a: More");
    click(&mut h, "Backups …");
    h.get_by_label("Backups of The a");
    h.get_by_label_contains("Today, ");
    click(&mut h, "Bring back");
    h.get_by_label("Bring back The a?");
    h.key_press(Key::Escape);
    settle(&mut h);
    assert_eq!(fs::read(&scene).unwrap(), b"a = 2\n");
    click(&mut h, "The a: More");
    click(&mut h, "Backups …");
    click(&mut h, "Bring back");
    h.get_by_role_and_label(Role::Button, "Bring back").click();
    settle(&mut h);
    h.get_by_label("The a is back");
    assert_eq!(fs::read(&scene).unwrap(), before);
    click(&mut h, "The a: More");
    click(&mut h, "Backups …");
    assert_eq!(h.query_all_by_label("Bring back").count(), 2, "what was there is a backup now");
    click(&mut h, "Make a backup");
    assert_eq!(h.query_all_by_label("Bring back").count(), 3);
    h.key_press(Key::Escape);
    settle(&mut h);
    assert!(h.state().dialog.is_none());
}

#[test]
fn versions_that_nobody_uses_go_after_a_question() {
    let s = Stage::with("clean-window", &["v0.2.0", "v0.2.1", "v0.3.0"]);
    s.install("0.2.1");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    s.install("0.2.0");
    s.install("0.3.0");
    let mut h = open(&s, vec2(1100.0, 1000.0));
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    h.get_by_label_contains("No project needs 0.2.0.");
    click(&mut h, "Clean up …");
    assert!(matches!(&h.state().dialog, Some(Dialog::Clean(all)) if all.len() == 1));
    click(&mut h, "Remove");
    let left: Vec<String> = versions::installed(&s.hub).into_iter().map(|v| v.id).collect();
    assert_eq!(left, ["0.3.0", "0.2.1"]);
    assert!(h.query_by_label("Clean up …").is_none());
}
