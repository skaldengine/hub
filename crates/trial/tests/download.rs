use skald_hub_core::{Fail, Job, Stage as Step, fetch, versions};
use skald_hub_trial::{Release, Stage, Trick, stage::RELEASES};
use std::{fs, path::Path, time::Duration};

fn install(s: &Stage, id: &str) -> Result<versions::Installed, Fail> {
    versions::install(&s.hub, id, &Job::default())
}

fn left(folder: &Path) -> Vec<String> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    all.map(|f| f.file_name().to_string_lossy().into_owned()).collect()
}

fn one(name: &str) -> (Stage, String) {
    let mut s = Stage::new(name);
    let path = s.publish(Release::engine("v0.2.1"));
    (s, path)
}

#[test]
fn an_installed_version_is_whole_and_leaves_nothing_behind() {
    let (s, path) = one("whole");
    let v = install(&s, "latest").unwrap();
    assert_eq!((v.id.as_str(), v.about.as_str()), ("0.2.1", "Skald, commit 0123abc"));
    assert!(versions::program(&v.folder).is_file() && v.size > 1_000_000);
    assert_eq!(left(&s.hub.versions()), ["0.2.1"]);
    assert!(left(&s.hub.downloads()).is_empty());
    install(&s, "v0.2.1").unwrap();
    assert_eq!(s.server.asked(&path).len(), 1);
}

#[test]
fn a_cut_connection_goes_on_where_it_stopped() {
    let (s, path) = one("cut");
    s.server.trick(&path, Trick::CutAt(300_000), 2);
    install(&s, "0.2.1").unwrap();
    let asked = s.server.asked(&path);
    assert_eq!(asked.len(), 3);
    assert_eq!(asked[0], None);
    let start = |i: usize| asked[i].as_ref().unwrap()[6..].trim_end_matches('-').parse::<u64>().unwrap();
    assert!(start(1) > 0 && start(2) > start(1), "{asked:?}");
}

#[test]
fn a_lost_network_is_told_and_the_next_try_continues() {
    let (s, path) = one("lost");
    s.server.trick(&path, Trick::CutAt(100_000), 4);
    assert_eq!(install(&s, "0.2.1").unwrap_err().code, "offline");
    assert!(versions::installed(&s.hub).is_empty());
    let known = versions::list(&s.hub, false);
    let had = known.available[0].downloaded;
    assert!(had >= 100_000, "{had}");
    install(&s, "0.2.1").unwrap();
    assert_eq!(s.server.asked(&path).last().unwrap().as_deref(), Some(format!("bytes={had}-").as_str()));
}

