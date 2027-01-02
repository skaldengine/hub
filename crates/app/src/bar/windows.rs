use egui::{Context, Rect, Ui};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    ptr::null_mut,
    sync::{
        OnceLock,
        atomic::{AtomicI32, AtomicIsize, AtomicU8, Ordering::Relaxed},
    },
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, ScreenToClient},
    UI::{
        HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
        Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent},
        Shell::{
            ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAREX, ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA,
            SHAppBarMessage,
        },
        WindowsAndMessaging::*,
    },
};

const NOTHING: u8 = 0;
const HOVER: u8 = 1;
const DOWN: u8 = 2;

static OLD: AtomicIsize = AtomicIsize::new(0);
static LARGE: AtomicU8 = AtomicU8::new(NOTHING);
static SHAPE: [AtomicI32; 4] = [const { AtomicI32::new(0) }; 4];
static WINDOW: OnceLock<Context> = OnceLock::new();

#[derive(Clone, Copy)]
struct Shape {
    high: i32,
    logo_wide: i32,
    logo_high: i32,
    button: i32,
}

pub fn may_be_own() -> bool {
    true
}

pub fn moves() -> bool {
    let mut on: i32 = 1;
    let asked = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    asked == 0 || on != 0
}

pub fn install(c: &eframe::CreationContext) {
    WINDOW.set(c.egui_ctx.clone()).ok();
    if let Ok(RawWindowHandle::Win32(h)) = c.window_handle().map(|h| h.as_raw()) {
        take_over(h.hwnd.get() as HWND);
    }
}

pub fn large_button() -> (bool, bool) {
    let now = LARGE.load(Relaxed);
    (now != NOTHING, now == DOWN)
}

pub fn hold(ui: &mut Ui, [strip, logo]: [Rect; 2], button: f32) {
    let k = ui.ctx().pixels_per_point();
    let all = [strip.height(), logo.width(), logo.height(), button];
    SHAPE.iter().zip(all).for_each(|(to, v)| to.store((v * k).round() as i32, Relaxed));
}

pub fn edges(_: &Context, _: bool) {}

fn take_over(window: HWND) {
    // SAFETY: the window is alive and belongs to this thread, and the procedure stays for as long as the program runs
    unsafe {
        let new = heard as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
        OLD.store(GetWindowLongPtrW(window, GWLP_WNDPROC), Relaxed);
        SetWindowLongPtrW(window, GWLP_WNDPROC, new as usize as isize);
    }
    without_bar(window);
}

fn without_bar(window: HWND) {
    let how = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
    let [wide, high] = outside(window);
    // SAFETY: the window is alive and belongs to this thread
    unsafe {
        SetWindowPos(window, null_mut(), 0, 0, wide, high - old_bar(window), how);
    }
}

fn old_bar(window: HWND) -> i32 {
    // SAFETY: both only read numbers of the system
    unsafe { GetSystemMetricsForDpi(SM_CYCAPTION, GetDpiForWindow(window)) + border(window) }
}

fn outside(window: HWND) -> [i32; 2] {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: writes into the variable above and nowhere else
    unsafe { GetWindowRect(window, &mut r) };
    [r.right - r.left, r.bottom - r.top]
}

