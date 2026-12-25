use super::{
    Asked, Card, Machine, driver_page,
    needs::{Need, Rules},
    verdict::{Able, Runs, Verdict},
    vulkan,
};
use crate::{SYSTEM, versions::Versions};
use semver::Version;
use serde::Serialize;
use std::collections::BTreeMap;

const FIRST: Version = Version::new(0, 2, 1);
const LEAST: &str = "Vulkan 1.3";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Report {
    pub verdict: Verdict,
    pub says: String,
    #[serde(rename = "2d")]
    pub flat: Runs,
    #[serde(rename = "3d")]
    pub solid: Runs,
    pub judged_for: String,
    pub versions: BTreeMap<String, Able>,
    pub card: Option<Card>,
    pub others: Vec<String>,
    pub computer: Machine,
    pub system: &'static str,
    pub driver_page: Option<&'static str>,
    pub checked_by: String,
    #[serde(skip)]
    pub nightly: bool,
    #[serde(skip)]
    facts: Facts,
}

#[derive(Clone, Debug, PartialEq)]
struct Facts {
    can: Vec<String>,
    told: Vec<(String, Lacks)>,
    rules: Rules,
    names: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Lacks {
    flat: Vec<String>,
    all: Vec<String>,
}

impl Lacks {
    fn able(&self) -> Able {
        Able { flat: self.flat.is_empty(), solid: self.flat.is_empty() && self.all.is_empty() }
    }
}

impl Card {
    fn lacks(&self, need: &Need) -> Lacks {
        lacking(need, |n| !self.can.iter().any(|c| c == n))
    }
    fn says(&self) -> Lacks {
        Lacks { flat: self.missing_for_2d.clone(), all: self.missing.clone() }
    }
}

fn lacking(need: &Need, gone: impl Fn(&str) -> bool) -> Lacks {
    let gone = |n: &&String| vulkan::knows(n) && gone(n);
    let flat: Vec<String> = need.flat.iter().filter(gone).cloned().collect();
    let all = flat.iter().chain(need.solid.iter().filter(gone)).cloned().collect();
    Lacks { flat, all }
}

impl Facts {
    fn by(&self, need: &Need) -> Lacks {
        let told = |n: &str| self.told.iter().any(|(_, l)| l.flat.iter().chain(&l.all).any(|m| m == n));
        lacking(need, |n| if self.can.is_empty() { told(n) } else { !self.can.iter().any(|c| c == n) })
    }
    fn lacks(&self, id: &str) -> Lacks {
        let told = self.told.iter().find(|t| t.0 == id).map(|t| t.1.clone());
        told.unwrap_or_else(|| self.by(self.rules.of(id)))
    }
    fn able(&self, id: &str) -> Able {
        self.lacks(id).able()
    }
}

struct Known<'a> {
    now: &'a str,
    installed: Vec<&'a str>,
    ready: Vec<&'a str>,
    newest: Version,
}

impl<'a> Known<'a> {
    fn of(v: &'a Versions, first: &'a str) -> Self {
        let installed: Vec<&str> = v.installed.iter().map(|v| v.id.as_str()).collect();
        let ready: Vec<&str> = v.available.iter().filter(|r| r.package.is_some()).map(|r| r.id.as_str()).collect();
        let now = installed.first().or(ready.first()).copied().unwrap_or(first);
        let newest = installed.iter().chain(&ready).filter_map(|id| Version::parse(id).ok()).max().unwrap_or(FIRST);
        Self { now, installed, ready, newest }
    }
    fn runs(&self, f: &Facts, part: fn(&Able) -> bool) -> Runs {
        let good = |id: &&&str| part(&f.able(id));
        if part(&f.able(self.now)) {
            return Runs::Yes;
        }
        if let Some(id) = self.installed.iter().find(good) {
            return Runs::With { version: id.to_string(), installed: true };
        }
        if let Some(id) = self.ready.iter().find(good) {
            return Runs::With { version: id.to_string(), installed: false };
        }
        let fits = |need: &Need| part(&f.by(need).able());
        match f.rules.after(&self.newest).find(|r| fits(&r.1)) {
            Some((from, _)) => Runs::From { version: from.to_string() },
            None if f.rules.later.as_ref().is_some_and(fits) => Runs::Soon,
            None => Runs::Never,
        }
    }
}

