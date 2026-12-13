//! Renderizador 3D em Vulkan (offscreen) com depth buffer.
//!
//! Por que offscreen: a UI do Hamster é rasterizada na CPU e depois copiada
//! para a swapchain. Em vez de reescrever toda a apresentação, este módulo
//! desenha a cena 3D em uma imagem Vulkan própria (com profundidade), lê o
//! resultado de volta e o HamsterRaster compõe esse RGBA na área do viewport.
//!
//! O que a GPU resolve aqui:
//!   • pipeline gráfico de verdade (vertex/index buffer, shaders SPIR-V);
//!   • depth buffer (oclusão correta entre triângulos);
//!   • recorte no plano próximo (triângulo que cruza a câmera é cortado
//!     pela GPU, em vez de descartado pela CPU);
//!   • textura de cor base por primitiva (sampler + descriptor set, com cache
//!     entre quadros). Primitiva sem textura usa uma textura branca 1×1.
//!
//! A deformação (skinning, animação de nós e morph targets) é calculada na
//! CPU pelo importador (`Creator/GLTF`); este renderizador só recebe os
//! vértices já deformados a cada quadro. A cor final é
//! `cor do vértice × textura`, com luz direcional simples (Lambert + ambiente).
//! Sem mipmaps por enquanto; o sampler é linear com wrap REPEAT (padrão do glTF).

use std::ffi::CStr;
use std::mem::size_of;
use std::sync::Arc;

use ash::{vk, Device, Instance};

use super::hamster_camera_3d::Camera;
use super::hamster_gltf::{GltfTexture, GltfVertex, LoadedScene};

/// Formato da imagem de cor offscreen. O readback entrega RGBA8, que é o
/// mesmo formato do buffer da UI.
const FORMATO_COR: vk::Format = vk::Format::R8G8B8A8_UNORM;

/// Formato das texturas. UNORM (sem decodificação sRGB) para casar com o alvo de cor, que
/// também é UNORM e não faz conversão na saída: cor do vértice e textura ficam no mesmo espaço.
const FORMATO_TEXTURA: vk::Format = vk::Format::R8G8B8A8_UNORM;

/// Quantas texturas diferentes ficam em cache (fora a branca padrão). Quando estoura, o
/// cache é esvaziado no começo do próximo quadro e as texturas voltam sob demanda.
const MAX_TEXTURAS: usize = 64;

/// Textura na GPU + o descriptor set que a expõe ao fragment shader.
struct TexturaGpu {
    imagem: Imagem,
    set: vk::DescriptorSet,
    /// Endereço do `Arc` de pixels de origem (0 na textura padrão). Serve de chave.
    chave: usize,
    largura: u32,
    altura: u32,
    /// Mantém o `Arc` vivo para o endereço da chave não ser reaproveitado por outra imagem.
    _dono: Option<Arc<[u8]>>,
}

/// Faixa de índices desenhada com um mesmo descriptor set.
struct Lote {
    primeiro: u32,
    quantidade: u32,
    set: vk::DescriptorSet,
}

fn chave_da_textura(t: &GltfTexture) -> usize {
    Arc::as_ptr(&t.rgba) as *const u8 as usize
}

struct Imagem {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
}

struct Alvo {
    width: u32,
    height: u32,
    color: Imagem,
    depth: Imagem,
    framebuffer: vk::Framebuffer,
}

