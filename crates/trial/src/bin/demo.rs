use skald_hub_core::{Job, fetch, projects, releases, settings, versions};
use skald_hub_trial::stage::{FOR_2D, FOR_3D, laptop};
use skald_hub_trial::{Release, Stage, Trick};
use std::{
    collections::VecDeque,
    env, fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};

const LOOKS: [(&str, &str, &str); 4] =
    [("en", "dark", ""), ("de", "dark", ""), ("en", "light", "-light"), ("de", "light", "-light")];
const SMALL: &str = "860x600";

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
    demo.pages(&first, "first-", &["versions", "install"]);
    let package = versions::list(&first.hub, false).available[0].package.clone().unwrap();
    let begun = fetch::part(&releases::archive(&first.hub, &package));
    fs::create_dir_all(begun.parent().unwrap()).unwrap();
    fs::write(&begun, vec![0; 9_000_000]).unwrap();
    versions::list(&first.hub, true);
    demo.take(&first, "install-begun", &["--page", "install", "--size", SMALL]);
    fs::remove_file(&begun).unwrap();
    let host = first.server.url.len();
    let path = versions::list(&first.hub, false).available[0].package.clone().unwrap().url[host..].to_string();
    first.server.trick(&path, Trick::Slow(Duration::from_millis(400)), LOOKS.len());
    demo.take(&first, "installing", &["--page", "projects", "--also", "install 0.2.1", "--after", "4500"]);
    first.server.trick(&path, Trick::Slow(Duration::from_millis(400)), LOOKS.len());
    let coming = ["--page", "versions", "--also", "install 0.2.1", "--after", "4500"];
    demo.take(&first, "installing-versions", &coming);
    first.server.calm();
    first.install("0.2.1");
    demo.take(&first, "welcome-ready", &["--page", "projects"]);

    let mut full = stage(&place.join("full"));
    for (tag, date) in [("v0.1.8", "2026-12-02T10:00:00Z"), ("v0.1.9", "2026-12-11T10:00:00Z")] {
        full.publish(Release { date, ..Release::engine(tag) });
    }
    versions::list(&full.hub, true);
    full.install("0.1.8");
    full.install("0.1.9");
    full.install("0.2.0");
    let newest = full.install("0.2.1");
    fs::write(newest.folder.join("can-upgrade"), "").unwrap();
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
    projects::back_up(&full.hub, "raven-tale", &Job::default()).unwrap();
    let own = place.join("My own Skald");
    fs::create_dir_all(&own).unwrap();
    fs::copy(versions::program(&newest.folder), versions::program(&own)).unwrap();
    versions::link(&full.hub, &own).unwrap();
    demo.pages(&full, "", &["projects", "new", "versions", "install", "pc", "settings"]);
    let dialogs: [(&str, &[&str]); 11] = [
        ("menu", &["--page", "versions", "--press", "1130x244"]),
        ("details", &["--page", "versions", "--dialog", "open"]),
        ("details-small", &["--page", "versions", "--dialog", "open", "--size", SMALL]),
        ("backups", &["--page", "projects", "--dialog", "backups"]),
        ("restore", &["--page", "projects", "--dialog", "restore"]),
        ("clean", &["--page", "versions", "--dialog", "clean"]),
        ("remove", &["--page", "versions", "--dialog", "remove"]),
        ("notes", &["--page", "versions", "--dialog", "notes"]),
        ("notes-small", &["--page", "versions", "--dialog", "notes", "--size", SMALL]),
        ("change", &["--page", "projects", "--dialog", "use"]),
        ("change-small", &["--page", "projects", "--dialog", "use", "--size", SMALL]),
    ];
    demo.all(&full, &dialogs.map(|(name, args)| (name.to_string(), args)));
    let kept = settings::read(&full.hub);
    settings::write(&full.hub, &settings::Settings { tiles: true, ..kept.clone() }).unwrap();
    demo.pages(&full, "tiles-", &["projects"]);
    settings::write(&full.hub, &kept).unwrap();
    demo.take(&full, "news", &["--page", "projects", "--also", "backup kart-night"]);
    opening(&demo, &full);
    fs::remove_dir_all(projects::find(&full.hub, "old-cave").unwrap().path).unwrap();
    versions::remove(&full.hub, "0.2.0", &Job::default()).unwrap();
    let all = versions::list(&full.hub, true).available;
    let old = all.into_iter().find(|r| r.id == "0.2.0").and_then(|r| r.package).unwrap();
    full.server.trick(&old.url[full.server.url.len()..], Trick::Spoil, 99);
    demo.take(&full, "trouble", &["--page", "projects", "--also", "install 0.2.0"]);
    demo.take(&full, "trouble-small", &["--page", "projects", "--also", "install 0.2.0", "--size", SMALL]);
    full.publish(Release::with_servers("v0.3.0"));
    versions::list(&full.hub, true);
    demo.pages(&full, "fresh-", &["versions"]);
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
    demo.pages(&s, "weak-", &["pc", "new", "versions"]);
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
    let mut r = Release::with_servers("v0.2.1");
    let inside = format!("{}/assets/more.bin", r.name.trim_end_matches(".zip").trim_end_matches(".tar.gz"));
    r.items.push(skald_hub_trial::Item::File(inside, filler));
    s.publish(Release { date: "2026-12-24T10:00:00Z", servers: r.servers, ..Release::of("v0.2.1", r.name, r.items) });
    s.publish(Release { date: "2026-12-25T03:00:00Z", ..Release::engine("nightly") });
    versions::list(&s.hub, true);
    s
}

