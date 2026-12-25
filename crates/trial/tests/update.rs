use skald_hub_core::{Job, SYSTEM, VERSION, update};
use skald_hub_trial::{Item, Stage, Trick, hex, pack};
use std::fs;

const LATEST: &str = "/repos/skaldengine/hub/releases/latest";

fn publish(s: &Stage, version: &str, bytes: Vec<u8>) -> String {
    let end = if cfg!(windows) { "-setup.exe" } else { ".tar.gz" };
    let name = format!("skald-hub-{version}-{SYSTEM}{end}");
    let sum = hex(&bytes);
    let size = bytes.len();
    let path = format!("/hub/{name}");
    let url = s.server.put(&path, bytes);
    let list = s.server.put("/hub/SHA256SUMS", format!("{sum} *{name}\n"));
    let text = format!(
        r#"{{"tag_name": "v{version}", "html_url": "https://example.org", "assets": [
            {{"name": "{name}", "size": {size}, "digest": "sha256:{sum}", "browser_download_url": "{url}"}},
            {{"name": "SHA256SUMS", "browser_download_url": "{list}"}}]}}"#
    );
    s.server.put(LATEST, text);
    path
}

#[test]
fn only_a_newer_hub_is_offered() {
    let s = Stage::new("hub-check");
    assert_eq!(update::check(&s.hub).unwrap().newest, None);
    publish(&s, VERSION, vec![1; 100]);
    assert_eq!(update::check(&s.hub).unwrap().newest, None);
    publish(&s, "9.0.0", vec![1; 100]);
    let found = update::check(&s.hub).unwrap();
    assert_eq!(found.newest.as_deref(), Some("9.0.0"));
    assert_eq!(found.package.unwrap().size, 100);
}

#[test]
fn a_spoiled_hub_is_not_started() {
    let s = Stage::new("hub-spoil");
    let path = publish(&s, "9.0.0", vec![1; 1000]);
    let package = update::check(&s.hub).unwrap().package.unwrap();
    s.server.trick(&path, Trick::Spoil, 9);
    assert_eq!(update::load(&s.hub, &package, &Job::default()).unwrap_err().code, "spoiled");
    s.server.calm();
    let file = update::load(&s.hub, &package, &Job::default()).unwrap();
    assert_eq!(fs::read(file).unwrap(), vec![1; 1000]);
}

#[test]
fn the_programs_are_replaced_together() {
    let s = Stage::new("hub-swap");
    let place = s.dir.join("hub");
    fs::create_dir_all(&place).unwrap();
    let names = ["skald-hub", "skald-hub-app"].map(|n| format!("{n}{}", std::env::consts::EXE_SUFFIX));
    names.iter().for_each(|n| fs::write(place.join(n), "old").unwrap());
    let make = |names: &[String]| {
        let items: Vec<_> = names.iter().map(|n| Item::Program(format!("skald-hub/{n}"), b"new".to_vec())).collect();
        let file = s.dir.join("hub.tar.gz");
        fs::write(&file, pack(&items, "hub.tar.gz")).unwrap();
        file
    };
    let swap = |f: &std::path::Path| update::Place(place.clone()).swap(&s.hub, f, &Job::default());
    assert_eq!(swap(&make(&names[..1])).unwrap_err().code, "bad_archive");
    assert_eq!(fs::read_to_string(place.join(&names[0])).unwrap(), "old");
    swap(&make(&names)).unwrap();
    names.iter().for_each(|n| assert_eq!(fs::read_to_string(place.join(n)).unwrap(), "new"));
    assert_eq!(fs::read_dir(&place).unwrap().count(), 2);
}
