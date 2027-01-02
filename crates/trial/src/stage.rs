use crate::{Item, Server, hex, pack};
use serde_json::{Value, json};
use skald_hub_core::{
    Hub, SYSTEM, busy,
    editor::Eyes,
    versions::{self, Installed, parts},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

pub const RELEASES: &str = "/repos/skaldengine/skald/releases";
pub const FOR_3D: [&str; 4] =
    ["VK_EXT_mesh_shader", "VK_KHR_ray_query", "VK_KHR_acceleration_structure", "VK_KHR_deferred_host_operations"];
pub const FOR_2D: [&str; 1] = ["shader_storage_image_read_without_format"];
const NOTES: &str = include_str!("notes.md");
pub const END: &str = if cfg!(windows) { "zip" } else { "tar.gz" };

pub struct Stage {
    pub dir: PathBuf,
    pub server: Server,
    pub hub: Hub,
    releases: Vec<Value>,
    keep: bool,
}

pub struct Release<'a> {
    pub tag: &'a str,
    pub name: String,
    pub items: Vec<Item>,
    pub list: Option<String>,
    pub digest: Option<String>,
    pub size: Option<usize>,
    pub servers: Vec<(String, Vec<u8>)>,
    pub date: &'a str,
    pub text: &'a str,
}

pub fn fake() -> PathBuf {
    let own = std::env::current_exe().unwrap();
    let name = format!("fake-skald{}", std::env::consts::EXE_SUFFIX);
    let found = own.ancestors().skip(1).take(7).map(|d| d.join(&name)).find(|p| p.is_file());
    found.unwrap_or_else(|| panic!("{name} is missing beside {}: cargo build --workspace", own.display()))
}

pub fn noise(length: usize) -> Vec<u8> {
    let mut x = 0x2545_f491_u32;
    let next = |_| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x as u8
    };
    (0..length).map(next).collect()
}

pub fn doctor() -> Value {
    json!({"card": "Test Card 9000", "cards": [{"name": "Test Card 9000", "used": true, "kind": "discrete",
        "vendor": "0x10de", "driver": "Test 1.0", "vulkan": "1.4.0", "memory_mb": 8192,
        "missing": [], "missing_for_2d": []}], "warnings": []})
}

pub fn laptop(vulkan: &str, missing: &[&str], missing_for_2d: &[&str]) -> Value {
    let name = "Intel(R) UHD Graphics";
    json!({"card": name, "cards": [{"name": name, "used": true, "kind": "integrated", "vendor": "0x8086",
        "driver": "Intel Corporation 101.2145", "vulkan": vulkan, "memory_mb": 3993,
        "missing": missing, "missing_for_2d": missing_for_2d}], "warnings": []})
}

pub fn engine(folder: &str, more: &[&str]) -> Vec<Item> {
    let at = |n: &str| format!("{folder}{n}");
    let program = fs::read(fake()).unwrap();
    let mut all = vec![
        Item::Program(at(&format!("skald{}", std::env::consts::EXE_SUFFIX)), program),
        Item::File(at("COMMIT.txt"), b"Skald, commit 0123abc\n".to_vec()),
        Item::File(at("doctor.json"), doctor().to_string().into_bytes()),
        Item::File(at("assets/noise.bin"), noise(1_000_000)),
    ];
    all.extend(more.iter().map(|n| Item::File(at(n), b"yes".to_vec())));
    all
}

impl<'a> Release<'a> {
    pub fn engine(tag: &'a str) -> Self {
        let id = tag.trim_start_matches('v');
        let folder = format!("skald-{id}-{SYSTEM}/");
        Self::of(tag, format!("skald-{id}-{SYSTEM}.{END}"), engine(&folder, &[]))
    }
    pub fn of(tag: &'a str, name: String, items: Vec<Item>) -> Self {
        let sum = hex(&pack(&items, &name));
        let list = Some(format!("{sum} *{name}\n"));
        let (date, digest) = ("2026-12-20T10:00:00Z", Some(format!("sha256:{sum}")));
        Self { tag, name, items, list, digest, size: None, servers: vec![], date, text: NOTES }
    }
    pub fn with_servers(tag: &'a str) -> Self {
        let mut r = Self::engine(tag);
        let folder = r.name.trim_end_matches(&format!(".{END}")).to_string();
        let servers = parts::PARTS.map(|id| (parts::file(id), format!("{id} of {tag}").repeat(900).into_bytes()));
        for (name, bytes) in &servers {
            r.items.push(Item::Program(format!("{folder}/player/{name}"), bytes.clone()));
        }
        Self { servers: servers.to_vec(), ..Self::of(tag, r.name, r.items) }
    }
    pub fn on(tag: &'a str, doctor: &Value) -> Self {
        let mut r = Self::engine(tag);
        for item in &mut r.items {
            if let Item::File(name, bytes) = item
                && name.ends_with("doctor.json")
            {
                *bytes = doctor.to_string().into_bytes();
            }
        }
        Self::of(tag, r.name, r.items)
    }
}

