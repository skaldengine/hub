use clap::Parser;
use skald_hub_core::{
    Command, Fail, Hub, Job, card,
    engine::{keep_own_streams, quiet},
    files, run, text,
};
use std::{
    io::{IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    time::Duration,
};

/// Gets, updates and starts the game engine Skald.
///
/// Every command answers with JSON on the standard output. Errors are one line that begins with
/// "Error:" on the error output, and the program ends with 1. Without a command the window opens.
#[derive(Parser)]
#[command(name = "skald-hub", version, max_term_width = 110)]
struct Args {
    /// Folder for versions, settings and the list of projects. Otherwise SKALD_HUB_HOME or the usual one
    #[arg(long, global = true, value_name = "FOLDER")]
    home: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<Command>,
}

fn main() -> ExitCode {
    card::child();
    keep_own_streams();
    let args = Args::parse();
    let done = match &args.command {
        Some(command) => answer(&args, command),
        None => window(&args),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn answer(args: &Args, command: &Command) -> Result<(), Fail> {
    let hub = Hub::open(args.home.clone())?;
    let job = Job::default();
    let ready = AtomicBool::new(false);
    let answer = std::thread::scope(|s| {
        s.spawn(|| show(&job, &ready));
        let answer = run(&hub, command, &job);
        ready.store(true, Relaxed);
        answer
    })?;
    let text = serde_json::to_string_pretty(&answer).map_err(|e| Fail::new("bad_answer").with("detail", e))?;
    writeln!(std::io::stdout(), "{text}").ok();
    Ok(())
}

fn show(job: &Job, ready: &AtomicBool) {
    let live = std::io::stderr().is_terminal();
    let (mut last, mut wide) = (None, 0);
    while !ready.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(100));
        let look = job.look();
        let Some(share) = look.share() else { continue };
        let en = text::Lang::En;
        let part = (share * 100.0) as u32;
        let line = format!("{}: {part} % of {}", text::get(en, look.stage.key()), text::size(en, look.total));
        if live {
            wide = wide.max(line.len());
            eprint!("\r{line:wide$}");
        } else if last != Some((look.stage, part / 10)) {
            eprintln!("{line}");
        }
        last = Some((look.stage, part / 10));
    }
    if live && wide > 0 {
        eprint!("\r{:wide$}\r", "");
    }
}

fn window(args: &Args) -> Result<(), Fail> {
    let own = std::env::current_exe().map_err(|e| Fail::new("no_window").with("path", e))?;
    let program = own.with_file_name(format!("skald-hub-app{}", std::env::consts::EXE_SUFFIX));
    let mut c = quiet(std::process::Command::new(&program));
    if let Some(home) = &args.home {
        c.arg("--home").arg(home);
    }
    let started = files::patient(|| c.spawn());
    started.map(drop).map_err(|_| Fail::new("no_window").with("path", program.display()))
}
