use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    #[serde(rename = "3d")]
    Solid,
    #[serde(rename = "2d")]
    Flat,
    Later,
    OldDriver,
    TooOld,
    NoVulkan,
    Software,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "runs", rename_all = "snake_case")]
pub enum Runs {
    Yes,
    With { version: String, installed: bool },
    From { version: String },
    Soon,
    Driver,
    Never,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub struct Able {
    #[serde(rename = "2d")]
    pub flat: bool,
    #[serde(rename = "3d")]
    pub solid: bool,
}

impl Verdict {
    pub fn key(self) -> &'static str {
        match self {
            Verdict::Solid => "solid",
            Verdict::Flat => "flat",
            Verdict::Later => "later",
            Verdict::OldDriver => "old_driver",
            Verdict::TooOld => "too_old",
            Verdict::NoVulkan => "no_vulkan",
            Verdict::Software => "software",
        }
    }
    pub fn needs_driver(self) -> bool {
        matches!(self, Verdict::OldDriver | Verdict::NoVulkan | Verdict::Software)
    }
}

impl Runs {
    pub fn key(&self) -> &'static str {
        match self {
            Runs::Yes => "yes",
            Runs::With { .. } => "with",
            Runs::From { .. } => "from",
            Runs::Soon => "soon",
            Runs::Driver => "driver",
            Runs::Never => "never",
        }
    }
    pub fn version(&self) -> String {
        match self {
            Runs::With { version, .. } => version.clone(),
            Runs::From { version } => version.strip_suffix(".0").unwrap_or(version).into(),
            _ => String::new(),
        }
    }
    pub fn here(&self) -> bool {
        matches!(self, Runs::Yes | Runs::With { installed: true, .. })
    }
    pub fn to_install(&self) -> Option<&str> {
        if let Runs::With { version, installed: false } = self { Some(version) } else { None }
    }
}
