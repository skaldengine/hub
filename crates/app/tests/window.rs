use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use skald_hub_app::{Dialog, Page, Window, theme};
use skald_hub_core::{Command, Hub, Lang, projects, versions};
use skald_hub_trial::{Stage, Trick};
use std::time::{Duration, Instant};

type Test<'a> = Harness<'a, Window>;

fn open(s: &Stage, size: egui::Vec2) -> Test<'static> {
    let hub: Hub = Stage::hub_at(&s.hub.home, &s.server);
    let mut window = Window::new(hub);
    window.speak(Lang::En);
    let builder = Harness::builder().with_size(size).with_context_setup(theme::apply);
    let mut h = builder.build_ui_state(|ui, w: &mut Window| w.ui(ui), window);
    settle(&mut h);
    h
}

fn settle(h: &mut Test) {
    let started = Instant::now();
    let mut calm = 0;
    while calm < 6 {
        assert!(started.elapsed() < Duration::from_secs(60), "the window never comes to rest");
        h.step();
        calm = if h.state().idle() { calm + 1 } else { 0 };
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn click(h: &mut Test, name: &str) {
    h.get_by_label(name).click();
    settle(h);
}

#[test]
fn a_beginner_gets_from_nothing_to_an_open_project() {
    let s = Stage::with("beginner", &["v0.2.0", "v0.2.1"]);
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.get_by_label("Make your own games");
    assert!(h.query_by_label("New project").is_none());
    click(&mut h, "Install Skald 0.2.1");
    h.get_by_label("Skald 0.2.1 is installed.");
    click(&mut h, "New project");
    assert_eq!(h.state().page, Page::New);
    assert_eq!(h.state().form.name, "My game");
    h.get_by_role_and_label(Role::RadioButton, "Third person");
    click(&mut h, "Racing");
    h.get_by_role_and_label(Role::TextInput, "Name").focus();
    settle(&mut h);
    h.key_press(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().page, Page::Projects);
    h.get_by_label("Open");
    let all = projects::list(&s.hub);
    assert_eq!((all.len(), all[0].title.as_str(), all[0].version.as_deref()), (1, "my-game", Some("0.2.1")));
    assert_eq!(std::fs::read_to_string(all[0].path.join("kind.txt")).unwrap(), "racing");
    assert!(all[0].path.join("edited.txt").is_file());
}

#[test]
fn everything_important_works_with_the_keyboard() {
    let s = Stage::with("keyboard", &["v0.2.1"]);
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num2);
    settle(&mut h);
    assert_eq!(h.state().page, Page::Versions);
    let mut steps = 0;
    while !h.get_by_label("Install").is_focused() {
        h.key_press(Key::Tab);
        h.step();
        steps += 1;
        assert!(steps < 30, "Tab never reaches the button");
    }
    h.key_press(Key::Enter);
    settle(&mut h);
    assert_eq!(versions::installed(&s.hub).len(), 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    settle(&mut h);
    assert_eq!(h.state().page, Page::New);
    assert!(h.get_by_role_and_label(Role::TextInput, "Name").is_focused());
    h.key_press(Key::Escape);
    h.step();
    h.key_press(Key::Escape);
    h.step();
    h.key_press(Key::Escape);
    settle(&mut h);
    assert_eq!(h.state().page, Page::Projects);
}

#[test]
fn trouble_is_told_and_can_be_tried_again() {
    let mut s = Stage::new("trouble-window");
    let path = s.publish(skald_hub_trial::Release::engine("v0.2.1"));
    s.server.trick(&path, Trick::Spoil, 2);
    let mut h = open(&s, vec2(1080.0, 720.0));
    click(&mut h, "Install Skald 0.2.1");
    h.get_by_label_contains("arrived damaged twice");
    click(&mut h, "Try again");
    assert_eq!(versions::installed(&s.hub).len(), 1);
}

#[test]
fn removing_a_version_asks_first_and_names_the_projects() {
    let s = Stage::with("ask", &["v0.2.1"]);
    s.install("0.2.1");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.state_mut().page = Page::Versions;
    settle(&mut h);
    click(&mut h, "Remove this version");
    h.get_by_label("Remove Skald 0.2.1?");
    h.get_by_label_contains("The a");
    h.key_press(Key::Escape);
    settle(&mut h);
    assert!(h.query_by_label("Remove Skald 0.2.1?").is_none());
    assert_eq!(versions::installed(&s.hub).len(), 1);
    click(&mut h, "Remove this version");
    click(&mut h, "Remove");
    assert!(versions::installed(&s.hub).is_empty());
    h.state_mut().page = Page::Projects;
    settle(&mut h);
    h.get_by_label("Install 0.2.1 and open");
}

#[test]
fn changing_a_version_makes_a_backup() {
    let s = Stage::with("change-window", &["v0.2.0", "v0.2.1"]);
    s.install("0.2.0");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    s.install("0.2.1");
    let mut h = open(&s, vec2(1080.0, 720.0));
    let project = h.state().data.projects.as_ref().unwrap()[0].clone();
    assert_eq!(project.version.as_deref(), Some("0.2.0"));
    let dialog = Dialog::change(&project, &h.state().data);
    h.state_mut().dialog = Some(dialog);
    settle(&mut h);
    click(&mut h, "Back up and change");
    assert_eq!(projects::list(&s.hub)[0].version.as_deref(), Some("0.2.1"));
    assert_eq!(std::fs::read_dir(s.hub.backups()).unwrap().count(), 1);
}

#[test]
fn every_page_shows_in_both_languages_and_small() {
    let s = Stage::with("pages", &["v0.2.0", "v0.2.1", "nightly"]);
    s.install("0.2.0");
    s.install("nightly");
    for i in 0..8 {
        projects::add(&s.hub, &s.game(&format!("game{i}"), "")).unwrap();
    }
    std::fs::remove_dir_all(s.dir.join("games here/game3")).unwrap();
    for size in [vec2(820.0, 560.0), vec2(1500.0, 950.0)] {
        let mut h = open(&s, size);
        for (lang, title) in [(Lang::En, "Settings"), (Lang::De, "Einstellungen")] {
            h.state_mut().speak(lang);
            for page in [Page::Projects, Page::New, Page::Versions, Page::Pc, Page::Learn, Page::Settings] {
                h.state_mut().go(page);
                settle(&mut h);
                assert!(h.query_by_label("?").is_none(), "a text is missing on {page:?}");
                assert!(h.query_all_by_label(title).next().is_some());
            }
        }
    }
}

#[test]
fn nothing_is_cut_off_at_the_right_edge() {
    let s = Stage::with("edge", &["v0.2.1"]);
    let mut h = open(&s, vec2(820.0, 560.0));
    let nobody = skald_hub_core::card::judge(vec![], vec![], "test".into());
    h.state_mut().data.report = Some(Ok(nobody));
    for lang in [Lang::En, Lang::De] {
        h.state_mut().speak(lang);
        for page in [Page::Projects, Page::Versions, Page::Pc, Page::Learn, Page::Settings] {
            h.state_mut().go(page);
            settle(&mut h);
            for role in [Role::Link, Role::Button, Role::Label] {
                for node in h.query_all_by_role(role) {
                    let edge = node.rect().right();
                    assert!(edge < 790.0, "{page:?} {lang:?}: {edge} {node:?}");
                }
            }
        }
    }
}

#[test]
fn the_settings_say_that_the_hub_is_new_only_when_asked() {
    let s = Stage::with("asked", &["v0.2.1"]);
    let mut h = open(&s, vec2(1080.0, 1000.0));
    h.state_mut().go(Page::Settings);
    settle(&mut h);
    assert!(h.query_by_label("The Hub is up to date").is_none());
    let before = h.get_by_label("Look for updates").rect();
    click(&mut h, "Look for updates");
    h.get_by_label("The Hub is up to date");
    assert_eq!(h.get_by_label("Look for updates").rect(), before, "news must not move what somebody is about to click");
}

#[test]
fn a_missing_driver_is_told_on_the_first_page() {
    let s = Stage::with("driver", &["v0.2.1"]);
    let mut h = open(&s, vec2(1080.0, 720.0));
    let report = |names: Vec<String>| skald_hub_core::card::judge(vec![], names, "test".into());
    h.state_mut().data.report = Some(Ok(report(vec![])));
    settle(&mut h);
    h.get_by_label("No driver for the graphics card was found");
    h.get_by_label("NVIDIA");
    h.state_mut().data.report = Some(Ok(report(vec!["AMD Radeon RX 6600".into()])));
    settle(&mut h);
    h.get_by_label("Get the driver");
    click(&mut h, "More about this");
    assert_eq!(h.state().page, Page::Pc);
}

#[test]
fn without_a_network_the_window_says_so_and_goes_on() {
    let s = Stage::new("dark");
    let hub = Hub::at(s.hub.home.clone(), Some("http://127.0.0.1:9".into()));
    let mut window = Window::new(hub);
    window.speak(Lang::En);
    let builder = Harness::builder().with_size(vec2(1080.0, 720.0)).with_context_setup(theme::apply);
    let mut h = builder.build_ui_state(|ui, w: &mut Window| w.ui(ui), window);
    settle(&mut h);
    h.get_by_label_contains("The server cannot be reached");
    h.get_by_label("Try again");
    h.state_mut().start(&egui::Context::default(), Command::Projects);
}

#[test]
fn a_list_that_may_be_old_says_so() {
    let s = Stage::with("old-list", &["v0.2.1"]);
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    assert!(h.query_by_label_contains("GitHub cannot be reached").is_none());
    s.server.trick(skald_hub_trial::stage::RELEASES, Trick::Status(500), 99);
    h.key_press(Key::F5);
    settle(&mut h);
    h.get_by_label_contains("GitHub cannot be reached");
    h.get_by_label("Skald 0.2.1");
}

#[test]
fn every_text_that_the_code_asks_for_exists() {
    let mut files = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    files.push(files[0].join("../../core/src"));
    let mut found = 0;
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(std::fs::read_dir(path).unwrap().flatten().map(|f| f.path()));
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for word in text.split('"').skip(1).step_by(2) {
            let Some((group, rest)) = word.split_once('.') else { continue };
            let groups = ["app", "update", "welcome", "projects", "new", "versions", "remove", "use", "pc", "settings"];
            let plain = |t: &str| t.chars().all(|c| c.is_ascii_lowercase() || c == '_');
            if groups.contains(&group) && !rest.is_empty() && plain(rest) && rest != "json" {
                let key = skald_hub_core::text::find(Lang::De, word);
                assert!(key.is_some(), "{word} in {}", path.display());
                found += 1;
            }
        }
        for code in text.split("Fail::new(\"").skip(1).filter_map(|t| t.split('"').next()) {
            assert!(skald_hub_core::text::find(Lang::De, &format!("fail.{code}")).is_some(), "fail.{code}");
        }
    }
    assert!(found > 100, "{found}");
}
