use crate::{Page, Window, state::For};
use egui::{Context, Key, KeyboardShortcut as Short, Modifiers};
use skald_hub_core::Command;

pub const PAGES: [(Page, Key); 5] = [
    (Page::Projects, Key::Num1),
    (Page::Versions, Key::Num2),
    (Page::Pc, Key::Num3),
    (Page::Learn, Key::Num4),
    (Page::Settings, Key::Num5),
];

pub fn handle(w: &mut Window, ctx: &Context) {
    let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&Short::new(m, k)));
    for (page, key) in PAGES {
        if pressed(Modifiers::COMMAND, key) {
            w.go(page);
        }
    }
    if pressed(Modifiers::COMMAND, Key::N) {
        w.go(Page::New);
    }
    if pressed(Modifiers::COMMAND, Key::O) {
        w.pick(ctx, For::Add);
    }
    if pressed(Modifiers::NONE, Key::F5) {
        w.look_again(ctx);
    }
    if !ctx.any_popup_open() && !ctx.text_edit_focused() && pressed(Modifiers::NONE, Key::Escape) {
        back(w);
    }
}

fn back(w: &mut Window) {
    let creating = w.work.find(|c| matches!(c, Command::New { .. })).is_some();
    if !w.notices.close_last() && w.page == Page::New && !creating {
        w.page = Page::Projects;
    }
}
