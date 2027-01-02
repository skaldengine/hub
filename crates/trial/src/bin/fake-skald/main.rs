mod window;

use std::{
    env, fs,
    path::Path,
    process::exit,
    time::{Duration, Instant},
};

const KINDS: [(&str, &str); 6] = [
    ("thirdperson", "a figure seen from behind, a meadow between mountains, things to climb"),
    ("firstperson", "through your own eyes: switches, doors, sliding"),
    ("racing", "karts on a small course"),
    ("empty", "ground, sky, one cube"),
    ("platformer2d", "2D, painted: run, jump, swim and dash"),
    ("newkind", "something that only a later engine has"),
];

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let own = env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let has = |name: &str| own.join(name).exists();
    match words.as_slice() {
        ["wait", seconds] => std::thread::sleep(Duration::from_secs(seconds.parse().unwrap())),
        ["--version"] => {
            println!("skald {}", fs::read_to_string(own.join("version.txt")).unwrap_or("9.9.9".into()).trim());
        }
        ["--help"] => {
            println!("Usage: skald <COMMAND>\n\nCommands:\n  new      Create a game\n  edit     The editor");
            if has("can-upgrade") {
                println!("  upgrade  Bring a game to this version");
            }
        }
        ["new", "--help"] => {
            println!("Create a new game\n\nKinds of games:");
            KINDS.iter().for_each(|(name, about)| println!("  {name:12} {about}"));
            if has("lists-kinds") {
                println!("\nOptions:\n      --list  List the kinds of games");
            }
        }
        ["new", "--list"] => println!("{}", list()),
        ["new", name, rest @ ..] => new(&own, name, rest),
        ["doctor"] if has("no-doctor") => fail("no device"),
        ["doctor"] => println!("{}", fs::read_to_string(own.join("doctor.json")).unwrap()),
        ["--game", project, "upgrade", "--dry"] => {
            fs::write(own.join("dry.txt"), project).unwrap();
            println!(r#"{{"changed": ["game.toml", "scenes/first.toml"], "missing": ["parts"], "dry": true}}"#);
        }
        ["upgrade", "--help"] => println!("Options:\n      --packages  Also add packages\n      --undo"),
        ["--game", project, "upgrade", ..] if has("upgrade-fails") => fail(&format!("{project} is too odd")),
        ["--game", project, "upgrade", "--undo"] => {
            if fs::remove_file(Path::new(project).join("upgraded.txt")).is_err() {
                fail("There is no upgrade of this game to take back: cache/upgrade/ has no list of one");
            }
        }
        ["--game", project, "upgrade", how] => fs::write(Path::new(project).join("upgraded.txt"), how).unwrap(),
        ["--game", project, "edit", "--alone"] => edit(&own, Path::new(project)),
        other => fail(&format!("unknown {other:?}")),
    }
}

fn list() -> String {
    let (own, example) = KINDS.split_at(5);
    let words = |all: &[(&str, &str)]| {
        let all: Vec<String> = all.iter().map(|(n, a)| format!(r#"{{"name": "{n}", "about": "{a}"}}"#)).collect();
        all.join(", ")
    };
    format!(r#"{{"kinds": [{}], "examples": [{}]}}"#, words(own), words(example))
}

fn edit(own: &Path, project: &Path) {
    fs::write(project.join("edited.txt"), own.display().to_string()).unwrap();
    let wish = |name: &str| {
        let text = fs::read_to_string(own.join(name)).ok()?;
        std::thread::sleep(Duration::from_secs_f32(text.trim().parse().unwrap_or(0.0)));
        Some(())
    };
    if wish("editor-fails").is_some() {
        fail("no graphics card for 3D");
    }
    if wish("editor-crashes").is_some() {
        eprintln!("loading the scene start");
        crash();
    }
    if wish("editor-quits").is_some() {
        return;
    }
    if wish("editor-tells").is_some() {
        eprintln!("some line before\nError: no graphics card for 3D");
        std::thread::spawn(window::tell);
    } else {
        wish("editor-waits");
        window::open();
    }
    if own.join("editor-notes-itself").exists() {
        fs::create_dir_all(project.join("cache")).unwrap();
        let told = format!(r#"{{"pid": {}, "by": "editor"}}"#, std::process::id());
        fs::write(project.join("cache/dev.json"), told).unwrap();
    }
    let started = Instant::now();
    let on = || !own.join("close").exists() && own.join("doctor.json").exists();
    while on() && started.elapsed() < Duration::from_secs(30) {
        window::breathe();
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn crash() -> ! {
    if cfg!(windows) {
        exit(0xC000_0005_u32 as i32);
    }
    std::process::abort();
}

fn new(own: &Path, name: &str, rest: &[&str]) {
    let kind = if let ["--kind", kind] = rest { kind } else { "thirdperson" };
    if !KINDS.iter().any(|k| k.0 == kind) {
        fail(&format!("there is no kind '{kind}'"));
    }
    let to = env::current_dir().unwrap().join(name);
    fs::create_dir(&to).unwrap();
    let engine = fs::read_to_string(own.join("writes-engine")).map(|v| format!("engine = \"{v}\"\n"));
    let game = format!("title = \"{name}\"\nstart = \"start\"\n{}", engine.unwrap_or_default());
    fs::write(to.join("game.toml"), game).unwrap();
    fs::create_dir(to.join("scenes")).unwrap();
    let scene = if kind.ends_with("2d") { "[canvas]\n" } else { "[env]\n" };
    fs::write(to.join("scenes/start.toml"), scene).unwrap();
    fs::write(to.join("kind.txt"), kind).unwrap();
}

fn fail(why: &str) -> ! {
    eprintln!("some line before\nError: {why}");
    exit(1);
}
