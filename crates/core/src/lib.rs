pub mod busy;
pub mod card;
pub mod clean;
pub mod clock;
pub mod command;
pub mod editor;
pub mod engine;
pub mod fail;
pub mod fetch;
pub mod files;
pub mod hub;
pub mod job;
pub mod net;
pub mod projects;
pub mod releases;
mod run;
pub mod settings;
pub mod storage;
pub mod sums;
pub mod terminal;
pub mod text;
pub mod unpack;
pub mod update;
pub mod versions;

pub use command::{Answer, Change, Command};
pub use fail::{Fail, Result};
pub use hub::Hub;
pub use job::{Job, Look, Stage};
pub use run::run;
pub use text::Lang;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SYSTEM: &str = if cfg!(all(windows, target_arch = "aarch64")) {
    "windows-aarch64"
} else if cfg!(windows) {
    "windows-x86_64"
} else if cfg!(target_arch = "aarch64") {
    "linux-aarch64"
} else {
    "linux-x86_64"
};
