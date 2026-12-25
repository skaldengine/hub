use crate::{Hub, files};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs};

const BUILT_IN: &str = include_str!("../../../learn.toml");
const FRESH: u64 = 86400;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub id: String,
    pub group: String,
    #[serde(default)]
    pub icon: String,
    pub url: String,
    pub title: BTreeMap<String, String>,
    #[serde(default)]
    pub about: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct List {
    entry: Vec<toml::Table>,
}

impl Entry {
    pub fn title(&self, lang: crate::Lang) -> &str {
        pick(&self.title, lang)
    }
    pub fn about(&self, lang: crate::Lang) -> &str {
        pick(&self.about, lang)
    }
}

fn pick(words: &BTreeMap<String, String>, lang: crate::Lang) -> &str {
    let key = if lang == crate::Lang::De { "de" } else { "en" };
    words.get(key).or_else(|| words.get("en")).map_or("", String::as_str)
}

pub fn read(text: &str) -> Option<Vec<Entry>> {
    let list: List = toml::from_str(text).ok()?;
    let all = list.entry.into_iter().filter_map(|t| t.try_into::<Entry>().ok());
    let all: Vec<Entry> = all.filter(|e| e.url.starts_with("https://")).collect();
    (!all.is_empty()).then_some(all)
}

pub fn built_in() -> Vec<Entry> {
    read(BUILT_IN).unwrap_or_default()
}

pub fn list(hub: &Hub) -> Vec<Entry> {
    let file = hub.cache().join("learn.toml");
    let age = fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if age.is_none_or(|a| a.as_secs() > FRESH) {
        let page = hub.http.text(&hub.learn_url(), None).ok().filter(|p| p.status == 200);
        if let Some(p) = page.filter(|p| read(&p.text).is_some()) {
            files::write(&file, p.text.as_bytes()).ok();
        }
    }
    let kept = fs::read_to_string(&file).ok().and_then(|t| read(&t));
    kept.unwrap_or_else(built_in)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_list_is_whole() {
        let count = BUILT_IN.matches("[[entry]]").count();
        let all = read(BUILT_IN).unwrap();
        assert_eq!(all.len(), count);
        for e in &all {
            assert!(e.title.contains_key("en") && e.title.contains_key("de"), "{}", e.id);
            assert!(e.about.contains_key("en") && e.about.contains_key("de"), "{}", e.id);
        }
    }

    #[test]
    fn an_entry_of_a_later_hub_does_not_spoil_the_list() {
        let text = "[[entry]]\nid=\"a\"\ngroup=\"g\"\nurl=\"https://a\"\nfilm=3\ntitle={en=\"A\"}\n\
                    [[entry]]\nid=\"b\"\n[[entry]]\nid=\"c\"\ngroup=\"g\"\nurl=\"file:///c\"\ntitle={en=\"C\"}\n";
        let all = read(text).unwrap();
        assert_eq!(all.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["a"]);
        assert_eq!(all[0].title(crate::Lang::De), "A");
    }
}