/// Resultado de um viewport 3D renderizado na GPU.
pub struct ImagemGpu {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct Renderer3D {
    device: Device,
    memory_properties: vk::PhysicalDeviceMemoryProperties,
    queue: vk::Queue,
    render_pass: vk::RenderPass,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    pool: vk::CommandPool,
    cmd: vk::CommandBuffer,
    fence: vk::Fence,
    depth_format: vk::Format,
    alvo: Option<Alvo>,
    readback_buffer: vk::Buffer,
    readback_memory: vk::DeviceMemory,
    readback_size: vk::DeviceSize,
    vertex_buffer: vk::Buffer,
    vertex_memory: vk::DeviceMemory,
    vertex_capacity: vk::DeviceSize,
    index_buffer: vk::Buffer,
    index_memory: vk::DeviceMemory,
    index_capacity: vk::DeviceSize,
    set_layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    desc_pool: vk::DescriptorPool,
    /// `texturas[0]` é sempre a textura branca 1×1 (primitivas sem textura).
    texturas: Vec<TexturaGpu>,
}

impl Renderer3D {
    /// Cria o pipeline e os recursos fixos. `vert_spv`/`frag_spv` são os bytes
    /// SPIR-V empacotados em `Libraries/FrontEnd/shaders/`.
    pub unsafe fn new(
        instance: &Instance,
        pd: vk::PhysicalDevice,
        device: &Device,
        queue_family: u32,
        queue: vk::Queue,
        vert_spv: &[u8],
        frag_spv: &[u8],
    ) -> Result<Self, String> {
        let device = device.clone();
        let memory_properties = instance.get_physical_device_memory_properties(pd);
        let depth_format = escolher_depth(instance, pd)?;

        let vert_words = spirv_words(vert_spv)?;
        let frag_words = spirv_words(frag_spv)?;
        let vert = device
            .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&vert_words), None)
            .map_err(|e| format!("shader 3D (vertex): {e:?}"))?;
        let frag = device
            .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&frag_words), None)
            .map_err(|e| {
                device.destroy_shader_module(vert, None);
                format!("shader 3D (fragment): {e:?}")
            })?;

        let result = Self::montar(
            device.clone(),
            memory_properties,
            queue_family,
            queue,
            depth_format,
            vert,
            frag,
        );
        // Os módulos já foram usados na criação do pipeline; podem sair.
        device.destroy_shader_module(frag, None);
        device.destroy_shader_module(vert, None);
        result
    }

    unsafe fn montar(
        device: Device,
        memory_properties: vk::PhysicalDeviceMemoryProperties,
        queue_family: u32,
        queue: vk::Queue,
        depth_format: vk::Format,
        vert: vk::ShaderModule,
        frag: vk::ShaderModule,
    ) -> Result<Self, String> {
        let color_ref = vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL);
        let depth_ref = vk::AttachmentReference::default()
            .attachment(1)
            .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        let attachments = [
            vk::AttachmentDescription::default()
                .format(FORMATO_COR)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL),
            vk::AttachmentDescription::default()
                .format(depth_format)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::DONT_CARE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL),
        ];
        let refs = [color_ref];
        let subpass = vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&refs)
            .depth_stencil_attachment(&depth_ref);
        let dependency = vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                    | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
            )
            .dst_stage_mask(
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
                    | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS,
            )
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(
                vk::AccessFlags::COLOR_ATTACHMENT_WRITE
                    | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
            );
        let render_pass = device
            .create_render_pass(
                &vk::RenderPassCreateInfo::default()
                    .attachments(&attachments)
                    .subpasses(std::slice::from_ref(&subpass))
                    .dependencies(std::slice::from_ref(&dependency)),
                None,
            )
            .map_err(|e| format!("render pass 3D: {e:?}"))?;

        let push = vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX)
            .offset(0)
            .size(size_of::<[f32; 16]>() as u32);
        let (set_layout, sampler, desc_pool) = criar_recursos_de_textura(&device)?;
        let layout = device
            .create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(std::slice::from_ref(&set_layout))
                    .push_constant_ranges(std::slice::from_ref(&push)),
                None,
            )
            .map_err(|e| {
                device.destroy_descriptor_pool(desc_pool, None);
                device.destroy_sampler(sampler, None);
                device.destroy_descriptor_set_layout(set_layout, None);
                format!("pipeline layout 3D: {e:?}")
            })?;

        let entry = CStr::from_bytes_with_nul(b"main\0").unwrap();
        let stages = [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vert)
                .name(entry),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(frag)
                .name(entry),
        ];
        let binding = vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride(size_of::<GltfVertex>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX);
        let attributes = [
            vk::VertexInputAttributeDescription::default()
                .location(0)
                .binding(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(0),
            vk::VertexInputAttributeDescription::default()
                .location(1)
                .binding(0)
                .format(vk::Format::R32G32B32_SFLOAT)
                .offset(12),
            vk::VertexInputAttributeDescription::default()
                .location(2)
                .binding(0)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(24),
            vk::VertexInputAttributeDescription::default()
                .location(3)
                .binding(0)
                .format(vk::Format::R32G32B32A32_SFLOAT)
                .offset(32),
        ];
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(std::slice::from_ref(&binding))
            .vertex_attribute_descriptions(&attributes);
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let raster = vk::PipelineRasterizationStateCreateInfo::default()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .depth_bias_enable(false)
            .line_width(1.0);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1)
            .sample_shading_enable(false);
        let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
            .depth_test_enable(true)
            .depth_write_enable(true)
            .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL)
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false);
        let blend_attachment = vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(false)
            .color_write_mask(vk::ColorComponentFlags::RGBA);
        let blend = vk::PipelineColorBlendStateCreateInfo::default()
            .logic_op_enable(false)
            .attachments(std::slice::from_ref(&blend_attachment));
        let dynamic = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic_state =
            vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic);

        let infos = [vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&raster)
            .multisample_state(&multisample)
            .depth_stencil_state(&depth_stencil)
            .color_blend_state(&blend)
            .dynamic_state(&dynamic_state)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0)];
        let pipeline = match device.create_graphics_pipelines(vk::PipelineCache::null(), &infos, None) {
            Ok(mut p) => p.remove(0),
            Err((_, e)) => {
                device.destroy_pipeline_layout(layout, None);
                device.destroy_descriptor_pool(desc_pool, None);
                device.destroy_sampler(sampler, None);
                device.destroy_descriptor_set_layout(set_layout, None);
                device.destroy_render_pass(render_pass, None);
                return Err(format!("pipeline gráfico 3D: {e:?}"));
            }
        };

        let pool = device
            .create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(queue_family)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )
            .map_err(|e| format!("command pool 3D: {e:?}"))?;
        let cmd = device
            .allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )
            .map_err(|e| format!("command buffer 3D: {e:?}"))?[0];
        let fence = device
            .create_fence(
                &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                None,
            )
            .map_err(|e| format!("fence 3D: {e:?}"))?;

        let mut renderer = Self {
            device,
            memory_properties,
            queue,
            render_pass,
            layout,
            pipeline,
            pool,
            cmd,
            fence,
            depth_format,
            alvo: None,
            readback_buffer: vk::Buffer::null(),
            readback_memory: vk::DeviceMemory::null(),
            readback_size: 0,
            vertex_buffer: vk::Buffer::null(),
            vertex_memory: vk::DeviceMemory::null(),
            vertex_capacity: 0,
            index_buffer: vk::Buffer::null(),
            index_memory: vk::DeviceMemory::null(),
            index_capacity: 0,
            set_layout,
            sampler,
            desc_pool,
            texturas: Vec::new(),
        };
        // Textura branca 1×1: multiplicar por ela não muda a cor do vértice. Se falhar,
        // `renderer` é largado aqui e o Drop libera tudo que já foi criado.
        let branca = renderer.criar_textura(1, 1, &[255, 255, 255, 255], 0, None)?;
        renderer.texturas.push(branca);
        Ok(renderer)
    }

    /// Desenha a cena em uma imagem própria e devolve RGBA8 (largura × altura).
    pub unsafe fn render(
        &mut self,
        width: u32,
        height: u32,
        cena: &LoadedScene,
        camera: &Camera,
        clear: [f32; 4],
        animation: Option<usize>,
        time: f32,
    ) -> Result<ImagemGpu, String> {
        if width == 0 || height == 0 {
            return Ok(ImagemGpu { width, height, rgba: Vec::new() });
        }
        self.garantir_alvo(width, height)?;

        let anim = animation.filter(|&a| a < cena.scene.animation_count());
        let mut vertices: Vec<GltfVertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        // (primeiro índice, quantidade, textura) de cada primitiva com algo a desenhar
        let mut pedidos: Vec<(u32, u32, Option<GltfTexture>)> = Vec::new();
        for p in 0..cena.primitive_count {
            let Some(prim) = cena.scene.primitive_deformed(p, anim, time) else {
                continue;
            };
            let base = vertices.len() as u32;
            let primeiro = indices.len() as u32;
            vertices.extend_from_slice(&prim.vertices);
            if prim.indices.is_empty() {
                indices.extend(0..prim.vertices.len() as u32);
            } else {
                indices.extend(prim.indices.iter().map(|i| base + *i));
            }
            let quantidade = indices.len() as u32 - primeiro;
            if quantidade == 0 {
                continue;
            }
            let textura = cena.scene.base_color_texture(p).filter(|t| t.valida());
            pedidos.push((primeiro, quantidade, textura));
        }
        if indices.is_empty() {
            return Ok(ImagemGpu {
                width,
                height,
                rgba: vec![0; width as usize * height as usize * 4],
            });
        }

        self.enviar_vertices(&vertices)?;
        self.enviar_indices(&indices)?;

        // Texturas novas sobem para a GPU antes de gravar o quadro. O quadro anterior já
        // terminou (render espera a fence), então esvaziar o cache aqui é seguro.
        let texturas_pedidas: Vec<&GltfTexture> =
            pedidos.iter().filter_map(|(_, _, t)| t.as_ref()).collect();
        self.preparar_cache(&texturas_pedidas);
        let mut lotes: Vec<Lote> = Vec::with_capacity(pedidos.len());
        for (primeiro, quantidade, textura) in &pedidos {
            let set = self.set_da_textura(textura.as_ref());
            lotes.push(Lote { primeiro: *primeiro, quantidade: *quantidade, set });
        }

        let vp = camera.view_proj(width as f32 / height as f32);
        self.device.wait_for_fences(&[self.fence], true, u64::MAX)
            .map_err(|e| format!("fence 3D: {e:?}"))?;
        self.device.reset_fences(&[self.fence])
            .map_err(|e| format!("fence 3D: {e:?}"))?;
        self.device
            .reset_command_buffer(self.cmd, vk::CommandBufferResetFlags::empty())
            .map_err(|e| format!("command buffer 3D: {e:?}"))?;
        self.device
            .begin_command_buffer(
                self.cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )
            .map_err(|e| format!("begin 3D: {e:?}"))?;

        let alvo = self.alvo.as_ref().ok_or("alvo 3D ausente")?;
        let clears = [
            vk::ClearValue { color: vk::ClearColorValue { float32: clear } },
            vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 } },
        ];
        self.device.cmd_begin_render_pass(
            self.cmd,
            &vk::RenderPassBeginInfo::default()
                .render_pass(self.render_pass)
                .framebuffer(alvo.framebuffer)
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: vk::Extent2D { width, height },
                })
                .clear_values(&clears),
            vk::SubpassContents::INLINE,
        );
        self.device
            .cmd_bind_pipeline(self.cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline);
        self.device.cmd_set_viewport(
            self.cmd,
            0,
            &[vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            }],
        );
        self.device.cmd_set_scissor(
            self.cmd,
            0,
            &[vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent: vk::Extent2D { width, height },
            }],
        );
        self.device
            .cmd_bind_vertex_buffers(self.cmd, 0, &[self.vertex_buffer], &[0]);
        self.device
            .cmd_bind_index_buffer(self.cmd, self.index_buffer, 0, vk::IndexType::UINT32);
        self.device.cmd_push_constants(
            self.cmd,
            self.layout,
            vk::ShaderStageFlags::VERTEX,
            0,
            std::slice::from_raw_parts(vp.m.as_ptr() as *const u8, size_of::<[f32; 16]>()),
        );
        let mut atual = vk::DescriptorSet::null();
        for lote in &lotes {
            if lote.set != atual {
                self.device.cmd_bind_descriptor_sets(
                    self.cmd,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.layout,
                    0,
                    &[lote.set],
                    &[],
                );
                atual = lote.set;
            }
            // Os índices já carregam o deslocamento de vértice da primitiva.
            self.device
                .cmd_draw_indexed(self.cmd, lote.quantidade, 1, lote.primeiro, 0, 0);
        }
        self.device.cmd_end_render_pass(self.cmd);

        // A cor sai do render pass em COLOR_ATTACHMENT_OPTIMAL; leva para
        // TRANSFER_SRC_OPTIMAL antes da cópia para a memória do host.
        let range = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .level_count(1)
            .layer_count(1);
        let to_copy = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::TRANSFER_READ)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(alvo.color.image)
            .subresource_range(range);
        self.device.cmd_pipeline_barrier(
            self.cmd,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[to_copy],
        );
        let bytes = width as vk::DeviceSize * height as vk::DeviceSize * 4;
        self.device.cmd_copy_image_to_buffer(
            self.cmd,
            alvo.color.image,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            self.readback_buffer,
            &[vk::BufferImageCopy::default()
                .buffer_offset(0)
                .buffer_row_length(0)
                .buffer_image_height(0)
                .image_subresource(
                    vk::ImageSubresourceLayers::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .mip_level(0)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                .image_extent(vk::Extent3D { width, height, depth: 1 })],
        );
        self.device
            .end_command_buffer(self.cmd)
            .map_err(|e| format!("end 3D: {e:?}"))?;

        let cmds = [self.cmd];
        let submit = vk::SubmitInfo::default().command_buffers(&cmds);
        self.device
            .queue_submit(self.queue, &[submit], self.fence)
            .map_err(|e| format!("submit 3D: {e:?}"))?;
        self.device
            .wait_for_fences(&[self.fence], true, u64::MAX)
            .map_err(|e| format!("espera 3D: {e:?}"))?;

        let mapped = self
            .device
            .map_memory(self.readback_memory, 0, bytes, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("map 3D: {e:?}"))? as *const u8;
        let rgba = std::slice::from_raw_parts(mapped, bytes as usize).to_vec();
        self.device.unmap_memory(self.readback_memory);
        Ok(ImagemGpu { width, height, rgba })
    }

    unsafe fn garantir_alvo(&mut self, width: u32, height: u32) -> Result<(), String> {
        if let Some(alvo) = &self.alvo {
            if alvo.width == width && alvo.height == height {
                return Ok(());
            }
        }
        self.device
            .device_wait_idle()
            .map_err(|e| format!("espera GPU: {e:?}"))?;
        self.destruir_alvo();

        let color = criar_imagem(
            &self.device,
            &self.memory_properties,
            FORMATO_COR,
            width,
            height,
            vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC,
            vk::ImageAspectFlags::COLOR,
        )?;
        let depth = match criar_imagem(
            &self.device,
            &self.memory_properties,
            self.depth_format,
            width,
            height,
            vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
            aspect_depth(self.depth_format),
        ) {
            Ok(d) => d,
            Err(e) => {
                destruir_imagem(&self.device, color);
                return Err(e);
            }
        };
        let views = [color.view, depth.view];
        let framebuffer = match self.device.create_framebuffer(
            &vk::FramebufferCreateInfo::default()
                .render_pass(self.render_pass)
                .attachments(&views)
                .width(width)
                .height(height)
                .layers(1),
            None,
        ) {
            Ok(f) => f,
            Err(e) => {
                destruir_imagem(&self.device, color);
                destruir_imagem(&self.device, depth);
                return Err(format!("framebuffer 3D: {e:?}"));
            }
        };

        let bytes = width as vk::DeviceSize * height as vk::DeviceSize * 4;
        if self.readback_size < bytes {
            if self.readback_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.readback_buffer, None);
                self.readback_buffer = vk::Buffer::null();
            }
            if self.readback_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.readback_memory, None);
                self.readback_memory = vk::DeviceMemory::null();
            }
            let (buffer, memory) = criar_buffer(
                &self.device,
                &self.memory_properties,
                bytes,
                vk::BufferUsageFlags::TRANSFER_DST,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            self.readback_buffer = buffer;
            self.readback_memory = memory;
            self.readback_size = bytes;
        }

        self.alvo = Some(Alvo { width, height, color, depth, framebuffer });
        Ok(())
    }

    unsafe fn enviar_vertices(&mut self, vertices: &[GltfVertex]) -> Result<(), String> {
        let bytes: &[u8] = std::slice::from_raw_parts(
            vertices.as_ptr() as *const u8,
            vertices.len() * size_of::<GltfVertex>(),
        );
        let need = bytes.len() as vk::DeviceSize;
        if self.vertex_capacity < need {
            if self.vertex_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.vertex_buffer, None);
                self.vertex_buffer = vk::Buffer::null();
            }
            if self.vertex_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.vertex_memory, None);
                self.vertex_memory = vk::DeviceMemory::null();
            }
            let (buffer, memory) = criar_buffer(
                &self.device,
                &self.memory_properties,
                need,
                vk::BufferUsageFlags::VERTEX_BUFFER,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            self.vertex_buffer = buffer;
            self.vertex_memory = memory;
            self.vertex_capacity = need;
        }
        if need > 0 {
            let mapped = self
                .device
                .map_memory(self.vertex_memory, 0, need, vk::MemoryMapFlags::empty())
                .map_err(|e| format!("map vértices: {e:?}"))? as *mut u8;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped, need as usize);
            self.device.unmap_memory(self.vertex_memory);
        }
        Ok(())
    }

    unsafe fn enviar_indices(&mut self, indices: &[u32]) -> Result<(), String> {
        let bytes: &[u8] = std::slice::from_raw_parts(
            indices.as_ptr() as *const u8,
            indices.len() * size_of::<u32>(),
        );
        let need = bytes.len() as vk::DeviceSize;
        if self.index_capacity < need {
            if self.index_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.index_buffer, None);
                self.index_buffer = vk::Buffer::null();
            }
            if self.index_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.index_memory, None);
                self.index_memory = vk::DeviceMemory::null();
            }
            let (buffer, memory) = criar_buffer(
                &self.device,
                &self.memory_properties,
                need,
                vk::BufferUsageFlags::INDEX_BUFFER,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            )?;
            self.index_buffer = buffer;
            self.index_memory = memory;
            self.index_capacity = need;
        }
        if need > 0 {
            let mapped = self
                .device
                .map_memory(self.index_memory, 0, need, vk::MemoryMapFlags::empty())
                .map_err(|e| format!("map índices: {e:?}"))? as *mut u8;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), mapped, need as usize);
            self.device.unmap_memory(self.index_memory);
        }
        Ok(())
    }

    /// Esvazia o cache se as texturas novas deste quadro não couberem nele.
    unsafe fn preparar_cache(&mut self, pedidas: &[&GltfTexture]) {
        let mut novas: Vec<usize> = Vec::new();
        for t in pedidas {
            let chave = chave_da_textura(t);
            let existe = self
                .texturas
                .iter()
                .any(|g| g.chave == chave && g.largura == t.width && g.altura == t.height);
            if !existe && !novas.contains(&chave) {
                novas.push(chave);
            }
        }
        if self.texturas.len() - 1 + novas.len() > MAX_TEXTURAS {
            self.esvaziar_cache();
        }
    }

    /// Destrói todas as texturas, menos a branca padrão (índice 0).
    unsafe fn esvaziar_cache(&mut self) {
        if self.texturas.len() <= 1 {
            return;
        }
        let _ = self.device.device_wait_idle();
        for t in self.texturas.drain(1..) {
            let _ = self.device.free_descriptor_sets(self.desc_pool, &[t.set]);
            destruir_imagem(&self.device, t.imagem);
        }
    }

    /// Descriptor set da textura (cria e guarda em cache se for nova). Qualquer falha ou
    /// cache cheio cai na textura branca: o modelo aparece só com a cor do vértice.
    unsafe fn set_da_textura(&mut self, textura: Option<&GltfTexture>) -> vk::DescriptorSet {
        let Some(t) = textura else {
            return self.texturas[0].set;
        };
        let chave = chave_da_textura(t);
        if let Some(g) = self
            .texturas
            .iter()
            .find(|g| g.chave == chave && g.largura == t.width && g.altura == t.height)
        {
            return g.set;
        }
        if self.texturas.len() - 1 >= MAX_TEXTURAS {
            return self.texturas[0].set;
        }
        match self.criar_textura(t.width, t.height, &t.rgba, chave, Some(t.rgba.clone())) {
            Ok(g) => {
                let set = g.set;
                self.texturas.push(g);
                set
            }
            Err(e) => {
                eprintln!("[Hamster] warning: textura 3D {}x{} falhou: {e}", t.width, t.height);
                self.texturas[0].set
            }
        }
    }

    /// Cria a imagem, envia os pixels RGBA8 por um buffer de staging e monta o descriptor set.
    unsafe fn criar_textura(
        &self,
        largura: u32,
        altura: u32,
        rgba: &[u8],
        chave: usize,
        dono: Option<Arc<[u8]>>,
    ) -> Result<TexturaGpu, String> {
        let bytes = largura as usize * altura as usize * 4;
        if largura == 0 || altura == 0 || rgba.len() != bytes {
            return Err(format!(
                "textura {largura}x{altura} com {} bytes (esperado {bytes})",
                rgba.len()
            ));
        }
        let imagem = criar_imagem(
            &self.device,
            &self.memory_properties,
            FORMATO_TEXTURA,
            largura,
            altura,
            vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
            vk::ImageAspectFlags::COLOR,
        )?;
        let (staging, staging_mem) = match criar_buffer(
            &self.device,
            &self.memory_properties,
            bytes as vk::DeviceSize,
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        ) {
            Ok(b) => b,
            Err(e) => {
                destruir_imagem(&self.device, imagem);
                return Err(e);
            }
        };
        let enviado = self.copiar_para_imagem(staging, staging_mem, &imagem, largura, altura, rgba);
        self.device.destroy_buffer(staging, None);
        self.device.free_memory(staging_mem, None);
        if let Err(e) = enviado {
            destruir_imagem(&self.device, imagem);
            return Err(e);
        }

        let layouts = [self.set_layout];
        let set = match self.device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(self.desc_pool)
                .set_layouts(&layouts),
        ) {
            Ok(mut v) => v.remove(0),
            Err(e) => {
                destruir_imagem(&self.device, imagem);
                return Err(format!("descriptor set da textura: {e:?}"));
            }
        };
        let info_imagem = [vk::DescriptorImageInfo::default()
            .image_view(imagem.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let info_sampler = [vk::DescriptorImageInfo::default().sampler(self.sampler)];
        self.device.update_descriptor_sets(
            &[
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .image_info(&info_imagem),
                vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(1)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&info_sampler),
            ],
            &[],
        );
        Ok(TexturaGpu { imagem, set, chave, largura, altura, _dono: dono })
    }

    /// Copia `rgba` para o staging, depois staging → imagem, deixando a imagem em
    /// SHADER_READ_ONLY_OPTIMAL. Bloqueia até a fila terminar (acontece só ao subir uma
    /// textura nova, nunca a cada quadro).
    unsafe fn copiar_para_imagem(
        &self,
        staging: vk::Buffer,
        staging_mem: vk::DeviceMemory,
        imagem: &Imagem,
        largura: u32,
        altura: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let mapped = self
            .device
            .map_memory(staging_mem, 0, rgba.len() as vk::DeviceSize, vk::MemoryMapFlags::empty())
            .map_err(|e| format!("map staging da textura: {e:?}"))? as *mut u8;
        std::ptr::copy_nonoverlapping(rgba.as_ptr(), mapped, rgba.len());
        self.device.unmap_memory(staging_mem);

        let cmd = self
            .device
            .allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(self.pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )
            .map_err(|e| format!("command buffer da textura: {e:?}"))?[0];
        let resultado = self.gravar_e_enviar_textura(cmd, staging, imagem, largura, altura);
        self.device.free_command_buffers(self.pool, &[cmd]);
        resultado
    }

    unsafe fn gravar_e_enviar_textura(
        &self,
        cmd: vk::CommandBuffer,
        staging: vk::Buffer,
        imagem: &Imagem,
        largura: u32,
        altura: u32,
    ) -> Result<(), String> {
        let range = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .level_count(1)
            .layer_count(1);
        self.device
            .begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )
            .map_err(|e| format!("begin da textura: {e:?}"))?;

        let para_destino = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::UNDEFINED)
            .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(imagem.image)
            .subresource_range(range);
        self.device.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[para_destino],
        );
        self.device.cmd_copy_buffer_to_image(
            cmd,
            staging,
            imagem.image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[vk::BufferImageCopy::default()
                .buffer_offset(0)
                .buffer_row_length(0)
                .buffer_image_height(0)
                .image_subresource(
                    vk::ImageSubresourceLayers::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .mip_level(0)
                        .base_array_layer(0)
                        .layer_count(1),
                )
                .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                .image_extent(vk::Extent3D { width: largura, height: altura, depth: 1 })],
        );
        let para_leitura = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(imagem.image)
            .subresource_range(range);
        self.device.cmd_pipeline_barrier(
            cmd,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[para_leitura],
        );
        self.device
            .end_command_buffer(cmd)
            .map_err(|e| format!("end da textura: {e:?}"))?;

        let cmds = [cmd];
        self.device
            .queue_submit(self.queue, &[vk::SubmitInfo::default().command_buffers(&cmds)], vk::Fence::null())
            .map_err(|e| format!("submit da textura: {e:?}"))?;
        self.device
            .queue_wait_idle(self.queue)
            .map_err(|e| format!("espera da textura: {e:?}"))
    }

    unsafe fn destruir_alvo(&mut self) {
        if let Some(alvo) = self.alvo.take() {
            self.device.destroy_framebuffer(alvo.framebuffer, None);
            destruir_imagem(&self.device, alvo.color);
            destruir_imagem(&self.device, alvo.depth);
        }
    }
}

