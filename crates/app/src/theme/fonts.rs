use egui::{
    Align, Color32, FontData, FontDefinitions, FontFamily, FontId, FontTweak,
    epaint::text::{LayoutJob, TextFormat, TextWrapping, VariationCoords},
};
use egui_phosphor::Variant;

const HOST: &[u8] = include_bytes!("../../../../assets/HostGrotesk.ttf");
const INTER: &[u8] = include_bytes!("../../../../assets/Inter.ttf");
const MEDIUM: &str = "medium";
const BOLD: &str = "bold";
const SOLID: &str = "icons solid";

pub fn install(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    let weight = |bytes: &'static [u8], w: f32| {
        let coords = VariationCoords::new([(b"wght", w)]);
        FontData::from_static(bytes).tweak(FontTweak { coords, ..Default::default() })
    };
    let sign = |v: Variant| {
        let tweak = FontTweak { scale: 1.16, y_offset_factor: 0.09, ..Default::default() };
        FontData::from_static(v.font_bytes()).tweak(tweak)
    };
    for (name, data) in [
        ("host", weight(HOST, 400.0)),
        (MEDIUM, weight(HOST, 500.0)),
        (BOLD, weight(HOST, 600.0)),
        ("inter", weight(INTER, 430.0)),
        ("inter bold", weight(INTER, 600.0)),
        ("icons", sign(Variant::Regular)),
        (SOLID, sign(Variant::Fill)),
    ] {
        f.font_data.insert(name.into(), data.into());
    }
    let mut set = |k: FontFamily, l: &[&str]| f.families.insert(k, l.iter().map(|s| s.to_string()).collect());
    set(FontFamily::Proportional, &["host", "inter", "icons"]);
    set(FontFamily::Monospace, &["inter", "icons"]);
    set(FontFamily::Name(MEDIUM.into()), &[MEDIUM, "inter", "icons"]);
    set(FontFamily::Name(BOLD.into()), &[BOLD, "inter bold", "icons"]);
    set(FontFamily::Name(SOLID.into()), &[SOLID, "inter"]);
    ctx.set_fonts(f);
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn solid(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SOLID.into()))
}

pub fn big(words: &str, size: f32, color: Color32, wide: f32) -> LayoutJob {
    let tight = if size >= 22.0 { -0.02 } else { -0.01 };
    let line_height = Some((size * 1.22).round());
    let format = TextFormat {
        font_id: bold(size),
        extra_letter_spacing: size * tight,
        line_height,
        color,
        valign: Align::Center,
        ..Default::default()
    };
    let mut job = LayoutJob::single_section(words.into(), format);
    job.wrap = TextWrapping { max_width: wide.max(40.0), max_rows: 3, ..Default::default() };
    job
}
