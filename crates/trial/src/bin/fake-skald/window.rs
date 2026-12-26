#[cfg(not(windows))]
pub fn open() {}

#[cfg(not(windows))]
pub fn breathe() {}

#[cfg(not(windows))]
pub fn tell() {}

#[cfg(windows)]
use std::ptr::{null, null_mut};
#[cfg(windows)]
use windows_sys::{Win32::UI::WindowsAndMessaging::*, w};

#[cfg(windows)]
pub fn open() {
    let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
    let (kind, title, none) = (w!("STATIC"), w!("The editor that only pretends"), null_mut());
    // SAFETY: the class belongs to Windows, and both texts live as long as the program
    let window = unsafe { CreateWindowExW(0, kind, title, style, 60, 60, 640, 480, none, none, none, null()) };
    assert!(!window.is_null());
}

#[cfg(windows)]
pub fn tell() {
    // SAFETY: both texts live as long as the program
    unsafe { MessageBoxW(null_mut(), w!("no graphics card for 3D"), w!("Skald"), MB_ICONERROR) };
}

#[cfg(windows)]
pub fn breathe() {
    // SAFETY: the message is written before it is read
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&m);
        }
    }
}
