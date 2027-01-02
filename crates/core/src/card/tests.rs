use super::{Asked, Card, MAKERS, Machine, Report, Rules, Runs, Verdict, judge};
use crate::{
    Lang,
    releases::{Package, Release},
    versions::{Installed, Versions},
};

const READ: &str = "shader_storage_image_read_without_format";
const FOR_3D: [&str; 4] =
    ["VK_EXT_mesh_shader", "VK_KHR_ray_query", "VK_KHR_acceleration_structure", "VK_KHR_deferred_host_operations"];

fn own(l: &[&str]) -> Vec<String> {
    l.iter().map(|s| s.to_string()).collect()
}

fn card(name: &str, kind: &str, missing: &[&str], flat: &[&str]) -> Card {
    let vulkan = "1.3.267".into();
    let (missing, missing_for_2d) = (own(missing), own(flat));
    Card { name: name.into(), kind: kind.into(), vulkan, missing, missing_for_2d, ..Card::default() }
}

fn seen(name: &str, kind: &str, without: &[&str]) -> Card {
    let rules = Rules::default();
    let need = rules.of("0.2.1");
    let can = need.flat.iter().chain(&need.solid).filter(|n| !without.contains(&n.as_str())).cloned().collect();
    Card { can, driver: "Intel Corporation 101.2145".into(), ..card(name, kind, &[], &[]) }
}

fn versions(installed: &[&str], available: &[&str]) -> Versions {
    let package = || Package { name: String::new(), size: 1, url: String::new(), digest: None, list: None };
    let release = |id: &str| Release {
        id: id.into(),
        nightly: id == "nightly",
        date: String::new(),
        notes: String::new(),
        text: None,
        package: Some(package()),
        parts: vec![],
        downloaded: 0,
    };
    Versions {
        installed: installed.iter().map(|id| Installed { id: id.to_string(), ..Installed::default() }).collect(),
        available: available.iter().filter(|id| **id != "nightly").map(|id| release(id)).collect(),
        nightly: available.contains(&"nightly").then(|| release("nightly")),
        ..Versions::default()
    }
}

fn told(id: &str, cards: Vec<Card>) -> Asked {
    Asked { told: vec![(id.into(), cards)], ..Asked::default() }
}

fn laptop() -> Report {
    let lacks: Vec<&str> = FOR_3D.into_iter().chain([READ]).collect();
    let engine =
        Card { driver: "Intel Corporation Intel driver".into(), ..card("Intel UHD", "integrated", &FOR_3D, &[READ]) };
    let asked = Asked { own: vec![seen("Intel UHD", "integrated", &lacks)], ..told("0.2.1", vec![engine]) };
    judge(asked, &versions(&["0.2.1"], &["0.2.1", "0.2.0"]))
}

fn from(version: &str) -> Runs {
    Runs::From { version: version.into() }
}

#[test]
fn a_weak_laptop_hears_when_it_can_start() {
    let mut r = laptop();
    assert_eq!((r.verdict, &r.flat, &r.solid), (Verdict::Later, &from("0.3.0"), &Runs::Soon));
    assert_eq!(r.says, "Not yet, but from Skald 0.3.");
    assert_eq!(r.card.as_ref().unwrap().driver, "Intel Corporation 101.2145");
    assert_eq!(r.driver_page, None);
    assert!(!r.able("0.2.1").flat && r.able("0.3.0").flat && !r.able("0.3.0").solid);
    r.look(&versions(&["0.2.1"], &["0.2.1", "nightly"]));
    assert!(r.nightly && r.word(Lang::En, "about").contains("nightly"));
    r.look(&versions(&["0.2.1"], &["0.3.0", "0.2.1"]));
    assert_eq!((r.verdict, r.flat.to_install()), (Verdict::Later, Some("0.3.0")));
    r.look(&versions(&["0.3.0", "0.2.1"], &["0.3.0"]));
    assert_eq!((r.verdict, &r.flat, &r.solid), (Verdict::Flat, &Runs::Yes, &Runs::Soon));
    r.look(&versions(&["0.2.1", "nightly"], &["0.2.1"]));
    assert_eq!(r.verdict, Verdict::Flat);
    r.look(&versions(&[], &["0.3.0", "0.2.1"]));
    assert_eq!((r.verdict, r.judged_for.as_str()), (Verdict::Flat, "0.3.0"));
}

#[test]
fn an_installed_engine_knows_better_than_the_list() {
    let engine = |flat: &[&str]| vec![card("Odd", "discrete", &["VK_EXT_mesh_shader"], flat)];
    let known = versions(&["0.4.0"], &["0.4.0"]);
    let asked = Asked { own: vec![seen("Odd", "discrete", &[])], ..told("0.4.0", engine(&["something_new"])) };
    assert_eq!(judge(asked, &known).flat, Runs::Soon);
    let asked = Asked { own: vec![seen("Odd", "discrete", &["shader_int64"])], ..told("0.4.0", engine(&[])) };
    assert_eq!(judge(asked, &known).flat, Runs::Yes);
}

