use crate::theme;
use egui::{
    Context, CursorIcon, Id, LayerId, Order, Rect, Sense, Stroke, StrokeKind, Ui, ViewportCommand,
    viewport::ResizeDirection as To,
};

const EDGE: f32 = 6.0;

pub fn may_be_own() -> bool {
    ["XDG_CURRENT_DESKTOP", "WAYLAND_DISPLAY"].iter().any(|n| std::env::var_os(n).is_some_and(|v| !v.is_empty()))
}

pub fn moves() -> bool {
    true
}

pub fn install(_: &eframe::CreationContext) {}

pub fn large_button() -> (bool, bool) {
    (false, false)
}

pub fn hold(ui: &mut Ui, areas: [Rect; 2], _: f32) {
    for (i, r) in areas.into_iter().enumerate() {
        let resp = ui.interact(r, Id::unique(("bar", i)), Sense::CLICK | Sense::DRAG);
        if resp.double_clicked() {
            let large = ui.input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!large));
        } else if resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }
}

pub fn edges(ctx: &Context, large: bool) {
    if large {
        return;
    }
    let all = ctx.content_rect();
    let layer = LayerId::new(Order::Tooltip, Id::unique("edge"));
    ctx.layer_painter(layer).rect_stroke(all, 0.0, Stroke::new(1.0, theme::edge()), StrokeKind::Inside);
    let Some(at) = ctx.input(|i| i.pointer.latest_pos()).filter(|p| all.contains(*p)) else { return };
    let near =
        [at.x < all.left() + EDGE, at.x > all.right() - EDGE, at.y < all.top() + EDGE, at.y > all.bottom() - EDGE];
    let (to, cursor) = match near {
        [true, _, true, _] => (To::NorthWest, CursorIcon::ResizeNorthWest),
        [true, _, _, true] => (To::SouthWest, CursorIcon::ResizeSouthWest),
        [_, true, true, _] => (To::NorthEast, CursorIcon::ResizeNorthEast),
        [_, true, _, true] => (To::SouthEast, CursorIcon::ResizeSouthEast),
        [true, ..] => (To::West, CursorIcon::ResizeWest),
        [_, true, ..] => (To::East, CursorIcon::ResizeEast),
        [_, _, true, _] => (To::North, CursorIcon::ResizeNorth),
        [.., true] => (To::South, CursorIcon::ResizeSouth),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(to));
    }
}