#[test]
fn stopping_keeps_what_is_loaded() {
    let (s, path) = one("stop");
    s.server.trick(&path, Trick::Slow(Duration::from_millis(60)), 1);
    let job = Job::default();
    let answer = std::thread::scope(|t| {
        t.spawn(|| {
            let started = std::time::Instant::now();
            while started.elapsed() < Duration::from_secs(30) {
                let look = job.look();
                if look.stage == Step::Download && look.done > 200_000 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            job.stop();
        });
        versions::install(&s.hub, "0.2.1", &job)
    });
    assert_eq!(answer.unwrap_err().code, "stopped");
    assert!(versions::list(&s.hub, false).available[0].downloaded >= 200_000);
    install(&s, "0.2.1").unwrap();
    assert!(s.server.asked(&path)[1].is_some());
}

#[test]
fn a_server_without_ranges_or_with_wrong_ones_still_works() {
    for (name, trick) in [("ignores", Trick::IgnoreRange), ("wrong-range", Trick::WrongRange)] {
        let (s, path) = one(name);
        s.server.trick(&path, Trick::CutAt(200_000), 1);
        s.server.trick(&path, trick, 1);
        install(&s, "0.2.1").unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn a_spoiled_file_is_loaded_again_and_never_installed() {
    let (s, path) = one("spoil-once");
    s.server.trick(&path, Trick::Spoil, 1);
    install(&s, "0.2.1").unwrap();
    assert_eq!(s.server.asked(&path), [None, None]);

    let (s, path) = one("spoil");
    s.server.trick(&path, Trick::Spoil, 9);
    assert_eq!(install(&s, "0.2.1").unwrap_err().code, "spoiled");
    assert!(left(&s.hub.versions()).is_empty() && left(&s.hub.downloads()).is_empty());
}

#[test]
fn a_file_changed_on_the_disk_is_not_trusted() {
    let (s, path) = one("changed");
    let known = versions::list(&s.hub, true);
    let package = known.available[0].package.clone().unwrap();
    let file = skald_hub_core::releases::archive(&s.hub, &package);
    fs::create_dir_all(s.hub.downloads()).unwrap();
    fs::write(&file, vec![0; package.size as usize]).unwrap();
    install(&s, "0.2.1").unwrap();
    fs::remove_dir_all(s.hub.versions()).unwrap();
    fs::write(fetch::part(&file), vec![0; 5000]).unwrap();
    install(&s, "0.2.1").unwrap();
    assert_eq!(s.server.asked(&path), [None, Some("bytes=5000-".into()), None]);
}

#[test]
fn without_two_agreeing_checksums_nothing_is_loaded() {
    let wrong = "0".repeat(64);
    let mut s = Stage::new("sums");
    let mut try_with = |list: Option<String>, digest: Option<String>| {
        let r = Release { list, digest, ..Release::engine("v0.3.0") };
        let path = s.publish(r);
        versions::list(&s.hub, true);
        let answer = install(&s, "0.3.0").map(|_| "good").unwrap_or_else(|e| e.code);
        fs::remove_dir_all(s.hub.versions()).ok();
        fs::remove_dir_all(s.hub.downloads()).ok();
        (answer, s.server.asked(&path).len())
    };
    let good = Release::engine("v0.3.0");
    let (list, digest) = (good.list.clone(), good.digest.clone());
    let lie = Some(format!("{wrong} *{}\n", good.name));
    assert_eq!(try_with(lie.clone(), digest.clone()), ("sums_differ", 0));
    assert_eq!(try_with(Some("nothing about it\n".into()), None), ("no_sum", 0));
    assert_eq!(try_with(None, None), ("no_sum", 0));
    assert_eq!(try_with(list, None), ("good", 1));
    assert_eq!(try_with(None, digest), ("good", 2));
    assert_eq!(try_with(lie, None), ("spoiled", 4));
}

#[test]
fn a_server_in_trouble_gets_more_tries_and_a_refusal_does_not() {
    let (s, path) = one("trouble");
    s.server.trick(&path, Trick::Status(503), 2);
    install(&s, "0.2.1").unwrap();

    let (s, path) = one("refused");
    s.server.trick(&path, Trick::Status(403), 1);
    assert_eq!(install(&s, "0.2.1").unwrap_err().code, "server_says");
    assert_eq!(s.server.asked(&path).len(), 1);

    let (s, _) = one("many");
    s.server.trick(RELEASES, Trick::TooMany, 1);
    assert_eq!(install(&s, "0.2.1").unwrap_err().code, "too_many");
}

#[test]
fn a_file_that_moved_is_followed() {
    let (s, path) = one("moved");
    let bytes = Release::engine("v0.2.1");
    let real = s.server.put("/elsewhere", skald_hub_trial::pack(&bytes.items, &bytes.name));
    s.server.take(&path);
    s.server.lead(&path, &real);
    install(&s, "0.2.1").unwrap();
}

#[test]
fn too_little_room_is_told_before_anything_is_loaded() {
    let (mut s, path) = one("room");
    s.hub.free = |_| Ok(1_000_000);
    let e = install(&s, "0.2.1").unwrap_err();
    assert_eq!(e.code, "no_room");
    assert!(e.to_string().contains("1 MB are free"), "{e}");
    assert!(s.server.asked(&path).is_empty());
}

#[test]
fn a_disk_that_fills_up_is_told_and_leaves_no_half_version() {
    let Ok(disk) = std::env::var("SKALD_HUB_SMALL_DISK") else { return };
    let mut s = Stage::new("full");
    s.publish(Release::engine("v0.2.1"));
    let home = Path::new(&disk).join("home");
    s.hub = skald_hub_core::Hub { free: |_| Ok(u64::MAX), ..Stage::hub_at(&home, &s.server) };
    fs::create_dir_all(&home).unwrap();
    let filler = Path::new(&disk).join("filler");
    fs::write(&filler, vec![1; 1]).unwrap();
    let mut file = fs::OpenOptions::new().append(true).open(&filler).unwrap();
    while std::io::Write::write_all(&mut file, &[1; 65536]).is_ok() {}
    drop(file);
    let e = install(&s, "0.2.1").unwrap_err();
    assert_eq!(e.code, "disk_is_full", "{e}");
    let length = fs::metadata(&filler).unwrap().len();
    let size = versions::list(&s.hub, true).available[0].package.as_ref().unwrap().size;
    fs::OpenOptions::new().write(true).open(&filler).unwrap().set_len(length - size - 400_000).unwrap();
    let e = install(&s, "0.2.1").unwrap_err();
    assert_eq!(e.code, "disk_is_full", "{e}");
    assert!(versions::installed(&s.hub).is_empty() && left(&s.hub.versions()).is_empty());
    fs::remove_file(&filler).unwrap();
    install(&s, "0.2.1").unwrap();
    fs::remove_dir_all(home).unwrap();
}