impl Stage {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-hub-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        Self::at(dir)
    }
    pub fn at(dir: PathBuf) -> Self {
        fs::create_dir_all(&dir).unwrap();
        let dir = std::path::absolute(dir).unwrap();
        let server = Server::start();
        let hub = Self::hub_at(&dir.join("home"), &server);
        let stage = Self { dir, server, hub, releases: vec![], keep: false };
        stage.tell();
        stage
    }
    pub fn keep(mut self) -> Self {
        self.keep = true;
        self
    }
    pub fn hub_at(home: &Path, server: &Server) -> Hub {
        let eyes = Eyes { window: |_| None, blind: Duration::from_secs(1), ..Eyes::default() };
        Hub { pause: Duration::from_millis(1), eyes, ..Hub::at(home.into(), Some(server.url.clone())) }
    }
    pub fn with_servers(name: &str, tags: &[&str]) -> Self {
        let mut stage = Self::new(name);
        tags.iter().for_each(|t| drop(stage.publish(Release::with_servers(t))));
        stage
    }
    pub fn with(name: &str, tags: &[&str]) -> Self {
        let mut stage = Self::new(name);
        tags.iter().for_each(|t| drop(stage.publish(Release::engine(t))));
        stage
    }
    fn tell(&self) {
        self.server.put(RELEASES, Value::from(self.releases.clone()).to_string());
    }
    pub fn publish(&mut self, r: Release) -> String {
        let bytes = pack(&r.items, &r.name);
        let path = format!("/dl/{}/{}", r.tag, r.name);
        let mut assets = vec![json!({"name": r.name, "size": r.size.unwrap_or(bytes.len()), "digest": r.digest,
            "updated_at": r.date, "browser_download_url": self.server.put(&path, bytes)})];
        let mut list = r.list;
        for (name, bytes) in r.servers {
            let sum = hex(&bytes);
            list.iter_mut().for_each(|l| *l += &format!("{sum} *{name}\n"));
            let (size, url) = (bytes.len(), self.server.put(&format!("/dl/{}/{name}", r.tag), bytes));
            assets.push(json!({"name": name, "size": size, "digest": format!("sha256:{sum}"),
                "browser_download_url": url}));
        }
        if let Some(list) = list {
            let url = self.server.put(&format!("/dl/{}/SHA256SUMS", r.tag), list);
            assets.push(json!({"name": "SHA256SUMS", "size": 97, "browser_download_url": url}));
        }
        self.releases.retain(|old| old["tag_name"] != r.tag);
        self.releases.push(json!({"tag_name": r.tag, "prerelease": r.tag == "nightly", "published_at": r.date,
            "html_url": "https://example.org/notes", "body": r.text, "assets": assets}));
        self.tell();
        path
    }
    pub fn install(&self, id: &str) -> Installed {
        skald_hub_core::versions::install(&self.hub, id, &skald_hub_core::Job::default()).unwrap()
    }
    pub fn close(&self, v: &Installed) {
        let mark = v.folder.join("close");
        fs::write(&mark, "").unwrap();
        let program = versions::program(&v.folder);
        let started = Instant::now();
        while busy::runs(&program) {
            assert!(started.elapsed() < Duration::from_secs(20), "the editor that only pretends does not close");
            std::thread::sleep(Duration::from_millis(50));
        }
        fs::remove_file(mark).unwrap();
    }
    pub fn game(&self, name: &str, more: &str) -> PathBuf {
        let folder = self.dir.join("games here").join(name);
        for (file, text) in [
            ("game.toml", format!("title = \"The {name}\"\n{more}")),
            ("scenes/first.toml", "a = 1\n".into()),
            ("cache/saves/slot1.json", "{}".into()),
            ("cache/editor/big.bin", "x".repeat(1000)),
            ("dist/out.txt", "out".into()),
        ] {
            let file = folder.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        folder
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !self.keep {
            fs::remove_dir_all(&self.dir).ok();
        }
    }
}

pub struct Running(Child);

impl Running {
    pub fn of(v: &Installed) -> Self {
        let program = skald_hub_core::versions::program(&v.folder);
        Self(Command::new(program).args(["wait", "60"]).spawn().unwrap())
    }
    pub fn id(&self) -> u32 {
        self.0.id()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}
