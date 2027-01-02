use crate::{
    Page, Window,
    form::Plan,
    pick::For,
    pictures::Source,
    theme::{self, icons},
    widgets::{self, Look, Tile},
};
use egui::{CentralPanel, Context, Frame, Key, Margin, Panel, ScrollArea, Ui};
use skald_hub_core::{Command, engine::Kind};

const GAP: f32 = 14.0;

pub fn show(w: &mut Window, ui: &mut Ui) {
    let mut back = false;
    ui.horizontal(|ui| {
        back = widgets::icon_button(ui, icons::ARROW_LEFT, w.say.t("app.back")).clicked();
        ui.label(theme::big(w.say.t("new.title"), 27.0, theme::bright(), ui.available_width()));
    });
    if back {
        w.go(Page::Projects);
    }
    ui.add_space(12.0);
    let version = w.form.version.clone().or_else(|| w.data.versions.installed.first().map(|v| v.id.clone()));
    let Some(version) = version else {
        widgets::text(ui, w.say.t("new.none"), theme::warn());
        ui.add_space(6.0);
        if widgets::button(ui, Look::Main, None, w.say.t("new.to_versions")).clicked() {
            w.go(Page::Versions);
        }
        return;
    };
    w.form.version = Some(version.clone());
    let all = kinds(w, ui.ctx(), &version);
    if !all.is_empty() && !all.iter().any(|k| k.name == w.form.kind) {
        w.form.kind = all[0].name.clone();
    }
    let frame = Frame::new().inner_margin(Margin { left: 28, right: 0, top: 0, bottom: 20 });
    Panel::right("form").exact_size(316.0).resizable(false).show_separator_line(false).frame(frame).show(ui, |ui| {
        ScrollArea::vertical().id_salt("form").show(ui, |ui| form(w, ui, &all));
    });
    CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
        ScrollArea::vertical().id_salt("kinds").auto_shrink([false, false]).show(ui, |ui| {
            if all.is_empty() {
                ui.spinner();
            }
            let able = w.able(&version);
            let (flat, solid): (Vec<Kind>, Vec<Kind>) = all.into_iter().partition(|k| k.flat);
            let (solid, flat) = (("new.solid", solid, able.solid), ("new.flat", flat, able.flat));
            let order = if able.solid || !able.flat { [solid, flat] } else { [flat, solid] };
            for (title, kinds, runs) in order.iter().filter(|g| !g.1.is_empty()) {
                group(w, ui, w.say.t(title), kinds, *runs);
            }
            ui.add_space(8.0);
        });
    });
}

fn group(w: &mut Window, ui: &mut Ui, title: &str, kinds: &[Kind], runs: bool) {
    ui.label(theme::big(title, 16.0, theme::bright(), ui.available_width()));
    ui.add_space(4.0);
    widgets::wide(ui, ui.available_width() - 14.0, |ui| {
        widgets::grid(ui, 200.0, GAP, kinds.len(), |ui, wide, i| {
            let k = &kinds[i];
            let (title, about) = w.say.kind(&k.name, &k.about);
            let about = if runs { about.as_str() } else { w.say.t("new.not_here") };
            let picture = w.pictures.get(ui.ctx(), &Source::Kind(k.name.clone()), wide);
            let (icon, on) = (icons::GAME_CONTROLLER, w.form.kind == k.name);
            let tile = Tile { title: &title, about, warns: !runs, picture, icon, on };
            if widgets::tile(ui, wide, &tile).clicked() {
                w.form.kind = k.name.clone();
                w.form.chosen = true;
            }
        });
    });
    ui.add_space(14.0);
}

pub fn easy_first(all: &mut [Kind]) {
    const FIRST: [&str; 7] =
        ["thirdperson", "firstperson", "platformer2d", "racing", "platformer", "topdown2d", "empty"];
    all.sort_by_key(|k| FIRST.iter().position(|f| *f == k.name).unwrap_or(FIRST.len()));
}

fn kinds(w: &mut Window, ctx: &Context, version: &str) -> Vec<Kind> {
    if let Some(known) = w.data.kinds.get(version) {
        return known.clone();
    }
    let ask = Command::Kinds { version: Some(version.into()) };
    if w.work.find(|c| *c == ask).is_none() {
        w.data.kinds.insert(version.into(), vec![]);
        w.start(ctx, ask);
    }
    vec![]
}

fn label(ui: &mut Ui, words: &str) {
    ui.add_space(10.0);
    widgets::text(ui, words, theme::soft());
}

fn form(w: &mut Window, ui: &mut Ui, kinds: &[Kind]) {
    let kind = kinds.iter().find(|k| k.name == w.form.kind);
    if let Some((title, about)) = kind.map(|k| w.say.kind(&k.name, &k.about)) {
        ui.label(theme::big(&title, 19.0, theme::bright(), ui.available_width()));
        widgets::paragraph(ui, &about, theme::soft());
    }
    let name = w.say.t("new.name");
    label(ui, name);
    let field = widgets::field(ui, None, &mut w.form.name, w.say.t("new.name_hint"), name);
    if std::mem::take(&mut w.form.fresh) {
        field.request_focus();
    }
    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    place(w, ui);
    if w.data.versions.installed.len() > 1 {
        versions(w, ui);
    }
    let able = w.able(w.form.version.as_deref().unwrap_or_default());
    let runs = if kind.is_some_and(|k| k.flat) { able.flat } else { able.solid };
    if !runs && !kinds.is_empty() {
        ui.add_space(12.0);
        widgets::paragraph(ui, w.say.t("new.only_create"), theme::warn());
    }
    ui.add_space(20.0);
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

fn place(w: &mut Window, ui: &mut Ui) {
    label(ui, w.say.t("new.path"));
    let (path, trouble) = match w.plan() {
        Plan::Good(_, to) => (to, None),
        Plan::Taken(to) => (to, Some("new.name_taken")),
        Plan::BadName => (w.form_folder(), Some("new.name_bad")),
    };
    widgets::paragraph(ui, &path.display().to_string(), theme::bright());
    if let Some(key) = trouble {
        widgets::paragraph(ui, w.say.t(key), theme::warn());
    }
    ui.add_space(2.0);
    if widgets::button(ui, Look::Plain, Some(icons::FOLDER_OPEN), w.say.t("new.change")).clicked() {
        w.pick(ui.ctx(), For::Form);
    }
}

fn versions(w: &mut Window, ui: &mut Ui) {
    label(ui, w.say.t("new.version"));
    let mut chosen = w.form.version.clone().unwrap_or_default();
    let shown = w.say.version(&chosen);
    egui::ComboBox::from_id_salt("version").width(ui.available_width()).selected_text(shown).show_ui(ui, |ui| {
        for v in &w.data.versions.installed {
            ui.selectable_value(&mut chosen, v.id.clone(), w.say.version(&v.id));
        }
    });
    w.form.chosen |= w.form.version.as_ref() != Some(&chosen);
    w.form.version = Some(chosen);
}
