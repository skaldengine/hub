use crate::{
    Page, Window,
    form::Plan,
    pictures,
    state::For,
    theme::{self, icons},
    widgets::{self, Look, Tile},
};
use egui::{CentralPanel, Frame, Key, Margin, Panel, RichText, ScrollArea, Ui};
use skald_hub_core::{Command, engine::Kind};

const GAP: f32 = 12.0;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let mut back = false;
    ui.horizontal(|ui| {
        back = widgets::icon_button(ui, icons::ARROW_LEFT, w.say.t("app.back")).clicked();
        ui.label(RichText::new(w.say.t("new.title")).font(theme::bold(24.0)).color(theme::bright()));
    });
    if back {
        w.page = Page::Projects;
    }
    ui.add_space(12.0);
    let version = w.form.version.clone().or_else(|| w.data.versions.installed.first().map(|v| v.id.clone()));
    let Some(version) = version else {
        widgets::text(ui, w.say.t("new.none"), theme::warn());
        if widgets::button(ui, Look::Main, None, w.say.t("new.to_versions")).clicked() {
            w.go(Page::Versions);
        }
        return;
    };
    w.form.version = Some(version.clone());
    let kinds = w.data.kinds.get(&version).cloned();
    if kinds.is_none() {
        let ask = Command::Kinds { version: Some(version.clone()) };
        if w.work.find(|c| *c == ask).is_none() {
            w.data.kinds.insert(version.clone(), vec![]);
            w.start(ui.ctx(), ask);
        }
    }
    let kinds = kinds.unwrap_or_default();
    if !kinds.is_empty() && !kinds.iter().any(|k| k.name == w.form.kind) {
        w.form.kind = kinds[0].name.clone();
    }
    let frame = Frame::new().inner_margin(Margin { left: 26, right: 0, top: 0, bottom: 20 });
    Panel::right("form").exact_size(306.0).resizable(false).show_separator_line(false).frame(frame).show(ui, |ui| {
        ScrollArea::vertical().id_salt("form").show(ui, |ui| form(w, ui, &kinds));
    });
    CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
        ScrollArea::vertical().id_salt("kinds").auto_shrink([false, false]).show(ui, |ui| {
            if kinds.is_empty() {
                ui.spinner();
            }
            let able = w.able(&version);
            let (flat, solid): (Vec<Kind>, Vec<Kind>) = kinds.into_iter().partition(|k| k.flat);
            let groups = [("new.solid", solid, able.solid), ("new.flat", flat, able.flat)];
            let order = if able.solid { [0, 1] } else { [1, 0] };
            for i in order {
                let (title, all, runs) = &groups[i];
                if !all.is_empty() {
                    group(w, ui, title, all, *runs);
                }
            }
            ui.add_space(20.0);
        });
    });
}

fn group(w: &mut Window, ui: &mut Ui, title: &str, kinds: &[Kind], runs: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(w.say.t(title)).font(theme::bold(14.5)).color(theme::bright()));
        if !runs {
            widgets::badge(ui, w.say.t("new.not_here"), theme::warn());
        }
    });
    ui.add_space(4.0);
    let all = ui.available_width() - 14.0;
    let count = ((all + GAP) / (190.0 + GAP)).floor().max(1.0) as usize;
    let wide = ((all + GAP) / count as f32 - GAP).floor();
    for line in kinds.chunks(count) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            ui.add_space(3.0);
            for k in line {
                let (title, about) = w.say.kind(&k.name, &k.about);
                let picture = pictures::kind(ui.ctx(), &k.name);
                let on = w.form.kind == k.name;
                let tile = Tile { title: &title, about: &about, picture, icon: icons::GAME_CONTROLLER, on };
                if widgets::tile(ui, wide, &tile).clicked() {
                    w.form.kind = k.name.clone();
                    w.form.chosen = true;
                }
            }
        });
        ui.add_space(GAP - 6.0);
    }
    ui.add_space(12.0);
}

fn label(ui: &mut Ui, words: &str) {
    ui.add_space(8.0);
    widgets::text(ui, words, theme::weak());
}

fn form(w: &mut Window, ui: &mut Ui, kinds: &[Kind]) {
    let about = kinds.iter().find(|k| k.name == w.form.kind).map(|k| w.say.kind(&k.name, &k.about));
    if let Some((title, about)) = about {
        ui.label(RichText::new(title).font(theme::bold(18.0)).color(theme::bright()));
        widgets::text(ui, about, theme::text());
        ui.add_space(6.0);
    }
    label(ui, w.say.t("new.name"));
    let name = w.say.t("new.name");
    let field = widgets::field(ui, None, &mut w.form.name, w.say.t("new.name_hint"), name);
    if std::mem::take(&mut w.form.fresh) {
        field.request_focus();
    }
    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));

    label(ui, w.say.t("new.path"));
    let plan = w.plan();
    let (words, color) = match &plan {
        Plan::Good(_, to) => (to.display().to_string(), theme::text()),
        Plan::Taken(to) => (to.display().to_string(), theme::warn()),
        Plan::BadName => (w.form_folder().display().to_string(), theme::text()),
    };
    ui.add(egui::Label::new(RichText::new(words).color(color).size(12.5)).wrap());
    match plan {
        Plan::Taken(_) => drop(widgets::text(ui, w.say.t("new.name_taken"), theme::warn())),
        Plan::BadName => drop(widgets::text(ui, w.say.t("new.name_bad"), theme::warn())),
        Plan::Good(..) => {}
    }
    if widgets::button(ui, Look::Plain, Some(icons::FOLDER_OPEN), w.say.t("new.change")).clicked() {
        w.pick(ui.ctx(), For::Form);
    }

    if w.data.versions.installed.len() > 1 {
        label(ui, w.say.t("new.version"));
        let mut chosen = w.form.version.clone().unwrap_or_default();
        let shown = format!("Skald {chosen}");
        egui::ComboBox::from_id_salt("version").width(ui.available_width()).selected_text(shown).show_ui(ui, |ui| {
            for v in &w.data.versions.installed {
                ui.selectable_value(&mut chosen, v.id.clone(), format!("Skald {}", v.id));
            }
        });
        w.form.chosen |= w.form.version.as_ref() != Some(&chosen);
        w.form.version = Some(chosen);
    }
    let able = w.able(w.form.version.as_deref().unwrap_or_default());
    let flat = kinds.iter().any(|k| k.flat && k.name == w.form.kind);
    let runs = if flat { able.flat } else { able.solid };
    if !runs && !kinds.is_empty() {
        ui.add_space(12.0);
        ui.add(egui::Label::new(RichText::new(w.say.t("new.only_create")).color(theme::warn())).wrap());
    }
    ui.add_space(18.0);
    if w.work.find(|c| matches!(c, Command::New { .. })).is_some() {
        widgets::text(ui, w.say.t("new.creating"), theme::bright());
        widgets::bar(ui, None, 6.0);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        return;
    }
    let good = matches!(w.plan(), Plan::Good(..)) && !kinds.is_empty();
    let words = w.say.t(if runs { "new.create" } else { "new.create_only" });
    let pressed = ui.add_enabled_ui(good, |ui| widgets::full(ui, Some(icons::PLUS), words).clicked());
    if good && (pressed.inner || enter) {
        w.create(ui.ctx(), runs);
    }
}