#[test]
fn a_laptop_is_judged_by_its_better_card() {
    let inner = card("Intel UHD", "integrated", &["VK_EXT_mesh_shader"], &[]);
    let better = card("NVIDIA RTX 4060", "discrete", &[], &[]);
    let known = versions(&["0.2.1"], &[]);
    let r = judge(told("0.2.1", vec![inner.clone(), better]), &known);
    assert_eq!((r.verdict, r.card.unwrap().name.as_str()), (Verdict::Solid, "NVIDIA RTX 4060"));
    assert_eq!(r.others, ["Intel UHD"]);
    let r = judge(told("0.2.1", vec![inner]), &known);
    assert_eq!((r.verdict, r.solid), (Verdict::Flat, Runs::Soon));
}

#[test]
fn without_an_engine_the_hub_looks_for_itself() {
    let own = vec![seen("Intel UHD", "integrated", &FOR_3D), seen("AMD Radeon", "discrete", &[])];
    let r = judge(Asked { own, ..Asked::default() }, &Versions::default());
    assert_eq!((r.verdict, r.judged_for.as_str()), (Verdict::Solid, "0.2.1"));
    let card = r.card.unwrap();
    assert!(card.name == "AMD Radeon" && card.can.is_empty() && r.checked_by.starts_with("skald-hub"));
}

#[test]
fn too_old_is_only_what_no_version_can_use() {
    let known = versions(&["0.2.1"], &["0.2.1"]);
    let old = card("Intel HD 4000", "integrated", &["Vulkan 1.3"], &["Vulkan 1.3"]);
    let r = judge(told("0.2.1", vec![old]), &known);
    assert_eq!((r.verdict, r.flat, r.driver_page), (Verdict::OldDriver, Runs::Driver, Some(MAKERS[2].1)));
    let odd = Asked { own: vec![seen("Odd", "discrete", &["shader_int64"])], ..Asked::default() };
    let r = judge(odd, &known);
    assert_eq!((r.verdict, r.flat, r.solid), (Verdict::TooOld, Runs::Never, Runs::Never));
}

#[test]
fn a_computer_without_a_driver_still_names_its_card() {
    let names = vec!["AMD Radeon HD 6450".to_string()];
    let r = judge(Asked { names, ..Asked::default() }, &Versions::default());
    assert_eq!((r.verdict, r.driver_page), (Verdict::NoVulkan, Some(MAKERS[1].1)));
    assert_eq!(r.card.unwrap().name, "AMD Radeon HD 6450");
    let slow = card("Microsoft Basic Render Driver", "software", &["x"], &["x"]);
    let names = vec!["NVIDIA GeForce RTX 3060".to_string()];
    let r = judge(Asked { names, ..told("0.2.1", vec![slow]) }, &versions(&["0.2.1"], &[]));
    assert_eq!((r.verdict, r.driver_page), (Verdict::Software, Some(MAKERS[0].1)));
    assert!(!r.able("0.2.1").flat);
}

#[test]
fn the_copied_details_have_no_empty_line_and_say_what_is_missing() {
    let system = "Windows 11 24H2 (26100.1)".into();
    let mut r = laptop();
    r.computer = Machine { processor: "Intel i5".into(), memory_mb: 7900, system };
    let text = r.details();
    for line in [
        "Not yet, but from Skald 0.3.",
        "2D: Yes, from Skald 0.3",
        "Driver: Intel Corporation 101.2145",
        "Processor: Intel i5",
        "Main memory: 7900 MB",
        "System: Windows 11 24H2 (26100.1)",
        "Missing for 2D in Skald 0.2.1: shader_storage_image_read_without_format",
    ] {
        assert!(text.lines().any(|l| l == line), "{line} in\n{text}");
    }
    assert!(!text.contains("Also in") && text.lines().all(|l| !l.trim_end().ends_with(':')), "{text}");
}

#[test]
fn every_answer_has_its_words() {
    let with = |installed| Runs::With { version: "0.3.0".into(), installed };
    let all = [Runs::Yes, with(true), with(false), from("0.3.0"), Runs::Soon, Runs::Never, Runs::Driver];
    let mut r = laptop();
    for lang in [Lang::En, Lang::De] {
        for runs in &all {
            assert!(Report::answer(lang, runs).len() > 1, "{runs:?}");
        }
        for (verdict, runs) in [
            (Verdict::Solid, &all[..2]),
            (Verdict::Flat, &all[2..6]),
            (Verdict::Later, &all[2..5]),
            (Verdict::OldDriver, &all[6..]),
            (Verdict::TooOld, &all[5..6]),
            (Verdict::NoVulkan, &all[6..]),
            (Verdict::Software, &all[6..]),
        ] {
            for lead in runs {
                (r.verdict, r.flat, r.solid) = (verdict, lead.clone(), lead.clone());
                for what in ["title", "about", "here", "short"] {
                    let text = r.word(lang, what);
                    assert!(text.len() > 5 && !text.contains('{'), "{verdict:?} {lead:?} {what}: {text}");
                }
            }
        }
    }
}
