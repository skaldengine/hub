use super::Card;
use ash::{Entry, Instance, ext, khr, vk};
use std::{error::Error, ffi::CStr};

type Lacks = Vec<String>;

const FOR_3D: [&CStr; 4] = [
    ext::mesh_shader::NAME,
    khr::ray_query::NAME,
    khr::acceleration_structure::NAME,
    khr::deferred_host_operations::NAME,
];

macro_rules! lacks {
    ($out:ident, $have:ident: $($name:ident),* $(,)?) => {
        $(if $have.$name == vk::FALSE { $out.push(stringify!($name).to_string()); })*
    };
}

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
    let have = unsafe { instance.enumerate_device_extension_properties(phys) }.unwrap_or_default();
    let new = newest >= vk::API_VERSION_1_3 && p.api_version >= vk::API_VERSION_1_3;
    let old = || vec!["Vulkan 1.3".to_string()];
    let missing_for_2d = if new { unsafe { flat(instance, phys) } } else { old() };
    let missing = if new { unsafe { solid(instance, phys, &have, &missing_for_2d) } } else { old() };
    let v = p.api_version;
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
        driver: if new { unsafe { driver(instance, phys) } } else { String::new() },
        vulkan: format!("{}.{}.{}", vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v)),
        memory_mb: unsafe { memory(instance, phys) } >> 20,
        missing,
        missing_for_2d,
    }
}

fn text(t: Option<&CStr>) -> String {
    t.map(|t| t.to_string_lossy().trim().to_string()).unwrap_or_default()
}

unsafe fn driver(instance: &Instance, phys: vk::PhysicalDevice) -> String {
    let mut driver = vk::PhysicalDeviceDriverProperties::default();
    let mut all = vk::PhysicalDeviceProperties2::default().push_next(&mut driver);
    unsafe { instance.get_physical_device_properties2(phys, &mut all) };
    let words = [text(driver.driver_name_as_c_str().ok()), text(driver.driver_info_as_c_str().ok())];
    words.join(" ").trim().to_string()
}

unsafe fn memory(instance: &Instance, phys: vk::PhysicalDevice) -> u64 {
    let memory = unsafe { instance.get_physical_device_memory_properties(phys) };
    let own = memory.memory_heaps_as_slice().iter().filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL));
    own.map(|h| h.size).max().unwrap_or(0)
}

unsafe fn flat(instance: &Instance, phys: vk::PhysicalDevice) -> Lacks {
    let (mut v11, mut v12, mut v13) = Default::default();
    let mut all = vk::PhysicalDeviceFeatures2::default().push_next(&mut v11).push_next(&mut v12).push_next(&mut v13);
    unsafe { instance.get_physical_device_features2(phys, &mut all) };
    let core = all.features;
    let (v11, v12, v13): (
        vk::PhysicalDeviceVulkan11Features,
        vk::PhysicalDeviceVulkan12Features,
        vk::PhysicalDeviceVulkan13Features,
    ) = (v11, v12, v13);
    let mut out = vec![];
    lacks!(out, core: shader_storage_image_read_without_format, shader_storage_image_write_without_format,
        sampler_anisotropy, independent_blend, texture_compression_bc, shader_sampled_image_array_dynamic_indexing,
        shader_storage_image_array_dynamic_indexing, shader_int64);
    lacks!(out, v11: shader_draw_parameters);
    lacks!(out, v12: buffer_device_address, descriptor_indexing, runtime_descriptor_array,
        descriptor_binding_partially_bound, descriptor_binding_sampled_image_update_after_bind,
        descriptor_binding_storage_image_update_after_bind, descriptor_binding_update_unused_while_pending,
        shader_sampled_image_array_non_uniform_indexing, scalar_block_layout, timeline_semaphore, host_query_reset);
    lacks!(out, v13: dynamic_rendering, synchronization2, maintenance4, shader_demote_to_helper_invocation,
        subgroup_size_control);
    out
}

unsafe fn solid(
    instance: &Instance,
    phys: vk::PhysicalDevice,
    have: &[vk::ExtensionProperties],
    flat: &[String],
) -> Lacks {
    let has = |n: &CStr| have.iter().any(|h| h.extension_name_as_c_str() == Ok(n));
    let without: Lacks = FOR_3D.iter().filter(|n| !has(n)).map(|n| n.to_string_lossy().into_owned()).collect();
    if !without.is_empty() {
        return without;
    }
    let (mut v11, mut v12) = Default::default();
    let mut mesh = vk::PhysicalDeviceMeshShaderFeaturesEXT::default();
    let mut tree = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default();
    let mut rays = vk::PhysicalDeviceRayQueryFeaturesKHR::default();
    let mut all = vk::PhysicalDeviceFeatures2::default()
        .push_next(&mut v11)
        .push_next(&mut v12)
        .push_next(&mut mesh)
        .push_next(&mut tree)
        .push_next(&mut rays);
    unsafe { instance.get_physical_device_features2(phys, &mut all) };
    let core = all.features;
    let (v11, v12): (vk::PhysicalDeviceVulkan11Features, vk::PhysicalDeviceVulkan12Features) = (v11, v12);
    let mut out = flat.to_vec();
    lacks!(out, core: shader_int16, multi_draw_indirect, geometry_shader);
    lacks!(out, v11: storage_buffer16_bit_access);
    lacks!(out, v12: shader_storage_image_array_non_uniform_indexing, draw_indirect_count,
        storage_buffer8_bit_access, shader_int8, shader_float16, vulkan_memory_model,
        vulkan_memory_model_device_scope, sampler_filter_minmax);
    lacks!(out, mesh: mesh_shader, task_shader);
    lacks!(out, tree: acceleration_structure, descriptor_binding_acceleration_structure_update_after_bind);
    lacks!(out, rays: ray_query);
    out
}
