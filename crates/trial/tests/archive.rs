use skald_hub_core::{Fail, Job, SYSTEM, versions};
use skald_hub_trial::{Item, Release, Stage, stage::engine};
use std::fs;

fn install(s: &mut Stage, end: &str, items: Vec<Item>) -> Result<versions::Installed, Fail> {
    s.publish(Release::of("v0.4.0", format!("skald-0.4.0-{SYSTEM}.{end}"), items));
    versions::list(&s.hub, true);
    versions::install(&s.hub, "0.4.0", &Job::default())
}

fn with(name: &str) -> Vec<Item> {
    let mut all = engine("skald/", &[]);
    all.push(Item::File(name.into(), b"evil".to_vec()));
    all
}

#[test]
fn an_archive_never_writes_outside_of_its_folder() {
    let names = ["../evil.txt", "skald/../../evil.txt", "/evil.txt", "C:/evil.txt", "skald\\..\\..\\evil.txt", "a:b"];
    for end in ["zip", "tar.gz"] {
        let mut s = Stage::new(&format!("evil-{}", end.len()));
        for name in names.iter().chain(&["skald/con", "skald/end.", "skald/a//b"]) {
            let e = install(&mut s, end, with(name)).expect_err(name);
            assert_eq!(e.code, "unsafe_archive", "{end} {name}: {e}");
            assert!(versions::installed(&s.hub).is_empty());
            let left: Vec<_> = fs::read_dir(s.hub.versions()).into_iter().flatten().flatten().collect();
            assert!(left.is_empty(), "{end} {name}: {left:?}");
        }
        for place in [s.dir.join("evil.txt"), s.hub.home.join("evil.txt"), s.hub.versions().join("evil.txt")] {
            assert!(!place.exists(), "{}", place.display());
        }
    }
}

#[test]
fn an_archive_with_a_link_is_refused() {
    for end in ["zip", "tar.gz"] {
        let mut s = Stage::new(&format!("link-{}", end.len()));
        let mut items = vec![Item::Link("skald/out".into(), "../../..".into())];
        items.extend(engine("skald/", &[]));
        items.push(Item::File("skald/out/evil.txt".into(), b"evil".to_vec()));
        assert_eq!(install(&mut s, end, items).unwrap_err().code, "unsafe_archive", "{end}");
        assert!(!s.dir.join("evil.txt").exists());
    }
}

#[test]
fn both_kinds_of_archives_work_with_and_without_a_folder_around() {
    for end in ["zip", "tar.gz"] {
        for folder in ["skald-0.4.0/", ""] {
            let mut s = Stage::new(&format!("shape-{}-{}", end.len(), folder.len()));
            let v = install(&mut s, end, engine(folder, &[])).unwrap();
            assert!(v.folder.join("assets/noise.bin").is_file());
            versions::remove(&s.hub, "0.4.0", &Job::default()).unwrap();
        }
    }
}

#[test]
fn what_is_no_engine_is_not_installed() {
    let mut s = Stage::new("empty");
    let e = install(&mut s, "zip", vec![Item::File("readme.txt".into(), b"hello".to_vec())]).unwrap_err();
    assert_eq!(e.code, "no_engine_inside");
    let two = vec![Item::File("a/x".into(), vec![1]), Item::File("b/x".into(), vec![1])];
    assert_eq!(install(&mut s, "tar.gz", two).unwrap_err().code, "no_engine_inside");
    assert!(versions::installed(&s.hub).is_empty());
}

#[test]
fn a_file_that_is_no_archive_is_told() {
    for end in ["zip", "tar.gz"] {
        let mut s = Stage::new(&format!("noise-{}", end.len()));
        let name = format!("skald-0.4.0-{SYSTEM}.{end}");
        let path = s.publish(Release::of("v0.4.0", name.clone(), vec![]));
        let bytes = skald_hub_trial::stage::noise(50_000);
        let sum = skald_hub_trial::hex(&bytes);
        let r = Release {
            size: Some(bytes.len()),
            digest: Some(format!("sha256:{sum}")),
            list: None,
            ..Release::of("v0.4.0", name, vec![])
        };
        s.publish(r);
        s.server.put(&path, bytes);
        versions::list(&s.hub, true);
        let e = versions::install(&s.hub, "0.4.0", &Job::default()).unwrap_err();
        assert_eq!(e.code, "bad_archive", "{end}: {e}");
        assert_eq!(fs::read_dir(s.hub.downloads()).unwrap().count(), 0);
    }
}
