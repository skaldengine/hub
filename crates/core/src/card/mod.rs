mod features;
mod judge;
mod machine;
mod names;
mod needs;
mod own;
mod report;
#[cfg(test)]
mod tests;
mod verdict;
mod vulkan;

use crate::{
    Hub,
    engine::Engine,
    fail::Fail,
    versions::{self, Installed},
};
use serde::{Deserialize, Serialize};

pub use judge::{Report, judge};
pub use machine::Machine;
pub use needs::Rules;
pub use own::child;
pub use verdict::{Able, Runs, Verdict};

const MOST_ASKED: usize = 4;

pub const MAKERS: [(&str, &str); 3] = [
    ("NVIDIA", "https://www.nvidia.com/drivers"),
    ("AMD", "https://www.amd.com/support"),
    ("Intel", "https://www.intel.com/content/www/us/en/download-center/home.html"),
];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Card {
    pub name: String,
    pub used: bool,
    pub kind: String,
    pub vendor: String,
    pub driver: String,
    pub vulkan: String,
    pub memory_mb: u64,
    pub missing: Vec<String>,
    pub missing_for_2d: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub can: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub told: Vec<(String, Vec<Card>)>,
    pub own: Vec<Card>,
    pub names: Vec<String>,
    pub rules: Rules,
    pub machine: Machine,
}

pub fn report(hub: &Hub) -> Report {
    let mut known = versions::kept(hub);
    if known.installed.is_empty() && known.available.is_empty() {
        known = versions::list(hub, false);
    }
    let (rules, own, told) = std::thread::scope(|s| {
        let rules = s.spawn(|| needs::list(hub));
        let own = s.spawn(own::ask);
        let told = known.installed.iter().take(MOST_ASKED).map(|v| s.spawn(|| ask(v))).collect::<Vec<_>>();
        let told = told.into_iter().filter_map(|t| t.join().ok().flatten()).collect();
        (rules.join().unwrap_or_default(), own.join().ok().and_then(Result::ok).unwrap_or_default(), told)
    });
    judge(Asked { told, own, names: names::cards(), rules, machine: machine::look() }, &known)
}

fn ask(v: &Installed) -> Option<(String, Vec<Card>)> {
    let doctor = Engine::of(v).doctor().ok()?;
    let cards: Vec<Card> = serde_json::from_value(doctor.get("cards")?.clone()).ok()?;
    (!cards.is_empty()).then(|| (v.id.clone(), cards))
}

fn driver_page(card: &str) -> Option<&'static str> {
    let name = card.to_lowercase();
    let is = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if is(&["nvidia", "geforce", "quadro", "rtx", "gtx"]) {
        Some(MAKERS[0].1)
    } else if is(&["amd", "radeon", "ati "]) {
        Some(MAKERS[1].1)
    } else if is(&["intel", "arc("]) {
        Some(MAKERS[2].1)
    } else {
        None
    }
}

fn failed(detail: impl std::fmt::Display) -> Fail {
    Fail::new("check_failed").with("detail", detail)
}