pub fn judge(asked: Asked, known: &Versions) -> Report {
    let Asked { told, mut own, names, rules, machine } = asked;
    let first = FIRST.to_string();
    let now = Known::of(known, &first).now;
    for c in &mut own {
        let l = c.lacks(rules.of(now));
        (c.missing_for_2d, c.missing) = (l.flat, l.all);
    }
    let cards = told.first().map_or(&own, |t| &t.1);
    let mut card = cards.iter().find(|c| c.used).or_else(|| best(cards)).cloned();
    let slow = card.as_ref().is_none_or(|c| c.kind == "software");
    let names = if slow { names } else { vec![] };
    let mut can = vec![];
    if let Some(c) = &mut card
        && let Some(twin) = own.iter().find(|o| o.name == c.name)
    {
        can.clone_from(&twin.can);
        if !vulkan::has_number(&c.driver) {
            c.driver.clone_from(&twin.driver);
        }
        c.can.clear();
    }
    let chosen = card.as_ref().map(|c| c.name.clone()).or_else(|| names.first().cloned());
    let seen = cards.iter().map(|c| &c.name).chain(&names);
    let mut others: Vec<String> = seen.filter(|n| Some(*n) != chosen.as_ref()).cloned().collect();
    others.dedup();
    let card = card.or_else(|| chosen.map(|name| Card { name, ..Card::default() }));
    let same = |cards: &[Card]| cards.iter().find(|c| Some(&c.name) == card.as_ref().map(|c| &c.name)).map(Card::says);
    let checked_by = told.first().map_or_else(|| format!("skald-hub {}", crate::VERSION), |t| format!("skald {}", t.0));
    let told = told.iter().filter_map(|(id, cards)| Some((id.clone(), same(cards)?))).collect();
    let mut r = Report {
        verdict: Verdict::NoVulkan,
        says: String::new(),
        flat: Runs::Driver,
        solid: Runs::Driver,
        judged_for: String::new(),
        versions: BTreeMap::new(),
        card,
        others,
        computer: machine,
        system: SYSTEM,
        driver_page: None,
        checked_by,
        nightly: false,
        facts: Facts { can, told, rules, names },
    };
    r.look(known);
    r
}

impl Report {
    pub fn look(&mut self, all: &Versions) {
        let first = FIRST.to_string();
        let known = Known::of(all, &first);
        let kind = self.card.as_ref().map_or("", |c| c.kind.as_str());
        let blind = match kind {
            "" => Some(Verdict::NoVulkan),
            "software" => Some(Verdict::Software),
            _ => None,
        };
        let f = &self.facts;
        let now = f.lacks(known.now);
        let (mut flat, mut solid) = (known.runs(f, |a| a.flat), known.runs(f, |a| a.solid));
        let old = flat == Runs::Never && now.flat.iter().any(|m| m == LEAST);
        let verdict = blind.unwrap_or(match (&flat, &solid) {
            _ if old => Verdict::OldDriver,
            (Runs::Never, _) => Verdict::TooOld,
            (_, s) if s.here() => Verdict::Solid,
            (f, _) if f.here() => Verdict::Flat,
            _ => Verdict::Later,
        });
        if verdict.needs_driver() {
            (flat, solid) = (Runs::Driver, Runs::Driver);
        }
        let nightly = all.nightly.as_ref().filter(|r| r.package.is_some());
        let ids = known.installed.iter().chain(&known.ready).copied().chain(nightly.map(|r| r.id.as_str()));
        let able = |id: &str| if verdict.needs_driver() { Able { flat: false, solid: false } } else { f.able(id) };
        self.versions = ids.map(|id| (id.to_string(), able(id))).collect();
        self.nightly = verdict == Verdict::Later && nightly.is_some_and(|r| able(&r.id).flat);
        self.judged_for = known.now.into();
        let chosen = self.card.as_ref().and_then(|c| driver_page(&c.name));
        let hidden = || self.others.iter().chain(&self.facts.names).find_map(|n| driver_page(n));
        self.driver_page = chosen.or_else(hidden).filter(|_| verdict.needs_driver() || verdict == Verdict::TooOld);
        if let Some(c) = self.card.as_mut().filter(|_| blind.is_none()) {
            (c.missing_for_2d, c.missing) = (now.flat, now.all);
        }
        (self.verdict, self.flat, self.solid) = (verdict, flat, solid);
        self.says = self.word(crate::Lang::En, "title");
    }
    pub fn able(&self, id: &str) -> Able {
        let blind = Able { flat: false, solid: false };
        let unknown = || if self.verdict.needs_driver() { blind } else { self.facts.able(id) };
        self.versions.get(id).copied().unwrap_or_else(unknown)
    }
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
