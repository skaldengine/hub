use crate::{
    Hub, SYSTEM,
    fail::{Fail, Result},
    fetch, files, sums,
    versions::parts::{self, Part},
};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const NIGHTLY: &str = "nightly";
const FRESH: u64 = 600;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Asset {
    pub name: String,
    #[serde(default)]
    pub size: u64,
    #[serde(rename = "browser_download_url")]
    pub url: String,
    #[serde(default)]
    pub digest: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Published {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Package {
    pub name: String,
    pub size: u64,
    #[serde(skip)]
    pub url: String,
    #[serde(skip)]
    pub digest: Option<String>,
    #[serde(skip)]
    pub list: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Release {
    pub id: String,
    pub nightly: bool,
    pub date: String,
    pub notes: String,
    #[serde(skip)]
    pub text: Option<String>,
    pub package: Option<Package>,
    pub parts: Vec<Part>,
    pub downloaded: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    asked: u64,
    etag: Option<String>,
    all: Vec<Published>,
}

pub struct Known {
    pub all: Vec<Release>,
    pub trouble: Option<Fail>,
}

impl Asset {
    fn sum(&self) -> Option<String> {
        let sum = self.digest.as_deref()?.strip_prefix("sha256:")?;
        sums::is_sum(sum).then(|| sum.to_lowercase())
    }
}

impl Published {
    pub fn package(&self, fits: impl Fn(&str) -> bool) -> Option<Package> {
        let asset = self.assets.iter().find(|a| fits(&a.name))?;
        let list = self.assets.iter().find(|a| a.name.starts_with("SHA256SUMS"));
        Some(Package {
            name: asset.name.clone(),
            size: asset.size,
            url: asset.url.clone(),
            digest: asset.sum(),
            list: list.map(|l| l.url.clone()),
        })
    }
    pub fn version(&self) -> Option<Version> {
        Version::parse(self.tag_name.trim_start_matches('v')).ok()
    }
}

pub fn is_engine(name: &str, system: &str) -> bool {
    let known = name.starts_with("skald-") && !name.starts_with("skald-server") && !name.starts_with("skald-hub");
    known && [".zip", ".tar.gz"].iter().any(|end| name.ends_with(&format!("-{system}{end}")))
}

pub fn read(hub: &Hub, system: &str, all: &[Published]) -> Vec<Release> {
    const SYSTEMS: [&str; 4] = ["windows-x86_64", "windows-aarch64", "linux-x86_64", "linux-aarch64"];
    let mut found: Vec<(Option<Version>, Release)> = vec![];
    for r in all.iter().filter(|r| !r.draft) {
        let nightly = r.tag_name == NIGHTLY;
        let version = r.version();
        let stable = !r.prerelease && version.is_some();
        let has_engine = r.package(|n| SYSTEMS.iter().any(|s| is_engine(n, s))).is_some();
        if !has_engine || !(nightly || stable) {
            continue;
        }
        let package = r.package(|n| is_engine(n, system));
        let changed = r.assets.iter().find(|a| is_engine(&a.name, system)).and_then(|a| a.updated_at.clone());
        let date = if nightly { changed.or_else(|| r.published_at.clone()) } else { r.published_at.clone() };
        let part = |id: &&str| {
            let package = r.package(|n| n == parts::file(id))?;
            Some(Part { id: id.to_string(), size: package.size, package })
        };
        let id = version.as_ref().filter(|_| !nightly).map_or_else(|| NIGHTLY.to_string(), Version::to_string);
        let release = Release {
            id,
            nightly,
            date: date.unwrap_or_default().chars().take(10).collect(),
            notes: r.html_url.clone(),
            text: r.body.clone().filter(|b| !b.trim().is_empty()),
            downloaded: package.as_ref().map_or(0, |p| fetch::have(&archive(hub, p))),
            package,
            parts: parts::PARTS.iter().filter_map(part).collect(),
        };
        found.push((version, release));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|f| f.1).collect()
}

pub fn archive(hub: &Hub, p: &Package) -> PathBuf {
    let mark: String = p.digest.as_deref().unwrap_or("0000000000").chars().take(10).collect();
    hub.downloads().join(format!("{mark}-{}", p.name))
}

fn kept_file(hub: &Hub) -> PathBuf {
    hub.cache().join("releases.json")
}

pub fn kept(hub: &Hub) -> Known {
    let kept: Kept = files::read_json(&kept_file(hub));
    Known { all: read(hub, SYSTEM, &kept.all), trouble: None }
}

pub fn known(hub: &Hub, refresh: bool) -> Known {
    let file = kept_file(hub);
    let mut kept: Kept = files::read_json(&file);
    let age = files::now().saturating_sub(kept.asked);
    let mut trouble = None;
    if refresh || kept.asked == 0 || age > FRESH {
        match ask(hub, &kept) {
            Ok(new) => {
                kept = new;
                files::write_json(&file, &kept).ok();
            }
            Err(e) => trouble = Some(e),
        }
    }
    Known { all: read(hub, SYSTEM, &kept.all), trouble }
}

fn ask(hub: &Hub, kept: &Kept) -> Result<Kept> {
    let etag = kept.etag.as_deref().filter(|_| kept.all.iter().any(|r| r.body.is_some()));
    let page = hub.http.text(&format!("{}/releases?per_page=100", hub.engine_api()), etag)?;
    let asked = files::now();
    match page.status {
        304 => Ok(Kept { asked, etag: kept.etag.clone(), all: kept.all.clone() }),
        404 => Err(Fail::new("server_says").with("status", 404)),
        _ => {
            let all = serde_json::from_str(&page.text).map_err(|e| Fail::new("bad_answer").with("detail", e))?;
            Ok(Kept { asked, etag: page.etag, all })
        }
    }
}

pub fn choose(hub: &Hub, wish: &str) -> Result<Release> {
    let wish = wish.trim().trim_start_matches('v');
    let mut known = known(hub, wish == NIGHTLY);
    let fits = |r: &&Release| if wish == "latest" { !r.nightly && r.package.is_some() } else { r.id == wish };
    if known.trouble.is_none() && !known.all.iter().any(|r| fits(&r)) {
        known = self::known(hub, true);
    }
    if let (Some(e), true) = (&known.trouble, wish == NIGHTLY || known.all.is_empty()) {
        return Err(e.clone());
    }
    let release = known.all.iter().find(fits).cloned();
    let release = release.ok_or_else(|| match wish {
        NIGHTLY => Fail::new("no_nightly"),
        "latest" => Fail::new("nothing_for_system").with("system", SYSTEM),
        _ => Fail::new("no_such_version").with("version", wish),
    })?;
    if release.package.is_none() {
        return Err(Fail::new("not_for_system").with("version", &release.id).with("system", SYSTEM));
    }
    Ok(release)
}

pub fn sum(hub: &Hub, p: &Package) -> Result<String> {
    let list = match &p.list {
        Some(url) => {
            let page = hub.http.text(url, None)?;
            (page.status == 200).then(|| sums::listed(&page.text, &p.name)).flatten()
        }
        None => None,
    };
    sums::agree(&p.name, list, p.digest.clone())
}

#[cfg(test)]
mod tests {
    use super::is_engine;

    #[test]
    fn only_the_engine_for_this_system_fits() {
        let fits = |n| is_engine(n, "windows-x86_64");
        assert!(fits("skald-0.2.1-windows-x86_64.zip") && fits("skald-nightly-windows-x86_64.zip"));
        assert!(!fits("skald-server-windows-x86_64.exe") && !fits("skald-0.2.1-linux-x86_64.tar.gz"));
        assert!(!fits("skald-hub-0.1.0-windows-x86_64.zip") && !fits("skald-winterwacht.zip"));
        assert!(is_engine("skald-0.3.0-linux-x86_64.tar.gz", "linux-x86_64"));
    }
}
