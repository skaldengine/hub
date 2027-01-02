use crate::Window;
use skald_hub_core::{Command, projects};
use std::path::PathBuf;

#[derive(Default)]
pub struct Form {
    pub name: String,
    pub kind: String,
    pub folder: Option<PathBuf>,
    pub version: Option<String>,
    pub fresh: bool,
    pub chosen: bool,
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
        let folder = self.form.folder.take();
        self.form = Form { name: free.unwrap_or_default(), folder, fresh: true, ..Form::default() };
        self.suggest();
    }
    pub(crate) fn suggest(&mut self) {
        if self.form.chosen {
            return;
        }
        let ids: Vec<String> = self.data.versions.installed.iter().map(|v| v.id.clone()).collect();
        let wish = self.data.settings.version.as_ref().filter(|v| ids.contains(v) && self.able(v).flat);
        let solid = ids.iter().find(|id| self.able(id).solid);
        let flat = ids.iter().find(|id| self.able(id).flat);
        let version = wish.or(solid).or(flat).or(ids.first()).cloned();
        let small = version.as_ref().is_some_and(|v| !self.able(v).solid);
        let kind = if small { "platformer2d" } else { "thirdperson" };
        (self.form.version, self.form.kind) = (version, kind.into());
    }
    pub(crate) fn plan(&self) -> Plan {
        let name = slug(&self.form.name);
        if !projects::name_is_good(&name) {
            return Plan::BadName;
        }
        let to = self.form_folder().join(&name);
        if to.exists() { Plan::Taken(to) } else { Plan::Good(name, to) }
    }
    pub(crate) fn create(&mut self, ctx: &egui::Context, open: bool) {
        let busy = self.work.find(|c| matches!(c, Command::New { .. })).is_some();
        let (Plan::Good(name, _), Some(version), false) = (self.plan(), self.form.version.clone(), busy) else {
            return;
        };
        let folder = Some(self.form_folder());
        let kind = Some(self.form.kind.clone());
        let project = self.form_folder().join(&name).to_string_lossy().into_owned();
        let title = Some(self.form.name.trim().to_string());
        let new = Command::New { name, title, kind, folder, version: Some(version), open: false };
        self.then(ctx, new, open.then_some(Command::Open { project }));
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
