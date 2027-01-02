use egui_kittest::{Harness, kittest::Queryable};
use skald_hub_app::{Window, theme};
use skald_hub_core::{Hub, Lang};
use skald_hub_trial::Stage;
use std::time::{Duration, Instant};

pub type Test<'a> = Harness<'a, Window>;

pub fn open(s: &Stage, size: egui::Vec2) -> Test<'static> {
    with(Stage::hub_at(&s.hub.home, &s.server), size)
}

pub fn with(hub: Hub, size: egui::Vec2) -> Test<'static> {
    let mut window = Window::new(hub);
    window.speak(Lang::En);
    let builder = Harness::builder().with_size(size).with_step_dt(0.03).with_context_setup(theme::apply);
    let mut h = builder.build_ui_state(|ui, w: &mut Window| w.ui(ui), window);
    settle(&mut h);
    h
}

pub fn settle(h: &mut Test) {
    let started = Instant::now();
    let mut calm = 0;
    while calm < 6 {
        assert!(started.elapsed() < Duration::from_secs(60), "the window never comes to rest");
        h.step();
        calm = if h.state().idle() { calm + 1 } else { 0 };
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn click(h: &mut Test, name: &str) {
    h.get_by_label(name).click();
    settle(h);
}
