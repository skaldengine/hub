mod learn;
mod new;
mod pc;
mod projects;
mod row;
mod settings;
mod versions;
mod welcome;

use crate::{Data, Page, Window, notices};
use egui::{Frame, Margin, ScrollArea, Ui};
use skald_hub_core::card::Verdict;

const WIDE: f32 = 900.0;
const SIDE: i8 = 34;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let right = Frame::new().inner_margin(Margin { right: SIDE, ..Margin::ZERO });
    let frame = Frame::new().inner_margin(Margin { left: SIDE, right: 0, top: 26, bottom: 0 });
    frame.show(ui, |ui| {
        if w.notices.trouble() {
            right.show(ui, |ui| notices::trouble(w, ui));
        }
        if w.page == Page::New {
            right.show(ui, |ui| new::show(w, ui));
            return;
        }
        let area = ScrollArea::vertical().id_salt(format!("{:?}", w.page)).auto_shrink([false, false]);
        area.show(ui, |ui| {
            crate::widgets::wide(ui, WIDE.min(ui.available_width() - f32::from(SIDE)), |ui| {
                match w.page {
                    Page::Projects | Page::New => projects::show(w, ui),
                    Page::Versions => versions::show(w, ui),
                    Page::Pc => pc::show(w, ui),
                    Page::Learn => learn::show(w, ui),
                    Page::Settings => settings::show(w, ui),
                }
                ui.add_space(28.0);
            });
        });
    });
}

pub fn none_runs_solid(data: &Data) -> bool {
    matches!(&data.report, Some(Ok(r)) if r.verdict != Verdict::Solid)
}
