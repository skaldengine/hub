use egui::{Color32, ColorImage, Context, Id, Pos2, Rect, TextureHandle, TextureOptions, Ui, pos2};
use std::sync::OnceLock;

const SVG: &str = include_str!("../../../../assets/logo.svg");
const BOX: f32 = 256.0;
const GOLD: Color32 = super::DARK.logo;
const FINE: usize = 8;

pub fn paint(ui: &Ui, r: Rect) {
    let px = (r.width() * ui.ctx().pixels_per_point()).round().clamp(8.0, 1024.0) as usize;
    let t = texture(ui.ctx(), px);
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    ui.painter().image(t.id(), r, uv, Color32::WHITE);
}
fn texture(ctx: &Context, px: usize) -> TextureHandle {
    let id = Id::unique(("logo", px, super::logo()));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let img = ColorImage::new([px, px], raster(px).into_iter().map(|a| super::logo().gamma_multiply(a)).collect());
    let t = ctx.load_texture("logo", img, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}
pub fn window_icon() -> egui::IconData {
    const EDGE: usize = 64;
    let raven = raster(EDGE);
    let back = [0x14, 0x18, 0x1f];
    let mut rgba = Vec::with_capacity(EDGE * EDGE * 4);
    for (i, a) in raven.iter().enumerate() {
        let far = |v: usize| (v as f32 + 0.5 - EDGE as f32 / 2.0).abs() - (EDGE as f32 / 2.0 - 12.0);
        let (x, y) = (far(i % EDGE).max(0.0), far(i / EDGE).max(0.0));
        let whole = (12.5 - x.hypot(y)).clamp(0.0, 1.0);
        let gold = [GOLD.r(), GOLD.g(), GOLD.b()];
        rgba.extend((0..3).map(|c| (back[c] as f32 + (gold[c] as f32 - back[c] as f32) * a.min(1.0)) as u8));
        rgba.push((whole * 255.0) as u8);
    }
    egui::IconData { rgba, width: EDGE as u32, height: EDGE as u32 }
}

fn loops() -> &'static [Vec<[f32; 2]>] {
    static ALL: OnceLock<Vec<Vec<[f32; 2]>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let d = SVG.split(" d=\"").nth(1).and_then(|t| t.split('"').next()).unwrap_or_default();
        let one = |t: &str| {
            let gap = |c: char| c.is_ascii_alphabetic() || c.is_whitespace() || c == ',';
            let n: Vec<f32> = t.split(gap).filter_map(|n| n.parse().ok()).collect();
            n.as_chunks::<2>().0.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>()
        };
        d.split('Z').map(one).filter(|p| p.len() > 2).collect()
    })
}
fn raster(px: usize) -> Vec<f32> {
    let k = px as f32 / BOX;
    let mut out = vec![0.0; px * px];
    let mut cuts: Vec<f32> = vec![];
    for line in 0..px * FINE {
        let y = (line as f32 + 0.5) / FINE as f32;
        cuts.clear();
        for p in loops() {
            for (i, a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                let (ay, by) = (a[1] * k, b[1] * k);
                if (ay <= y) != (by <= y) {
                    cuts.push((a[0] + (b[0] - a[0]) * (y - ay) / (by - ay)) * k);
                }
            }
        }
        cuts.sort_by(f32::total_cmp);
        let row = &mut out[line / FINE * px..][..px];
        for c in cuts.as_chunks::<2>().0 {
            let (from, to) = (c[0].clamp(0.0, px as f32), c[1].clamp(0.0, px as f32));
            for (x, v) in row.iter_mut().enumerate().take(to.ceil() as usize).skip(from as usize) {
                *v += (to.min(x as f32 + 1.0) - from.max(x as f32)).max(0.0) / FINE as f32;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_raven_has_a_body_and_an_eye() {
        let r = raster(64);
        let share = r.iter().sum::<f32>() / r.len() as f32;
        assert!((0.15..0.6).contains(&share) && r.iter().all(|a| (0.0..=1.001).contains(a)), "{share}");
        assert!(loops().len() > 1, "without the eye");
        assert_eq!(r[0], 0.0);
    }
}
