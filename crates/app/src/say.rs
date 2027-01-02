use skald_hub_core::{Lang, clock, files, releases::NIGHTLY, text};
use std::fmt::Display;

#[derive(Clone, Copy, PartialEq)]
pub struct Say(pub Lang);

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

impl Say {
    pub fn t(self, key: &str) -> &'static str {
        text::get(self.0, key)
    }
    pub fn f(self, key: &str, values: &[(&str, &dyn Display)]) -> String {
        let values: Vec<(&str, String)> = values.iter().map(|(n, v)| (*n, v.to_string())).collect();
        text::fill(self.0, key, &values)
    }
    pub fn size(self, bytes: u64) -> String {
        text::size(self.0, bytes)
    }
    pub fn memory(self, mb: u64) -> String {
        if mb < 1024 { format!("{mb} MB") } else { format!("{} GB", (mb + 512) / 1024) }
    }
    pub fn date(self, date: &str) -> String {
        let parts: Vec<&str> = date.split('-').collect();
        let [year, month, day] = parts[..] else { return date.into() };
        let name = month.parse::<usize>().ok().and_then(|m| MONTHS.get(m.wrapping_sub(1)));
        match (self.0, name) {
            (Lang::De, _) => format!("{day}.{month}.{year}"),
            (Lang::En, Some(name)) => format!("{} {name} {year}", day.trim_start_matches('0')),
            _ => date.into(),
        }
    }
    pub fn ago(self, then: u64, now: u64) -> String {
        match clock::days_between(then, now, clock::offset()) {
            days if then == 0 || days > 400 => self.t("projects.long_ago").into(),
            0 => self.t("projects.today").into(),
            1 => self.t("projects.yesterday").into(),
            n => self.f("projects.days", &[("n", &n)]),
        }
    }
    pub fn moment(self, then: u64, now: u64) -> String {
        let here = clock::offset();
        let stamp = files::stamp(then.saturating_add_signed(here));
        let time = format!("{}:{}", &stamp[11..13], &stamp[13..15]);
        match clock::days_between(then, now, here) {
            0 => self.f("backup.today", &[("time", &time)]),
            1 => self.f("backup.yesterday", &[("time", &time)]),
            _ => format!("{}, {time}", self.date(&stamp[..10])),
        }
    }
    pub fn left(self, seconds: u64) -> String {
        let (key, n) =
            if seconds < 90 { ("versions.seconds", seconds.max(1)) } else { ("versions.minutes", seconds / 60) };
        let time = self.f(key, &[("n", &n)]);
        self.f("versions.left", &[("time", &time)])
    }
    pub fn version(self, id: &str) -> String {
        if id == NIGHTLY { self.t("versions.nightly_name").into() } else { format!("Skald {id}") }
    }
    pub fn part(self, id: &str) -> &'static str {
        self.t(match id {
            "server-linux-x86_64" => "part.linux",
            "server-linux-aarch64" => "part.arm",
            _ => "part.windows",
        })
    }
    pub fn kind(self, name: &str, about: &str) -> (String, String) {
        let find = |what: &str| text::find(self.0, &format!("kind.{name}.{what}")).map(String::from);
        (find("title").unwrap_or_else(|| capital(name)), find("about").unwrap_or_else(|| capital(about)))
    }
}

pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|a| a.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_times_read_well() {
        let (en, de) = (Say(Lang::En), Say(Lang::De));
        assert_eq!((en.date("2026-12-05"), de.date("2026-12-05")), ("5 Dec 2026".into(), "05.12.2026".into()));
        assert_eq!((en.left(5), de.left(200)), ("5 s left".into(), "noch 3 min".into()));
        let now = 1_798_873_200;
        assert_eq!(
            (en.ago(now - 60, now), de.ago(now - 2 * 86400, now)),
            ("Opened today".into(), "Vor 2 Tagen geöffnet".into())
        );
        assert!(de.moment(now, now).starts_with("Heute, ") && en.moment(now - 30 * 86400, now).contains(" 2026, "));
        assert_eq!((en.memory(7930), en.memory(512)), ("8 GB".into(), "512 MB".into()));
        assert_eq!(en.kind("newkind", "a thing").0, "Newkind");
    }
}
