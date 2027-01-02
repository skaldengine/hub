use skald_hub_core::{
    Hub, Job,
    card::{self, Runs, Verdict},
    engine::Engine,
    files, versions,
};
use skald_hub_trial::{
    Release, Running, Stage, Trick,
    stage::{FOR_2D, FOR_3D, RELEASES, laptop},
};
use std::{fs, time::Duration};

fn ids(hub: &Hub) -> Vec<String> {
    versions::installed(hub).into_iter().map(|v| v.id).collect()
}

fn job() -> Job {
    Job::default()
}

#[test]
fn versions_stand_side_by_side_and_the_newest_comes_first() {
    let mut s = Stage::with("side", &["v0.2.1", "v0.10.0", "v0.9.0", "nightly"]);
    s.publish(Release::of("v0.0.1", "skald-winterwacht.zip".into(), vec![]));
    let all = versions::list(&s.hub, true);
    let names: Vec<_> = all.available.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(names, ["0.10.0", "0.9.0", "0.2.1"]);
    for id in ["nightly", "0.2.1", "0.10.0"] {
        s.install(id);
    }
    assert_eq!(ids(&s.hub), ["0.10.0", "0.2.1", "nightly"]);
    assert_eq!(versions::of_choice(&s.hub, None).unwrap().id, "0.10.0");
    versions::remove(&s.hub, "0.10.0", &job()).unwrap();
    assert_eq!(ids(&s.hub), ["0.2.1", "nightly"]);
    assert_eq!(versions::remove(&s.hub, "0.10.0", &job()).unwrap_err().code, "not_installed");
}

#[test]
fn a_missing_nightly_is_no_trouble_and_a_new_one_replaces_the_old() {
    let mut s = Stage::with("nightly", &["v0.2.1"]);
    let all = versions::list(&s.hub, true);
    assert!(all.nightly.is_none() && all.fail.is_none());
    assert_eq!(versions::install(&s.hub, "nightly", &job()).unwrap_err().code, "no_nightly");

    s.publish(Release::engine("nightly"));
    let first = s.install("nightly");
    assert!(first.nightly && !versions::list(&s.hub, true).installed[0].newer);

    let r = Release::engine("nightly");
    let items = skald_hub_trial::stage::engine("skald/", &["second.txt"]);
    s.publish(Release { date: "2026-12-24T03:00:00Z", ..Release::of("nightly", r.name, items) });
    assert!(versions::list(&s.hub, true).installed[0].newer);
    let second = s.install("nightly");
    assert_eq!((second.date.as_str(), ids(&s.hub).len()), ("2026-12-24", 1));
    assert!(second.folder.join("second.txt").is_file() && second.sum != first.sum);
}

#[test]
fn a_running_version_is_neither_removed_nor_replaced() {
    let mut s = Stage::with("runs", &["nightly"]);
    let v = s.install("nightly");
    let running = Running::of(&v);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(versions::remove(&s.hub, "nightly", &job()).unwrap_err().code, "still_runs");
    let r = Release::engine("nightly");
    s.publish(Release::of("nightly", r.name, skald_hub_trial::stage::engine("skald/", &["new.txt"])));
    versions::list(&s.hub, true);
    assert_eq!(versions::install(&s.hub, "nightly", &job()).unwrap_err().code, "still_runs");
    assert!(versions::program(&v.folder).is_file());
    drop(running);
    assert!(s.install("nightly").folder.join("new.txt").is_file());
    versions::remove(&s.hub, "nightly", &job()).unwrap();
    assert!(ids(&s.hub).is_empty());
}

#[test]
fn a_half_version_is_never_offered() {
    let s = Stage::with("half", &["v0.2.1"]);
    let half = s.hub.versions().join("0.2.0");
    fs::create_dir_all(&half).unwrap();
    fs::write(versions::program(&half), "x").unwrap();
    fs::create_dir_all(s.hub.versions().join(".new-0.2.1/old")).unwrap();
    assert!(ids(&s.hub).is_empty());
    s.install("0.2.1");
    assert_eq!(ids(&s.hub), ["0.2.1"]);
    assert!(!s.hub.versions().join(".new-0.2.1").exists());
    fs::remove_file(versions::program(&s.hub.versions().join("0.2.1"))).unwrap();
    assert!(ids(&s.hub).is_empty());
    s.install("0.2.1");
    assert_eq!(ids(&s.hub), ["0.2.1"]);
}

#[test]
fn a_folder_that_somebody_deleted_is_simply_gone() {
    let s = Stage::with("deleted", &["v0.2.1"]);
    let v = s.install("0.2.1");
    fs::remove_dir_all(&v.folder).unwrap();
    assert!(ids(&s.hub).is_empty());
    assert_eq!(versions::remove(&s.hub, "0.2.1", &job()).unwrap_err().code, "not_installed");
    fs::remove_dir_all(&s.hub.home).unwrap();
    s.install("0.2.1");
}

