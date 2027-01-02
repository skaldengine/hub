mod colors;
mod fonts;
pub mod logo;

pub use colors::*;
pub use egui_phosphor::regular as icons;
pub use fonts::{big, body, bold, medium, solid};

use egui::{
    Color32, CornerRadius, Margin, Shadow, Stroke, Style, TextStyle, Theme, ThemePreference, Visuals,
    style::WidgetVisuals, vec2,
};
use skald_hub_core::settings::Appearance;

pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);
    ctx.set_style_of(Theme::Dark, style(visuals(Visuals::dark(), &DARK, 140)));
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
    let mut s = Style { visuals, animation_time: 0.12, ..Default::default() };
    s.text_styles = [
        (TextStyle::Small, body(13.0)),
        (TextStyle::Body, body(14.5)),
        (TextStyle::Button, medium(14.5)),
        (TextStyle::Heading, bold(25.0)),
        (TextStyle::Monospace, body(13.5)),
    ]
    .into();
    let p = &mut s.spacing;
    p.item_spacing = vec2(10.0, 6.0);
    p.button_padding = vec2(12.0, 7.0);
    p.window_margin = Margin::same(20);
    p.menu_margin = Margin::same(6);
    p.menu_spacing = 4.0;
    p.interact_size = vec2(32.0, 32.0);
    p.icon_width = 20.0;
    p.icon_spacing = 10.0;
    p.icon_width_inner = 10.0;
    p.combo_width = 60.0;
    p.combo_height = 320.0;
    p.tooltip_width = 360.0;
    p.scroll.floating = true;
    p.scroll.bar_width = 10.0;
    p.scroll.floating_width = 5.0;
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
        fg_stroke: Stroke::new(1.3, text),
        corner_radius: CornerRadius::same(9),
        expansion: 0.0,
    };
    let none = Color32::TRANSPARENT;
    v.widgets.noninteractive = look(p.paper, p.line, p.bright);
    v.widgets.inactive = look(p.calm, none, p.bright);
    v.widgets.hovered = look(p.calm_hover, none, p.bright);
    v.widgets.active = look(p.calm_hover, none, p.bright);
    v.widgets.open = look(p.calm_hover, none, p.bright);
    v.weak_text_color = Some(p.soft);
    v.selection.bg_fill = p.gold.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.bright);
    v.hyperlink_color = p.bright;
    v.faint_bg_color = p.quiet;
    v.extreme_bg_color = p.panel;
    v.text_edit_bg_color = Some(p.panel);
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.bad;
    v.panel_fill = p.paper;
    v.window_fill = p.panel;
    v.window_stroke = Stroke::NONE;
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(14);
    v.window_shadow = shadow(12, 40, dark);
    v.popup_shadow = shadow(12, 40, dark);
    v.disabled_alpha = 0.45;
    v
}

fn shadow(down: i8, blur: u8, dark: u8) -> Shadow {
    Shadow { offset: [0, down], blur, spread: 0, color: Color32::from_black_alpha(dark) }
}

pub fn floating() -> Shadow {
    Shadow { offset: [0, 8], blur: 28, spread: 0, color: shade(26) }
}
