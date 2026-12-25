#[cfg(windows)]
pub fn cards() -> Vec<String> {
    use windows_sys::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW};
    let mut all: Vec<String> = vec![];
    for i in 0..16 {
        // SAFETY: the structure is plain data and says its own size, as the function asks for
        let device = unsafe {
            let mut d: DISPLAY_DEVICEW = std::mem::zeroed();
            d.cb = size_of::<DISPLAY_DEVICEW>() as u32;
            if EnumDisplayDevicesW(std::ptr::null(), i, &mut d, 0) == 0 {
                break;
            }
            d
        };
        let text = device.DeviceString;
        let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
        let name = String::from_utf16_lossy(&text[..end]);
        let real = !name.is_empty() && !name.starts_with("Microsoft") && !name.contains("Virtual");
        if real && !all.contains(&name) {
            all.push(name);
        }
    }
    all
}

#[cfg(not(windows))]
pub fn cards() -> Vec<String> {
    vec![]
}