#[test]
fn without_a_network_the_last_list_stays() {
    let s = Stage::with("offline", &["v0.2.1"]);
    assert!(versions::list(&s.hub, true).fail.is_none());
    s.server.trick(RELEASES, Trick::Status(500), 99);
    let all = versions::list(&s.hub, true);
    assert_eq!(all.fail.unwrap().code, "server_down");
    assert_eq!(all.available.len(), 1);
    let nobody = Hub::at(s.dir.join("other"), Some("http://127.0.0.1:9".into()));
    let all = versions::list(&nobody, false);
    assert_eq!((all.fail.unwrap().code, all.available.len()), ("offline", 0));
    assert_eq!(versions::install(&nobody, "latest", &job()).unwrap_err().code, "offline");
}

#[test]
fn an_unchanged_list_is_not_sent_again() {
    let s = Stage::with("etag", &["v0.2.1"]);
    versions::list(&s.hub, true);
    versions::list(&s.hub, false);
    assert_eq!(s.server.asked(RELEASES).len(), 1);
    assert_eq!(versions::list(&s.hub, true).available.len(), 1);
    s.server.put(RELEASES, "no json");
    let all = versions::list(&s.hub, true);
    assert_eq!((all.fail.unwrap().code, all.available.len()), ("bad_answer", 1));
}

#[test]
fn two_hubs_do_not_get_in_each_others_way() {
    let s = Stage::with("two", &["v0.2.1", "v0.2.0"]);
    let lock = files::lock(&s.hub.lock_file("version-0.2.1"), Duration::ZERO).unwrap();
    let other = Stage::hub_at(&s.hub.home, &s.server);
    assert_eq!(versions::install(&other, "0.2.1", &job()).unwrap_err().code, "other_hub");
    versions::install(&other, "0.2.0", &job()).unwrap();
    drop(lock);
    versions::install(&other, "0.2.1", &job()).unwrap();
}

#[test]
fn what_does_not_exist_for_this_system_says_so() {
    let mut s = Stage::new("system");
    s.publish(Release::of("v0.5.0", "skald-0.5.0-windows-aarch64.zip".into(), vec![]));
    assert_eq!(versions::install(&s.hub, "latest", &job()).unwrap_err().code, "nothing_for_system");
    assert_eq!(versions::install(&s.hub, "0.5.0", &job()).unwrap_err().code, "not_for_system");
    assert_eq!(versions::install(&s.hub, "0.6.0", &job()).unwrap_err().code, "no_such_version");
    assert!(versions::list(&s.hub, false).available[0].package.is_none());
}

#[test]
fn the_engine_answers_about_the_card() {
    let s = Stage::with("card", &["v0.2.1"]);
    let v = s.install("0.2.1");
    let r = card::report(&s.hub);
    assert_eq!((r.verdict, r.checked_by.as_str()), (Verdict::Solid, "skald 0.2.1"));
    assert_eq!(r.card.unwrap().name, "Test Card 9000");
    fs::write(v.folder.join("no-doctor"), "").unwrap();
    assert!(Engine::of(&v).doctor().unwrap_err().to_string().contains("no device"));
    assert!(card::report(&s.hub).checked_by.starts_with("skald-hub"));
}

#[test]
fn a_weak_laptop_gets_its_answer_for_every_version() {
    let mut s = Stage::new("weak");
    s.publish(Release::on("v0.2.1", &laptop("1.3.267", &FOR_3D, &FOR_2D)));
    s.install("0.2.1");
    let r = card::report(&s.hub);
    assert_eq!((r.verdict, r.flat, r.solid), (Verdict::Later, Runs::From { version: "0.3.0".into() }, Runs::Soon));
    s.publish(Release::on("v0.3.0", &laptop("1.3.267", &FOR_3D, &[])));
    versions::list(&s.hub, true);
    let r = card::report(&s.hub);
    assert_eq!((r.verdict, r.flat.to_install()), (Verdict::Later, Some("0.3.0")));
    s.install("0.3.0");
    let r = card::report(&s.hub);
    assert_eq!((r.verdict, r.checked_by.as_str()), (Verdict::Flat, "skald 0.3.0"));
    assert!(r.able("0.3.0").flat && !r.able("0.3.0").solid && !r.able("0.2.1").flat);
}

#[test]
fn new_rules_come_without_a_new_hub() {
    let mut s = Stage::new("rules");
    s.publish(Release::on("v0.2.1", &laptop("1.3.267", &FOR_3D, &FOR_2D)));
    s.install("0.2.1");
    s.server.put("/needs.toml", "<html>");
    assert_eq!(card::report(&s.hub).flat, Runs::From { version: "0.3.0".into() });
    let rules = "needs = [{ from = '0.2.0', flat = ['Vulkan 1.3'] }, { from = '0.2.5', flat = ['Vulkan 1.3'] }]";
    s.server.put("/needs.toml", rules);
    let r = card::report(&s.hub);
    let soon = Runs::From { version: "0.2.5".into() };
    assert_eq!((&r.flat, &r.solid), (&soon, &soon));
}

#[test]
fn the_notes_of_a_version_are_kept_for_the_time_without_a_network() {
    let s = Stage::with("notes", &["v0.2.1"]);
    assert!(versions::list(&s.hub, true).release("0.2.1").unwrap().text.as_ref().unwrap().contains("## Fixed"));
    s.server.trick(RELEASES, Trick::Status(500), 9);
    let old = versions::list(&s.hub, true);
    assert!(old.fail.is_some() && old.release("0.2.1").unwrap().text.is_some());
}
