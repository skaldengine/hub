use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use image::{RgbaImage, imageops::FilterType};
use skald_hub_core::projects::Project;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::mpsc::{Receiver, channel},
};

const STEP: f32 = 160.0;
const MOST: f32 = 1920.0;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Source {
    File(PathBuf),
    Kind(String),
}

impl Source {
    pub fn of(p: &Project) -> Option<Self> {
        let kind = || p.kind.clone().filter(|k| kind_bytes(k).is_some()).map(Source::Kind);
        p.picture.clone().map(Source::File).or_else(kind)
    }
    fn read(&self) -> Option<Vec<u8>> {
        match self {
            Source::File(f) => std::fs::read(f).ok(),
            Source::Kind(k) => kind_bytes(k).map(<[u8]>::to_vec),
        }
    }
}

#[derive(Default)]
struct Entry {
    ready: Option<TextureHandle>,
    asked: Option<Receiver<Option<ColorImage>>>,
    failed: bool,
    old: bool,
    seen: u64,
}

#[derive(Clone)]
pub enum Picture {
    Here(TextureHandle),
    Coming,
    Missing,
}

#[derive(Default)]
pub struct Pictures {
    all: HashMap<(Source, u32), Entry>,
}

impl Pictures {
    pub fn arrive(&mut self, ctx: &Context) {
        const KEPT: u64 = 600;
        let frame = ctx.cumulative_frame_nr();
        for e in self.all.values_mut() {
            let Some(Ok(loaded)) = e.asked.as_ref().map(Receiver::try_recv) else { continue };
            e.asked = None;
            e.failed = loaded.is_none();
            if let Some(image) = loaded {
                e.ready = Some(ctx.load_texture("picture", image, TextureOptions::LINEAR));
            }
        }
        self.all.retain(|_, e| e.asked.is_some() || frame.saturating_sub(e.seen) < KEPT);
    }
    pub fn of(&mut self, ctx: &Context, source: Option<&Source>, wide: f32) -> Picture {
        source.map_or(Picture::Missing, |s| self.get(ctx, s, wide))
    }
    pub fn get(&mut self, ctx: &Context, source: &Source, wide: f32) -> Picture {
        let pixels = ((wide * ctx.pixels_per_point() / STEP).ceil() * STEP).clamp(STEP, MOST) as u32;
        let e = self.all.entry((source.clone(), pixels)).or_default();
        e.seen = ctx.cumulative_frame_nr();
        if e.asked.is_none() && (e.old || e.ready.is_none() && !e.failed) {
            (e.old, e.failed) = (false, false);
            let (send, receive) = channel();
            let (source, ctx) = (source.clone(), ctx.clone());
            std::thread::spawn(move || {
                send.send(source.read().and_then(|b| decode(&b, pixels))).ok();
                ctx.request_repaint();
            });
            e.asked = Some(receive);
        }
        match &e.ready {
            Some(t) => Picture::Here(t.clone()),
            None if e.failed => Picture::Missing,
            None => self.ready(source).map_or(Picture::Coming, Picture::Here),
        }
    }
    fn ready(&self, source: &Source) -> Option<TextureHandle> {
        let same = self.all.iter().filter(|(k, e)| k.0 == *source && e.ready.is_some());
        same.max_by_key(|(k, _)| k.1).and_then(|(_, e)| e.ready.clone())
    }
    pub fn forget(&mut self) {
        self.all.iter_mut().filter(|(k, _)| matches!(k.0, Source::File(_))).for_each(|(_, e)| e.old = true);
    }
    pub fn idle(&self) -> bool {
        self.all.values().all(|e| e.asked.is_none())
    }
}

fn decode(bytes: &[u8], pixels: u32) -> Option<ColorImage> {
    let image: RgbaImage = image::load_from_memory(bytes).ok()?.to_rgba8();
    let wide = image.width();
    let to = pixels.min(wide * 3);
    let high = (to * image.height()).div_ceil(wide.max(1)).max(1);
    let filter = if to < wide { FilterType::Triangle } else { FilterType::CatmullRom };
    let image = if to == wide { image } else { image::imageops::resize(&image, to, high, filter) };
    let size = [image.width() as usize, image.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, &image))
}

macro_rules! pictures {
    ($($name:literal),* $(,)?) => {
        fn kind_bytes(name: &str) -> Option<&'static [u8]> {
            match name {
                $($name => Some(include_bytes!(concat!("../../../assets/kinds/", $name, ".jpg"))),)*
                _ => None,
            }
        }
    };
}

pictures!(
    "arena",
    "cards",
    "empty",
    "empty2d",
    "factory",
    "firstperson",
    "football",
    "metroidvania",
    "platformer",
    "platformer2d",
    "puzzle",
    "racing",
    "rhythm",
    "rpg2d",
    "story",
    "strategy",
    "survival",
    "tactics",
    "thirdperson",
    "topdown",
    "topdown2d",
    "town",
    "wildlife",
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_can_be_read_in_any_size() {
        let bytes = Source::Kind("empty2d".into()).read().unwrap();
        assert_eq!(decode(&bytes, 160).unwrap().resolution(), [160, 90]);
        assert!(Source::Kind("unheard".into()).read().is_none());
    }
}
