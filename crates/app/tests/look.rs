mod help;

use egui::{Key, Role, Theme, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use help::{click, open, settle, with};
use skald_hub_app::{Dialog, Page};
use skald_hub_core::{
    Command, Hub, Lang, projects,
    settings::{self, Appearance, Settings},
    versions,
};
use skald_hub_trial::{
    Release, Stage,
    stage::{FOR_2D, FOR_3D, laptop},
};

#[test]
fn what_is_new_opens_inside_the_hub() {
    let s = Stage::with("news", &["v0.2.1"]);
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.state_mut().go(Page::Install);
    settle(&mut h);
    click(&mut h, "What is new");
    h.get_by_label("What is new in Skald 0.2.1");
    h.get_by_label("Games to try");
    h.get_by_label("First steps");
    h.key_press(Key::Escape);
    settle(&mut h);
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().page, Page::Install);
    click(&mut h, "What is new");
    click(&mut h, "Close");
    assert!(h.state().dialog.is_none());
    click(&mut h, "What is new");
    let all = h.query_all_by_label("Install");
    all.max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    settle(&mut h);
    assert!(h.state().dialog.is_none() && versions::installed(&s.hub).is_empty(), "the options come first");
    click(&mut h, "Install");
    assert_eq!((h.state().page, versions::installed(&s.hub).len()), (Page::Versions, 1));
    click(&mut h, "What is new");
    assert!(h.query_by_label("Install").is_none());
}

#[test]
fn without_a_network_the_notes_say_so() {
    let s = Stage::new("no-news");
    let hub = Hub::at(s.hub.home.clone(), Some("http://127.0.0.1:9".into()));
    let mut h = with(hub, vec2(1080.0, 720.0));
    h.state_mut().go(Page::Settings);
    h.state_mut().dialog = Some(Dialog::Notes("0.2.1".into()));
    settle(&mut h);
    h.get_by_label_contains("The server cannot be reached");
    h.get_by_label("Try again");
}

#[test]
fn light_and_dark_change_at_once_and_follow_the_system() {
    let s = Stage::with("light", &["v0.2.1"]);
    settings::write(&s.hub, &Settings { language: Some(Lang::En), ..settings::read(&s.hub) }).unwrap();
    let mut h = open(&s, vec2(1080.0, 720.0));
    h.state_mut().go(Page::Settings);
    settle(&mut h);
    for (name, theme, kept) in [("Light", Theme::Light, Appearance::Light), ("Dark", Theme::Dark, Appearance::Dark)] {
        click(&mut h, name);
        assert_eq!((h.ctx.theme(), settings::read(&s.hub).appearance), (theme, kept));
    }
    click(&mut h, "System");
    assert_eq!(settings::read(&s.hub).appearance, Appearance::System);
    for theme in [Theme::Light, Theme::Dark, Theme::Light] {
        h.input_mut().system_theme = Some(theme);
        settle(&mut h);
        assert_eq!(h.ctx.theme(), theme);
    }
}

#[test]
fn the_window_has_its_own_buttons_and_no_text_lies_under_them() {
    let s = Stage::with("bar", &["v0.2.1"]);
    let mut h = open(&s, vec2(860.0, 600.0));
    for name in ["Minimise", "Maximise", "Close the window"] {
        assert!(h.get_by_label(name).rect().bottom() < 36.0);
    }
    for page in [Page::Projects, Page::Versions, Page::Install, Page::Pc, Page::Settings] {
        h.state_mut().go(page);
        settle(&mut h);
        for role in [Role::Button, Role::Link, Role::Label] {
            for node in h.query_all_by_role(role).filter(|n| n.rect().left() > 230.0) {
                let r = node.rect();
                assert!(r.top() >= 36.0 || r.left() > 720.0, "{page:?}: {node:?}");
            }
        }
    }
    h.state_mut().own_bar = false;
    settle(&mut h);
    assert!(h.query_by_label("Close the window").is_none());
}

fn not_here(h: &help::Test) -> usize {
    let all = h.query_all_by_role(Role::RadioButton);
    all.filter(|n| n.accesskit_node().description().as_deref() == Some("Does not run on this PC")).count()
}

#[test]
fn a_weak_laptop_installs_creates_and_hears_what_helps() {
    let mut s = Stage::new("weak-window");
    s.publish(Release::on("v0.2.1", &laptop("1.3.267", &FOR_3D, &FOR_2D)));
    s.install("0.2.1");
    let mut h = open(&s, vec2(1080.0, 1000.0));
    h.get_by_label_contains("from version 0.3");
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    h.get_by_label_contains("does not run on this PC");
    h.state_mut().data.report = None;
    h.state_mut().go(Page::New);
    assert_eq!(h.state().form.kind, "thirdperson");
    h.state_mut().start(&egui::Context::default(), Command::Doctor);
    settle(&mut h);
    assert_eq!(not_here(&h), h.query_all_by_role(Role::RadioButton).count());
    click(&mut h, "Create only");
    h.get_by_label("My game is created");
    let made = projects::list(&s.hub).remove(0).path;
    assert_eq!(std::fs::read_to_string(made.join("kind.txt")).unwrap(), "platformer2d");
    assert!(!made.join("edited.txt").exists());
    s.publish(Release::on("v0.3.0", &laptop("1.3.267", &FOR_3D, &[])));
    h.state_mut().go(Page::Pc);
    h.key_press(Key::F5);
    settle(&mut h);
    h.get_by_label("Yes, with Skald 0.3.0.");
    click(&mut h, "Go to Versions");
    click(&mut h, "Install");
    h.state_mut().go(Page::Pc);
    settle(&mut h);
    h.get_by_label("Yes, for games in 2D.");
    h.state_mut().go(Page::New);
    settle(&mut h);
    assert_eq!(h.state().form.version.as_deref(), Some("0.3.0"));
    h.get_by_label("Create and open");
    assert!((1..h.query_all_by_role(Role::RadioButton).count()).contains(&not_here(&h)));
    h.state_mut().form.kind = "racing".into();
    settle(&mut h);
    h.get_by_label("Create only");
}
