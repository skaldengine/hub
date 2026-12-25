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
    gap: 0x0a0d12, 0xebe7e0;
    panel: 0x14181f, 0xf6f4f0;
    stripe: 0x171c24, 0xfdfcfa;
    raised: 0x1d232d, 0xffffff;
    hover: 0x283040, 0xf0ebe2;
    pressed: 0x323c4f, 0xe5ddd0;
    well: 0x0c1016, 0xece8e1;
    popup: 0x191e27, 0xffffff;
    line: 0x222936, 0xddd7cc;
    edge: 0x364154, 0xb9b0a1;
    bright: 0xf2f5fa, 0x1b1813;
    text: 0xcbd3df, 0x3d382f;
    weak: 0x8f9cb0, 0x645d51;
    faint: 0x808da1, 0x696256;
    accent: 0xf2b266, 0xeea34a;
    accent_hover: 0xffc580, 0xf6b566;
    accent_dim: 0xc08c50, 0xdd9235;
    accent_ink: 0xf2b266, 0x8a4b00;
    on_accent: 0x1b1408, 0x1b1408;
    select: 0x3b3225, 0xfbe6c8;
    link: 0x8fb8f6, 0x1d5bb8;
    good: 0x79c98a, 0x1a6c3d;
    warn: 0xe9c46a, 0x855000;
    bad: 0xf0716b, 0xb3261e;
    bad_hover: 0xff8b84, 0xc5372e;
    on_bad: 0x1b1408, 0xffffff;
    logo: 0xf2a541, 0xb0640c;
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

pub fn shade(a: u8) -> Color32 {
    Color32::from_black_alpha(if IS_LIGHT.get() { a / 3 } else { a })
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
            for ink in [p.bright, p.text, p.weak, p.faint, p.accent_ink, p.link, p.good, p.warn, p.bad] {
                for ground in [p.gap, p.panel, p.stripe, p.raised, p.well, p.popup] {
                    let k = contrast(ink, ground);
                    assert!(k >= 4.5, "{name}: {ink:?} on {ground:?} is only {k}");
                }
            }
            for (ink, ground) in [
                (p.on_accent, p.accent),
                (p.on_accent, p.accent_hover),
                (p.on_accent, p.accent_dim),
                (p.on_bad, p.bad),
                (p.on_bad, p.bad_hover),
                (p.accent_ink, p.select),
            ] {
                assert!(contrast(ink, ground) >= 4.5, "{name}: {ink:?} on {ground:?}");
            }
        }
    }
}
