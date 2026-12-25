use skald_hub_core::{projects, settings, versions};
use skald_hub_trial::stage::{FOR_2D, FOR_3D, laptop};
use skald_hub_trial::{Release, Stage, Trick};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::Duration,
};

const LOOKS: [(&str, &str, &str); 4] =
    [("en", "dark", ""), ("de", "dark", ""), ("en", "light", "-light"), ("de", "light", "-light")];
const SMALL: &str = "820x560";

struct Demo {
    app: String,
    out: String,
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [app, out] = args.as_slice() else { panic!("demo <skald-hub-app> <folder for the pictures>") };
    fs::create_dir_all(out).unwrap();
    let demo = Demo { app: app.clone(), out: out.clone() };
    let place = env::temp_dir().join("Skald demo");
    fs::remove_dir_all(&place).ok();

    let first = stage(&place.join("first"));
    demo.take(&first, "welcome", &["--page", "projects"]);
    demo.take(&first, "welcome-small", &["--page", "projects", "--size", SMALL]);
    demo.take(&first, "versions-empty", &["--page", "versions"]);
    let host = first.server.url.len();
    let path = versions::list(&first.hub, false).available[0].package.clone().unwrap().url[host..].to_string();
    first.server.trick(&path, Trick::Slow(Duration::from_millis(400)), LOOKS.len());
    demo.take(&first, "installing", &["--page", "projects", "--also", "install 0.2.1", "--after", "4500"]);
    first.server.calm();
    first.install("0.2.1");
    demo.take(&first, "welcome-ready", &["--page", "projects"]);

    let mut full = stage(&place.join("full"));
    full.install("0.2.0");
    full.install("0.2.1");
    full.install("nightly");
    let home = settings::read(&full.hub).projects(&full.hub);
    for (name, kind, version) in [
        ("old-cave", "platformer2d", "0.2.0"),
        ("lantern-road", "thirdperson", "0.2.1"),
        ("kart-night", "racing", "0.2.1"),
        ("raven-tale", "firstperson", "nightly"),
    ] {
        project(&full, &home, name, kind, version);
    }
    for page in ["projects", "new", "versions", "pc", "settings"] {
        demo.take(&full, page, &["--page", page]);
        demo.take(&full, &format!("{page}-small"), &["--page", page, "--size", SMALL]);
    }
    demo.take(&full, "remove", &["--page", "versions", "--dialog", "remove"]);
    demo.take(&full, "notes", &["--page", "versions", "--dialog", "notes"]);
    demo.take(&full, "notes-small", &["--page", "versions", "--dialog", "notes", "--size", SMALL]);
    demo.take(&full, "change", &["--page", "projects", "--dialog", "use"]);
    demo.take(&full, "change-small", &["--page", "projects", "--dialog", "use", "--size", SMALL]);
    demo.take(&full, "news", &["--page", "projects", "--also", "backup kart-night"]);
    opening(&demo, &full);
    fs::remove_dir_all(projects::find(&full.hub, "old-cave").unwrap().path).unwrap();
    versions::remove(&full.hub, "0.2.0", &skald_hub_core::Job::default()).unwrap();
    let all = versions::list(&full.hub, true).available;
    let old = all.into_iter().find(|r| r.id == "0.2.0").and_then(|r| r.package).unwrap();
    full.server.trick(&old.url[full.server.url.len()..], Trick::Spoil, 99);
    demo.take(&full, "trouble", &["--page", "projects", "--also", "install 0.2.0"]);
    demo.take(&full, "trouble-small", &["--page", "projects", "--also", "install 0.2.0", "--size", SMALL]);
    full.server.url = "http://127.0.0.1:9".into();
    let file = full.hub.cache().join("releases.json");
    let mut kept: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    kept["asked"] = 1.into();
    fs::write(&file, kept.to_string()).unwrap();
    demo.take(&full, "offline", &["--page", "versions"]);
    weak(&demo, &place.join("weak"));
}

fn opening(demo: &Demo, s: &Stage) {
    let v = versions::find(&s.hub, "0.2.0").unwrap();
    let mark = |name: &str| v.folder.join(name);
    let open = ["--page", "projects", "--also", "open old-cave"];
    fs::write(mark("editor-waits"), "6").unwrap();
    demo.take(s, "starting", &[&open[..], &["--after", "2500"]].concat());
    fs::remove_file(mark("editor-waits")).unwrap();
    s.close(&v);
    fs::write(mark("editor-fails"), "0.5").unwrap();
    demo.take(s, "did-not-open", &open);
    demo.take(s, "did-not-open-small", &[&open[..], &["--size", SMALL]].concat());
    fs::remove_file(mark("editor-fails")).unwrap();
}

