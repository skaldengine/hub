use std::{env, fs, path::Path, process::exit, time::Duration};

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
        ["--help"] => {
            println!("Usage: skald <COMMAND>\n\nCommands:\n  new      Create a game\n  edit     The editor");
            if has("can-upgrade") {
                println!("  upgrade  Bring a game to this version");
            }
        }
        ["new", "--help"] => {
            println!("Create a new game\n\nKinds of games:");
            KINDS.iter().for_each(|(name, about)| println!("  {name:12} {about}"));
        }
        ["new", name, rest @ ..] => new(name, rest),
        ["doctor"] if has("no-doctor") => fail("no device"),
        ["doctor"] => println!("{}", fs::read_to_string(own.join("doctor.json")).unwrap()),
        ["--game", project, "upgrade"] if has("upgrade-fails") => fail(&format!("{project} is too odd")),
        ["--game", project, "upgrade"] => fs::write(Path::new(project).join("upgraded.txt"), "yes").unwrap(),
        ["--game", _, "edit", "--alone"] if has("editor-fails") => fail("no graphics card for 3D"),
        ["--game", project, "edit", "--alone"] => {
            fs::write(Path::new(project).join("edited.txt"), own.display().to_string()).unwrap();
        }
        other => fail(&format!("unknown {other:?}")),
    }
}

fn new(name: &str, rest: &[&str]) {
    let kind = if let ["--kind", kind] = rest { kind } else { "thirdperson" };
    if !KINDS.iter().any(|k| k.0 == kind) {
        fail(&format!("there is no kind '{kind}'"));
    }
    let to = env::current_dir().unwrap().join(name);
    fs::create_dir(&to).unwrap();
    fs::write(to.join("game.toml"), format!("title = \"{name}\"\n")).unwrap();
    fs::write(to.join("kind.txt"), kind).unwrap();
}

fn fail(why: &str) -> ! {
    eprintln!("some line before\nError: {why}");
    exit(1);
}
