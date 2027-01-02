use skald_hub_core::{
    Change, Command, Hub, Job, clean, projects, run, settings, storage,
    terminal::{self, path_with},
    versions::{self, Order, parts},
};
use skald_hub_trial::{Release, Running, Stage, Trick};
use std::{fs, path::Path, time::Duration};

const LINUX: &str = "server-linux-x86_64";
const WINDOWS: &str = "server-windows-x86_64";

fn job() -> Job {
    Job::default()
}

fn order(version: &str) -> Order {
    Order { version: version.into(), ..Order::default() }
}

fn ids(hub: &Hub) -> Vec<String> {
    versions::installed(hub).into_iter().map(|v| v.id).collect()
}

fn new_file(program: &str) -> String {
    format!("{}/new.txt", program.rsplit_once('/').unwrap().0)
}

fn names(all: &[&str]) -> Option<Vec<String>> {
    Some(all.iter().map(ToString::to_string).collect())
}

#[test]
fn servers_stay_away_and_come_later_one_by_one() {
    let s = Stage::with_servers("parts", &["v0.3.1"]);
    let known = versions::list(&s.hub, true).available.remove(0);
    assert_eq!(known.parts.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), parts::PARTS);
    let all = s.install("0.3.1");
    assert_eq!(all.parts, parts::PARTS);
    versions::remove(&s.hub, "0.3.1", &job()).unwrap();

    let small = versions::install_with(&s.hub, &Order { parts: names(&[WINDOWS]), ..order("0.3.1") }, &job()).unwrap();
    assert_eq!(small.parts, [WINDOWS]);
    assert!(small.size < all.size);
    let with = parts::change(&s.hub, "0.3.1", LINUX, false, &job()).unwrap();
    assert_eq!(with.parts, [LINUX, WINDOWS]);
    let name = parts::file(LINUX);
    assert_eq!(fs::read(with.folder.join("player").join(&name)).unwrap(), b"server-linux-x86_64 of v0.3.1".repeat(900));
    assert!(with.size > small.size && !versions::repair(&s.hub, "0.3.1", &job()).unwrap().again);
    let without = parts::change(&s.hub, "0.3.1", WINDOWS, true, &job()).unwrap();
    assert_eq!((without.parts, ids(&s.hub).len()), (vec![LINUX.to_string()], 1));
    assert!(!versions::repair(&s.hub, "0.3.1", &job()).unwrap().again);
    assert_eq!(parts::change(&s.hub, "0.3.1", "server-mars", false, &job()).unwrap_err().code, "no_such_part");
    assert_eq!(fs::read_dir(s.hub.downloads()).unwrap().count(), 0);
}

#[test]
fn a_part_that_arrives_damaged_is_not_taken() {
    let s = Stage::with_servers("bad-part", &["v0.3.1"]);
    versions::install_with(&s.hub, &Order { parts: names(&[]), ..order("0.3.1") }, &job()).unwrap();
    s.server.trick(&format!("/dl/v0.3.1/{}", parts::file(LINUX)), Trick::Spoil, 9);
    assert_eq!(parts::change(&s.hub, "0.3.1", LINUX, false, &job()).unwrap_err().code, "spoiled");
    assert!(versions::find(&s.hub, "0.3.1").unwrap().parts.is_empty());
}

#[test]
fn a_new_nightly_keeps_its_place_and_its_parts() {
    let mut s = Stage::with_servers("nightly-parts", &["nightly"]);
    let place = s.dir.join("other drive");
    let wish = Order { parts: names(&[LINUX]), folder: Some(place.clone()), ..order("nightly") };
    versions::install_with(&s.hub, &wish, &job()).unwrap();
    let mut r = Release::with_servers("nightly");
    r.items.push(skald_hub_trial::Item::File(new_file(r.items[0].name()), b"x".to_vec()));
    let servers = r.servers.clone();
    s.publish(Release { servers, ..Release::of("nightly", r.name, r.items) });
    versions::list(&s.hub, true);
    assert_eq!(parts::change(&s.hub, "nightly", WINDOWS, false, &job()).unwrap_err().code, "old_nightly");
    let new = s.install("nightly");
    assert_eq!((new.folder, new.parts), (place.join("nightly"), vec![LINUX.to_string()]));
    assert!(!versions::list(&s.hub, false).installed[0].newer);
}

