use crate::{Window, pages::none_runs_solid};
use skald_hub_core::{Command, projects};
use std::path::PathBuf;

#[derive(Default)]
pub struct Form {
    pub name: String,
    pub kind: String,
    pub folder: Option<PathBuf>,
    pub version: Option<String>,
    pub fresh: bool,
}

pub enum Plan {
    Good(String, PathBuf),
    BadName,
    Taken(PathBuf),
}

pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        match c {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            c if c.is_ascii_alphanumeric() || c == '_' => out.push(c),
            _ if out.ends_with('-') => {}
            _ => out.push('-'),
        }
    }
    let short: String = out.trim_matches(['-', '_']).chars().take(60).collect();
    short.trim_end_matches('-').into()
}

impl Window {
    pub(crate) fn form_folder(&self) -> PathBuf {
        self.form.folder.clone().unwrap_or_else(|| self.data.settings.projects(&self.hub))
    }
    pub(crate) fn open_form(&mut self) {
        let folder = self.form_folder();
        let first = self.say.t("new.start_name");
        let names = std::iter::once(first.to_string()).chain((2..100).map(|n| format!("{first} {n}")));
        let free = names.into_iter().find(|n| !folder.join(slug(n)).exists());
        let newest = self.data.versions.installed.first().map(|v| v.id.clone());
        let flat = none_runs_solid(&self.data);
        let kind = if flat { "platformer2d" } else { "thirdperson" };
        self.form = Form {
            name: free.unwrap_or_default(),
            kind: kind.into(),
            folder: self.form.folder.take(),
            version: newest,
            fresh: true,
        };
    }
    pub(crate) fn plan(&self) -> Plan {
        let name = slug(&self.form.name);
        if !projects::name_is_good(&name) {
            return Plan::BadName;
        }
        let to = self.form_folder().join(&name);
        if to.exists() { Plan::Taken(to) } else { Plan::Good(name, to) }
    }
    pub(crate) fn create(&mut self, ctx: &egui::Context) {
        let busy = self.work.find(|c| matches!(c, Command::New { .. })).is_some();
        let (Plan::Good(name, _), Some(version), false) = (self.plan(), self.form.version.clone(), busy) else {
            return;
        };
        let folder = Some(self.form_folder());
        let kind = Some(self.form.kind.clone());
        self.start(ctx, Command::New { name, kind, folder, version: Some(version), open: true });
    }
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn any_name_becomes_a_folder() {
        for (name, folder) in [
            ("My game", "my-game"),
            ("Größte Übung!", "groesste-uebung"),
            ("  a  &  b  ", "a-b"),
            ("Raben_2", "raben_2"),
            ("???", ""),
            ("夜", ""),
        ] {
            assert_eq!(slug(name), folder, "{name}");
        }
    }
}
