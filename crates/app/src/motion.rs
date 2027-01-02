use egui::{Context, Id, Rect, Sense, Theme, Ui, UiBuilder, Vec2, emath::TSTransform, lerp, pos2, vec2};
use std::{fmt::Debug, hash::Hash};

const GLIDE: f32 = 0.26;
const ARRIVE: f32 = 0.28;
const FIRST: f32 = 1.0 / 60.0;
const NEXT: f32 = 0.035;
const MOST: usize = 9;
const RISE: f32 = 12.0;
const LONGEST_STEP: f32 = 0.05;

#[derive(Clone, Copy)]
struct Age {
    age: f32,
    seen: u64,
}

#[derive(Clone, Copy)]
struct Way {
    key: u64,
    from: [f32; 4],
    to: [f32; 4],
    age: f32,
    seen: u64,
}

pub fn obey(ctx: &Context, moves: bool) {
    if !moves {
        [Theme::Light, Theme::Dark].into_iter().for_each(|t| ctx.style_mut_of(t, |s| s.animation_time = 0.0));
    }
}

fn still(ctx: &Context) -> bool {
    ctx.global_style().animation_time <= 0.0
}

fn now(ctx: &Context) -> (u64, f32) {
    (ctx.cumulative_frame_nr(), ctx.input(|i| i.unstable_dt).min(LONGEST_STEP))
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn mix(ui: &Ui, id: Id, on: bool, slow: f32) -> f32 {
    let long = ui.ctx().global_style().animation_time * slow;
    ui.ctx().animate_bool_with_time_and_easing(id, on, long, ease)
}

fn age(ctx: &Context, id: Id, until: f32) -> (f32, bool) {
    let (frame, step) = now(ctx);
    let id = id.with("age");
    let kept: Option<Age> = ctx.data(|d| d.get_temp(id));
    let (age, new) = match kept.filter(|a| a.seen + 1 >= frame) {
        Some(a) if a.seen == frame => (a.age, false),
        Some(a) => (a.age + step, false),
        None if still(ctx) => (f32::MAX, true),
        None => (FIRST, true),
    };
    ctx.data_mut(|d| d.insert_temp(id, Age { age, seen: frame }));
    if age < until {
        ctx.request_repaint();
    }
    (age, new)
}

fn follow(ctx: &Context, id: Id, key: u64, to: [f32; 4]) -> [f32; 4] {
    let (frame, step) = now(ctx);
    let id = id.with("way");
    let fresh = Way { key, from: to, to, age: GLIDE, seen: frame };
    let kept: Option<Way> = ctx.data(|d| d.get_temp(id));
    let mut way = kept.filter(|w| w.seen + 1 >= frame && !still(ctx)).unwrap_or(fresh);
    let at = |w: &Way| {
        let t = ease(w.age / GLIDE);
        std::array::from_fn(|i| lerp(w.from[i]..=w.to[i], t))
    };
    if way.seen != frame {
        way.age += step;
    }
    if way.key == key {
        let moved: [f32; 4] = std::array::from_fn(|i| way.from[i] + to[i] - way.to[i]);
        (way.from, way.to) = (moved, to);
    } else {
        way = Way { key, from: at(&way), to, age: 0.0, seen: frame };
    }
    way.seen = frame;
    ctx.data_mut(|d| d.insert_temp(id, way));
    if way.age < GLIDE {
        ctx.request_repaint();
    }
    at(&way)
}

pub fn glide(ctx: &Context, id: Id, key: impl Hash + Debug, to: Rect) -> Rect {
    let [l, t, r, b] = follow(ctx, id, Id::unique(key).value(), [to.left(), to.top(), to.right(), to.bottom()]);
    Rect::from_min_max(pos2(l, t), pos2(r, b))
}

fn drawn<R>(ui: &mut Ui, by: Vec2, seen: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let moved = TSTransform::from_translation(by);
    let shown = ui.with_visual_transform(moved, |ui| {
        ui.multiply_opacity(seen);
        add(ui)
    });
    shown.inner
}

pub fn rise<R>(ui: &mut Ui, id: impl Hash + Debug, by: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let t = ease(age(ui.ctx(), Id::unique(id), ARRIVE).0 / ARRIVE);
    drawn(ui, vec2(0.0, (1.0 - t) * by), t, add)
}

pub fn lift<R>(ui: &mut Ui, id: impl Hash + Debug, by: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let t = ease(age(ui.ctx(), Id::unique(id), ARRIVE).0 / ARRIVE);
    drawn(ui, vec2(0.0, (1.0 - t) * by), 1.0, add)
}

pub fn item<R>(ui: &mut Ui, list: &str, name: impl Hash + Debug, slot: usize, add: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    let list = Id::unique(list);
    let id = list.with(name);
    let wait = match age(&ctx, list, 0.0).0 < NEXT {
        true => slot.min(MOST) as f32 * NEXT,
        false => 0.0,
    };
    let late = id.with("late");
    if age(&ctx, id, 0.0).1 {
        ctx.data_mut(|d| d.insert_temp(late, wait));
    }
    let wait = ctx.data(|d| d.get_temp(late)).unwrap_or(0.0);
    let t = ease((age(&ctx, id, wait + ARRIVE).0 - wait) / ARRIVE);
    let at = ui.cursor().min;
    let [x, y, ..] = follow(&ctx, id, slot as u64, [at.x, at.y, 0.0, 0.0]);
    let by = vec2(x - at.x, y - at.y + (1.0 - t) * RISE);
    ui.push_id(id, |ui| drawn(ui, by, t, add)).inner
}

pub fn unfold(ui: &mut Ui, id: impl Hash + Debug, open: bool, add: impl FnOnce(&mut Ui)) {
    let id = Id::unique(id);
    let t = mix(ui, id, open, 1.9);
    if t <= 0.0 {
        return;
    }
    let ctx = ui.ctx().clone();
    let full: f32 = ctx.data(|d| d.get_temp(id)).unwrap_or(0.0);
    ui.add_space((t - 1.0) * ui.spacing().item_spacing.y);
    let mut inside = ui.new_child(UiBuilder::new().id_salt(id).max_rect(ui.available_rect_before_wrap()));
    let top = inside.max_rect().top();
    if t < 1.0 {
        let mut clip = inside.clip_rect();
        clip.max.y = clip.max.y.min(top + full * t);
        inside.set_clip_rect(clip);
        inside.multiply_opacity(t);
    }
    add(&mut inside);
    let mut all = inside.min_rect();
    ctx.data_mut(|d| d.insert_temp(id, all.height()));
    all.max.y = top + all.height() * t;
    ui.allocate_rect(all, Sense::hover());
}

pub fn near(ctx: &Context, id: Id, to: f32) -> f32 {
    const FAST: f32 = 12.0;
    let (frame, step) = now(ctx);
    let id = id.with("near");
    let kept: Option<(f32, u64)> = ctx.data(|d| d.get_temp(id));
    let value = match kept.filter(|k| k.1 + 1 >= frame && k.0 <= to && !still(ctx)) {
        Some((v, seen)) if seen == frame => v,
        Some((v, _)) => v + (to - v) * (1.0 - (-step * FAST).exp()),
        None => to,
    };
    ctx.data_mut(|d| d.insert_temp(id, (value, frame)));
    if to - value > 0.001 {
        ctx.request_repaint();
    }
    value
}

pub fn turning(ctx: &Context, id: Id, on: bool) -> f32 {
    const ROUND: f32 = std::f32::consts::TAU;
    const LONG: f32 = 0.8;
    let id = id.with("turn");
    let before: f32 = ctx.data(|d| d.get_temp(id)).unwrap_or(0.0);
    if still(ctx) || !on && before == 0.0 {
        return 0.0;
    }
    let next = before + now(ctx).1 * ROUND / LONG;
    let angle = match next >= ROUND {
        true if on => next - ROUND,
        true => 0.0,
        false => next,
    };
    ctx.data_mut(|d| d.insert_temp(id, angle));
    ctx.request_repaint();
    angle
}
