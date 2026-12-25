mod names;
mod own;
mod vulkan;

use crate::{
    Hub, SYSTEM,
    engine::Engine,
    fail::{Fail, Result},
    versions,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use own::child;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum Verdict {
    #[serde(rename = "3d")]
    Solid,
    #[serde(rename = "2d")]
    Flat,
    #[serde(rename = "old_driver")]
    OldDriver,
    #[serde(rename = "too_old")]
    TooOld,
    #[serde(rename = "no_vulkan")]
    NoVulkan,
    #[serde(rename = "software")]
    Software,
}

pub const MAKERS: [(&str, &str); 3] = [
    ("NVIDIA", "https://www.nvidia.com/drivers"),
    ("AMD", "https://www.amd.com/support"),
    ("Intel", "https://www.intel.com/content/www/us/en/download-center/home.html"),
];

impl Verdict {
    pub fn key(self) -> &'static str {
        match self {
            Verdict::Solid => "solid",
            Verdict::Flat => "flat",
            Verdict::OldDriver => "old_driver",
            Verdict::TooOld => "too_old",
            Verdict::NoVulkan => "no_vulkan",
            Verdict::Software => "software",
        }
    }
    pub fn runs_flat(self) -> bool {
        matches!(self, Verdict::Solid | Verdict::Flat)
    }
}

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
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Report {
    pub verdict: Verdict,
    pub says: String,
    pub card: Option<Card>,
    pub others: Vec<String>,
    pub system: &'static str,
    pub driver_page: Option<&'static str>,
    pub checked_by: String,
}

pub fn report(hub: &Hub) -> Result<Report> {
    if let Ok(v) = versions::newest(hub) {
        let engine = Engine::of(&v);
        if let Some(cards) = engine.doctor().ok().and_then(|d| read(&d)).filter(|c| !c.is_empty()) {
            let slow = cards.iter().all(|c| c.kind == "software");
            let names = if slow { names::cards() } else { vec![] };
            return Ok(judge(cards, names, format!("skald {}", v.id)));
        }
    }
    let by = format!("skald-hub {}", crate::VERSION);
    match own::ask() {
        Ok(cards) => Ok(judge(cards, names::cards(), by)),
        Err(e) if e.code == "check_failed" => Ok(judge(vec![], names::cards(), by)),
        Err(e) => Err(e),
    }
}

fn read(doctor: &Value) -> Option<Vec<Card>> {
    serde_json::from_value(doctor.get("cards")?.clone()).ok()
}

pub fn judge(cards: Vec<Card>, names: Vec<String>, checked_by: String) -> Report {
    let used = cards.iter().find(|c| c.used).or_else(|| best(&cards)).cloned();
    let verdict = match &used {
        None => Verdict::NoVulkan,
        Some(c) if c.kind == "software" => Verdict::Software,
        Some(c) if c.missing.is_empty() => Verdict::Solid,
        Some(c) if c.missing_for_2d.is_empty() => Verdict::Flat,
        Some(c) if c.missing_for_2d.iter().any(|m| m == "Vulkan 1.3") => Verdict::OldDriver,
        Some(_) => Verdict::TooOld,
    };
    let chosen = used.as_ref().map(|c| c.name.clone()).or_else(|| names.first().cloned());
    let seen = cards.iter().map(|c| &c.name).chain(&names);
    let mut others: Vec<String> = seen.filter(|n| Some(*n) != chosen.as_ref()).cloned().collect();
    others.dedup();
    let hidden = || others.iter().find_map(|n| driver_page(n)).filter(|_| verdict != Verdict::Solid);
    let page = chosen.as_deref().and_then(driver_page).or_else(hidden);
    let card = used.or_else(|| chosen.map(|name| Card { name, ..Card::default() }));
    let says = crate::text::get(crate::Lang::En, &format!("pc.{}.title", verdict.key())).to_string();
    Report { verdict, says, card, others, system: SYSTEM, driver_page: page, checked_by }
}

fn best(cards: &[Card]) -> Option<&Card> {
    let own = |c: &Card| match c.kind.as_str() {
        "discrete" => 2,
        "integrated" => 1,
        _ => 0,
    };
    let rank = |c: &&Card| {
        let real = c.kind != "software" && !c.driver.to_lowercase().contains("dozen");
        (real, c.missing_for_2d.is_empty(), c.missing.is_empty(), own(c), c.memory_mb)
    };
    cards.iter().max_by_key(rank)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str, kind: &str, missing: &[&str], flat: &[&str]) -> Card {
        let own = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        Card {
            name: name.into(),
            kind: kind.into(),
            missing: own(missing),
            missing_for_2d: own(flat),
            ..Card::default()
        }
    }

    fn says(cards: Vec<Card>) -> (Verdict, String) {
        let r = judge(cards, vec![], "test".into());
        (r.verdict, r.card.map(|c| c.name).unwrap_or_default())
    }

    #[test]
    fn a_laptop_is_judged_by_its_better_card() {
        let inner = card("Intel UHD", "integrated", &["VK_EXT_mesh_shader"], &[]);
        let own = card("NVIDIA RTX 4060", "discrete", &[], &[]);
        assert_eq!(says(vec![inner.clone(), own]), (Verdict::Solid, "NVIDIA RTX 4060".into()));
        assert_eq!(says(vec![inner]), (Verdict::Flat, "Intel UHD".into()));
    }

    #[test]
    fn what_is_too_old_says_what_may_help() {
        let old = card("Intel HD 4000", "integrated", &["Vulkan 1.3"], &["Vulkan 1.3"]);
        assert_eq!(says(vec![old]).0, Verdict::OldDriver);
        let odd = card("Odd", "discrete", &["shader_int64"], &["shader_int64"]);
        assert_eq!(says(vec![odd]).0, Verdict::TooOld);
        assert_eq!(says(vec![card("llvmpipe", "software", &["x"], &[])]).0, Verdict::Software);
    }

    #[test]
    fn a_computer_without_vulkan_still_names_its_card() {
        let r = judge(vec![], vec!["AMD Radeon HD 6450".into()], "test".into());
        assert_eq!((r.verdict, r.driver_page), (Verdict::NoVulkan, Some("https://www.amd.com/support")));
        assert_eq!(r.card.unwrap().name, "AMD Radeon HD 6450");
    }

    #[test]
    fn a_card_without_its_driver_is_told_where_to_get_it() {
        let slow = card("Microsoft Basic Render Driver", "software", &["x"], &["x"]);
        let r = judge(vec![slow], vec!["NVIDIA GeForce RTX 3060".into()], "test".into());
        assert_eq!((r.verdict, r.driver_page), (Verdict::Software, Some(MAKERS[0].1)));
    }

    #[test]
    fn the_answer_of_the_engine_is_understood() {
        let text = r#"{"card": "A", "cards": [{"name": "A", "used": true, "kind": "discrete", "vendor": "0x8086",
            "driver": "Intel 1.2", "vulkan": "1.4.0", "memory_mb": 7930, "missing": [], "missing_for_2d": [],
            "queues": ["1 × graphics"], "limits": {"a": 1}, "extensions": 200}], "warnings": []}"#;
        let cards = read(&serde_json::from_str(text).unwrap()).unwrap();
        assert_eq!((cards[0].memory_mb, cards[0].used), (7930, true));
        assert_eq!(judge(cards, vec![], "skald".into()).verdict, Verdict::Solid);
    }
}