unsafe extern "system" fn heard(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let usual = || {
        // SAFETY: the address is the procedure that the window had before, with the arguments of this very message
        unsafe {
            let old = std::mem::transmute::<isize, WNDPROC>(OLD.load(Relaxed));
            CallWindowProcW(old, window, message, w, l)
        }
    };
    let on_large = w == HTMAXBUTTON as usize;
    match message {
        WM_NCCALCSIZE if w != 0 => {
            let rect = l as *mut RECT;
            // SAFETY: with this message the address leads to NCCALCSIZE_PARAMS, which begins with the rectangle
            unsafe {
                let top = (*rect).top;
                let said = usual();
                (*rect).top = top;
                if IsZoomed(window) != 0 {
                    (*rect).top += border(window);
                    leave_room(window, &mut *rect);
                }
                said
            }
        }
        WM_GETMINMAXINFO => {
            let said = usual();
            // SAFETY: with this message the address leads to MINMAXINFO
            unsafe { (*(l as *mut MINMAXINFO)).ptMinTrackSize.y -= old_bar(window) };
            said
        }
        WM_DPICHANGED => {
            let before = outside(window);
            let said = usual();
            // SAFETY: only asks for the state of the window
            if outside(window) != before && unsafe { IsZoomed(window) } == 0 {
                without_bar(window);
            }
            said
        }
        WM_NCHITTEST => match usual() {
            said if said == HTCLIENT as isize => where_is(window, l) as isize,
            said => said,
        },
        WM_NCMOUSEMOVE => {
            if on_large {
                watch(window);
            }
            show_large(if !on_large { NOTHING } else { LARGE.load(Relaxed).max(HOVER) });
            usual()
        }
        WM_NCMOUSELEAVE => {
            show_large(NOTHING);
            usual()
        }
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if on_large => {
            show_large(DOWN);
            0
        }
        WM_NCLBUTTONUP if on_large => {
            if LARGE.load(Relaxed) == DOWN {
                show_large(NOTHING);
                // SAFETY: posting a message to the own window has no other condition
                unsafe {
                    let order = if IsZoomed(window) != 0 { SC_RESTORE } else { SC_MAXIMIZE };
                    PostMessageW(window, WM_SYSCOMMAND, order as usize, 0);
                }
            }
            0
        }
        _ => usual(),
    }
}

fn show_large(state: u8) {
    if LARGE.swap(state, Relaxed) != state
        && let Some(ctx) = WINDOW.get()
    {
        ctx.request_repaint();
    }
}

fn watch(window: HWND) {
    let size = size_of::<TRACKMOUSEEVENT>() as u32;
    let mut wish =
        TRACKMOUSEEVENT { cbSize: size, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: window, dwHoverTime: 0 };
    // SAFETY: the structure is complete and says its own size
    unsafe { TrackMouseEvent(&mut wish) };
}

fn border(window: HWND) -> i32 {
    // SAFETY: both only read numbers of the system
    unsafe {
        let dpi = GetDpiForWindow(window);
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

unsafe fn leave_room(window: HWND, rect: &mut RECT) {
    unsafe {
        let mut bar: APPBARDATA = std::mem::zeroed();
        bar.cbSize = size_of::<APPBARDATA>() as u32;
        if SHAppBarMessage(ABM_GETSTATE, &mut bar) & ABS_AUTOHIDE as usize == 0 {
            return;
        }
        let mut screen: MONITORINFO = std::mem::zeroed();
        screen.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut screen) == 0 {
            return;
        }
        for edge in [ABE_LEFT, ABE_TOP, ABE_RIGHT, ABE_BOTTOM] {
            (bar.uEdge, bar.rc) = (edge, screen.rcMonitor);
            if SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut bar) == 0 {
                continue;
            }
            match edge {
                ABE_LEFT => rect.left += 2,
                ABE_TOP => rect.top += 2,
                ABE_RIGHT => rect.right -= 2,
                _ => rect.bottom -= 2,
            }
        }
    }
}

fn where_is(window: HWND, l: LPARAM) -> u32 {
    let [high, logo_wide, logo_high, button] = [0, 1, 2, 3].map(|i| SHAPE[i].load(Relaxed));
    let mut at = POINT { x: i32::from(l as i16), y: i32::from((l >> 16) as i16) };
    let mut inside = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: both write into the variables above and nowhere else
    let large = unsafe {
        ScreenToClient(window, &mut at);
        GetClientRect(window, &mut inside);
        IsZoomed(window) != 0
    };
    let edge = if large { 0 } else { border(window) };
    hit(at, inside.right, edge, Shape { high, logo_wide, logo_high, button })
}

fn hit(at: POINT, wide: i32, edge: i32, s: Shape) -> u32 {
    let from_right = wide - 1 - at.x;
    if at.y < edge {
        return match at.x {
            x if x < edge => HTTOPLEFT,
            _ if from_right < edge => HTTOPRIGHT,
            _ => HTTOP,
        };
    }
    let on_strip = at.y < s.high;
    if on_strip && from_right < s.button * 3 {
        return if from_right / s.button.max(1) == 1 { HTMAXBUTTON } else { HTCLIENT };
    }
    if on_strip || at.x < s.logo_wide && at.y < s.logo_high { HTCAPTION } else { HTCLIENT }
}

#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;