#[test]
fn a_version_lives_where_somebody_wants_it_and_can_move() {
    let s = Stage::with_servers("places", &["v0.3.0", "v0.3.1"]);
    let (one, two) = (s.dir.join("one"), s.dir.join("two"));
    let v = versions::install_with(&s.hub, &Order { folder: Some(one.clone()), ..order("0.3.1") }, &job()).unwrap();
    assert_eq!(v.folder, one.join("0.3.1"));
    s.install("0.3.0");
    assert_eq!(ids(&s.hub), ["0.3.1", "0.3.0"]);
    let running = Running::of(&v);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(versions::shift(&s.hub, "0.3.1", &two, &job()).unwrap_err().code, "still_runs");
    drop(running);
    let moved = versions::shift(&s.hub, "0.3.1", &two, &job()).unwrap();
    assert_eq!((moved.folder.clone(), ids(&s.hub).len()), (two.join("0.3.1"), 2));
    assert!(!v.folder.exists() && moved.parts.len() == 3);
    let wrong = versions::shift(&s.hub, "0.3.1", &moved.folder, &job()).unwrap_err();
    assert_eq!(wrong.code, "inside_itself");
    fs::create_dir_all(one.join("0.3.1")).unwrap();
    assert_eq!(versions::shift(&s.hub, "0.3.1", &one, &job()).unwrap_err().code, "exists");
    fs::rename(&two, s.dir.join("unplugged")).unwrap();
    let all = versions::list(&s.hub, false);
    assert_eq!((all.installed.len(), all.away), (1, vec![two.clone()]));
    fs::rename(s.dir.join("unplugged"), &two).unwrap();
    assert_eq!(ids(&s.hub).len(), 2);
    versions::remove(&s.hub, "0.3.1", &job()).unwrap();
    assert!(!two.join("0.3.1").exists() && versions::list(&s.hub, false).away.is_empty());
    run(&s.hub, &Command::Settings(Change { versions: Some(two.clone()), ..Change::default() }), &job()).unwrap();
    assert_eq!(s.install("0.3.1").folder, two.join("0.3.1"));
}

#[test]
fn a_damaged_version_is_found_and_made_whole() {
    let s = Stage::with_servers("repair", &["v0.3.1"]);
    let v = versions::install_with(&s.hub, &Order { parts: names(&[LINUX]), ..order("0.3.1") }, &job()).unwrap();
    let good = versions::repair(&s.hub, "0.3.1", &job()).unwrap();
    assert!(good.files > 3 && good.wrong.is_empty() && !good.again);
    let file = v.folder.join("assets/noise.bin");
    let mut bytes = fs::read(&file).unwrap();
    bytes[500] ^= 1;
    fs::write(&file, &bytes).unwrap();
    fs::remove_file(v.folder.join("COMMIT.txt")).unwrap();
    let r = versions::repair(&s.hub, "0.3.1", &job()).unwrap();
    assert_eq!((r.wrong, r.again), (vec!["COMMIT.txt".to_string(), "assets/noise.bin".into()], true));
    assert_eq!(r.version.parts, [LINUX]);
    assert_ne!(fs::read(&file).unwrap(), bytes);
    fs::remove_file(v.folder.join("hub-files.json")).unwrap();
    assert!(
        versions::repair(&s.hub, "0.3.1", &job()).unwrap().again,
        "older versions have no list and are loaded anew"
    );
    assert!(!versions::repair(&s.hub, "0.3.1", &job()).unwrap().again);
}

#[test]
fn an_own_build_is_used_and_never_deleted() {
    let s = Stage::with("linked", &["v0.3.1"]);
    let v = s.install("0.3.1");
    let own = s.dir.join("my build");
    fs::create_dir_all(&own).unwrap();
    assert_eq!(versions::link(&s.hub, &own).unwrap_err().code, "no_engine_there");
    fs::copy(versions::program(&v.folder), versions::program(&own)).unwrap();
    fs::write(own.join("version.txt"), "0.3.1").unwrap();
    assert_eq!(versions::link(&s.hub, &own).unwrap_err().code, "version_there");
    fs::write(own.join("version.txt"), "0.4.0").unwrap();
    assert_eq!(versions::link(&s.hub, &own).unwrap().versions, ["0.4.0"]);
    let all = versions::installed(&s.hub);
    assert!(all[0].linked && all[0].id == "0.4.0" && all[0].folder == own);
    assert_eq!(versions::of_choice(&s.hub, None).unwrap().id, "0.3.1", "an own build is taken only when wanted");
    let used = clean::unused(&all, &[]);
    assert!(used.is_empty(), "the newest of the Hub and the own build both stay: {used:?}");
    for code in [
        versions::repair(&s.hub, "0.4.0", &job()).unwrap_err().code,
        versions::shift(&s.hub, "0.4.0", &s.dir.join("x"), &job()).unwrap_err().code,
        parts::change(&s.hub, "0.4.0", LINUX, true, &job()).unwrap_err().code,
    ] {
        assert_eq!(code, "not_from_hub");
    }
    versions::remove(&s.hub, "0.4.0", &job()).unwrap();
    assert!(versions::program(&own).is_file());
    assert_eq!(ids(&s.hub), ["0.3.1"]);
    assert_eq!(versions::link(&s.hub, &s.hub.versions()).unwrap().versions, ["0.3.1"]);
    assert_eq!(ids(&s.hub), ["0.3.1"]);
}

