#[cfg(not(windows))]
#[path = "other.rs"]
mod system;
#[cfg(windows)]
#[path = "windows.rs"]
mod system;

use crate::{Window, side, theme};
use egui::{
    Area, Color32, Context, Id, Order, Painter, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, ViewportCommand,
    WidgetInfo, emath::GuiRounding, pos2, vec2,
};

pub use system::{install, may_be_own, moves};

pub const HIGH: f32 = 36.0;
const LOGO: f32 = 60.0;
const BUTTON: f32 = 46.0;
const RED: Color32 = Color32::from_rgb(0xc4, 0x2b, 0x1c);

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Small,
    Large,
    Close,
}

pub fn top(own: bool) -> i8 {
    if own { HIGH as i8 + 10 } else { 26 }
}

pub fn under(ui: &mut Ui) {
    let all = ui.ctx().content_rect();
    let strip = Rect::from_min_size(all.min, vec2(all.width(), HIGH));
    let logo = Rect::from_min_size(all.min, vec2(side::WIDE, LOGO));
    system::hold(ui, [strip, logo], BUTTON);
}

pub fn over(w: &Window, ctx: &Context) {
    let all = ctx.content_rect();
    let large = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let at = pos2(all.right() - 3.0 * BUTTON, all.top());
    Area::new(Id::unique("bar")).order(Order::Tooltip).fixed_pos(at).constrain(false).show(ctx, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.horizontal(|ui| {
            let size = w.say.t(if large { "app.restore" } else { "app.maximise" });
            if button(ui, Sign::Small, w.say.t("app.minimise"), large).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
            if button(ui, Sign::Large, size, large).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!large));
            }
            if button(ui, Sign::Close, w.say.t("app.close_window"), large).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
    });
    system::edges(ctx, large);
}

fn button(ui: &mut Ui, sign: Sign, name: &str, large: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(BUTTON, HIGH - 2.0), Sense::CLICK);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let (mut hot, mut down) = (resp.hovered(), resp.is_pointer_button_down_on());
    if sign == Sign::Large {
        let told = system::large_button();
        (hot, down) = (hot || told.0, down || told.1);
    }
    let fill = match (sign, down, hot) {
        (Sign::Close, true, _) => RED.gamma_multiply(0.85),
        (Sign::Close, _, true) => RED,
        (_, true, _) => theme::calm_hover(),
        (_, _, true) => theme::calm(),
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(r, 0.0, fill);
    let ink = match (sign, hot || down) {
        (Sign::Close, true) => Color32::WHITE,
        (_, true) => theme::bright(),
        _ => theme::soft(),
    };
    draw(ui.painter(), sign, r, ink, large);
    resp
}

fn draw(p: &Painter, sign: Sign, r: Rect, ink: Color32, large: bool) {
    let line = Stroke::new(1.0, ink);
    let middle = r.center().round_to_pixel_center(p.pixels_per_point());
    let square = Rect::from_center_size(middle, vec2(10.0, 10.0));
    match sign {
        Sign::Small => {
            p.hline(square.x_range(), middle.y, line);
        }
        Sign::Large if large => {
            let front = Rect::from_min_max(square.min + vec2(0.0, 2.0), square.max - vec2(2.0, 0.0));
            p.rect_stroke(front, 1.5, line, StrokeKind::Middle);
            let back = [square.left_top() + vec2(2.5, 0.0), square.right_top(), square.right_bottom() - vec2(0.0, 2.5)];
            p.line(back.to_vec(), line);
        }
        Sign::Large => {
            p.rect_stroke(square, 1.5, line, StrokeKind::Middle);
        }
        Sign::Close => {
            p.line_segment([square.left_top(), square.right_bottom()], line);
            p.line_segment([square.right_top(), square.left_bottom()], line);
        }
    }
}
