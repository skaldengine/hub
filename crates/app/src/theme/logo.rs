use egui::{Color32, ColorImage, Context, Id, Pos2, Rect, TextureHandle, TextureOptions, Ui, pos2};
use std::sync::OnceLock;

const RAVEN: &str = include_str!("../../../../assets/logo.svg");
const WORD: &str = include_str!("../../../../assets/word.svg");
const BOX: f32 = 256.0;
pub const WIDE: f32 = 726.0 / BOX;
const GOLD: Color32 = super::DARK.gold;
const FINE: usize = 8;
const BENDS: usize = 10;

type Loops = Vec<Vec<[f32; 2]>>;

pub fn paint(ui: &Ui, r: Rect) {
    let scale = ui.ctx().pixels_per_point();
    let high = (r.height() * scale).round().clamp(8.0, 1024.0) as usize;
    let wide = (r.height() * WIDE * scale).round() as usize;
    let all = Pos2::ZERO;
    for (name, size, color) in [("raven", [high, high], GOLD), ("word", [wide, high], super::bright())] {
        let t = texture(ui.ctx(), name, size, color);
        let place = Rect::from_min_size(r.min, egui::vec2(size[0] as f32, size[1] as f32) / scale);
        ui.painter().image(t.id(), place, Rect::from_min_max(all, pos2(1.0, 1.0)), Color32::WHITE);
    }
}

pub fn raven_in(ui: &Ui, r: Rect, color: Color32) {
    let edge = (r.height() * ui.ctx().pixels_per_point()).round().clamp(8.0, 1024.0) as usize;
    let t = texture(ui.ctx(), "raven", [edge, edge], color);
    ui.painter().image(t.id(), r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
}

fn texture(ctx: &Context, name: &'static str, size: [usize; 2], color: Color32) -> TextureHandle {
    let id = Id::unique((name, size, color));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let shape = if name == "word" { word() } else { raven() };
    let pixels = raster(shape, size).into_iter().map(|a| color.gamma_multiply(a.min(1.0))).collect();
    let t = ctx.load_texture(name, ColorImage::new(size, pixels), TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

pub fn window_icon() -> egui::IconData {
    const EDGE: usize = 64;
    let raven = raster(raven(), [EDGE, EDGE]);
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

fn raven() -> &'static Loops {
    static ALL: OnceLock<Loops> = OnceLock::new();
    ALL.get_or_init(|| loops(RAVEN))
}

fn word() -> &'static Loops {
    static ALL: OnceLock<Loops> = OnceLock::new();
    ALL.get_or_init(|| loops(WORD))
}

fn loops(svg: &str) -> Loops {
    let d = svg.split(" d=\"").nth(1).and_then(|t| t.split('"').next()).unwrap_or_default();
    let (mut all, mut now): (Loops, Vec<[f32; 2]>) = (vec![], vec![]);
    let starts: Vec<usize> = d.match_indices(|c: char| c.is_ascii_alphabetic()).map(|(i, _)| i).collect();
    for (i, from) in starts.iter().enumerate() {
        let part = &d[*from..starts.get(i + 1).copied().unwrap_or(d.len())];
        let gap = |c: char| c == ',' || c.is_whitespace();
        let n: Vec<f32> = part[1..].split(gap).filter_map(|n| n.parse().ok()).collect();
        let last = now.last().copied().unwrap_or_default();
        match &part[..1] {
            "M" | "L" => now.extend(n.as_chunks::<2>().0),
            "H" => now.extend(n.iter().map(|x| [*x, last[1]])),
            "V" => now.extend(n.iter().map(|y| [last[0], *y])),
            "Q" => {
                for [bx, by, x, y] in n.as_chunks::<4>().0 {
                    let [ax, ay] = now.last().copied().unwrap_or_default();
                    now.extend((1..=BENDS).map(|i| {
                        let t = i as f32 / BENDS as f32;
                        let bend = |a: f32, b: f32, c: f32| (a * (1.0 - t) + 2.0 * b * t) * (1.0 - t) + c * t * t;
                        [bend(ax, *bx, *x), bend(ay, *by, *y)]
                    }));
                }
            }
            _ => all.push(std::mem::take(&mut now)),
        }
    }
    all
}

fn raster(loops: &Loops, [wide, high]: [usize; 2]) -> Vec<f32> {
    let k = high as f32 / BOX;
    let mut out = vec![0.0; wide * high];
    let mut cuts: Vec<f32> = vec![];
    for line in 0..high * FINE {
        let y = (line as f32 + 0.5) / FINE as f32;
        cuts.clear();
        for p in loops {
            for (i, a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                let (ay, by) = (a[1] * k, b[1] * k);
                if (ay <= y) != (by <= y) {
                    cuts.push((a[0] + (b[0] - a[0]) * (y - ay) / (by - ay)) * k);
                }
            }
        }
        cuts.sort_by(f32::total_cmp);
        let row = &mut out[line / FINE * wide..][..wide];
        for c in cuts.as_chunks::<2>().0 {
            let (from, to) = (c[0].clamp(0.0, wide as f32), c[1].clamp(0.0, wide as f32));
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
    fn the_raven_has_a_body_and_an_eye_and_the_word_stands_beside_it() {
        let r = raster(raven(), [64, 64]);
        let share = r.iter().sum::<f32>() / r.len() as f32;
        assert!((0.15..0.6).contains(&share) && r.iter().all(|a| (0.0..=1.001).contains(a)), "{share}");
        assert!(raven().len() > 1, "without the eye");
        assert_eq!(r[0], 0.0);
        let w = raster(word(), [182, 64]);
        let filled = |x: usize| (0..64).map(|y| w[y * 182 + x]).sum::<f32>() > 0.0;
        assert!((0..60).all(|x| !filled(x)) && (70..182).filter(|x| filled(*x)).count() > 90);
    }
}
