#[cfg(not(windows))]
pub fn of(_: u32) -> Option<bool> {
    None
}

#[cfg(not(windows))]
pub fn message(_: u32) -> bool {
    false
}

#[cfg(not(windows))]
pub fn to_front(_: u32) -> bool {
    false
}

#[cfg(windows)]
pub fn to_front(process: u32) -> bool {
    let window = look(process).window;
    if window.is_null() {
        return false;
    }
    // SAFETY: a window that is gone by now makes the calls fail and nothing else
    unsafe {
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
    true
}

#[cfg(windows)]
pub fn of(process: u32) -> Option<bool> {
    Some(look(process).found)
}

#[cfg(windows)]
pub fn message(process: u32) -> bool {
    look(process).message
}

#[cfg(windows)]
fn look(process: u32) -> Look {
    let mut look = Look { process, window: std::ptr::null_mut(), found: false, message: false };
    // SAFETY: the function below gets the address of 'look' only while this call runs
    unsafe { EnumWindows(Some(one), &raw mut look as LPARAM) };
    look
}

#[cfg(windows)]
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE,
            SetForegroundWindow, ShowWindow,
        },
    },
    core::BOOL,
};

#[cfg(windows)]
struct Look {
    process: u32,
    window: HWND,
    found: bool,
    message: bool,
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
        let message = String::from_utf16_lossy(&name[..long]) == MESSAGE_BOX;
        look.message |= message;
        look.found = large && !message;
        if look.found {
            look.window = window;
        }
        BOOL::from(!look.found)
    }
}
