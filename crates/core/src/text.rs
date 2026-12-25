use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    De,
}

pub type Table = HashMap<String, String>;

static ENGLISH: LazyLock<Table> = LazyLock::new(|| read(include_str!("../../../texts/en.toml")));
static GERMAN: LazyLock<Table> = LazyLock::new(|| read(include_str!("../../../texts/de.toml")));

fn read(text: &str) -> Table {
    let mut all = Table::new();
    let table: toml::Table = toml::from_str(text).expect("the texts of the Hub are valid TOML");
    flatten("", &table, &mut all);
    all
}

fn flatten(before: &str, table: &toml::Table, all: &mut Table) {
    for (name, value) in table {
        let key = if before.is_empty() { name.clone() } else { format!("{before}.{name}") };
        match value {
            toml::Value::Table(t) => flatten(&key, t, all),
            toml::Value::String(s) => {
                all.insert(key, s.clone());
            }
            _ => {}
        }
    }
}

pub fn table(lang: Lang) -> &'static Table {
    match lang {
        Lang::En => &ENGLISH,
        Lang::De => &GERMAN,
    }
}

pub fn find(lang: Lang, key: &str) -> Option<&'static str> {
    table(lang).get(key).or_else(|| ENGLISH.get(key)).map(String::as_str)
}

pub fn get(lang: Lang, key: &str) -> &'static str {
    find(lang, key).unwrap_or("?")
}

pub fn fill(lang: Lang, key: &str, values: &[(&str, String)]) -> String {
    let mut text = get(lang, key).to_string();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

pub fn of_system() -> Lang {
    match sys_locale::get_locale() {
        Some(l) if l.to_lowercase().starts_with("de") => Lang::De,
        _ => Lang::En,
    }
}

pub fn size(lang: Lang, bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    let text = match mb {
        m if m >= 1000.0 => format!("{:.1} GB", m / 1000.0),
        m if m >= 10.0 => format!("{m:.0} MB"),
        m if m >= 0.1 => format!("{m:.1} MB"),
        _ => format!("{:.0} kB", (bytes as f64 / 1e3).ceil()),
    };
    if lang == Lang::De { text.replace('.', ",") } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_say_the_same_things() {
        let (en, de) = (table(Lang::En), table(Lang::De));
        let lost: Vec<_> = en.keys().filter(|k| !de.contains_key(*k)).collect();
        let more: Vec<_> = de.keys().filter(|k| !en.contains_key(*k)).collect();
        assert!(lost.is_empty() && more.is_empty(), "only English: {lost:?}, only German: {more:?}");
        for (key, text) in en {
            assert_eq!(holes(text), holes(&de[key]), "{key}");
        }
    }

    fn holes(text: &str) -> Vec<String> {
        let mut all: Vec<_> = text.split('{').skip(1).filter_map(|p| Some(p.split_once('}')?.0.to_string())).collect();
        all.sort();
        all.dedup();
        all
    }

    #[test]
    fn sizes_are_short() {
        assert_eq!(size(Lang::En, 131_463_022), "131 MB");
        assert_eq!(size(Lang::De, 2_450_000_000), "2,5 GB");
        assert_eq!(size(Lang::En, 97), "1 kB");
    }
}
