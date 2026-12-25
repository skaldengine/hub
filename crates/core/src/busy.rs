use std::{fs, io, path::Path};

pub fn locked(e: &io::Error) -> bool {
    let shared = cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33));
    shared || e.kind() == io::ErrorKind::ExecutableFileBusy
}

pub fn runs(program: &Path) -> bool {
    match fs::OpenOptions::new().write(true).open(program) {
        Ok(_) => false,
        Err(e) => locked(&e),
    }
}

pub fn any_runs(version: &Path) -> bool {
    let player = version.join("player");
    let inside = [version, &player].into_iter().filter_map(|d| fs::read_dir(d).ok()).flatten().flatten();
    let programs = inside.map(|f| f.path()).filter(|p| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("skald") && p.is_file()
    });
    programs.into_iter().any(|p| runs(&p))
}
