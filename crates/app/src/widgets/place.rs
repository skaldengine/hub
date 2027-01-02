use super::{line, text};
use crate::theme;
use egui::{Align, Frame, Label, Layout, Margin, Stroke, Ui, vec2};

pub fn head(ui: &mut Ui, title: &str, about: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add(Label::new(theme::big(title, 27.0, theme::bright(), ui.available_width())));
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
    if !about.is_empty() {
        text(ui, about, theme::soft());
    }
    ui.add_space(14.0);
}

pub fn heading(ui: &mut Ui, title: &str) {
    ui.add_space(14.0);
    ui.add(Label::new(theme::big(title, 16.0, theme::bright(), ui.available_width())));
    ui.add_space(4.0);
}

pub fn wide(ui: &mut Ui, most: f32, add: impl FnOnce(&mut Ui)) {
    let width = ui.available_width().min(most);
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = Frame::new().fill(theme::panel()).stroke(Stroke::new(1.0, theme::line())).corner_radius(14);
    let inside = frame.inner_margin(Margin::symmetric(18, 13)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    inside.inner
}

pub fn setting(ui: &mut Ui, title: &str, about: &str, right: impl FnOnce(&mut Ui)) {
    let size = vec2(ui.available_width(), 48.0);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(size.y);
        right(ui);
        ui.add_space(12.0);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let high = ui.text_style_height(&egui::TextStyle::Body);
                let all = if about.is_empty() { high } else { 2.0 * high };
                ui.add_space(((size.y - all) / 2.0).max(0.0));
                line(ui, title, theme::medium(14.5), theme::bright());
                if !about.is_empty() {
                    line(ui, about, theme::body(13.0), theme::soft());
                }
            });
        });
    });
}
