mod colors;
mod fonts;
pub mod logo;

pub use colors::*;
pub use egui_phosphor::regular as icons;
pub use fonts::{body, bold, solid};

use egui::{
    Color32, CornerRadius, Margin, Shadow, Stroke, Style, TextStyle, Theme, ThemePreference, Visuals,
    style::WidgetVisuals, vec2,
};
use skald_hub_core::settings::Appearance;

pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);
    ctx.set_style_of(Theme::Dark, style(visuals(Visuals::dark(), &DARK, 130)));
    ctx.set_style_of(Theme::Light, style(visuals(Visuals::light(), &LIGHT, 45)));
}

pub fn wear(ctx: &egui::Context, wish: Appearance) -> bool {
    ctx.set_theme(match wish {
        Appearance::System => ThemePreference::System,
        Appearance::Light => ThemePreference::Light,
        Appearance::Dark => ThemePreference::Dark,
    });
    follow(ctx)
}

fn style(visuals: Visuals) -> Style {
    let mut s = Style { visuals, animation_time: 0.09, ..Default::default() };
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

fn visuals(mut v: Visuals, p: &Palette, dark: u8) -> Visuals {
    let look = |fill, line, text| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, line),
        fg_stroke: Stroke::new(1.2, text),
        corner_radius: CornerRadius::same(5),
        expansion: 0.0,
    };
    v.widgets.noninteractive = look(p.panel, p.line, p.text);
    v.widgets.inactive = look(p.raised, p.line, p.text);
    v.widgets.hovered = look(p.hover, p.edge, p.bright);
    v.widgets.active = look(p.pressed, p.accent_ink, p.bright);
    v.widgets.open = look(p.hover, p.edge, p.bright);
    v.weak_text_color = Some(p.weak);
    v.selection.bg_fill = p.select;
    v.selection.stroke = Stroke::new(1.0, p.accent_ink);
    v.hyperlink_color = p.link;
    v.faint_bg_color = p.stripe;
    v.extreme_bg_color = p.well;
    v.code_bg_color = p.well;
    v.text_edit_bg_color = Some(p.well);
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.bad;
    v.panel_fill = p.panel;
    v.window_fill = p.popup;
    v.window_stroke = Stroke::new(1.0, p.edge);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    v.window_shadow = Shadow { offset: [0, 14], blur: 36, spread: 0, color: Color32::from_black_alpha(dark) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(dark) };
    v.disabled_alpha = 0.45;
    v
}
