use crate::{
    busy,
    text::{self, Lang},
};
use std::{fmt, io, path::Path};

pub type Result<T> = std::result::Result<T, Fail>;

#[derive(Clone, Debug, PartialEq)]
pub struct Fail {
    pub code: &'static str,
    pub values: Vec<(&'static str, String)>,
}

impl Fail {
    pub fn new(code: &'static str) -> Self {
        Self { code, values: vec![] }
    }
    pub fn with(mut self, name: &'static str, value: impl fmt::Display) -> Self {
        self.values.push((name, value.to_string()));
        self
    }
    pub fn say(&self, lang: Lang) -> String {
        text::fill(lang, &format!("fail.{}", self.code), &self.values)
    }
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values.iter().find(|v| v.0 == name).map(|v| v.1.as_str())
    }
    pub fn passes(&self) -> bool {
        matches!(self.code, "offline" | "server_down")
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.say(Lang::En))
    }
}

impl std::error::Error for Fail {}

pub trait At<T> {
    fn at(self, path: &Path) -> Result<T>;
}

impl<T> At<T> for io::Result<T> {
    fn at(self, path: &Path) -> Result<T> {
        self.map_err(|e| of_file(&e, path))
    }
}

pub fn of_file(e: &io::Error, path: &Path) -> Fail {
    use io::ErrorKind as K;
    let code = match e.kind() {
        _ if busy::locked(e) => "in_use",
        K::StorageFull | K::QuotaExceeded => "disk_is_full",
        K::PermissionDenied => "no_access",
        K::NotFound => "gone",
        _ => "file",
    };
    Fail::new(code).with("path", path.display()).with("detail", e)
}
