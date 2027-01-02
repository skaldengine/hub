mod help;

use egui::{Shape, Theme, vec2};
use egui_kittest::kittest::Queryable;
use help::{click, open, settle};
use skald_hub_app::Page;
use skald_hub_core::projects::{self, New};
use skald_hub_trial::Stage;

fn with_three(name: &str) -> Stage {
    let s = Stage::with(name, &["v0.3.0"]);
    s.install("0.3.0");
    for name in ["ant", "bear", "crow"] {
        let new = New { name: name.into(), kind: Some("racing".into()), ..New::default() };
        projects::create(&s.hub, &new, &Default::default()).unwrap();
    }
    s
}

fn animations(h: &help::Test, time: f32) {
    [Theme::Light, Theme::Dark].into_iter().for_each(|t| h.ctx.style_mut_of(t, |s| s.animation_time = time));
}

fn drawn(shape: &Shape, words: &str) -> Option<f32> {
    match shape {
        Shape::Text(t) if t.galley.text() == words => Some(t.pos.y),
        Shape::Vec(all) => all.iter().find_map(|s| drawn(s, words)),
        _ => None,
    }
}

fn height(h: &help::Test, words: &str) -> f32 {
    h.output().shapes.iter().find_map(|s| drawn(&s.shape, words)).unwrap()
}

#[test]
fn sorted_projects_glide_to_their_place_and_then_the_window_rests() {
    let s = with_three("glide");
    let mut h = open(&s, vec2(1100.0, 800.0));
    animations(&h, 0.12);
    h.run();
    let first = height(&h, "ant");
    h.get_by_label("Name").click();
    let mut way = vec![first];
    for _ in 0..20 {
        h.step();
        way.push(height(&h, "ant"));
    }
    let last = way[20];
    assert!(last < first - 150.0, "the oldest project is now the first: {way:?}");
    assert!(way.windows(2).all(|w| w[1] <= w[0]), "it never turns back: {way:?}");
    assert!(way.iter().filter(|y| (last + 1.0..first - 1.0).contains(*y)).count() >= 4, "it jumped: {way:?}");
    for page in [Page::Versions, Page::New, Page::Install, Page::Pc, Page::Settings, Page::Projects] {
        h.state_mut().go(page);
        settle(&mut h);
        h.run_steps(30);
        assert!(h.run() <= 2, "{page:?} never comes to rest");
    }
}

#[test]
fn without_animations_everything_is_in_its_place_at_once() {
    let s = with_three("still");
    let mut h = open(&s, vec2(1100.0, 800.0));
    animations(&h, 0.0);
    settle(&mut h);
    let first = height(&h, "ant");
    h.get_by_label("Name").click();
    h.run_steps(3);
    let at_once = height(&h, "ant");
    h.run_steps(20);
    assert!(at_once < first - 150.0);
    assert_eq!(height(&h, "ant"), at_once);
    click(&mut h, "Versions");
    h.get_by_label("Skald 0.3.0: Details").click();
    h.run_steps(3);
    let at_once = h.get_by_label("Editor and engine").rect();
    h.run_steps(20);
    assert_eq!(h.get_by_label("Editor and engine").rect(), at_once);
}
