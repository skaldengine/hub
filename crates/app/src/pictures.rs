use egui::{ColorImage, Context, Id, TextureHandle, TextureOptions};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, channel},
};

enum State {
    Asked(Receiver<Option<ColorImage>>),
    Ready(TextureHandle),
    Failed,
}

#[derive(Default)]
pub struct Pictures(HashMap<PathBuf, State>);

impl Pictures {
    pub fn get(&mut self, ctx: &Context, file: &Path) -> Option<TextureHandle> {
        let state = self.0.entry(file.into()).or_insert_with(|| {
            let (send, receive) = channel();
            let (file, ctx) = (file.to_path_buf(), ctx.clone());
            std::thread::spawn(move || {
                send.send(std::fs::read(file).ok().and_then(|b| decode(&b))).ok();
                ctx.request_repaint();
            });
            State::Asked(receive)
        });
        if let State::Asked(answer) = state
            && let Ok(image) = answer.try_recv()
        {
            *state =
                image.map_or(State::Failed, |i| State::Ready(ctx.load_texture("project", i, TextureOptions::LINEAR)));
        }
        if let State::Ready(t) = state { Some(t.clone()) } else { None }
    }
    pub fn forget(&mut self) {
        self.0.clear();
    }
}

fn decode(bytes: &[u8]) -> Option<ColorImage> {
    let image = image::load_from_memory(bytes).ok()?.thumbnail(480, 270).to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], &image))
}

macro_rules! kinds {
    ($($name:literal),* $(,)?) => {
        fn kind_bytes(name: &str) -> Option<&'static [u8]> {
            match name {
                $($name => Some(include_bytes!(concat!("../../../assets/kinds/", $name, ".jpg"))),)*
                _ => None,
            }
        }
    };
}

kinds!(
    "arena",
    "cards",
    "empty",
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

pub fn kind(ctx: &Context, name: &str) -> Option<TextureHandle> {
    let id = Id::unique(("kind", name));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let t = ctx.load_texture(name, decode(kind_bytes(name)?)?, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}
