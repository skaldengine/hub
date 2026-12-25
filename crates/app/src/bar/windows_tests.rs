use super::*;
use windows_sys::{
    Win32::{Graphics::Gdi::ClientToScreen, System::LibraryLoader::GetModuleHandleW},
    w,
};

const SIZE: Shape = Shape { high: 36, logo_wide: 224, logo_high: 60, button: 46 };

unsafe extern "system" fn plain(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if message == WM_DPICHANGED {
            let r = *(l as *const RECT);
            let how = SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(window, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, how);
            return 0;
        }
        DefWindowProcW(window, message, w, l)
    }
}

fn inside(window: HWND) -> [i32; 2] {
    let (_, r) = rects(window);
    [r.right - r.left, r.bottom - r.top]
}

fn open() -> HWND {
    unsafe {
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.lpfnWndProc = Some(plain);
        class.hInstance = GetModuleHandleW(std::ptr::null());
        class.lpszClassName = w!("skald hub test");
        RegisterClassW(&class);
        let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
        let (name, none, start) = (class.lpszClassName, null_mut(), std::ptr::null());
        CreateWindowExW(0, name, name, style, 40, 40, 900, 600, none, none, class.hInstance, start)
    }
}

fn rects(window: HWND) -> (RECT, RECT) {
    unsafe {
        let (mut outer, mut inner) = (std::mem::zeroed::<RECT>(), std::mem::zeroed::<RECT>());
        GetWindowRect(window, &mut outer);
        GetClientRect(window, &mut inner);
        let mut at = POINT { x: 0, y: 0 };
        ClientToScreen(window, &mut at);
        (outer, RECT { left: at.x, top: at.y, right: at.x + inner.right, bottom: at.y + inner.bottom })
    }
}

fn ask(window: HWND, x: i32, y: i32) -> u32 {
    let at = (x & 0xffff) | (y << 16);
    unsafe { SendMessageW(window, WM_NCHITTEST, 0, at as isize) as u32 }
}

fn work_through() {
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&m);
        }
    }
}

#[test]
fn a_window_with_our_bar_behaves_like_every_other() {
    let window = open();
    assert!(!window.is_null());
    let all = [SIZE.high, SIZE.logo_wide, SIZE.logo_high, SIZE.button];
    SHAPE.iter().zip(all).for_each(|(to, v)| to.store(v, Relaxed));
    let asked = inside(window);
    take_over(window);
    assert_eq!(inside(window), asked, "the picture keeps the size that it was made for");
    let (outer, inner) = rects(window);
    assert_eq!(inner.top, outer.top, "nothing of the bar of Windows is left");
    assert!(inner.left > outer.left && inner.bottom < outer.bottom, "the edges for resizing stay");
    let (middle, right) = ((inner.left + inner.right) / 2, inner.right);
    for (x, y, wanted) in [
        (middle, inner.top + 1, HTTOP),
        (inner.left + 1, inner.top + 1, HTTOPLEFT),
        (right - 2, inner.top + 1, HTTOPRIGHT),
        (middle, inner.top + 20, HTCAPTION),
        (inner.left + 100, inner.top + 50, HTCAPTION),
        (middle, inner.top + 50, HTCLIENT),
        (right - 20, inner.top + 20, HTCLIENT),
        (right - 70, inner.top + 20, HTMAXBUTTON),
        (right - 110, inner.top + 20, HTCLIENT),
        (right - 150, inner.top + 20, HTCAPTION),
        (outer.left + 1, inner.top + 300, HTLEFT),
        (outer.right - 2, inner.top + 300, HTRIGHT),
        (middle, outer.bottom - 2, HTBOTTOM),
    ] {
        assert_eq!(ask(window, x, y), wanted, "{} {}", x - inner.left, y - inner.top);
    }
    let press = || unsafe {
        SendMessageW(window, WM_NCLBUTTONDOWN, HTMAXBUTTON as usize, 0);
        SendMessageW(window, WM_NCLBUTTONUP, HTMAXBUTTON as usize, 0);
        work_through();
        IsZoomed(window) != 0
    };
    assert!(press(), "the button makes the window large");
    let (_, large) = rects(window);
    let mut screen: MONITORINFO = unsafe { std::mem::zeroed() };
    screen.cbSize = size_of::<MONITORINFO>() as u32;
    unsafe { GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut screen) };
    let free = screen.rcWork;
    let near = |a: i32, b: i32| (a - b).abs() <= 2;
    let fits = near(large.left, free.left) && near(large.top, free.top) && near(large.right, free.right);
    assert!(fits && near(large.bottom, free.bottom), "the taskbar stays visible and nothing is cut off");
    assert_eq!(ask(window, (large.left + large.right) / 2, large.top), HTCAPTION);
    assert!(!press(), "the same button brings the old size back");
    let (back, _) = rects(window);
    assert_eq!((back.left, back.top, back.right, back.bottom), (outer.left, outer.top, outer.right, outer.bottom));
    let (wide, high) = (outer.right - outer.left, outer.bottom - outer.top);
    let bar = 600 - high;
    let wish = RECT { left: 40, top: 40, right: 40 + wide + 100, bottom: 40 + high + 50 + bar };
    unsafe { SendMessageW(window, WM_DPICHANGED, 96 | 96 << 16, &raw const wish as isize) };
    assert_eq!(inside(window), [asked[0] + 100, asked[1] + 50], "another monitor does not add the old bar again");
    let before = inside(window);
    let (now, _) = rects(window);
    unsafe { SendMessageW(window, WM_DPICHANGED, 96 | 96 << 16, &raw const now as isize) };
    assert_eq!(inside(window), before);
    unsafe { DestroyWindow(window) };
}