impl Drop for Renderer3D {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.destruir_alvo();
            // O pool de descriptors libera os sets junto; só as imagens precisam de destruição.
            for t in self.texturas.drain(..) {
                destruir_imagem(&self.device, t.imagem);
            }
            self.device.destroy_descriptor_pool(self.desc_pool, None);
            self.device.destroy_sampler(self.sampler, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            if self.readback_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.readback_buffer, None);
            }
            if self.readback_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.readback_memory, None);
            }
            if self.vertex_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.vertex_buffer, None);
            }
            if self.vertex_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.vertex_memory, None);
            }
            if self.index_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.index_buffer, None);
            }
            if self.index_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.index_memory, None);
            }
            self.device.destroy_fence(self.fence, None);
            self.device.destroy_command_pool(self.pool, None);
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_render_pass(self.render_pass, None);
        }
    }
}

/// Layout do set de textura (binding 0, só fragment), sampler linear com REPEAT e o pool
/// de descriptors. Se algo falha no meio, o que já foi criado é destruído.
unsafe fn criar_recursos_de_textura(
    device: &Device,
) -> Result<(vk::DescriptorSetLayout, vk::Sampler, vk::DescriptorPool), String> {
    let bindings = [
        vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        vk::DescriptorSetLayoutBinding::default()
            .binding(1)
            .descriptor_type(vk::DescriptorType::SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT),
    ];
    let set_layout = device
        .create_descriptor_set_layout(
            &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
            None,
        )
        .map_err(|e| format!("set layout de textura: {e:?}"))?;

    let sampler = device
        .create_sampler(
            &vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
                .address_mode_u(vk::SamplerAddressMode::REPEAT)
                .address_mode_v(vk::SamplerAddressMode::REPEAT)
                .address_mode_w(vk::SamplerAddressMode::REPEAT)
                .anisotropy_enable(false)
                .max_anisotropy(1.0)
                .min_lod(0.0)
                .max_lod(0.0)
                .border_color(vk::BorderColor::FLOAT_OPAQUE_BLACK),
            None,
        )
        .map_err(|e| {
            device.destroy_descriptor_set_layout(set_layout, None);
            format!("sampler de textura: {e:?}")
        })?;

    let max_sets = (MAX_TEXTURAS + 1) as u32;
    let tamanhos = [
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(max_sets),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLER)
            .descriptor_count(max_sets),
    ];
    let pool = device
        .create_descriptor_pool(
            &vk::DescriptorPoolCreateInfo::default()
                .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
                .max_sets(max_sets)
                .pool_sizes(&tamanhos),
            None,
        )
        .map_err(|e| {
            device.destroy_sampler(sampler, None);
            device.destroy_descriptor_set_layout(set_layout, None);
            format!("pool de descriptors da textura: {e:?}")
        })?;
    Ok((set_layout, sampler, pool))
}