#[test]
fn new_projects_take_the_version_of_choice() {
    let s = Stage::with("choice", &["v0.3.0", "v0.3.1"]);
    s.install("0.3.0");
    s.install("0.3.1");
    let set =
        |id: &str| run(&s.hub, &Command::Settings(Change { version: Some(id.into()), ..Change::default() }), &job());
    let make = |name: &str| {
        let new = projects::New { name: name.into(), ..Default::default() };
        projects::create(&s.hub, &new, &job()).unwrap().version.unwrap()
    };
    assert_eq!(make("a"), "0.3.1");
    set("0.3.0").unwrap();
    assert_eq!(make("b"), "0.3.0");
    assert_eq!(set("0.1.0").unwrap_err().code, "not_installed");
    versions::remove(&s.hub, "0.3.0", &job()).unwrap();
    assert_eq!(make("c"), "0.3.1", "a version that is gone is no choice");
    set("newest").unwrap();
    assert_eq!(settings::read(&s.hub).version, None);
}

#[test]
fn a_download_that_stopped_can_be_thrown_away() {
    let s = Stage::with("discard", &["v0.3.1"]);
    let url = versions::list(&s.hub, true).available[0].package.clone().unwrap().url;
    s.server.trick(&url[s.server.url.len()..], Trick::CutAt(5000), 99);
    assert!(versions::install(&s.hub, "0.3.1", &job()).is_err());
    let loaded = versions::list(&s.hub, false).available[0].downloaded;
    let seen = storage::look(&s.hub);
    assert!(loaded > 0 && seen.downloads == loaded && seen.versions == 0 && seen.free.is_some());
    assert_eq!(versions::discard(&s.hub, "0.3.1").unwrap(), loaded);
    assert_eq!(versions::list(&s.hub, false).available[0].downloaded, 0);
}

fn hidden(c: &mut std::process::Command) -> bool {
    let folder = c.get_current_dir().unwrap().to_path_buf();
    let path = c.get_envs().find(|e| e.0 == "PATH").and_then(|e| e.1).unwrap().to_owned();
    let first = std::env::split_paths(&path).next().unwrap();
    fs::write(folder.join("seen.txt"), first.to_string_lossy().as_bytes()).is_ok()
}

#[test]
fn a_terminal_opens_at_the_project_with_its_version_first() {
    let s = Stage::with("terminal", &["v0.3.0", "v0.3.1"]);
    let old = s.install("0.3.0");
    let a = s.game("a", "");
    projects::add(&s.hub, &a).unwrap();
    s.install("0.3.1");
    let hub = Hub { terminal: hidden, ..Stage::hub_at(&s.hub.home, &s.server) };
    let said = terminal::open(&hub, Some("a"), None).unwrap();
    assert_eq!((said.version.as_str(), said.folder.as_path()), ("0.3.0", a.as_path()));
    assert_eq!(Path::new(&fs::read_to_string(a.join("seen.txt")).unwrap()), old.folder);
    assert_eq!(terminal::open(&hub, Some("a"), Some("0.3.1")).unwrap().version, "0.3.1");
    let none = Hub { terminal: |_| false, ..Stage::hub_at(&s.hub.home, &s.server) };
    assert_eq!(terminal::open(&none, Some("a"), None).unwrap_err().code, "no_terminal");
    fs::write(old.folder.join("version.txt"), "0.3.0").unwrap();
    let shell = if cfg!(windows) { ["cmd", "/C"] } else { ["sh", "-c"] };
    let mut c = skald_hub_core::engine::quiet(std::process::Command::new(shell[0]));
    let out = c.args([shell[1], "skald --version"]).env("PATH", path_with(&old.folder)).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "skald 0.3.0");
}
