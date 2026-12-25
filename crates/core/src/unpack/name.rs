use std::path::PathBuf;

const TAKEN: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];

pub fn safe(name: &str) -> Option<PathBuf> {
    let name = name.strip_suffix('/').unwrap_or(name);
    if name.is_empty() || name.len() > 512 || name.chars().any(|c| c.is_control() || r#"\:<>"|?*"#.contains(c)) {
        return None;
    }
    let parts: Vec<&str> = name.split('/').collect();
    (parts.len() <= 32 && parts.iter().all(|p| plain(p))).then(|| parts.iter().collect())
}

pub fn plain(part: &str) -> bool {
    if part.is_empty() || part.ends_with(['.', ' ']) || part.contains(['/', '\\', ':']) {
        return false;
    }
    let stem = part.split('.').next().unwrap_or(part).trim_end().to_lowercase();
    let port = |p: &str| stem.strip_prefix(p).is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit());
    !TAKEN.contains(&stem.as_str()) && !port("com") && !port("lpt")
}

#[cfg(test)]
mod tests {
    use super::safe;

    #[test]
    fn usual_names_pass() {
        for good in ["skald.exe", "docs/en/a b.md", ".hidden/config", "console.log", "lib/libslang.so.0.1", "dir/"] {
            assert!(safe(good).is_some(), "{good}");
        }
    }

    #[test]
    fn nothing_leaves_the_folder() {
        for bad in [
            "",
            "/",
            "/etc/passwd",
            "../x",
            "a/../../x",
            "a/..",
            ".",
            "./a",
            "a//b",
            "C:/x",
            "C:x",
            r"a\b",
            r"\\host\x",
            "a:stream",
            "nul",
            "a/COM1.txt",
            "a.",
            "a ",
            "a\0b",
            "a\nb",
        ] {
            assert!(safe(bad).is_none(), "{bad:?}");
        }
    }
}
