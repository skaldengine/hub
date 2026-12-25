use super::{Card, failed, vulkan};
use crate::{
    engine::{listen, quiet},
    fail::Result,
};
use std::{
    process::{Command, Stdio},
    time::Duration,
};

const WORD: &str = "__check_card";
const PATIENCE: Duration = Duration::from_secs(20);

pub fn child() {
    if std::env::args().nth(1).as_deref() != Some(WORD) {
        return;
    }
    let code = match vulkan::cards() {
        Ok(cards) => {
            println!("{}", serde_json::to_string(&cards).unwrap_or_default());
            0
        }
        Err(e) => {
            eprintln!("Error: {e}");
            1
        }
    };
    std::process::exit(code);
}

pub fn ask() -> Result<Vec<Card>> {
    let program = std::env::current_exe().map_err(failed)?;
    let mut c = quiet(Command::new(program));
    c.arg(WORD).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let said = listen(&mut c, PATIENCE).map_err(failed)?;
    if !said.good {
        return Err(failed(said.err.trim()));
    }
    serde_json::from_str(said.out.trim()).map_err(failed)
}
