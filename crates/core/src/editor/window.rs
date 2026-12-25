#[cfg(not(windows))]
pub fn of(_: u32) -> Option<bool> {
    None
}

#[cfg(windows)]
pub fn of(process: u32) -> Option<bool> {
    let mut look = Look { process, found: false };
    // SAFETY: the function below gets the address of 'look' only while this call runs
    unsafe { EnumWindows(Some(one), &raw mut look as LPARAM) };
    Some(look.found)
}

#[cfg(windows)]
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        },
    },
    core::BOOL,
};

#[cfg(windows)]
struct Look {
    process: u32,
    found: bool,
}

#[cfg(windows)]
unsafe extern "system" fn one(window: HWND, to: LPARAM) -> BOOL {
    const MESSAGE_BOX: &str = "#32770";
    let (mut owner, mut r, mut name) = (0, RECT { left: 0, top: 0, right: 0, bottom: 0 }, [0; 16]);
    // SAFETY: 'to' is the address that 'of' gave, everything else writes into the variables above
    unsafe {
        let look = &mut *(to as *mut Look);
        GetWindowThreadProcessId(window, &mut owner);
        if owner != look.process || IsWindowVisible(window) == 0 {
            return 1;
        }
        let long = GetClassNameW(window, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
        GetWindowRect(window, &mut r);
        let large = r.right - r.left >= 200 && r.bottom - r.top >= 120 || IsIconic(window) != 0;
        look.found = large && String::from_utf16_lossy(&name[..long]) != MESSAGE_BOX;
        BOOL::from(!look.found)
    }
}
