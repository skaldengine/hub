use ash::vk;

macro_rules! features {
    ($($group:ident: $type:ty = $($name:ident)*;)*) => {
        const NAMES: &[&str] = &[$($(stringify!($name),)*)*];

        #[derive(Default)]
        pub struct Have {
            $(pub $group: $type,)*
        }

        impl Have {
            pub fn names(&self) -> Vec<String> {
                let mut all = vec![];
                $($(if self.$group.$name != vk::FALSE {
                    all.push(stringify!($name).to_string());
                })*)*
                all
            }
        }
    };
}

pub fn knows(name: &str) -> bool {
    name.starts_with("VK_") || name.starts_with("Vulkan ") || NAMES.contains(&name)
}

features! {
    core: vk::PhysicalDeviceFeatures =
        robust_buffer_access full_draw_index_uint32 image_cube_array independent_blend geometry_shader
        tessellation_shader sample_rate_shading dual_src_blend logic_op multi_draw_indirect
        draw_indirect_first_instance depth_clamp depth_bias_clamp fill_mode_non_solid depth_bounds wide_lines
        large_points alpha_to_one multi_viewport sampler_anisotropy texture_compression_etc2
        texture_compression_astc_ldr texture_compression_bc occlusion_query_precise pipeline_statistics_query
        vertex_pipeline_stores_and_atomics fragment_stores_and_atomics
        shader_tessellation_and_geometry_point_size shader_image_gather_extended
        shader_storage_image_extended_formats shader_storage_image_multisample
        shader_storage_image_read_without_format shader_storage_image_write_without_format
        shader_uniform_buffer_array_dynamic_indexing shader_sampled_image_array_dynamic_indexing
        shader_storage_buffer_array_dynamic_indexing shader_storage_image_array_dynamic_indexing
        shader_clip_distance shader_cull_distance shader_float64 shader_int64 shader_int16
        shader_resource_residency shader_resource_min_lod sparse_binding sparse_residency_buffer
        sparse_residency_image2_d sparse_residency_image3_d sparse_residency2_samples
        sparse_residency4_samples sparse_residency8_samples sparse_residency16_samples
        sparse_residency_aliased variable_multisample_rate inherited_queries;
    v11: vk::PhysicalDeviceVulkan11Features<'static> =
        storage_buffer16_bit_access uniform_and_storage_buffer16_bit_access storage_push_constant16
        storage_input_output16 multiview multiview_geometry_shader multiview_tessellation_shader
        variable_pointers_storage_buffer variable_pointers protected_memory sampler_ycbcr_conversion
        shader_draw_parameters;
    v12: vk::PhysicalDeviceVulkan12Features<'static> =
        sampler_mirror_clamp_to_edge draw_indirect_count storage_buffer8_bit_access
        uniform_and_storage_buffer8_bit_access storage_push_constant8 shader_buffer_int64_atomics
        shader_shared_int64_atomics shader_float16 shader_int8 descriptor_indexing
        shader_input_attachment_array_dynamic_indexing shader_uniform_texel_buffer_array_dynamic_indexing
        shader_storage_texel_buffer_array_dynamic_indexing shader_uniform_buffer_array_non_uniform_indexing
        shader_sampled_image_array_non_uniform_indexing shader_storage_buffer_array_non_uniform_indexing
        shader_storage_image_array_non_uniform_indexing shader_input_attachment_array_non_uniform_indexing
        shader_uniform_texel_buffer_array_non_uniform_indexing
        shader_storage_texel_buffer_array_non_uniform_indexing
        descriptor_binding_uniform_buffer_update_after_bind descriptor_binding_sampled_image_update_after_bind
        descriptor_binding_storage_image_update_after_bind descriptor_binding_storage_buffer_update_after_bind
        descriptor_binding_uniform_texel_buffer_update_after_bind
        descriptor_binding_storage_texel_buffer_update_after_bind
        descriptor_binding_update_unused_while_pending descriptor_binding_partially_bound
        descriptor_binding_variable_descriptor_count runtime_descriptor_array sampler_filter_minmax
        scalar_block_layout imageless_framebuffer uniform_buffer_standard_layout
        shader_subgroup_extended_types separate_depth_stencil_layouts host_query_reset timeline_semaphore
        buffer_device_address buffer_device_address_capture_replay buffer_device_address_multi_device
        vulkan_memory_model vulkan_memory_model_device_scope
        vulkan_memory_model_availability_visibility_chains shader_output_viewport_index shader_output_layer
        subgroup_broadcast_dynamic_id;
    v13: vk::PhysicalDeviceVulkan13Features<'static> =
        robust_image_access inline_uniform_block descriptor_binding_inline_uniform_block_update_after_bind
        pipeline_creation_cache_control private_data shader_demote_to_helper_invocation
        shader_terminate_invocation subgroup_size_control compute_full_subgroups synchronization2
        texture_compression_astc_hdr shader_zero_initialize_workgroup_memory dynamic_rendering
        shader_integer_dot_product maintenance4;
    mesh: vk::PhysicalDeviceMeshShaderFeaturesEXT<'static> =
        task_shader mesh_shader multiview_mesh_shader primitive_fragment_shading_rate_mesh_shader
        mesh_shader_queries;
    tree: vk::PhysicalDeviceAccelerationStructureFeaturesKHR<'static> =
        acceleration_structure acceleration_structure_capture_replay acceleration_structure_indirect_build
        acceleration_structure_host_commands descriptor_binding_acceleration_structure_update_after_bind;
    rays: vk::PhysicalDeviceRayQueryFeaturesKHR<'static> =
        ray_query;
}
