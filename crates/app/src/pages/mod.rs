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

pub const WIDE: f32 = 900.0;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let frame = Frame::new().inner_margin(Margin { left: 34, right: 34, top: 26, bottom: 0 });
    frame.show(ui, |ui| {
        notices::show(w, ui);
        if w.page == Page::New {
            new::show(w, ui);
            return;
        }
        let area = ScrollArea::vertical().id_salt(format!("{:?}", w.page)).auto_shrink([false, false]);
        area.show(ui, |ui| {
            crate::widgets::wide(ui, WIDE, |ui| {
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
