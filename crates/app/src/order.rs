use crate::{Page, Window};
use egui::Context;
use skald_hub_core::{Command, busy, releases::NIGHTLY, settings, storage, versions::parts::PARTS};
use std::path::PathBuf;

#[derive(Default)]
pub struct Order {
    pub version: Option<String>,
    pub parts: Vec<String>,
    pub folder: Option<PathBuf>,
    pub free: Option<u64>,
}

impl Window {
    pub(crate) fn remember(&mut self, change: impl FnOnce(&mut settings::Settings)) {
        let mut all = settings::read(&self.hub);
        change(&mut all);
        settings::write(&self.hub, &all).ok();
        self.data.settings = all;
    }
    pub(crate) fn install(&self, version: &str) -> Command {
        Command::Install { version: version.into(), parts: self.data.settings.parts.clone(), folder: None }
    }
    pub(crate) fn order_folder(&self) -> PathBuf {
        self.order.folder.clone().unwrap_or_else(|| self.data.settings.versions(&self.hub))
    }
    pub(crate) fn order_into(&mut self, folder: Option<PathBuf>) {
        self.order.folder = folder;
        self.order.free = storage::free(&self.hub, &self.order_folder());
    }
    fn first_to_get(&self) -> Option<String> {
        let newest = self.data.versions.newest().map(|r| r.id.clone())?;
        (self.data.versions.have(&newest).is_none() && self.installing(&newest).is_none()).then_some(newest)
    }
    pub(crate) fn order_first(&mut self) {
        self.order.version = self.first_to_get();
        self.order.parts = self.data.settings.parts.clone().unwrap_or_else(|| PARTS.map(String::from).to_vec());
        self.order_into(None);
    }
    pub(crate) fn order_if_none(&mut self) {
        if self.order.version.is_none() {
            self.order.version = self.first_to_get();
        }
    }
    pub(crate) fn ask_order(&mut self, version: Option<String>) {
        self.order_first();
        self.order.version = version.or(self.order.version.take());
        self.go(Page::Install);
    }
    pub(crate) fn keep_nightly_fresh(&mut self, ctx: &Context) {
        let known = self.data.asked && self.data.report.is_some() && self.data.versions.fail.is_none();
        if !self.data.settings.fresh_nightly || self.fresh || !known {
            return;
        }
        let old = self.data.versions.have(NIGHTLY).filter(|v| v.newer && !v.linked);
        if old.is_some_and(|v| !busy::any_runs(&v.folder)) {
            self.fresh = true;
            self.start(ctx, Command::install(NIGHTLY));
        }
    }
    pub(crate) fn send_order(&mut self, ctx: &Context) {
        let Some(version) = self.order.version.clone() else { return };
        let wanted = |id: &&str| self.order.parts.iter().any(|p| p == id);
        let parts: Vec<String> = PARTS.iter().filter(|id| wanted(id)).map(ToString::to_string).collect();
        let keep = (parts.len() < PARTS.len()).then(|| parts.clone());
        if self.data.settings.parts != keep {
            self.remember(|s| s.parts = keep);
        }
        let folder = self.order.folder.clone();
        self.start(ctx, Command::Install { version, parts: Some(parts), folder });
        self.go(Page::Versions);
    }
}
