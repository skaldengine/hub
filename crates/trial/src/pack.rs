use flate2::{Compression, write::GzEncoder};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

#[derive(Clone)]
pub enum Item {
    File(String, Vec<u8>),
    Program(String, Vec<u8>),
    Link(String, String),
}

impl Item {
    pub fn name(&self) -> &str {
        match self {
            Item::File(name, _) | Item::Program(name, _) | Item::Link(name, _) => name,
        }
    }
}

pub fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn pack(items: &[Item], name: &str) -> Vec<u8> {
    if name.ends_with(".zip") { zip(items) } else { tar(items) }
}

fn zip(items: &[Item]) -> Vec<u8> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    let options = |mode| SimpleFileOptions::default().unix_permissions(mode);
    for item in items {
        match item {
            Item::File(name, bytes) => {
                z.start_file(name.as_str(), options(0o644)).unwrap();
                z.write_all(bytes).unwrap();
            }
            Item::Program(name, bytes) => {
                z.start_file(name.as_str(), options(0o755)).unwrap();
                z.write_all(bytes).unwrap();
            }
            Item::Link(name, to) => z.add_symlink(name.as_str(), to.as_str(), options(0o777)).unwrap(),
        }
    }
    z.finish().unwrap().into_inner()
}

fn tar(items: &[Item]) -> Vec<u8> {
    let mut t = tar::Builder::new(GzEncoder::new(vec![], Compression::fast()));
    for item in items {
        let mut head = tar::Header::new_gnu();
        let (name, bytes, mode): (_, &[u8], _) = match item {
            Item::File(n, b) => (n, b, 0o644),
            Item::Program(n, b) => (n, b, 0o755),
            Item::Link(n, to) => {
                head.set_entry_type(tar::EntryType::Symlink);
                head.set_link_name(to).unwrap();
                (n, &[], 0o777)
            }
        };
        head.as_gnu_mut().unwrap().name[..name.len()].copy_from_slice(name.as_bytes());
        head.set_size(bytes.len() as u64);
        head.set_mode(mode);
        head.set_cksum();
        t.append(&head, bytes).unwrap();
    }
    t.into_inner().unwrap().finish().unwrap()
}
