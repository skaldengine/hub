use crate::{Page, Window};
use egui::{Context, Key, Modifiers};
use skald_hub_core::Command;

pub fn handle(w: &mut Window, ctx: &Context) {
    let pressed = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
    if pressed(Key::F5) {
        w.look_again(ctx);
    }
    if !ctx.any_popup_open() && !ctx.text_edit_focused() && pressed(Key::Escape) {
        back(w);
    }
}

fn back(w: &mut Window) {
    let creating = w.work.find(|c| matches!(c, Command::New { .. })).is_some();
    if w.notices.close_last() {
        return;
    }
    match w.page {
        Page::New if !creating => w.go(Page::Projects),
        Page::Install => w.go(Page::Versions),
        _ => {}
    }
}
