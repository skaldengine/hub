use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Machine {
    pub processor: String,
    pub memory_mb: u64,
    pub system: String,
}

pub fn look() -> Machine {
    let processor = inside::processor().unwrap_or_default();
    let processor = processor.split_whitespace().collect::<Vec<_>>().join(" ");
    Machine { processor, memory_mb: inside::memory().unwrap_or(0) >> 20, system: inside::system().unwrap_or_default() }
}

#[cfg(windows)]
mod inside {
    use std::ptr::null_mut;
    use windows_sys::Win32::System::{
        Registry::{HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW},
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    };

    const WINDOWS: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    const FIRST: &str = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0";
    const ELEVEN: u32 = 22000;

    fn read(key: &str, name: &str, kind: REG_ROUTINE_FLAGS, to: &mut [u16]) -> Option<usize> {
        let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (key, name) = (wide(key), wide(name));
        let mut size = size_of_val(to) as u32;
        let to = to.as_mut_ptr().cast();
        // SAFETY: both names end with a zero, and the size is the one of the room that the value is written to
        let code =
            unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), name.as_ptr(), kind, null_mut(), to, &mut size) };
        (code == 0).then_some(size as usize / 2)
    }
    fn text(key: &str, name: &str) -> Option<String> {
        let mut room = [0u16; 256];
        let length = read(key, name, RRF_RT_REG_SZ, &mut room)?;
        Some(String::from_utf16_lossy(&room[..length]).trim_end_matches('\0').to_string())
    }
    fn number(key: &str, name: &str) -> Option<u32> {
        let mut room = [0u16; 2];
        read(key, name, RRF_RT_REG_DWORD, &mut room)?;
        Some(u32::from(room[0]) | (u32::from(room[1]) << 16))
    }
    pub fn processor() -> Option<String> {
        text(FIRST, "ProcessorNameString")
    }
    pub fn memory() -> Option<u64> {
        // SAFETY: the structure is plain data and says its own size, as the function asks for
        unsafe {
            let mut all: MEMORYSTATUSEX = std::mem::zeroed();
            all.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
            (GlobalMemoryStatusEx(&mut all) != 0).then_some(all.ullTotalPhys)
        }
    }
    pub fn system() -> Option<String> {
        let build = text(WINDOWS, "CurrentBuildNumber")?;
        let product = text(WINDOWS, "ProductName").filter(|p| p.contains("Server"));
        let eleven = build.parse::<u32>().is_ok_and(|b| b >= ELEVEN);
        let usual = if eleven { "Windows 11" } else { "Windows 10" };
        let name = product.unwrap_or_else(|| usual.into());
        let part = text(WINDOWS, "DisplayVersion").map(|v| format!(" {v}")).unwrap_or_default();
        let patch = number(WINDOWS, "UBR").map(|n| format!(".{n}")).unwrap_or_default();
        Some(format!("{name}{part} ({build}{patch})"))
    }
}

#[cfg(not(windows))]
mod inside {
    use std::fs::read_to_string;

    fn line(file: &str, name: &str, sign: char) -> Option<String> {
        let text = read_to_string(file).ok()?;
        let mut all = text.lines().filter_map(|l| l.split_once(sign));
        all.find(|(n, _)| n.trim() == name).map(|(_, value)| value.trim().trim_matches('"').to_string())
    }
    pub fn processor() -> Option<String> {
        line("/proc/cpuinfo", "model name", ':')
    }
    pub fn memory() -> Option<u64> {
        let text = line("/proc/meminfo", "MemTotal", ':')?;
        text.split_whitespace().next()?.parse::<u64>().ok().map(|kb| kb * 1024)
    }
    pub fn system() -> Option<String> {
        line("/etc/os-release", "PRETTY_NAME", '=')
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_computer_is_described() {
        let m = super::look();
        assert!(m.memory_mb > 500 && !m.system.is_empty(), "{m:?}");
        assert!(!m.processor.contains("  ") && !m.system.contains('\0'), "{m:?}");
    }
}
