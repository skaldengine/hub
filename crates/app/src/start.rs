use crate::{
    Page, Window, bar, film, motion,
    shot::Shot,
    size::{self, Size},
    theme::{self, logo},
};
use clap::Parser;
use eframe::{NativeOptions, Renderer};
use egui::ViewportBuilder;
use skald_hub_core::{
    Command, Hub, Lang, card,
    settings::{self, Appearance},
    text,
};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    process::ExitCode,
    time::Duration,
};

#[derive(Parser)]
#[command(name = "skald-hub-app", version)]
struct Args {
    #[arg(long, value_name = "FOLDER")]
    home: Option<PathBuf>,
    #[arg(long, hide = true)]
    page: Option<Page>,
    #[arg(long, hide = true)]
    lang: Option<Lang>,
    #[arg(long, hide = true)]
    look: Option<Appearance>,
    #[arg(long, hide = true, value_parser = two)]
    size: Option<[f32; 2]>,
    #[arg(long, hide = true)]
    shot: Option<PathBuf>,
    #[arg(long, hide = true, value_name = "MILLISECONDS")]
    after: Option<u64>,
    #[arg(long, hide = true)]
    dialog: Option<String>,
    #[arg(long, hide = true)]
    down: Option<f32>,
    #[arg(long, hide = true, value_parser = two)]
    press: Option<[f32; 2]>,
    #[arg(long, hide = true, value_name = "FOLDER")]
    film: Option<PathBuf>,
    #[arg(long, hide = true, requires = "film")]
    steps: Option<String>,
    #[arg(long, hide = true)]
    also: Option<String>,
}

#[derive(Parser)]
#[command(no_binary_name = true)]
struct Line {
    #[command(subcommand)]
    command: Command,
}

fn two(text: &str) -> Result<[f32; 2], String> {
    let (w, h) = text.split_once('x').ok_or("for example 1080x720")?;
    let one = |t: &str| t.parse::<f32>().map_err(|e| e.to_string());
    Ok([one(w)?, one(h)?])
}

pub fn start() -> ExitCode {
    card::child();
    let args = Args::parse();
    let hub = match Hub::open(args.home.clone()) {
        Ok(hub) => hub,
        Err(e) => return say(&e.say(text::of_system())),
    };
    let lang = args.lang.unwrap_or_else(|| settings::read(&hub).lang());
    let hub = catch_unwind(AssertUnwindSafe(|| run(args, hub)));
    match hub {
        Ok(Ok(())) => ExitCode::SUCCESS,
        Ok(Err(e)) => say(&format!("{}\n\n{e}", text::get(lang, "app.no_window"))),
        Err(_) => say(text::get(lang, "app.no_window")),
    }
}

fn say(words: &str) -> ExitCode {
    eprintln!("Error: {words}");
    let quiet = std::env::args().any(|a| a == "--shot" || a == "--film");
    if !quiet {
        let dialog = rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Skald Hub");
        dialog.set_description(words).show();
    }
    ExitCode::FAILURE
}

fn run(args: Args, hub: Hub) -> eframe::Result {
    let hidden = args.shot.is_some() || args.film.is_some();
    let own_bar = hidden || bar::may_be_own();
    let size = Size::read(&hub);
    let view = ViewportBuilder::default()
        .with_title("Skald Hub")
        .with_app_id("skald-hub")
        .with_icon(logo::window_icon())
        .with_inner_size(args.size.unwrap_or(if hidden { size::USUAL } else { size.inner }))
        .with_min_inner_size(size::LEAST)
        .with_maximized(size.large && !hidden)
        .with_decorations(cfg!(windows) || !own_bar);
    let view = if hidden { view.with_active(false).with_taskbar(false) } else { view };
    let away = hidden && cfg!(windows);
    let view = if away { view.with_position([9000.0, 0.0]) } else { view };
    let options = NativeOptions { viewport: view, renderer: Renderer::Glow, centered: !away, ..Default::default() };
    let make = move |c: &eframe::CreationContext| -> Result<Box<dyn eframe::App>, _> {
        theme::apply(&c.egui_ctx);
        motion::obey(&c.egui_ctx, hidden || bar::moves());
        let mut window = Window::new(hub);
        (window.own_bar, window.look) = (own_bar, args.look);
        if own_bar {
            bar::install(c);
        }
        if let Some(lang) = args.lang {
            window.speak(lang);
        }
        if let Some(page) = args.page {
            window.go(page);
        }
        if let Some(also) = &args.also {
            window.start(&c.egui_ctx, Line::try_parse_from(also.split_whitespace())?.command);
        }
        if let Some(folder) = args.film {
            let steps = film::steps(args.steps.as_deref().unwrap_or("60"))?;
            return Ok(Box::new(film::Film::new(window, folder, &steps)));
        }
        let after = args.after.map(Duration::from_millis);
        Ok(match args.shot {
            Some(file) => {
                let mut shot = Shot::new(window, file, after, args.dialog);
                (shot.down, shot.press) = (args.down, args.press.map(egui::Pos2::from));
                Box::new(shot)
            }
            None => Box::new(window),
        })
    };
    eframe::run_native("skald-hub", options, Box::new(make))
}
