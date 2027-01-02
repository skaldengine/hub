use crate::{Window, shot, theme};
use eframe::{App, Frame, glow};
use egui::{
    Context, Event, Id, LayerId, Modifiers, Order, PointerButton, Pos2, RawInput, Shape, Stroke, Ui, ViewportCommand,
    pos2, vec2,
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
};

const RATE: f64 = 60.0;
const WAY: u32 = 26;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Wait(u32),
    Go(Pos2),
    Press(Pos2),
}

pub fn steps(text: &str) -> Result<Vec<Step>, String> {
    let number = |t: &str| t.parse::<f32>().map_err(|e| format!("{t}: {e}"));
    let place = |t: &str| {
        let (x, y) = t.split_once('x').ok_or(format!("{t}: for example 90x118"))?;
        Ok::<_, String>(pos2(number(x)?, number(y)?))
    };
    let one = |t: &str| match t.strip_prefix('~') {
        Some(t) => place(t).map(Step::Go),
        None if t.contains('x') => place(t).map(Step::Press),
        None => number(t).map(|n| Step::Wait(n as u32)),
    };
    text.split_whitespace().map(one).collect()
}

pub struct Film {
    window: Window,
    folder: PathBuf,
    moves: Vec<Vec<Event>>,
    mouse: Pos2,
    asked: u32,
    saved: Arc<AtomicU32>,
    time: Option<f64>,
}

impl Film {
    pub fn new(window: Window, folder: PathBuf, steps: &[Step]) -> Self {
        let mouse = pos2(640.0, 620.0);
        let moves = plan(steps, mouse);
        std::fs::create_dir_all(&folder).ok();
        Self { window, folder, moves, mouse, asked: 0, saved: Arc::default(), time: None }
    }
}

fn plan(steps: &[Step], mut at: Pos2) -> Vec<Vec<Event>> {
    let mut all = vec![];
    for step in steps {
        let to = match *step {
            Step::Wait(n) => {
                all.extend((0..n).map(|_| vec![]));
                continue;
            }
            Step::Go(to) | Step::Press(to) => to,
        };
        let from = at;
        all.extend((1..=WAY).map(|i| {
            let t = i as f32 / WAY as f32;
            vec![Event::PointerMoved(from + (to - from) * (t * t * (3.0 - 2.0 * t)))]
        }));
        if matches!(step, Step::Press(_)) {
            let button = |pressed| {
                let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
                vec![Event::PointerButton { pos: to, button, pressed, modifiers }]
            };
            all.extend([vec![], vec![], button(true), vec![], vec![], vec![], button(false)]);
        }
        at = to;
    }
    all
}

fn arrow(ctx: &Context, at: Pos2) {
    let outline = [(0.0, 0.0), (0.0, 16.5), (3.9, 13.0), (6.6, 19.0), (9.3, 17.8), (6.7, 12.0), (11.8, 11.6)];
    let points: Vec<Pos2> = outline.iter().map(|(x, y)| at + vec2(*x, *y)).collect();
    let (white, black) = (theme::LIGHT.panel, theme::LIGHT.bright);
    let layer = ctx.layer_painter(LayerId::new(Order::Debug, Id::unique("mouse")));
    let inner = vec![points[0], points[1], points[2], points[6]];
    layer.add(Shape::convex_polygon(inner, white, Stroke::NONE));
    layer.add(Shape::convex_polygon(vec![points[2], points[3], points[4], points[5]], white, Stroke::NONE));
    layer.add(Shape::closed_line(points, Stroke::new(1.2, black)));
}

impl App for Film {
    fn logic(&mut self, ctx: &Context, _: &mut Frame) {
        shot::draw_unseen(ctx);
    }
    fn raw_input_hook(&mut self, _: &Context, input: &mut RawInput) {
        let mouse = |e: &Event| {
            matches!(
                e,
                Event::PointerMoved(_) | Event::PointerButton { .. } | Event::MouseMoved(_) | Event::PointerGone
            )
        };
        input.events.retain(|e| !mouse(e));
        input.focused = true;
        let now = input.time.unwrap_or_default();
        let Some(time) = self.time.or_else(|| self.window.idle().then_some(now)) else { return };
        self.time = Some(time + 1.0 / RATE);
        input.time = self.time;
        if (self.asked as usize) < self.moves.len() {
            let events = std::mem::take(&mut self.moves[self.asked as usize]);
            if let Some(Event::PointerMoved(at)) = events.first() {
                self.mouse = *at;
            }
            input.events.extend(events);
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut Frame) {
        self.window.ui(ui);
        let ctx = ui.ctx().clone();
        ctx.request_repaint();
        if self.time.is_none() {
            return;
        }
        arrow(&ctx, self.mouse);
        if (self.asked as usize) < self.moves.len() {
            self.asked += 1;
            let (file, saved) = (self.folder.join(format!("{:04}.png", self.asked)), self.saved.clone());
            ctx.request_screenshot(move |image| {
                let [w, h] = image.resolution();
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
                let saved = saved.clone();
                std::thread::spawn(move || {
                    image::save_buffer(file, &bytes, w as u32, h as u32, image::ColorType::Rgb8).ok();
                    saved.fetch_add(1, Relaxed);
                });
            });
        } else if self.saved.load(Relaxed) >= self.asked {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
    fn on_exit(&mut self, _: Option<&glow::Context>) {
        self.window.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_follows_its_steps() {
        let all = steps("3 ~90x118 90x118").unwrap();
        assert_eq!(all, [Step::Wait(3), Step::Go(pos2(90.0, 118.0)), Step::Press(pos2(90.0, 118.0))]);
        assert!(steps("here").is_err());
        let moves = plan(&all, pos2(0.0, 0.0));
        assert_eq!(moves.len(), 3 + 2 * WAY as usize + 7);
        let pressed = |e: &&Event| matches!(e, Event::PointerButton { pressed: true, .. });
        assert_eq!(moves.iter().flatten().filter(pressed).count(), 1);
    }
}