fn project(s: &Stage, home: &Path, name: &str, kind: &str, version: &str) {
    let title = name.replace('-', " ").split(' ').map(|w| w[..1].to_uppercase() + &w[1..]).collect::<Vec<_>>();
    let new = projects::New {
        name: name.into(),
        kind: Some(kind.into()),
        folder: Some(home.into()),
        version: Some(version.into()),
        title: Some(title.join(" ")),
    };
    let made = projects::create(&s.hub, &new, &Job::default()).unwrap();
    let scenes = made.path.join("cache/editor").join(name).join("scenes");
    fs::create_dir_all(&scenes).unwrap();
    let kinds = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/kinds");
    let picture = fs::read(kinds.join(format!("{kind}.jpg"))).unwrap();
    fs::write(scenes.join("first.png"), picture).unwrap();
}

impl Demo {
    fn take(&self, s: &Stage, name: &str, args: &[&str]) {
        self.all(s, &[(name.into(), args)]);
    }
    fn all(&self, s: &Stage, pictures: &[(String, &[&str])]) {
        const TOGETHER: usize = 12;
        let mut open = VecDeque::new();
        for (name, args) in pictures {
            let most = if args.contains(&"--also") { 1 } else { TOGETHER };
            for (lang, look, end) in LOOKS {
                while open.len() >= most {
                    open.pop_front().into_iter().for_each(saved);
                }
                let file = Path::new(&self.out).join(format!("{name}-{lang}{end}.png"));
                let mut c = Command::new(&self.app);
                c.env("SKALD_HUB_HOME", &s.hub.home).env("SKALD_HUB_SERVER", &s.server.url);
                c.args(["--lang", lang, "--look", look, "--shot"]).arg(&file).args(*args);
                open.push_back((c.spawn().unwrap(), file));
            }
        }
        open.into_iter().for_each(saved);
    }
    fn pages(&self, s: &Stage, before: &str, pages: &[&str]) {
        let large: Vec<_> = pages.iter().map(|p| ["--page", *p]).collect();
        let small: Vec<_> = pages.iter().map(|p| ["--page", *p, "--size", SMALL]).collect();
        let mut all: Vec<(String, &[&str])> = vec![];
        for (i, page) in pages.iter().enumerate() {
            all.push((format!("{before}{page}"), &large[i]));
            all.push((format!("{before}{page}-small"), &small[i]));
        }
        self.all(s, &all);
    }
}

fn saved((mut app, file): (Child, PathBuf)) {
    const LONGEST: Duration = Duration::from_secs(120);
    let began = Instant::now();
    let ended = loop {
        match app.try_wait().unwrap() {
            Some(how) => break how.success(),
            None if began.elapsed() > LONGEST => {
                app.kill().ok();
                break false;
            }
            None => sleep(Duration::from_millis(20)),
        }
    };
    let good = ended && file.is_file();
    println!("{} {}", if good { "good" } else { "BAD " }, file.display());
    assert!(good, "{}", file.display());
}
