mod colors;
mod fonts;
pub mod logo;

pub use colors::*;
pub use egui_phosphor::regular as icons;
pub use fonts::{body, bold, solid};

use egui::{CornerRadius, Margin, Shadow, Stroke, Style, TextStyle, Visuals, style::WidgetVisuals, vec2};

pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, style());
}

fn style() -> Style {
    let mut s = Style { visuals: visuals(), animation_time: 0.09, ..Default::default() };
    s.text_styles = [
        (TextStyle::Small, body(12.0)),
        (TextStyle::Body, body(13.5)),
        (TextStyle::Button, body(13.5)),
        (TextStyle::Heading, bold(22.0)),
        (TextStyle::Monospace, body(12.5)),
    ]
    .into();
    let p = &mut s.spacing;
    p.item_spacing = vec2(8.0, 6.0);
    p.button_padding = vec2(10.0, 6.0);
    p.window_margin = Margin::same(22);
    p.menu_margin = Margin::same(6);
    p.menu_spacing = 3.0;
    p.interact_size = vec2(30.0, 30.0);
    p.icon_width = 18.0;
    p.icon_spacing = 9.0;
    p.icon_width_inner = 10.0;
    p.combo_width = 60.0;
    p.combo_height = 320.0;
    p.tooltip_width = 340.0;
    p.scroll.floating = true;
    p.scroll.bar_width = 9.0;
    p.scroll.floating_width = 4.0;
    p.scroll.floating_allocated_width = 0.0;
    p.scroll.foreground_color = false;
    s.interaction.tooltip_delay = 0.45;
    s.interaction.selectable_labels = false;
    s
}

fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    let look = |fill, line, text| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, line),
        fg_stroke: Stroke::new(1.2, text),
        corner_radius: CornerRadius::same(5),
        expansion: 0.0,
    };
    v.widgets.noninteractive = look(PANEL, LINE, TEXT);
    v.widgets.inactive = look(RAISED, LINE, TEXT);
    v.widgets.hovered = look(HOVER, EDGE, BRIGHT);
    v.widgets.active = look(PRESSED, ACCENT, BRIGHT);
    v.widgets.open = look(HOVER, EDGE, BRIGHT);
    v.weak_text_color = Some(WEAK);
    v.selection.bg_fill = SELECT;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = LINK;
    v.faint_bg_color = STRIPE;
    v.extreme_bg_color = WELL;
    v.text_edit_bg_color = Some(WELL);
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    v.panel_fill = PANEL;
    v.window_fill = POPUP;
    v.window_stroke = Stroke::new(1.0, EDGE);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    v.window_shadow = Shadow { offset: [0, 14], blur: 36, spread: 0, color: shade(130) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: shade(110) };
    v.disabled_alpha = 0.45;
    v
}
