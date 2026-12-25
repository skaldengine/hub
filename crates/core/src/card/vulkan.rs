use super::{Card, features::Have};
use ash::{Entry, Instance, ext, khr, vk};
use std::{error::Error, ffi::CStr};

pub use super::features::knows;

pub fn cards() -> Result<Vec<Card>, Box<dyn Error>> {
    // SAFETY: the library is the Vulkan loader of the system, and the instance lives until every card has answered
    unsafe {
        let entry = Entry::load()?;
        let newest = entry.try_enumerate_instance_version()?.unwrap_or(vk::API_VERSION_1_0);
        let app = vk::ApplicationInfo::default().api_version(newest.min(vk::API_VERSION_1_3));
        let instance = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app), None)?;
        let all = instance.enumerate_physical_devices();
        let all = all.map(|l| l.into_iter().map(|p| card(&instance, p, newest)).collect());
        instance.destroy_instance(None);
        Ok(all?)
    }
}

unsafe fn card(instance: &Instance, phys: vk::PhysicalDevice, newest: u32) -> Card {
    let p = unsafe { instance.get_physical_device_properties(phys) };
    let v = p.api_version;
    let new = newest.min(v) >= vk::API_VERSION_1_3;
    let version = version(p.vendor_id, p.driver_version, cfg!(windows));
    Card {
        name: text(p.device_name_as_c_str().ok()),
        used: false,
        kind: match p.device_type {
            vk::PhysicalDeviceType::DISCRETE_GPU => "discrete",
            vk::PhysicalDeviceType::INTEGRATED_GPU => "integrated",
            vk::PhysicalDeviceType::CPU => "software",
            _ => "other",
        }
        .into(),
        vendor: format!("{:#06x}", p.vendor_id),
        driver: if new { unsafe { driver(instance, phys, &version) } } else { version },
        vulkan: format!("{}.{}.{}", vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v)),
        memory_mb: unsafe { memory(instance, phys) } >> 20,
        can: unsafe { can(instance, phys, newest.min(v), new) },
        ..Card::default()
    }
}

fn text(t: Option<&CStr>) -> String {
    t.map(|t| t.to_string_lossy().trim().to_string()).unwrap_or_default()
}

unsafe fn driver(instance: &Instance, phys: vk::PhysicalDevice, version: &str) -> String {
    let mut driver = vk::PhysicalDeviceDriverProperties::default();
    let mut all = vk::PhysicalDeviceProperties2::default().push_next(&mut driver);
    unsafe { instance.get_physical_device_properties2(phys, &mut all) };
    let info = text(driver.driver_info_as_c_str().ok());
    let info = if has_number(&info) { &info } else { version };
    format!("{} {info}", text(driver.driver_name_as_c_str().ok())).trim().to_string()
}

pub fn has_number(text: &str) -> bool {
    text.contains(|c: char| c.is_ascii_digit())
}

fn version(vendor: u32, v: u32, windows: bool) -> String {
    match vendor {
        0x10de => format!("{}.{:02}", v >> 22, (v >> 14) & 0xff),
        0x8086 if windows => format!("{}.{}", v >> 14, v & 0x3fff),
        _ => format!("{}.{}.{}", v >> 22, (v >> 12) & 0x3ff, v & 0xfff),
    }
}

unsafe fn memory(instance: &Instance, phys: vk::PhysicalDevice) -> u64 {
    let memory = unsafe { instance.get_physical_device_memory_properties(phys) };
    let own = memory.memory_heaps_as_slice().iter().filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL));
    own.map(|h| h.size).max().unwrap_or(0)
}

unsafe fn can(instance: &Instance, phys: vk::PhysicalDevice, api: u32, new: bool) -> Vec<String> {
    let found = unsafe { instance.enumerate_device_extension_properties(phys) }.unwrap_or_default();
    let has = |n: &CStr| found.iter().any(|h| h.extension_name_as_c_str() == Ok(n));
    let mut have = Have::default();
    if new {
        let mut all = vk::PhysicalDeviceFeatures2::default()
            .push_next(&mut have.v11)
            .push_next(&mut have.v12)
            .push_next(&mut have.v13);
        if has(ext::mesh_shader::NAME) {
            all = all.push_next(&mut have.mesh);
        }
        if has(khr::acceleration_structure::NAME) {
            all = all.push_next(&mut have.tree);
        }
        if has(khr::ray_query::NAME) {
            all = all.push_next(&mut have.rays);
        }
        unsafe { instance.get_physical_device_features2(phys, &mut all) };
        have.core = all.features;
    } else {
        have.core = unsafe { instance.get_physical_device_features(phys) };
    }
    let levels = (0..=vk::api_version_minor(api)).map(|n| format!("Vulkan 1.{n}"));
    let extensions = found.iter().map(|e| text(e.extension_name_as_c_str().ok()));
    levels.chain(extensions).chain(have.names()).collect()
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn every_maker_counts_its_drivers_differently() {
        assert_eq!(version(0x8086, (101 << 14) | 2145, true), "101.2145");
        assert_eq!(version(0x10de, (552 << 22) | (4 << 14), true), "552.04");
        assert_eq!(version(0x1002, (2 << 22) | 279, true), "2.0.279");
        assert_eq!(version(0x8086, (24 << 22) | (1 << 12) | 3, false), "24.1.3");
    }
}
