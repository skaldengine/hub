use egui::{FontData, FontDefinitions, FontFamily, FontId, FontTweak, epaint::text::VariationCoords};
use egui_phosphor::Variant;

const INTER: &[u8] = include_bytes!("../../../../assets/Inter.ttf");
const BOLD: &str = "inter bold";
const SOLID: &str = "icons solid";

pub fn install(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    let weight = |w: f32| {
        let coords = VariationCoords::new([(b"wght", w)]);
        FontData::from_static(INTER).tweak(FontTweak { coords, ..Default::default() })
    };
    let sign = |v: Variant| {
        let tweak = FontTweak { scale: 1.16, y_offset_factor: 0.09, ..Default::default() };
        FontData::from_static(v.font_bytes()).tweak(tweak)
    };
    for (name, data) in [
        ("inter", weight(430.0)),
        (BOLD, weight(620.0)),
        ("icons", sign(Variant::Regular)),
        (SOLID, sign(Variant::Fill)),
    ] {
        f.font_data.insert(name.into(), data.into());
    }
    let mut set = |k: FontFamily, l: &[&str]| f.families.insert(k, l.iter().map(|s| s.to_string()).collect());
    set(FontFamily::Proportional, &["inter", "icons"]);
    set(FontFamily::Monospace, &["inter", "icons"]);
    set(FontFamily::Name(BOLD.into()), &[BOLD, "icons"]);
    set(FontFamily::Name(SOLID.into()), &[SOLID, "inter"]);
    ctx.set_fonts(f);
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn solid(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SOLID.into()))
}