fn weak(demo: &Demo, dir: &Path) {
    let mut s = Stage::at(dir.into()).keep();
    s.publish(Release::on("v0.2.1", &laptop("1.3.267", &FOR_3D, &FOR_2D)));
    versions::list(&s.hub, true);
    s.install("0.2.1");
    demo.take(&s, "weak-welcome", &["--page", "projects"]);
    let home = s.dir.join("other games");
    for page in ["pc", "new", "versions"] {
        demo.take(&s, &format!("weak-{page}"), &["--page", page]);
        demo.take(&s, &format!("weak-{page}-small"), &["--page", page, "--size", SMALL]);
    }
    s.publish(Release::on("v0.3.0", &laptop("1.3.267", &FOR_3D, &[])));
    versions::list(&s.hub, true);
    demo.take(&s, "weak-offer-pc", &["--page", "pc"]);
    demo.take(&s, "weak-offer-welcome", &["--page", "projects"]);
    s.install("0.3.0");
    let two = [("old-cave", "platformer2d", "0.2.1"), ("small-cave", "platformer2d", "0.3.0")];
    for (name, kind, version) in two {
        project(&s, &home, name, kind, version);
    }
    demo.take(&s, "weak-2d-projects", &["--page", "projects"]);
    demo.take(&s, "weak-2d-projects-small", &["--page", "projects", "--size", SMALL]);
    for page in ["pc", "new", "versions"] {
        demo.take(&s, &format!("weak-2d-{page}"), &["--page", page]);
    }
}

fn stage(dir: &Path) -> Stage {
    let mut s = Stage::at(dir.into()).keep();
    s.publish(Release::engine("v0.2.0"));
    let filler = skald_hub_trial::stage::noise(40_000_000);
    let mut r = Release::engine("v0.2.1");
    let inside = format!("{}/assets/more.bin", r.name.trim_end_matches(".zip").trim_end_matches(".tar.gz"));
    r.items.push(skald_hub_trial::Item::File(inside, filler));
    s.publish(Release { date: "2026-12-24T10:00:00Z", ..Release::of("v0.2.1", r.name, r.items) });
    s.publish(Release { date: "2026-12-25T03:00:00Z", ..Release::engine("nightly") });
    versions::list(&s.hub, true);
    s
}

fn project(s: &Stage, home: &Path, name: &str, kind: &str, version: &str) {
    let new = projects::New {
        name: name.into(),
        kind: Some(kind.into()),
        folder: Some(home.into()),
        version: Some(version.into()),
    };
    let made = projects::create(&s.hub, &new, &skald_hub_core::Job::default()).unwrap();
    let title = name.replace('-', " ").split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>();
    fs::write(made.path.join("game.toml"), format!("title = \"{}\"\nstart = \"start\"\n", title.join(" "))).unwrap();
    let scenes = made.path.join("cache/editor").join(name).join("scenes");
    fs::create_dir_all(&scenes).unwrap();
    let kinds = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/kinds");
    let picture = fs::read(kinds.join(format!("{kind}.jpg"))).unwrap();
    fs::write(scenes.join("first.png"), picture).unwrap();
}

impl Demo {
    fn take(&self, s: &Stage, name: &str, args: &[&str]) {
        let alone = args.contains(&"--also");
        let mut open = vec![];
        for (lang, look, end) in LOOKS {
            let file = Path::new(&self.out).join(format!("{name}-{lang}{end}.png"));
            let mut c = Command::new(&self.app);
            c.env("SKALD_HUB_HOME", &s.hub.home).env("SKALD_HUB_SERVER", &s.server.url);
            c.args(["--lang", lang, "--look", look, "--shot"]).arg(&file).args(args);
            open.push((c.spawn().unwrap(), file));
            if alone {
                open.drain(..).for_each(saved);
            }
        }
        open.into_iter().for_each(saved);
    }
}

fn saved((mut app, file): (Child, PathBuf)) {
    let good = app.wait().unwrap().success() && file.is_file();
    println!("{} {}", if good { "good" } else { "BAD " }, file.display());
    assert!(good, "{}", file.display());
}
