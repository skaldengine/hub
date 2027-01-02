use egui::{Color32, Context, Theme};
use std::cell::Cell;

const fn c(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

macro_rules! palette {
    ($($name:ident: $dark:literal, $light:literal;)*) => {
        #[derive(Clone, Copy)]
        pub struct Palette {
            $(pub $name: Color32,)*
        }
        pub const DARK: Palette = Palette { $($name: c($dark),)* };
        pub const LIGHT: Palette = Palette { $($name: c($light),)* };
        $(pub fn $name() -> Color32 {
            now().$name
        })*
    };
}

palette! {
    side: 0x0c0c0e, 0xe9e9ed;
    paper: 0x131315, 0xf5f5f7;
    panel: 0x1b1b1e, 0xffffff;
    night: 0x0c0c0e, 0x1b1b1e;
    desk: 0x1b1b1e, 0xe2e2e6;
    quiet: 0x26262a, 0xe6e6ea;
    line: 0x2a2a2f, 0xdedee3;
    edge: 0x5d5d65, 0xa9a9b1;
    bright: 0xededef, 0x131315;
    soft: 0xa5a5ad, 0x5c5c64;
    gold: 0xf2a541, 0xe08a16;
    ink: 0xededef, 0x131315;
    ink_hover: 0xffffff, 0x35353a;
    on_ink: 0x131315, 0xffffff;
    calm: 0x2c2c31, 0xe0e0e5;
    calm_hover: 0x3a3a40, 0xd3d3da;
    amber: 0xf2a541, 0x8a4b00;
    good: 0x79c98a, 0x1a6c3d;
    warn: 0xe9c46a, 0x855000;
    bad: 0xf0716b, 0xb3261e;
    bad_hover: 0xff8b84, 0xc5372e;
    on_bad: 0x1b1408, 0xffffff;
}

thread_local! {
    static IS_LIGHT: Cell<bool> = const { Cell::new(false) };
}

fn now() -> &'static Palette {
    if IS_LIGHT.get() { &LIGHT } else { &DARK }
}

pub fn follow(ctx: &Context) -> bool {
    let light = ctx.theme() == Theme::Light;
    IS_LIGHT.replace(light) != light
}

pub fn veil() -> Color32 {
    Color32::from_black_alpha(if IS_LIGHT.get() { 80 } else { 150 })
}

pub fn shade(a: u8) -> Color32 {
    Color32::from_black_alpha(if IS_LIGHT.get() { a } else { a.saturating_mul(3) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(c: Color32) -> f32 {
        let one = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * one(c.r()) + 0.7152 * one(c.g()) + 0.0722 * one(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (light(a) + 0.05, light(b) + 0.05);
        (a / b).max(b / a)
    }

    #[test]
    fn everything_can_be_read_in_both_palettes() {
        for (name, p) in [("dark", DARK), ("light", LIGHT)] {
            for ink in [p.bright, p.soft, p.amber, p.good, p.warn, p.bad] {
                for ground in [p.side, p.paper, p.panel, p.desk, p.quiet] {
                    let k = contrast(ink, ground);
                    assert!(k >= 4.5, "{name}: {ink:?} on {ground:?} is only {k}");
                }
            }
            for (ink, ground) in [
                (p.on_ink, p.ink),
                (p.on_ink, p.ink_hover),
                (p.bright, p.calm),
                (p.bright, p.calm_hover),
                (p.on_bad, p.bad),
                (p.on_bad, p.bad_hover),
            ] {
                assert!(contrast(ink, ground) >= 4.5, "{name}: {ink:?} on {ground:?}");
            }
        }
    }
}
