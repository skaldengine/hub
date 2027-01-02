use egui::Context;
use serde_json::{Value, json};
use skald_hub_core::{Hub, files};
use std::path::PathBuf;

pub const USUAL: [f32; 2] = [1200.0, 820.0];
pub const LEAST: [f32; 2] = [860.0, 600.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Size {
    pub inner: [f32; 2],
    pub large: bool,
}

fn file(hub: &Hub) -> PathBuf {
    hub.cache().join("window.json")
}

impl Size {
    pub fn read(hub: &Hub) -> Self {
        let kept: Value = files::read_json(&file(hub));
        let one = |i: usize, name: &str| {
            let v = kept[name].as_f64().map_or(USUAL[i], |v| v as f32);
            v.clamp(LEAST[i], 8000.0)
        };
        Self { inner: [one(0, "wide"), one(1, "high")], large: kept["large"] == true }
    }
    pub fn follow(&mut self, ctx: &Context) {
        let (large, whole, small, inner) = ctx.input(|i| {
            let v = i.viewport();
            (v.maximized, v.fullscreen == Some(true), v.minimized == Some(true), v.inner_rect)
        });
        if small || whole {
            return;
        }
        self.large = large.unwrap_or(false);
        if let (false, Some(r)) = (self.large, inner) {
            let zoom = ctx.zoom_factor();
            self.inner = [r.width() * zoom, r.height() * zoom];
        }
    }
    pub fn write(&self, hub: &Hub) {
        let [wide, high] = self.inner;
        files::write_json(&file(hub), &json!({ "wide": wide, "high": high, "large": self.large })).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_comes_back_in_the_size_it_had() {
        let home = std::env::temp_dir().join("skald-hub-size-test");
        let hub = Hub::at(home.clone(), None);
        std::fs::remove_dir_all(&home).ok();
        assert_eq!(Size::read(&hub), Size { inner: USUAL, large: false });
        let size = Size { inner: [1000.0, 700.0], large: true };
        size.write(&hub);
        assert_eq!(Size::read(&hub), size);
        Size { inner: [10.0, 1.0e9], large: false }.write(&hub);
        assert_eq!(Size::read(&hub).inner, [LEAST[0], 8000.0]);
        std::fs::remove_dir_all(&home).ok();
    }
}
