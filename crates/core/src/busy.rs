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

#[cfg(windows)]
pub fn alive(process: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
    };
    let (mut name, mut long) = ([0; 1024], 1024);
    // SAFETY: the handle is closed again, and the name is only read as far as the call says
    let told = unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if p.is_null() {
            return false;
        }
        let told = QueryFullProcessImageNameW(p, 0, name.as_mut_ptr(), &mut long) != 0;
        CloseHandle(p);
        told
    };
    told && is_skald(Path::new(&String::from_utf16_lossy(&name[..long as usize])))
}

#[cfg(not(windows))]
pub fn alive(process: u32) -> bool {
    fs::read_link(format!("/proc/{process}/exe")).is_ok_and(|p| is_skald(&p))
}

fn is_skald(program: &Path) -> bool {
    program.file_name().is_some_and(|n| n.to_string_lossy().starts_with("skald"))
}
