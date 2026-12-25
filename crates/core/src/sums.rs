use crate::fail::{Fail, Result};
use sha2::{Digest, Sha256};
use std::{fmt::Write, fs, io::Read, path::Path};

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut text, b| {
        write!(text, "{b:02x}").ok();
        text
    })
}

pub fn is_sum(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn listed(list: &str, name: &str) -> Option<String> {
    list.lines().find_map(|line| {
        let (sum, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim_start().trim_start_matches('*').trim_start_matches("./");
        (file == name && is_sum(sum)).then(|| sum.to_lowercase())
    })
}

pub fn agree(name: &str, list: Option<String>, digest: Option<String>) -> Result<String> {
    match (list, digest) {
        (Some(a), Some(b)) if a != b => Err(Fail::new("sums_differ").with("name", name)),
        (Some(a), _) | (None, Some(a)) => Ok(a),
        (None, None) => Err(Fail::new("no_sum").with("name", name)),
    }
}

pub fn of_file(path: &Path) -> std::io::Result<String> {
    let mut hash = Sha256::new();
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0; 1 << 20];
    loop {
        match file.read(&mut buffer)? {
            0 => return Ok(hex(&hash.finalize())),
            n => hash.update(&buffer[..n]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_names_files_in_every_usual_way() {
        let (a, b) = ("a".repeat(64), "B".repeat(64));
        let list = format!("{a} *one.zip\n{b}  ./two.tar.gz\nshort three.zip\n");
        assert_eq!(listed(&list, "one.zip"), Some(a));
        assert_eq!(listed(&list, "two.tar.gz"), Some("b".repeat(64)));
        assert_eq!(listed(&list, "three.zip"), None);
        assert_eq!(listed(&list, "zip"), None);
    }

    #[test]
    fn two_sources_have_to_agree() {
        let (a, b) = (Some("a".repeat(64)), Some("b".repeat(64)));
        assert_eq!(agree("x", a.clone(), b.clone()).unwrap_err().code, "sums_differ");
        assert_eq!(agree("x", None, None).unwrap_err().code, "no_sum");
        assert_eq!(agree("x", a.clone(), a.clone()).ok(), a);
        assert_eq!(agree("x", None, b.clone()).ok(), b);
    }
}
