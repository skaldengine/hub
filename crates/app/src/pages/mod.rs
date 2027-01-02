mod install;
mod new;
mod pc;
mod projects;
mod row;
mod settings;
mod storage;
mod tile;
mod version;
mod versions;
mod welcome;

use crate::{Page, Window, bar, motion, widgets};
use egui::{Frame, Margin, ScrollArea, Ui};

pub use new::easy_first;

const WIDE: f32 = 1040.0;
const SIDE: i8 = 34;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let frame = Frame::new().inner_margin(Margin { left: SIDE, right: 0, top: bar::top(w.own_bar), bottom: 0 });
    frame.show(ui, |ui| motion::rise(ui, ("page", w.page), 10.0, |ui| page(w, ui)));
}

fn page(w: &mut Window, ui: &mut Ui) {
    if matches!(w.page, Page::New | Page::Install) {
        let frame = Frame::new().inner_margin(Margin { right: SIDE, ..Margin::ZERO });
        let show = if w.page == Page::New { new::show } else { install::show };
        frame.show(ui, |ui| show(w, ui));
        return;
    }
    let area = ScrollArea::vertical().id_salt(format!("{:?}", w.page)).auto_shrink([false, false]);
    let area = match w.view.jump.take() {
        Some(y) => area.vertical_scroll_offset(y),
        None => area,
    };
    area.show(ui, |ui| {
        widgets::wide(ui, WIDE.min(ui.available_width() - f32::from(SIDE)), |ui| {
            match w.page {
                Page::Projects | Page::New => projects::show(w, ui),
                Page::Versions | Page::Install => versions::show(w, ui),
                Page::Pc => pc::show(w, ui),
                Page::Settings => settings::show(w, ui),
            }
            ui.add_space(28.0);
        });
    });
}
