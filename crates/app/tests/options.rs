mod help;

use egui::{Key, Role, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use help::{click, open, settle};
use skald_hub_app::Page;
use skald_hub_core::{
    Command, Lang,
    projects::{self, New},
    settings::{self, Settings},
    versions,
};
use skald_hub_trial::{Item, Release, Stage, stage::END};

fn ids(s: &Stage) -> Vec<String> {
    versions::installed(&s.hub).into_iter().map(|v| v.id).collect()
}

fn rows(h: &help::Test) -> Vec<String> {
    let all = h.query_all_by_role(Role::RadioButton).filter_map(|n| n.accesskit_node().label());
    all.filter(|n| n.starts_with("Skald ")).collect()
}

#[test]
fn whoever_installs_chooses_version_parts_and_folder() {
    let s = Stage::with_servers("order", &["v0.2.0", "v0.3.0", "v0.3.1", "nightly"]);
    let mut h = open(&s, vec2(1100.0, 900.0));
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    h.get_by_label("No version installed yet");
    click(&mut h, "Choose a version");
    assert_eq!(rows(&h), ["Skald 0.3.1", "Skald nightly", "Skald 0.3.0", "Skald 0.2.0"]);
    assert_eq!(h.state().order.version.as_deref(), Some("0.3.1"), "the newest is the first choice");
    click(&mut h, "Skald 0.3.0");
    click(&mut h, "Server for Linux");
    click(&mut h, "Server for Linux, ARM");
    let other = s.dir.join("other drive");
    h.state_mut().order.folder = Some(other.clone());
    click(&mut h, "Install");
    assert_eq!(h.state().page, Page::Versions);
    let v = versions::find(&s.hub, "0.3.0").unwrap();
    assert_eq!((v.folder, v.parts), (other.join("0.3.0"), vec!["server-windows-x86_64".to_string()]));
    click(&mut h, "Install a version");
    let wanted = &h.state().order;
    assert_eq!((wanted.parts.len(), &wanted.folder), (1, &None), "the parts are remembered, the folder is not");
    for _ in 0..2 {
        h.key_press(Key::Escape);
        h.step();
    }
    settle(&mut h);
    assert_eq!(h.state().page, Page::Versions);
    click(&mut h, "Options …");
    assert_eq!(h.state().order.version.as_deref(), Some("0.3.1"));
    click(&mut h, "Install");
    assert_eq!(ids(&s), ["0.3.1", "0.3.0"]);
    assert_eq!(versions::find(&s.hub, "0.3.1").unwrap().parts.len(), 1);
    click(&mut h, "Install a version");
    h.get_by_label_contains("You already have the newest version");
    click(&mut h, "Skald 0.3.0");
    h.get_by_label_contains("Is already installed, in ");
    click(&mut h, "Show it");
    assert_eq!(h.state().view.open.as_deref(), Some("0.3.0"));
}

#[test]
fn an_installed_version_opens_and_its_parts_come_and_go() {
    let s = Stage::with_servers("parts-window", &["v0.3.0"]);
    let v = s.install("0.3.0");
    let server = versions::parts::place(&v.folder, "server-linux-x86_64");
    projects::add(&s.hub, &s.game("a", "")).unwrap();
    let mut h = open(&s, vec2(1100.0, 900.0));
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    h.get_by_label_contains("for The a");
    click(&mut h, "Skald 0.3.0: Details");
    click(&mut h, "Remove Server for Linux");
    h.get_by_label("Server for Linux: removed from Skald 0.3.0");
    assert!(!server.exists());
    click(&mut h, "Load Server for Linux");
    h.get_by_label("Server for Linux: loaded for Skald 0.3.0");
    assert!(server.is_file());
    click(&mut h, "Skald 0.3.0: More");
    click(&mut h, "Check and repair");
    h.get_by_label_contains("Skald 0.3.0 is fine");
    std::fs::write(v.folder.join("assets/noise.bin"), "broken").unwrap();
    click(&mut h, "Skald 0.3.0: More");
    click(&mut h, "Check and repair");
    h.get_by_label("Skald 0.3.0 was loaded again and is fine now");
    assert_eq!(std::fs::metadata(v.folder.join("assets/noise.bin")).unwrap().len(), 1_000_000);
    click(&mut h, "Skald 0.3.0: Details");
    assert!(h.query_by_label("Remove Server for Linux").is_none());
}

#[test]
fn a_version_can_be_the_one_for_new_projects() {
    let s = Stage::with("usual-window", &["v0.3.0", "v0.3.1"]);
    s.install("0.3.0");
    s.install("0.3.1");
    settings::write(&s.hub, &Settings { language: Some(Lang::En), ..settings::read(&s.hub) }).unwrap();
    let mut h = open(&s, vec2(1100.0, 900.0));
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    click(&mut h, "Skald 0.3.0: More");
    click(&mut h, "Use for new projects");
    assert_eq!(settings::read(&s.hub).version.as_deref(), Some("0.3.0"));
    h.state_mut().go(Page::New);
    settle(&mut h);
    assert_eq!(h.state().form.version.as_deref(), Some("0.3.0"));
    h.state_mut().go(Page::Versions);
    settle(&mut h);
    click(&mut h, "Skald 0.3.0: More");
    click(&mut h, "Always use the newest");
    assert_eq!(settings::read(&s.hub).version, None);
}

#[test]
fn a_skald_of_your_own_stands_on_the_list_and_stays_untouched() {
    let s = Stage::with("own-window", &["v0.3.0"]);
    let v = s.install("0.3.0");
    let own = s.dir.join("built here");
    std::fs::rename(&v.folder, &own).unwrap();
    std::fs::remove_file(own.join("hub.json")).unwrap();
    std::fs::write(own.join("version.txt"), "0.9.0").unwrap();
    let mut h = open(&s, vec2(1100.0, 900.0));
    h.state_mut().go(Page::Versions);
    h.state_mut().start(&egui::Context::default(), Command::Link { folder: own.clone() });
    settle(&mut h);
    h.get_by_label("Skald 0.9.0 is on the list now");
    h.get_by_label("Own folder");
    click(&mut h, "Skald 0.9.0: More");
    assert!(h.query_by_label("Check and repair").is_none() && h.query_by_label("Remove …").is_none());
    click(&mut h, "Take off the list");
    assert!(ids(&s).is_empty() && versions::program(&own).is_file());
}

#[test]
fn an_old_nightly_is_updated_at_the_start_only_when_wanted() {
    let mut s = Stage::with("fresh-window", &["nightly"]);
    let sum = s.install("nightly").sum;
    let now = |s: &Stage| versions::find(&s.hub, "nightly").unwrap().sum;
    let mut new = Release::engine("nightly");
    let folder = new.name.trim_end_matches(&format!(".{END}")).to_string();
    new.items.push(Item::File(format!("{folder}/new.txt"), vec![1]));
    s.publish(Release::of("nightly", new.name, new.items));
    versions::list(&s.hub, true);
    drop(open(&s, vec2(1000.0, 700.0)));
    assert_eq!(now(&s), sum);
    settings::write(&s.hub, &Settings { fresh_nightly: true, ..settings::read(&s.hub) }).unwrap();
    drop(open(&s, vec2(1000.0, 700.0)));
    assert_ne!(now(&s), sum);
}

#[test]
fn projects_stand_as_tiles_or_rows_by_name_or_time() {
    let s = Stage::with("order-projects", &["v0.3.0"]);
    s.install("0.3.0");
    for name in ["bear", "crow", "ant"] {
        let new = New { name: name.into(), kind: Some("racing".into()), ..New::default() };
        projects::create(&s.hub, &new, &Default::default()).unwrap();
    }
    let mut h = open(&s, vec2(1200.0, 900.0));
    let places = |h: &help::Test| {
        let one = |n: &str| h.get_by_label(&format!("{n}: More")).rect().center();
        ["ant", "bear", "crow"].map(one)
    };
    let [ant, bear, crow] = places(&h);
    assert!(ant.y < crow.y && crow.y < bear.y, "the last one made stands first");
    click(&mut h, "Name");
    let [ant, bear, crow] = places(&h);
    assert!(ant.y < bear.y && bear.y < crow.y);
    click(&mut h, "Tiles");
    let [ant, bear, crow] = places(&h);
    assert!(ant.y == bear.y && ant.x < bear.x && bear.x < crow.x);
    let kept = settings::read(&s.hub);
    assert!(kept.tiles && kept.by_name);
}
