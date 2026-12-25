use super::{Report, Runs, Verdict};
use crate::{
    Lang, SYSTEM, VERSION,
    text::{fill, find, get},
};

impl Report {
    pub fn word(&self, lang: Lang, what: &str) -> String {
        let lead = if self.verdict == Verdict::Later { &self.flat } else { &self.solid };
        let other = if what == "here" { "title" } else { "about" };
        let group = format!("pc.{}", self.verdict.key());
        let keys = [what, other].map(|w| [format!("{group}.{w}_{}", lead.key()), format!("{group}.{w}")]);
        let key = keys.into_iter().flatten().find(|k| find(lang, k).is_some()).unwrap_or(group);
        let text = fill(lang, &key, &[("version", lead.version()), ("now", self.judged_for.clone())]);
        let more = self.nightly && matches!(what, "short" | "about");
        if more { format!("{text} {}", get(lang, "pc.nightly")) } else { text }
    }
    pub fn answer(lang: Lang, runs: &Runs) -> String {
        fill(lang, &format!("pc.runs.{}", runs.key()), &[("version", runs.version())])
    }
    pub fn missing_for_3d(&self) -> Vec<String> {
        let Some(c) = &self.card else { return vec![] };
        c.missing.iter().filter(|m| !c.missing_for_2d.contains(m)).cloned().collect()
    }
    pub fn details(&self) -> String {
        let c = self.card.clone().unwrap_or_default();
        let megabytes = |n: u64| if n == 0 { String::new() } else { format!("{n} MB") };
        let lacks = |what: &str| format!("Missing for {what} in Skald {}", self.judged_for);
        let lines = [
            ("2D".into(), Self::answer(Lang::En, &self.flat)),
            ("3D".into(), Self::answer(Lang::En, &self.solid)),
            ("Graphics card".into(), c.name),
            ("Driver".into(), c.driver),
            ("Vulkan".into(), c.vulkan),
            ("Graphics memory".into(), megabytes(c.memory_mb)),
            ("Processor".into(), self.computer.processor.clone()),
            ("Main memory".into(), megabytes(self.computer.memory_mb)),
            ("System".into(), self.computer.system.clone()),
            (lacks("2D"), c.missing_for_2d.join(", ")),
            (lacks("3D"), self.missing_for_3d().join(", ")),
            ("Also in this PC".into(), self.others.join(", ")),
        ];
        let head = format!("Skald Hub {VERSION}, {SYSTEM}, checked with {}\n{}", self.checked_by, self.says);
        let told = lines.iter().filter(|(_, value): &&(String, String)| !value.is_empty());
        told.fold(head, |all, (name, value)| format!("{all}\n{name}: {value}"))
    }
}