fn spirv_words(bytes: &[u8]) -> Result<Vec<u32>, String> {
    if bytes.len() < 4 || bytes.len() % 4 != 0 {
        return Err(format!("SPIR-V inválido: {} bytes", bytes.len()));
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

fn escolher_depth(instance: &Instance, pd: vk::PhysicalDevice) -> Result<vk::Format, String> {
    let candidatos = [
        vk::Format::D32_SFLOAT,
        vk::Format::D24_UNORM_S8_UINT,
        vk::Format::D16_UNORM,
    ];
    for formato in candidatos {
        let props = unsafe { instance.get_physical_device_format_properties(pd, formato) };
        if props
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
        {
            return Ok(formato);
        }
    }
    Err("nenhum formato de depth buffer suportado pela GPU".to_string())
}

fn aspect_depth(formato: vk::Format) -> vk::ImageAspectFlags {
    match formato {
        vk::Format::D24_UNORM_S8_UINT | vk::Format::D32_SFLOAT_S8_UINT => {
            vk::ImageAspectFlags::DEPTH | vk::ImageAspectFlags::STENCIL
        }
        _ => vk::ImageAspectFlags::DEPTH,
    }
}

unsafe fn tipo_memoria(
    props: &vk::PhysicalDeviceMemoryProperties,
    bits: u32,
    flags: vk::MemoryPropertyFlags,
) -> Result<u32, String> {
    (0..props.memory_type_count)
        .find(|&i| {
            bits & (1 << i) != 0
                && props.memory_types[i as usize]
                    .property_flags
                    .contains(flags)
        })
        .ok_or_else(|| "GPU sem tipo de memória adequado".to_string())
}

unsafe fn criar_imagem(
    device: &Device,
    props: &vk::PhysicalDeviceMemoryProperties,
    formato: vk::Format,
    width: u32,
    height: u32,
    usage: vk::ImageUsageFlags,
    aspect: vk::ImageAspectFlags,
) -> Result<Imagem, String> {
    let image = device
        .create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(formato)
                .extent(vk::Extent3D { width, height, depth: 1 })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )
        .map_err(|e| format!("imagem 3D: {e:?}"))?;
    let req = device.get_image_memory_requirements(image);
    let tipo = match tipo_memoria(props, req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL) {
        Ok(t) => t,
        Err(e) => {
            device.destroy_image(image, None);
            return Err(e);
        }
    };
    let memory = match device.allocate_memory(
        &vk::MemoryAllocateInfo::default()
            .allocation_size(req.size)
            .memory_type_index(tipo),
        None,
    ) {
        Ok(m) => m,
        Err(e) => {
            device.destroy_image(image, None);
            return Err(format!("memória da imagem 3D: {e:?}"));
        }
    };
    if let Err(e) = device.bind_image_memory(image, memory, 0) {
        device.free_memory(memory, None);
        device.destroy_image(image, None);
        return Err(format!("bind da imagem 3D: {e:?}"));
    }
    let view = match device.create_image_view(
        &vk::ImageViewCreateInfo::default()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(formato)
            .subresource_range(
                vk::ImageSubresourceRange::default()
                    .aspect_mask(aspect)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1),
            ),
        None,
    ) {
        Ok(v) => v,
        Err(e) => {
            device.free_memory(memory, None);
            device.destroy_image(image, None);
            return Err(format!("view da imagem 3D: {e:?}"));
        }
    };
    Ok(Imagem { image, memory, view })
}

