use super::read::{Block, Line, Piece, read};
use crate::theme;
use egui::{Color32, CornerRadius, FontId, Frame, Hyperlink, Id, Label, Layout, Margin, RichText, Stroke, Ui, vec2};
use std::sync::Arc;

const STEP: f32 = 20.0;

pub fn show(ui: &mut Ui, text: &str) {
    let id = Id::unique("notes");
    let kept = ui.data(|d| d.get_temp::<Arc<(String, Vec<Block>)>>(id)).filter(|k| k.0 == text);
    let notes = kept.unwrap_or_else(|| {
        let new = Arc::new((text.to_string(), read(text)));
        ui.data_mut(|d| d.insert_temp(id, new.clone()));
        new
    });
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 22.0;
        for block in &notes.1 {
            one(ui, block);
        }
    });
}

fn one(ui: &mut Ui, block: &Block) {
    match block {
        Block::Title(level, line) => {
            let size = [20.0, 17.5, 15.5][usize::from(level.saturating_sub(1).min(2))];
            ui.add_space(12.0);
            flow(ui, line, &|_| theme::bold(size), theme::bright());
            ui.add_space(4.0);
        }
        Block::Text(line) => {
            text(ui, line);
            ui.add_space(6.0);
        }
        Block::Item { deep, mark, line } => item(ui, *deep, *mark, line),
        Block::Quote(line) => {
            let frame = Frame::new().fill(theme::quiet()).corner_radius(CornerRadius::same(10));
            frame.inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                text(ui, line);
            });
            ui.add_space(6.0);
        }
        Block::Code(code) => {
            let frame = Frame::new().fill(theme::quiet()).stroke(Stroke::new(1.0, theme::line())).corner_radius(10);
            frame.inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(Label::new(RichText::new(code).monospace().color(theme::bright())).selectable(true).wrap());
            });
            ui.add_space(8.0);
        }
        Block::Table(rows) => table(ui, rows),
        Block::Rule => drop(ui.separator()),
    }
}

fn item(ui: &mut Ui, deep: usize, mark: Option<u64>, line: &Line) {
    let left = STEP * deep.saturating_sub(1).min(4) as f32;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(left);
        let mark = match mark {
            None => "•".into(),
            Some(0) => String::new(),
            Some(n) => format!("{n}."),
        };
        let wide = if mark.len() > 3 { STEP + 8.0 } else { STEP + 2.0 };
        ui.allocate_ui_with_layout(vec2(wide, 22.0), Layout::left_to_right(egui::Align::Min), |ui| {
            ui.set_min_width(wide);
            ui.label(RichText::new(mark).color(theme::amber()));
        });
        ui.vertical(|ui| text(ui, line));
    });
    ui.add_space(1.0);
}

fn table(ui: &mut Ui, rows: &[Vec<Line>]) {
    let count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let long = |l: &Line| l.iter().map(|p| p.text.chars().count()).sum::<usize>() as f32;
    let widest = |i: usize| rows.iter().filter_map(|r| r.get(i)).map(long).fold(6.0, f32::max).min(48.0);
    let shares: Vec<f32> = (0..count).map(widest).collect();
    let all: f32 = shares.iter().sum();
    let room = ui.available_width() - 12.0 * count as f32;
    for row in rows {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (cell, share) in row.iter().zip(&shares) {
                let wide = room * share / all;
                ui.allocate_ui_with_layout(vec2(wide, 0.0), Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(wide);
                    text(ui, cell);
                });
            }
        });
        ui.separator();
    }
    ui.add_space(6.0);
}

fn text(ui: &mut Ui, line: &Line) {
    flow(ui, line, &|p| if p.bold { theme::bold(14.5) } else { theme::body(14.5) }, theme::bright());
}

fn flow(ui: &mut Ui, line: &Line, font: &dyn Fn(&Piece) -> FontId, ink: Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 3.0);
        for p in line {
            let ink = if p.bold { theme::bright() } else { ink };
            let mut words = RichText::new(&p.text).font(font(p)).color(ink);
            if p.code {
                words = words.background_color(theme::quiet()).color(theme::bright());
            }
            match &p.link {
                Some(url) => {
                    let link = Hyperlink::from_label_and_url(words.color(theme::bright()), url);
                    ui.add(link.open_in_new_tab(true));
                }
                None => drop(ui.label(words)),
            }
        }
    });
}
