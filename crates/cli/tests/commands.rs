use serde_json::Value;
use skald_hub_trial::Stage;
use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

fn call(s: &Stage, args: &[&str]) -> (bool, Value, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_skald-hub"));
    let c = c.env("SKALD_HUB_HOME", &s.hub.home).env("SKALD_HUB_SERVER", &s.server.url).args(args);
    let out = c.output().unwrap();
    let json = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    (out.status.success(), json, String::from_utf8(out.stderr).unwrap())
}

#[test]
fn an_agent_can_do_everything_without_a_window() {
    let s = Stage::with("cli", &["v0.2.0", "v0.2.1"]);
    let good = |args: &[&str]| {
        let (good, json, err) = call(&s, args);
        assert!(good, "{args:?}: {err}");
        json
    };
    let list = good(&["list"]);
    assert_eq!(list["available"][0]["id"], "0.2.1");
    assert!(list["nightly"].is_null() && list["installed"].as_array().unwrap().is_empty());
    assert_eq!(good(&["install"])["installed"]["id"], "0.2.1");
    good(&["install", "0.2.0"]);
    assert_eq!(good(&["kinds"])["kinds"][0]["name"], "thirdperson");
    let made = good(&["new", "mygame", "--title", "Mein Spiel", "--kind", "empty", "--version", "0.2.0"]);
    let path = made["created"]["path"].as_str().unwrap().to_string();
    assert!(Path::new(&path).join("game.toml").is_file());
    assert_eq!(good(&["projects"])["projects"][0]["version"], "0.2.0");
    assert_eq!(good(&["open", "mygame"])["opened"]["title"], "Mein Spiel");
    s.close(&skald_hub_core::versions::find(&s.hub, "0.2.0").unwrap());
    assert_eq!(good(&["use", "mygame", "0.2.1", "--dry"])["plan"]["to"], "0.2.1");
    assert_eq!(good(&["use", "mygame", "0.2.1"])["changed"]["before"], "0.2.0");
    assert_eq!(good(&["backup", "mygame"])["backup"]["files"], 4);
    assert_eq!(good(&["backups", "mygame"])["backups"].as_array().unwrap().len(), 2);
    assert_eq!(good(&["restore", "mygame"])["restored"]["project"]["version"], "0.2.1");
    assert_eq!(good(&["clean", "--dry"])["cleaned"]["versions"][0], "0.2.0");
    assert_eq!(good(&["doctor"])["3d"]["runs"], "yes");
    assert_eq!(good(&["update", "--check"])["current"], skald_hub_core::VERSION);
    assert_eq!(good(&["settings", "--language", "de"])["language"], "de");
    let both = good(&["settings", "--appearance", "light"]);
    assert_eq!((&both["appearance"], &both["language"]), (&"light".into(), &"de".into()));
    assert_eq!(good(&["forget", "mygame"])["forgotten"]["path"], path);
    assert_eq!(good(&["remove", "0.2.0"])["removed"]["id"], "0.2.0");
}

#[test]
fn an_agent_chooses_parts_and_folders_too() {
    let s = Stage::with_servers("cli-parts", &["v0.3.0", "v0.3.1"]);
    let good = |args: &[&str]| {
        let (good, json, err) = call(&s, args);
        assert!(good, "{args:?}: {err}");
        json
    };
    let (other, third) = (s.dir.join("other drive"), s.dir.join("third drive"));
    let (other, third) = (other.to_str().unwrap(), third.to_str().unwrap());
    let none = good(&["install", "0.3.0", "--parts", "none", "--in", other]);
    assert_eq!(none["installed"]["parts"].as_array().unwrap().len(), 0);
    assert!(Path::new(other).join("0.3.0").is_dir());
    let one = ["server-linux-x86_64"];
    assert_eq!(good(&["part", "0.3.0", one[0]])["parts"]["parts"][0], one[0]);
    assert_eq!(good(&["part", "0.3.0", one[0], "--remove"])["parts"]["parts"].as_array().unwrap().len(), 0);
    assert_eq!(good(&["repair", "0.3.0"])["repaired"]["again"], false);
    assert_eq!(good(&["move", "0.3.0", third])["moved"]["id"], "0.3.0");
    assert!(Path::new(third).join("0.3.0").is_dir() && !Path::new(other).join("0.3.0").exists());
    good(&["install", "0.3.1"]);
    assert_eq!(good(&["settings", "--version", "0.3.0"])["version"], "0.3.0");
    assert_eq!(good(&["new", "mygame"])["created"]["version"], "0.3.0");
    assert!(good(&["settings", "--version", "newest"])["version"].is_null());
    assert!(good(&["storage"])["storage"]["versions"].as_u64().unwrap() > 1_000_000);
    let (bad, _, err) = call(&s, &["part", "0.3.0", "sound"]);
    assert!(!bad && err.contains("server-linux-aarch64"), "{err}");
}

#[test]
fn whoever_reads_the_answer_does_not_wait_for_the_editor_to_close() {
    let s = Stage::with("cli-open", &["v0.2.1"]);
    for args in [["install", "0.2.1"].as_slice(), &["new", "mygame"]] {
        assert!(call(&s, args).0);
    }
    let started = Instant::now();
    let (good, json, err) = call(&s, &["open", "mygame"]);
    assert!(good && json["opened"]["title"] == "mygame", "{err}");
    let waited = started.elapsed();
    s.close(&skald_hub_core::versions::find(&s.hub, "0.2.1").unwrap());
    assert!(waited < Duration::from_secs(20), "the answer took {waited:?}, the editor stays for 30 s");
}

#[test]
fn an_error_is_one_line_and_the_program_ends_with_1() {
    let s = Stage::new("cli-error");
    let (good, json, err) = call(&s, &["open", "nothing"]);
    assert!(!good && json.is_null());
    assert!(err.starts_with("Error: There is no project 'nothing'") && err.lines().count() == 1, "{err}");
}

#[test]
fn the_computer_is_judged_without_an_engine_and_without_vulkan() {
    let s = Stage::new("cli-card");
    let (good, json, err) = call(&s, &["doctor"]);
    assert!(good, "{err}");
    eprintln!("{json:#}");
    assert!(json["verdict"].is_string() && json["checked_by"].as_str().unwrap().starts_with("skald-hub"));
}
