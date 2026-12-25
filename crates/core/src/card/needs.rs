use crate::Hub;
use semver::Version;
use serde::Deserialize;

const BUILT_IN: &str = include_str!("../../../../needs.toml");
const FILE: &str = "needs.toml";

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Need {
    from: String,
    pub flat: Vec<String>,
    pub solid: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    all: Vec<(Version, Need)>,
    pub later: Option<Need>,
}

#[derive(Deserialize)]
struct List {
    needs: Vec<toml::Table>,
    later: Option<Need>,
}

impl Rules {
    pub fn read(text: &str) -> Option<Self> {
        let list: List = toml::from_str(text).ok()?;
        let all = list.needs.into_iter().filter_map(|t| t.try_into::<Need>().ok()).filter(|n| !n.flat.is_empty());
        let mut all: Vec<_> = all.filter_map(|n| Some((Version::parse(&n.from).ok()?, n))).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        let flat = all.last()?.1.flat.clone();
        let later = list.later.map(|n| if n.flat.is_empty() { Need { flat, ..n } } else { n });
        Some(Self { all, later })
    }
    pub fn of(&self, id: &str) -> &Need {
        let until = Version::parse(id).ok();
        let fits = |from: &Version| until.as_ref().is_none_or(|v| from <= v);
        let found = self.all.iter().rev().find(|(from, _)| fits(from));
        &found.unwrap_or(&self.all[0]).1
    }
    pub fn after<'a>(&'a self, newest: &'a Version) -> impl Iterator<Item = &'a (Version, Need)> {
        self.all.iter().filter(move |(from, _)| from > newest)
    }
}

impl Default for Rules {
    fn default() -> Self {
        Self::read(BUILT_IN).expect("the list of needs in the Hub is valid")
    }
}

pub fn list(hub: &Hub) -> Rules {
    let text = hub.daily(FILE, |t| Rules::read(t).is_some());
    text.and_then(|t| Rules::read(&t)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::vulkan;

    #[test]
    fn the_built_in_list_names_only_what_the_hub_can_check() {
        let rules = Rules::default();
        let later = rules.later.iter();
        for need in rules.all.iter().map(|r| &r.1).chain(later) {
            for name in need.flat.iter().chain(&need.solid) {
                assert!(vulkan::knows(name), "{name}");
            }
        }
    }

    #[test]
    fn a_version_that_says_nothing_has_the_rules_of_the_one_before() {
        let text = "[[needs]]\nfrom=\"0.2.0\"\nflat=[\"a\"]\n[[needs]]\nfrom=\"0.3.0\"\nflat=[\"b\"]\nnew=1\n\
                    [[needs]]\nfrom=\"soon\"\nflat=[\"c\"]\n[later]\nsolid=[\"d\"]\n";
        let rules = Rules::read(text).unwrap();
        for (id, flat) in [("0.1.0", "a"), ("0.2.9", "a"), ("0.3.0", "b"), ("1.0.0", "b"), ("nightly", "b")] {
            assert_eq!(rules.of(id).flat, [flat], "{id}");
        }
        assert_eq!(rules.after(&Version::new(0, 2, 5)).count(), 1);
        assert_eq!(rules.later.unwrap(), Need { flat: vec!["b".into()], solid: vec!["d".into()], ..Need::default() });
        assert!(Rules::read("needs = []").is_none() && Rules::read("<html>").is_none());
    }
}