unsafe fn destruir_imagem(device: &Device, img: Imagem) {
    device.destroy_image_view(img.view, None);
    device.free_memory(img.memory, None);
    device.destroy_image(img.image, None);
}

unsafe fn criar_buffer(
    device: &Device,
    props: &vk::PhysicalDeviceMemoryProperties,
    bytes: vk::DeviceSize,
    usage: vk::BufferUsageFlags,
    flags: vk::MemoryPropertyFlags,
) -> Result<(vk::Buffer, vk::DeviceMemory), String> {
    let buffer = device
        .create_buffer(
            &vk::BufferCreateInfo::default()
                .size(bytes)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),
            None,
        )
        .map_err(|e| format!("buffer 3D: {e:?}"))?;
    let req = device.get_buffer_memory_requirements(buffer);
    let tipo = match tipo_memoria(props, req.memory_type_bits, flags) {
        Ok(t) => t,
        Err(e) => {
            device.destroy_buffer(buffer, None);
            return Err(e);
        }
    };
    let memory = match device.allocate_memory(
        &vk::MemoryAllocateInfo::default()
            .allocation_size(req.size)
            .memory_type_index(tipo),
        None,
    ) {
        Ok(m) => m,
        Err(e) => {
            device.destroy_buffer(buffer, None);
            return Err(format!("memória do buffer 3D: {e:?}"));
        }
    };
    if let Err(e) = device.bind_buffer_memory(buffer, memory, 0) {
        device.free_memory(memory, None);
        device.destroy_buffer(buffer, None);
        return Err(format!("bind do buffer 3D: {e:?}"));
    }
    Ok((buffer, memory))
}
