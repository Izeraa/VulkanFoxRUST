//! Bootstrap de janela Hamster para Wayland + Vulkan, adaptado do protótipo Violin.
//! Apresenta a árvore 2D do WolfStorm pela swapchain Wayland/Vulkan.

use std::error::Error;
use std::ffi::c_void;

use wayland_client::{globals::registry_queue_init, protocol::{wl_compositor::WlCompositor, wl_seat::WlSeat}, Connection, Proxy};
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use super::hamster_gltf::CameraControles;
use super::hamster_layers::{LayerMode, LayerState};
use super::hamster_layout;
use super::hamster_parse;
use super::hamster_paths::Paths;
use super::hamster_raster;
use super::hamster_types::{Element, GeneratedRole, Tag, UiState};
use super::hamster_render::SceneView;

pub mod wayland {
    use wayland_client::{
        globals::GlobalListContents,
        protocol::{
            wl_callback,
            wl_compositor::WlCompositor,
            wl_pointer::{self, WlPointer},
            wl_registry::WlRegistry,
            wl_seat::{self, WlSeat},
            wl_surface::WlSurface,
        },
        Connection, Dispatch, Proxy, QueueHandle, WEnum,
    };
    use wayland_protocols::xdg::shell::client::{
        xdg_surface::{self, XdgSurface},
        xdg_toplevel::{self, XdgToplevel},
        xdg_wm_base::{self, XdgWmBase},
    };

    pub struct App {
        pub running: bool,
        pub configured: bool,
        pub width: u32,
        pub height: u32,
        pub seat: Option<WlSeat>,
        pub pointer: Option<WlPointer>,
        pub toplevel: Option<XdgToplevel>,
        pub pointer_x: f32,
        pub pointer_y: f32,
        pub pointer_down: bool,
        pub last_pointer_x: f32,
        pub last_pointer_y: f32,
        pub drag_dx: f32,
        pub drag_dy: f32,
        pub scroll: f32,
        pub clicks: Vec<(f32, f32)>,
        pub maximized: bool,
        pub redraw: bool,
        /// Há um `wl_surface.frame` pendente (animação 3D).
        pub frame_pending: bool,
        /// Mantém o callback vivo até o compositor responder `done`.
        pub frame_callback: Option<wl_callback::WlCallback>,
    }

    impl Dispatch<WlRegistry, GlobalListContents> for App {
        fn event(
            _: &mut Self,
            _: &WlRegistry,
            _: <WlRegistry as Proxy>::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<WlCompositor, ()> for App {
        fn event(
            _: &mut Self,
            _: &WlCompositor,
            _: <WlCompositor as Proxy>::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wl_callback::WlCallback, ()> for App {
        /// O compositor avisa no vsync. Isso fecha o laço de animação 3D:
        /// quando o `frame` pedido termina, marcamos redraw e o próximo
        /// quadro é desenhado no ritmo do monitor.
        fn event(
            state: &mut Self,
            _: &wl_callback::WlCallback,
            event: wl_callback::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let wl_callback::Event::Done { .. } = event {
                state.frame_pending = false;
                state.redraw = true;
            }
        }
    }

    impl Dispatch<WlSurface, ()> for App {
        fn event(
            _: &mut Self,
            _: &WlSurface,
            _: <WlSurface as Proxy>::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<WlSeat, ()> for App {
        fn event(
            state: &mut Self,
            seat: &WlSeat,
            event: wl_seat::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(capabilities) } = event {
                if capabilities.contains(wl_seat::Capability::Pointer) {
                    if state.pointer.is_none() {
                        state.pointer = Some(seat.get_pointer(qh, ())); 
                    }
                } else if let Some(pointer) = state.pointer.take() {
                    pointer.release();
                }
            }
        }
    }

    impl Dispatch<WlPointer, ()> for App {
        fn event(
            state: &mut Self,
            _: &WlPointer,
            event: wl_pointer::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                wl_pointer::Event::Enter { surface_x, surface_y, .. } => {
                    state.pointer_x = surface_x as f32;
                    state.pointer_y = surface_y as f32;
                    state.last_pointer_x = state.pointer_x;
                    state.last_pointer_y = state.pointer_y;
                    state.redraw = true;
                }
                wl_pointer::Event::Motion { surface_x, surface_y, .. } => {
                    let x = surface_x as f32;
                    let y = surface_y as f32;
                    if state.pointer_down {
                        state.drag_dx += x - state.last_pointer_x;
                        state.drag_dy += y - state.last_pointer_y;
                    }
                    state.last_pointer_x = x;
                    state.last_pointer_y = y;
                    state.pointer_x = x;
                    state.pointer_y = y;
                    state.redraw = true;
                }
                wl_pointer::Event::Axis { axis, value, .. } => {
                    if matches!(axis, WEnum::Value(wl_pointer::Axis::VerticalScroll)) {
                        state.scroll += value as f32;
                    }
                    state.redraw = true;
                }
                wl_pointer::Event::Button { serial, button, state: WEnum::Value(wl_pointer::ButtonState::Pressed), .. }
                    if button == 0x110 =>
                {
                    let x = state.pointer_x;
                    let y = state.pointer_y;
                    state.pointer_down = true;
                    state.last_pointer_x = x;
                    state.last_pointer_y = y;
                    state.drag_dx = 0.0;
                    state.drag_dy = 0.0;
                    let edge = if x < 8.0 && y < 8.0 { Some(xdg_toplevel::ResizeEdge::TopLeft) }
                        else if x >= state.width as f32 - 8.0 && y < 8.0 { Some(xdg_toplevel::ResizeEdge::TopRight) }
                        else if x < 8.0 && y >= state.height as f32 - 8.0 { Some(xdg_toplevel::ResizeEdge::BottomLeft) }
                        else if x >= state.width as f32 - 8.0 && y >= state.height as f32 - 8.0 { Some(xdg_toplevel::ResizeEdge::BottomRight) }
                        else if x < 8.0 { Some(xdg_toplevel::ResizeEdge::Left) }
                        else if x >= state.width as f32 - 8.0 { Some(xdg_toplevel::ResizeEdge::Right) }
                        else if y < 8.0 { Some(xdg_toplevel::ResizeEdge::Top) }
                        else if y >= state.height as f32 - 8.0 { Some(xdg_toplevel::ResizeEdge::Bottom) }
                        else { None };
                    if let (Some(edge), Some(seat), Some(toplevel)) = (edge, state.seat.as_ref(), state.toplevel.as_ref()) {
                        toplevel.resize(seat, serial, edge);
                    } else {
                        state.clicks.push((x, y));
                        state.redraw = true;
                    }
                }
                wl_pointer::Event::Button { button, state: WEnum::Value(wl_pointer::ButtonState::Released), .. } if button == 0x110 => {
                    state.pointer_down = false;
                    state.redraw = true;
                }
                _ => {}
            }
        }
    }

    impl Dispatch<XdgWmBase, ()> for App {
        fn event(
            _: &mut Self,
            base: &XdgWmBase,
            event: xdg_wm_base::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let xdg_wm_base::Event::Ping { serial } = event {
                base.pong(serial);
            }
        }
    }

    impl Dispatch<XdgSurface, ()> for App {
        fn event(
            state: &mut Self,
            surface: &XdgSurface,
            event: xdg_surface::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let xdg_surface::Event::Configure { serial } = event {
                surface.ack_configure(serial);
                state.configured = true;
                state.redraw = true;
            }
        }
    }

    impl Dispatch<XdgToplevel, ()> for App {
        fn event(
            state: &mut Self,
            _: &XdgToplevel,
            event: xdg_toplevel::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                xdg_toplevel::Event::Configure { width, height, .. } => {
                    // 0 = o compositor deixa o tamanho a cargo do cliente
                    if width > 0 && height > 0 {
                        state.redraw |= state.width != width as u32 || state.height != height as u32;
                        state.width = width as u32;
                        state.height = height as u32;
                    }
                }
                xdg_toplevel::Event::Close => { state.running = false; state.redraw = false; }
                _ => {}
            }
        }
    }
}

pub mod gpu {
    use std::error::Error;
    use std::ffi::c_void;

    use ash::{khr, vk};

    use super::super::hamster_gltf::{camera_para_com, CameraControles};
    use super::super::hamster_raster::ImagemRgba;
    use super::super::hamster_types::Element;
    use super::super::hamster_vulkan_3d::Renderer3D;

    pub struct Gpu {
        _entry: ash::Entry,
        instance: ash::Instance,
        surface_fn: khr::surface::Instance,
        surface: vk::SurfaceKHR,
        pd: vk::PhysicalDevice,
        device: ash::Device,
        swapchain_fn: khr::swapchain::Device,
        queue: vk::Queue,
        swapchain: vk::SwapchainKHR,
        images: Vec<vk::Image>,
        extent: vk::Extent2D,
        format: vk::Format,
        upload_buffer: vk::Buffer,
        upload_memory: vk::DeviceMemory,
        upload_size: vk::DeviceSize,
        pool: vk::CommandPool,
        cmd: vk::CommandBuffer,
        image_available: vk::Semaphore,
        render_done: Vec<vk::Semaphore>,
        fence: vk::Fence,
        /// Pipeline 3D opcional: None = cai no raster CPU.
        renderer_3d: Option<Renderer3D>,
    }

    impl Gpu {
        pub unsafe fn new(
            display: *mut c_void,
            wl_surface: *mut c_void,
            size: (u32, u32),
            vert_spv: &std::path::Path,
            frag_spv: &std::path::Path,
        ) -> Result<Self, Box<dyn Error>> {
            let entry = ash::Entry::load()?;

            let app_info = vk::ApplicationInfo::default()
                .application_name(c"Squirrel")
                .api_version(vk::API_VERSION_1_1);
            let instance_exts = [
                khr::surface::NAME.as_ptr(),
                khr::wayland_surface::NAME.as_ptr(),
            ];
            let instance = entry.create_instance(
                &vk::InstanceCreateInfo::default()
                    .application_info(&app_info)
                    .enabled_extension_names(&instance_exts),
                None,
            )?;

            let wayland_fn = khr::wayland_surface::Instance::new(&entry, &instance);
            let surface = wayland_fn.create_wayland_surface(
                &vk::WaylandSurfaceCreateInfoKHR::default()
                    .display(display)
                    .surface(wl_surface),
                None,
            )?;
            let surface_fn = khr::surface::Instance::new(&entry, &instance);

            let mut picked = None;
            'search: for pd in instance.enumerate_physical_devices()? {
                let families = instance.get_physical_device_queue_family_properties(pd);
                for (index, family) in families.iter().enumerate() {
                    let index = index as u32;
                    if family.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                        && surface_fn.get_physical_device_surface_support(pd, index, surface)?
                    {
                        picked = Some((pd, index));
                        break 'search;
                    }
                }
            }
            let (pd, family) =
                picked.ok_or("nenhuma GPU Vulkan com suporte a apresentar em Wayland")?;

            let priorities = [1.0f32];
            let queue_infos = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family)
                .queue_priorities(&priorities)];
            let device_exts = [khr::swapchain::NAME.as_ptr()];
            let device = instance.create_device(
                pd,
                &vk::DeviceCreateInfo::default()
                    .queue_create_infos(&queue_infos)
                    .enabled_extension_names(&device_exts),
                None,
            )?;
            let queue = device.get_device_queue(family, 0);
            let swapchain_fn = khr::swapchain::Device::new(&instance, &device);

            let pool = device.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(family)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?;
            let cmd = device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0];
            let image_available = device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
            let fence = device.create_fence(
                &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                None,
            )?;

            let renderer_3d = match (std::fs::read(vert_spv), std::fs::read(frag_spv)) {
                (Ok(vert), Ok(frag)) => {
                    match Renderer3D::new(&instance, pd, &device, family, queue, &vert, &frag) {
                        Ok(r) => {
                            eprintln!("[Hamster] pipeline 3D Vulkan pronto (depth buffer ativo)");
                            Some(r)
                        }
                        Err(e) => {
                            eprintln!("[Hamster] warning: pipeline 3D indisponível: {e}; usando CPU");
                            None
                        }
                    }
                }
                (Err(e), _) | (_, Err(e)) => {
                    eprintln!("[Hamster] warning: shader 3D ausente ({e}); usando CPU");
                    None
                }
            };

            let mut gpu = Self {
                _entry: entry,
                instance,
                surface_fn,
                surface,
                pd,
                device,
                swapchain_fn,
                queue,
                swapchain: vk::SwapchainKHR::null(),
                images: Vec::new(),
                extent: vk::Extent2D { width: 0, height: 0 },
                format: vk::Format::UNDEFINED,
                upload_buffer: vk::Buffer::null(),
                upload_memory: vk::DeviceMemory::null(),
                upload_size: 0,
                pool,
                cmd,
                image_available,
                render_done: Vec::new(),
                fence,
                renderer_3d,
            };
            gpu.recreate_swapchain(size.0, size.1)?;
            Ok(gpu)
        }

        unsafe fn recreate_swapchain(&mut self, width: u32, height: u32) -> Result<(), Box<dyn Error>> {
            self.device.device_wait_idle()?;

            let caps = self
                .surface_fn
                .get_physical_device_surface_capabilities(self.pd, self.surface)?;
            let formats = self
                .surface_fn
                .get_physical_device_surface_formats(self.pd, self.surface)?;
            let format = formats
                .iter()
                .find(|f| f.format == vk::Format::B8G8R8A8_UNORM)
                .copied()
                .or_else(|| formats.iter().find(|f| f.format == vk::Format::R8G8B8A8_UNORM).copied())
                .or_else(|| formats.first().copied())
                .ok_or("a surface não expõe nenhum formato")?;
            if !caps.supported_usage_flags.contains(vk::ImageUsageFlags::TRANSFER_DST) {
                return Err("a surface Wayland não aceita upload de pixels para a swapchain".into());
            }

            let extent = if caps.current_extent.width != u32::MAX {
                caps.current_extent
            } else {
                vk::Extent2D {
                    width: width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
                    height: height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
                }
            };

            let mut image_count = caps.min_image_count + 1;
            if caps.max_image_count > 0 {
                image_count = image_count.min(caps.max_image_count);
            }

            let alpha = [
                vk::CompositeAlphaFlagsKHR::OPAQUE,
                vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
                vk::CompositeAlphaFlagsKHR::INHERIT,
            ]
            .into_iter()
            .find(|flag| caps.supported_composite_alpha.contains(*flag))
            .unwrap_or(vk::CompositeAlphaFlagsKHR::OPAQUE);

            let old = self.swapchain;
            if self.upload_buffer != vk::Buffer::null() {
                self.device.destroy_buffer(self.upload_buffer, None);
                self.upload_buffer = vk::Buffer::null();
            }
            if self.upload_memory != vk::DeviceMemory::null() {
                self.device.free_memory(self.upload_memory, None);
                self.upload_memory = vk::DeviceMemory::null();
            }
            let new = self.swapchain_fn.create_swapchain(
                &vk::SwapchainCreateInfoKHR::default()
                    .surface(self.surface)
                    .min_image_count(image_count)
                    .image_format(format.format)
                    .image_color_space(format.color_space)
                    .image_extent(extent)
                    .image_array_layers(1)
                    .image_usage(vk::ImageUsageFlags::TRANSFER_DST)
                    .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
                    .pre_transform(caps.current_transform)
                    .composite_alpha(alpha)
                    .present_mode(vk::PresentModeKHR::FIFO)
                    .clipped(true)
                    .old_swapchain(old),
                None,
            )?;

            if old != vk::SwapchainKHR::null() {
                self.swapchain_fn.destroy_swapchain(old, None);
            }
            for semaphore in self.render_done.drain(..) {
                self.device.destroy_semaphore(semaphore, None);
            }

            self.swapchain = new;
            self.extent = extent;
            self.format = format.format;
            self.images = self.swapchain_fn.get_swapchain_images(new)?;

            self.upload_size = u64::from(extent.width)
                .checked_mul(u64::from(extent.height))
                .and_then(|n| n.checked_mul(4))
                .ok_or("tamanho do framebuffer excede o limite")?;
            self.upload_buffer = self.device.create_buffer(
                &vk::BufferCreateInfo::default()
                    .size(self.upload_size)
                    .usage(vk::BufferUsageFlags::TRANSFER_SRC)
                    .sharing_mode(vk::SharingMode::EXCLUSIVE),
                None,
            )?;
            let requirements = self.device.get_buffer_memory_requirements(self.upload_buffer);
            let memory_properties = self.instance.get_physical_device_memory_properties(self.pd);
            let memory_type = (0..memory_properties.memory_type_count)
                .find(|&index| {
                    requirements.memory_type_bits & (1 << index) != 0
                        && memory_properties.memory_types[index as usize]
                            .property_flags
                            .contains(vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT)
                })
                .ok_or("GPU sem memória HOST_VISIBLE | HOST_COHERENT para o framebuffer")?;
            self.upload_memory = self.device.allocate_memory(
                &vk::MemoryAllocateInfo::default()
                    .allocation_size(requirements.size)
                    .memory_type_index(memory_type),
                None,
            )?;
            self.device.bind_buffer_memory(self.upload_buffer, self.upload_memory, 0)?;
            for _ in 0..self.images.len() {
                self.render_done
                    .push(self.device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?);
            }
            Ok(())
        }

        /// Renderiza na GPU cada viewport 3D carregado e devolve a imagem RGBA
        /// para o raster da UI compor na posição certa. Se o pipeline 3D não
        /// estiver disponível, devolve vazio e o caminho CPU continua valendo.
        pub unsafe fn render_cenas(
            &mut self,
            elements: &[Element],
            camera_3d: &CameraControles,
            time: f32,
        ) -> Vec<(usize, ImagemRgba)> {
            let Some(renderer) = self.renderer_3d.as_mut() else {
                return Vec::new();
            };
            let mut imagens = Vec::new();
            for (i, e) in elements.iter().enumerate() {
                let Some(cena) = &e.gltf.0 else {
                    continue;
                };
                if e.w < 1.0 || e.h < 1.0 {
                    continue;
                }
                let w = e.w.round().max(1.0) as u32;
                let h = e.h.round().max(1.0) as u32;
                let camera = camera_para_com(cena, w as f32 / h as f32, camera_3d);
                let animacao = (cena.scene.animation_count() > 0).then_some(0);
                match renderer.render(w, h, cena, &camera, e.bg, animacao, time) {
                    Ok(img) => imagens.push((
                        i,
                        ImagemRgba {
                            x: e.x.round() as i32,
                            y: e.y.round() as i32,
                            w,
                            h,
                            pixels: img.rgba,
                        },
                    )),
                    Err(err) => {
                        eprintln!(
                            "[Hamster] warning: 3D GPU falhou em '{}': {err}; usando CPU",
                            e.id
                        );
                        break;
                    }
                }
            }
            imagens
        }

        pub unsafe fn draw(&mut self, width: u32, height: u32, rgba: &[u8]) -> Result<(), Box<dyn Error>> {
            if width == 0 || height == 0 {
                return Ok(());
            }
            if (width, height) != (self.extent.width, self.extent.height) {
                self.recreate_swapchain(width, height)?;
            }
            // A GPU pode ainda estar lendo o buffer do frame anterior; aguarde antes de sobrescrevê-lo.
            self.device.wait_for_fences(&[self.fence], true, u64::MAX)?;

            let expected = self.upload_size as usize;
            if rgba.len() < expected {
                return Err(format!("framebuffer incompleto: {} bytes; esperado {}", rgba.len(), expected).into());
            }
            let mapped = self.device.map_memory(
                self.upload_memory,
                0,
                self.upload_size,
                vk::MemoryMapFlags::empty(),
            )? as *mut u8;
            let target = std::slice::from_raw_parts_mut(mapped, expected);
            if matches!(self.format, vk::Format::B8G8R8A8_UNORM | vk::Format::B8G8R8A8_SRGB) {
                for (dst, src) in target.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
                    dst.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
                }
            } else {
                target.copy_from_slice(&rgba[..expected]);
            }
            self.device.unmap_memory(self.upload_memory);

            let index = match self.swapchain_fn.acquire_next_image(
                self.swapchain,
                u64::MAX,
                self.image_available,
                vk::Fence::null(),
            ) {
                Ok((index, _suboptimal)) => index,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    return self.recreate_swapchain(width, height);
                }
                Err(err) => return Err(err.into()),
            };
            self.device.reset_fences(&[self.fence])?;

            let image = self.images[index as usize];
            let range = vk::ImageSubresourceRange::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .level_count(1)
                .layer_count(1);

            self.device
                .reset_command_buffer(self.cmd, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                self.cmd,
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;

            let to_transfer = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::UNDEFINED)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .src_access_mask(vk::AccessFlags::empty())
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range);
            self.device.cmd_pipeline_barrier(
                self.cmd,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_transfer],
            );

            self.device.cmd_copy_buffer_to_image(
                self.cmd,
                self.upload_buffer,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[vk::BufferImageCopy::default()
                    .buffer_offset(0)
                    .buffer_row_length(0)
                    .buffer_image_height(0)
                    .image_subresource(vk::ImageSubresourceLayers::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .mip_level(0)
                        .base_array_layer(0)
                        .layer_count(1))
                    .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
                    .image_extent(vk::Extent3D { width: self.extent.width, height: self.extent.height, depth: 1 })],
            );

            let to_present = vk::ImageMemoryBarrier::default()
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::PRESENT_SRC_KHR)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::empty())
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(image)
                .subresource_range(range);
            self.device.cmd_pipeline_barrier(
                self.cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_present],
            );
            self.device.end_command_buffer(self.cmd)?;

            let wait = [self.image_available];
            let stages = [vk::PipelineStageFlags::TRANSFER];
            let cmds = [self.cmd];
            let signal = [self.render_done[index as usize]];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait)
                .wait_dst_stage_mask(&stages)
                .command_buffers(&cmds)
                .signal_semaphores(&signal);
            self.device.queue_submit(self.queue, &[submit], self.fence)?;

            let swapchains = [self.swapchain];
            let indices = [index];
            let present = vk::PresentInfoKHR::default()
                .wait_semaphores(&signal)
                .swapchains(&swapchains)
                .image_indices(&indices);
            match self.swapchain_fn.queue_present(self.queue, &present) {
                // `suboptimal` não força recriação (evita recriar a cada frame em alguns drivers)
                Ok(_) => Ok(()),
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => self.recreate_swapchain(width, height),
                Err(err) => Err(err.into()),
            }
        }
    }

    impl Drop for Gpu {
        fn drop(&mut self) {
            unsafe {
                // O renderer 3D usa o mesmo device; ele precisa morrer antes
                // de destroy_device().
                self.renderer_3d = None;
                let _ = self.device.device_wait_idle();
                self.device.destroy_fence(self.fence, None);
                self.device.destroy_semaphore(self.image_available, None);
                for semaphore in self.render_done.drain(..) {
                    self.device.destroy_semaphore(semaphore, None);
                }
                self.device.destroy_command_pool(self.pool, None);
                if self.upload_buffer != vk::Buffer::null() {
                    self.device.destroy_buffer(self.upload_buffer, None);
                }
                if self.upload_memory != vk::DeviceMemory::null() {
                    self.device.free_memory(self.upload_memory, None);
                }
                if self.swapchain != vk::SwapchainKHR::null() {
                    self.swapchain_fn.destroy_swapchain(self.swapchain, None);
                }
                self.device.destroy_device(None);
                self.surface_fn.destroy_surface(self.surface, None);
                self.instance.destroy_instance(None);
            }
        }
    }
}

struct WindowChrome {
    controls: [usize; 11],
    settings_panel: usize,
    mobile_menu_button: usize,
    mobile_menu_panel: usize,
    mobile_menu_items: Vec<usize>,
    left_sidebar_button: Option<usize>,
    right_sidebar_button: Option<usize>,
    dock_controls: Vec<(usize, Option<usize>, Option<usize>)>,
    dock_tabs: Vec<(usize, usize, usize, usize, String)>,
}

#[derive(Clone, Copy)]
struct DockDrag {
    index: usize,
    move_panel: bool,
    resize_x: bool,
    resize_y: bool,
    last_x: f32,
    last_y: f32,
}

fn element_is_left(e: &Element) -> bool {
    if e.layout_block != super::hamster_types::LayoutBlock::Auto {
        return e.layout_block == super::hamster_types::LayoutBlock::Left;
    }
    e.tag == Tag::SidebarLeft
        || (e.tag == Tag::Sidebar && e.side != "right" && e.dock.region != "right")
        || (e.dock.enabled && e.dock.region == "left")
}

fn element_is_right(e: &Element) -> bool {
    if e.layout_block != super::hamster_types::LayoutBlock::Auto {
        return e.layout_block == super::hamster_types::LayoutBlock::Right;
    }
    e.tag == Tag::SidebarRight
        || (e.tag == Tag::Sidebar && (e.side == "right" || e.dock.region == "right"))
        || (e.dock.enabled && e.dock.region == "right")
}

fn toggle_mobile_panel(elements: &[Element], ui: &mut UiState, right: bool, target: Option<usize>) {
    let panel = target.or_else(|| elements.iter().enumerate().find(|(_, e)| {
        !e.auto_generated
            && (if right { element_is_right(e) } else { element_is_left(e) })
            && (matches!(e.tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight)
                || (e.dock.enabled && matches!(e.tag, Tag::DockArea | Tag::DockPanel | Tag::SpecialDock)))
    }).map(|(i, _)| i));
    let Some(panel) = panel else { return; };
    let active = if right { &mut ui.sidebar_right_open_id } else { &mut ui.sidebar_left_open_id };
    *active = if *active == panel as i32 { -1 } else { panel as i32 };
    ui.sidebar_open_id = if *active >= 0 { *active } else if right { ui.sidebar_left_open_id } else { ui.sidebar_right_open_id };
}

fn add_window_chrome(elements: &mut Vec<Element>) -> WindowChrome {
    let tab_sources: Vec<(usize, String, String, u32, String)> = elements.iter().enumerate()
        .filter(|(_, e)| !e.auto_generated && e.tag == Tag::DockPanel && !e.dock.tab_group.is_empty())
        .map(|(i, e)| (i, e.id.clone(), e.dock.tab_group.clone(), e.dock.tab_index,
            if e.dock.panel_title.is_empty() { e.id.clone() }
            else { format!("{}{}", if e.dock.panel_icon.is_empty() { String::new() } else { format!("{} ", e.dock.panel_icon) }, e.dock.panel_title) }))
        .collect();
    let dock_sources: Vec<(usize, String, bool, bool)> = elements.iter().enumerate()
        .filter(|(_, e)| !e.auto_generated && e.dock.enabled && matches!(e.tag, Tag::DockPanel | Tag::DockArea | Tag::SpecialDock))
        .map(|(i, e)| (i, e.id.clone(), e.dock.closable, e.dock.collapsible)).collect();
    let mut controls = [0usize; 11];
    for (slot, (id, role, bg)) in [
        ("__window_mobile", GeneratedRole::WindowMobileMode, [0.16, 0.21, 0.30, 1.0]),
        ("__window_desktop", GeneratedRole::WindowDesktopMode, [0.16, 0.21, 0.30, 1.0]),
        ("__window_light", GeneratedRole::WindowLightTheme, [0.16, 0.21, 0.30, 1.0]),
        ("__window_dark", GeneratedRole::WindowDarkTheme, [0.16, 0.21, 0.30, 1.0]),
        ("__window_minimize", GeneratedRole::WindowMinimize, [0.16, 0.21, 0.30, 1.0]),
        ("__window_maximize", GeneratedRole::WindowMaximize, [0.16, 0.21, 0.30, 1.0]),
        ("__window_settings", GeneratedRole::WindowSettings, [0.16, 0.21, 0.30, 1.0]),
        ("__window_close", GeneratedRole::WindowClose, [0.72, 0.16, 0.20, 1.0]),
        ("__toggle_block_left", GeneratedRole::ToggleBlockLeft, [0.16, 0.21, 0.30, 1.0]),
        ("__toggle_block_right", GeneratedRole::ToggleBlockRight, [0.16, 0.21, 0.30, 1.0]),
        ("__toggle_block_top", GeneratedRole::ToggleBlockTop, [0.16, 0.21, 0.30, 1.0]),
    ].into_iter().enumerate() {
        let mut e = Element::default();
        e.id = id.to_string();
        e.label = match role {
            GeneratedRole::WindowMobileMode => "📱".into(),
            GeneratedRole::WindowDesktopMode => "🖥️".into(),
            GeneratedRole::WindowLightTheme => "☀️".into(),
            GeneratedRole::WindowDarkTheme => "🌙".into(),
            GeneratedRole::ToggleBlockLeft => "📥".into(),
            GeneratedRole::ToggleBlockRight => "📤".into(),
            GeneratedRole::ToggleBlockTop => "↕".into(),
            _ => String::new(),
        };
        e.tag = Tag::WindowControl;
        e.generated_role = role;
        e.auto_generated = true;
        e.open = true;
        e.layer = 154;
        e.fg = [1.0; 4];
        e.bg = bg;
        e.border_radius = 5.0;
        e.sort_key = u64::MAX - 10 + slot as u64;
        controls[slot] = elements.len();
        elements.push(e);
    }
    let mut panel = Element::default();
    panel.id = "__window_settings_panel".to_string();
    panel.label = "CONFIGURACOES".to_string();
    panel.tag = Tag::Head;
    panel.auto_generated = true;
    panel.open = true;
    panel.layer = 154;
    panel.fg = [0.92, 0.95, 1.0, 1.0];
    panel.bg = [0.12, 0.17, 0.25, 0.0];
    panel.text_align = "center".to_string();
    panel.sort_key = u64::MAX;
    let panel_index = elements.len();
    elements.push(panel);

    let menu_button = generated_control(elements, "__window_mobile_menu", GeneratedRole::MobileMenu, [0.16, 0.21, 0.30, 1.0]);
    elements[menu_button].mobile_only = true;
    let mut menu_panel = Element::default();
    menu_panel.id = "__window_mobile_menu_panel".into();
    menu_panel.label = "MENU".into();
    menu_panel.tag = Tag::Head;
    menu_panel.auto_generated = true;
    menu_panel.layer = 154;
    menu_panel.fg = [0.95, 0.97, 1.0, 1.0];
    menu_panel.bg = [0.12, 0.17, 0.25, 0.0];
    menu_panel.text_align = "left".into();
    menu_panel.sort_key = u64::MAX - 2;
    menu_panel.mobile_only = true;
    let menu_panel_index = elements.len();
    elements.push(menu_panel);
    let dropdowns: Vec<(String, String)> = elements.iter()
        .filter(|e| !e.auto_generated && e.tag == Tag::DropdownButton)
        .map(|e| (e.id.clone(), e.label.clone()))
        .collect();
    let mut menu_items = Vec::new();
    for (n, (id, label)) in dropdowns.into_iter().enumerate() {
        let idx = generated_control(elements, &format!("__mobile_menu_item_{n}"), GeneratedRole::MobileMenuEntry, [0.20, 0.27, 0.38, 1.0]);
        elements[idx].label = label;
        elements[idx].generated_parent_id = id;
        elements[idx].tag = Tag::Button;
        elements[idx].mobile_only = true;
        elements[idx].text_align = "left".into();
        menu_items.push(idx);
    }
    let has_left = elements.iter().any(|e| !e.auto_generated && (element_is_left(e) && (matches!(e.tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight) || e.dock.enabled)));
    let has_right = elements.iter().any(|e| !e.auto_generated && (element_is_right(e) && (matches!(e.tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight) || e.dock.enabled)));
    let declared_left_hamburger = elements.iter().any(|e| !e.auto_generated && (e.tag == Tag::HamburgerLeft || (e.tag == Tag::HamburgerButton && e.layout_block == super::hamster_types::LayoutBlock::Left)));
    let declared_right_hamburger = elements.iter().any(|e| !e.auto_generated && (e.tag == Tag::HamburgerRight || (e.tag == Tag::HamburgerButton && e.layout_block == super::hamster_types::LayoutBlock::Right)));
    let left_sidebar_button = (has_left && !declared_left_hamburger).then(|| generated_control(elements, "__mobile_sidebar_left", GeneratedRole::MobileSidebarLeft, [0.16, 0.21, 0.30, 1.0]));
    let right_sidebar_button = (has_right && !declared_right_hamburger).then(|| generated_control(elements, "__mobile_sidebar_right", GeneratedRole::MobileSidebarRight, [0.16, 0.21, 0.30, 1.0]));
    for idx in left_sidebar_button.into_iter().chain(right_sidebar_button) {
        elements[idx].mobile_only = true;
    }
    let mut dock_controls = Vec::new();
    for (parent, id, closable, collapsible) in dock_sources {
        let close = closable.then(|| generated_control(elements, &format!("__dock_close_{id}"), GeneratedRole::DockClose, [0.62, 0.18, 0.20, 1.0]));
        let collapse = collapsible.then(|| generated_control(elements, &format!("__dock_collapse_{id}"), GeneratedRole::DockCollapse, [0.20, 0.28, 0.40, 1.0]));
        for (idx, label) in close.into_iter().map(|i| (i, "×"))
            .chain(collapse.into_iter().map(|i| (i, "−"))) {
            elements[idx].label = label.into();
            elements[idx].generated_parent_id = id.clone();
        }
        dock_controls.push((parent, close, collapse));
    }
    let mut grupos: std::collections::BTreeMap<String, Vec<(usize, String, u32, String)>> = std::collections::BTreeMap::new();
    for (parent, id, group, tab_index, title) in tab_sources {
        grupos.entry(group).or_default().push((parent, id, tab_index, title));
    }
    let mut dock_tabs = Vec::new();
    for (group, mut tabs) in grupos {
        tabs.sort_by_key(|tab| (tab.2, tab.0));
        let count = tabs.len();
        for (slot, (parent, id, _, title)) in tabs.into_iter().enumerate() {
            let idx = generated_control(elements, &format!("__dock_tab_{group}_{slot}"), GeneratedRole::DockTab, [0.20, 0.28, 0.40, 1.0]);
            elements[idx].label = title;
            elements[idx].generated_parent_id = id;
            elements[idx].direction = group.clone();
            dock_tabs.push((idx, parent, slot, count, group.clone()));
        }
    }
    WindowChrome { controls, settings_panel: panel_index, mobile_menu_button: menu_button, mobile_menu_panel: menu_panel_index, mobile_menu_items: menu_items, left_sidebar_button, right_sidebar_button, dock_controls, dock_tabs }
}

fn generated_control(elements: &mut Vec<Element>, id: &str, role: GeneratedRole, bg: [f32; 4]) -> usize {
    let mut e = Element::default();
    e.id = id.into();
    e.tag = Tag::WindowControl;
    e.generated_role = role;
    e.auto_generated = true;
    e.open = true;
    e.layer = 154;
    e.fg = [1.0; 4];
    e.bg = bg;
    e.border_radius = 5.0;
    e.sort_key = u64::MAX - 1;
    let idx = elements.len();
    elements.push(e);
    idx
}

fn position_window_chrome(elements: &mut [Element], chrome: &WindowChrome, width: u32, height: u32, settings_open: bool, menu_open: bool, mobile: bool, light_theme: bool, hidden: [bool; 3], active_tabs: &std::collections::HashMap<String, String>) {
    let header = elements.iter().find(|e| e.tag == Tag::Head && !e.auto_generated && e.h > 0.0).map(|e| (e.y, e.h)).unwrap_or((0.0, (height as f32 * 0.08).max(42.0)));
    let button_w = (width as f32 * 0.029).clamp(32.0, 44.0);
    let button_h = (header.1 * 0.64).clamp(28.0, 40.0);
    let gap = 3.0;
    let start_x = (width as f32 - (button_w * 8.0 + gap * 7.0) - 8.0).max(4.0);
    for (slot, idx) in chrome.controls.into_iter().enumerate() {
        if let Some(e) = elements.get_mut(idx) {
            let is_block_toggle = matches!(e.generated_role, GeneratedRole::ToggleBlockLeft | GeneratedRole::ToggleBlockRight | GeneratedRole::ToggleBlockTop);
            if is_block_toggle { continue; }
            let right_slot = if slot < 8 { slot } else { slot - 3 };
            e.x = start_x + right_slot as f32 * (button_w + gap);
            e.y = header.0 + (header.1 - button_h) * 0.5;
            e.w = button_w;
            e.h = button_h;
            if matches!(e.generated_role, GeneratedRole::WindowMobileMode | GeneratedRole::WindowDesktopMode | GeneratedRole::WindowLightTheme | GeneratedRole::WindowDarkTheme) {
                let selected = match e.generated_role {
                    GeneratedRole::WindowMobileMode => mobile,
                    GeneratedRole::WindowDesktopMode => !mobile,
                    GeneratedRole::WindowLightTheme => light_theme,
                    GeneratedRole::WindowDarkTheme => !light_theme,
                    _ => false,
                };
                e.bg = if selected { [0.14, 0.40, 0.78, 1.0] } else { [0.16, 0.21, 0.30, 1.0] };
            }
        }
    }
    let small_w = (button_w * 0.85).max(28.0);
    for (slot, idx) in chrome.controls[8..].iter().copied().enumerate() {
        if let Some(e) = elements.get_mut(idx) {
            e.x = 8.0 + slot as f32 * (small_w + gap);
            e.y = header.0 + (header.1 - button_h) * 0.5;
            e.w = small_w;
            e.h = button_h;
            let is_hidden = match e.generated_role {
                GeneratedRole::ToggleBlockLeft => hidden[0],
                GeneratedRole::ToggleBlockRight => hidden[1],
                GeneratedRole::ToggleBlockTop => hidden[2],
                _ => false,
            };
            e.bg = if is_hidden { [0.14, 0.40, 0.78, 1.0] } else { [0.16, 0.21, 0.30, 1.0] };
        }
    }
    for &(parent, close, collapse) in &chrome.dock_controls {
        let Some(panel) = elements.get(parent) else { continue; };
        let (x, y, w, h, closed) = (panel.x, panel.y, panel.w, panel.h, panel.dock.closed);
        let size = (h.min(width as f32 * 0.035)).clamp(18.0, 28.0);
        let mut right = x + w - 4.0;
        for idx in [close, collapse].into_iter().flatten() {
            if let Some(button) = elements.get_mut(idx) {
                if closed || w <= 0.0 || h <= 0.0 {
                    button.x = 0.0; button.y = 0.0; button.w = 0.0; button.h = 0.0;
                } else {
                    right -= size;
                    button.x = right;
                    button.y = y + ((height as f32 * 0.03).max(20.0) - size).max(0.0) * 0.5;
                    button.w = size;
                    button.h = size;
                    right -= 3.0;
                }
            }
        }
    }
    for &(idx, parent, slot, count, ref group) in &chrome.dock_tabs {
        let Some(panel) = elements.get(parent) else { continue; };
        let (x, y, w, h, closed) = (panel.x, panel.y, panel.w, panel.h, panel.dock.closed);
        let bar_h = (height as f32 * 0.03).max(20.0).min(h + (height as f32 * 0.03).max(20.0));
        if let Some(tab) = elements.get_mut(idx) {
            if closed || count == 0 || w <= 0.0 {
                tab.x = 0.0; tab.y = 0.0; tab.w = 0.0; tab.h = 0.0;
            } else {
                tab.x = x + w * slot as f32 / count as f32;
                tab.y = (y - bar_h).max(0.0);
                tab.w = w / count as f32;
                tab.h = bar_h;
                let selected = active_tabs.get(group).is_some_and(|id| id == &tab.generated_parent_id);
                tab.bg = if selected { [0.14, 0.40, 0.78, 1.0] } else { [0.20, 0.28, 0.40, 1.0] };
            }
        }
    }
    if let Some(e) = elements.get_mut(chrome.settings_panel) {
        e.x = width as f32 * 0.225;
        e.y = height as f32 * 0.32;
        e.w = if settings_open { width as f32 * 0.55 } else { 0.0 };
        e.h = if settings_open { height as f32 * 0.18 } else { 0.0 };
        e.bg[3] = if settings_open { 1.0 } else { 0.0 };
    }
    let menu_size = (button_w * 0.9).max(32.0);
    let has_menu = !chrome.mobile_menu_items.is_empty();
    if let Some(e) = elements.get_mut(chrome.mobile_menu_button) {
        e.x = 8.0; e.y = header.0 + header.1 + 8.0; e.w = if mobile && has_menu { menu_size } else { 0.0 }; e.h = if mobile && has_menu { menu_size } else { 0.0 };
    }
    let item_count = chrome.mobile_menu_items.len();
    if let Some(e) = elements.get_mut(chrome.mobile_menu_panel) {
        e.x = 8.0; e.y = header.0 + header.1 + 8.0 + menu_size + 4.0;
        e.w = if mobile && menu_open && has_menu { (width as f32 * 0.60).clamp(180.0, 280.0) } else { 0.0 };
        e.h = if mobile && menu_open && has_menu { (item_count as f32 * 40.0 + 36.0).max(76.0) } else { 0.0 };
        e.bg[3] = if mobile && menu_open && has_menu { 1.0 } else { 0.0 };
    }
    for (row, &idx) in chrome.mobile_menu_items.iter().enumerate() {
        if let Some(e) = elements.get_mut(idx) {
            e.x = 14.0; e.y = header.0 + header.1 + 8.0 + menu_size + 40.0 + row as f32 * 40.0;
            e.w = if mobile && menu_open { (width as f32 * 0.60).clamp(180.0, 280.0) - 12.0 } else { 0.0 };
            e.h = if mobile && menu_open { 36.0 } else { 0.0 };
        }
    }
    for (idx, x) in [(chrome.left_sidebar_button, 8.0), (chrome.right_sidebar_button, (width as f32 - menu_size - 8.0).max(8.0))] {
        if let Some(idx) = idx {
            let left_below_menu = elements[idx].generated_role == GeneratedRole::MobileSidebarLeft && has_menu;
            if let Some(e) = elements.get_mut(idx) {
                e.x = x;
                e.y = header.0 + header.1 + 8.0 + if left_below_menu { menu_size + 6.0 } else { 0.0 };
                e.w = if mobile { menu_size } else { 0.0 };
                e.h = if mobile { menu_size } else { 0.0 };
            }
        }
    }
    let mut left_row = 0usize;
    let mut right_row = 0usize;
    for e in elements.iter_mut().filter(|e| {
        e.tag == Tag::HamburgerLeft || e.tag == Tag::HamburgerRight
            || (e.tag == Tag::HamburgerButton && matches!(e.layout_block, super::hamster_types::LayoutBlock::Left | super::hamster_types::LayoutBlock::Right))
    }) {
        let right = element_is_right(e);
        let row = if right { let r = right_row; right_row += 1; r } else { let r = left_row; left_row += 1; r };
        e.x = if right { (width as f32 - menu_size - 8.0).max(8.0) } else { 8.0 };
        e.y = header.0 + header.1 + 8.0 + row as f32 * (menu_size + 6.0);
        e.w = if mobile { menu_size } else { 0.0 };
        e.h = if mobile { menu_size } else { 0.0 };
    }
}

fn draw_frame(
    gpu: &mut gpu::Gpu,
    elements: &mut [Element],
    ui: &mut UiState,
    layers: &LayerState,
    chrome: &WindowChrome,
    original_colors: &[([f32; 4], [f32; 4])],
    width: u32,
    height: u32,
    clear: [f32; 4],
    settings_open: bool,
    menu_open: bool,
    light_theme: bool,
    camera_3d: &CameraControles,
    anim_time: f32,
) -> Result<(), Box<dyn Error>> {
    hamster_layout::layout(elements, ui, width, height);
    for (e, (bg, fg)) in elements.iter_mut().zip(original_colors) {
        e.bg = *bg;
        e.fg = *fg;
        if light_theme && matches!(e.tag, Tag::Head | Tag::Foot) && !e.auto_generated {
            e.bg = [0.78, 0.83, 0.91, 1.0];
            e.fg = [0.08, 0.12, 0.20, 1.0];
        }
    }
    position_window_chrome(
        elements,
        chrome,
        width,
        height,
        settings_open,
        menu_open,
        ui.mobile_mode,
        light_theme,
        [ui.hide_block_left, ui.hide_block_right, ui.hide_block_top],
        &ui.active_dock_tabs,
    );
    let active_clear = if light_theme { [0.93, 0.95, 0.98, 1.0] } else { clear };
    let imagens_3d = unsafe { gpu.render_cenas(elements, camera_3d, anim_time) };
    let pixels = hamster_raster::render_rgba_com_imagens(
        elements,
        ui,
        layers,
        width,
        height,
        active_clear,
        &imagens_3d,
    );
    unsafe { gpu.draw(width, height, &pixels)?; }
    Ok(())
}

#[derive(Default)]
struct CalculatorState {
    left: Option<f64>,
    operator: Option<char>,
    entry: String,
    replace_entry: bool,
}

impl CalculatorState {
    fn press(&mut self, key: char) -> Option<String> {
        if key.is_ascii_digit() {
            if self.replace_entry || self.entry == "0" { self.entry.clear(); }
            self.replace_entry = false;
            self.entry.push(key);
            return Some(self.entry.clone());
        }
        if key == '+' || key == '-' {
            let value = self.entry.parse::<f64>().ok().or(self.left)?;
            self.left = Some(value);
            self.operator = Some(key);
            self.entry.clear();
            self.replace_entry = false;
            return None;
        }
        if key == '=' {
            let left = self.left?;
            let right = self.entry.parse::<f64>().ok()?;
            let result = match self.operator? {
                '+' => left + right,
                '-' => left - right,
                _ => return None,
            };
            let display = if result.fract() == 0.0 { format!("{result:.0}") } else { result.to_string() };
            self.left = None;
            self.operator = None;
            self.entry = display.clone();
            self.replace_entry = true;
            return Some(display);
        }
        None
    }
}

fn process_anubisstage_action(action: &str, elements: &mut [Element], calculator: &mut CalculatorState) {
    let Some(argument) = action.strip_prefix("calculadora.clique(").and_then(|s| s.strip_suffix(')')) else {
        eprintln!("[AnubisStage] warning: ação ainda sem handler Hamster: {action}");
        return;
    };
    let argument = argument.trim().trim_matches(['\'', '"']);
    let mut chars = argument.chars();
    let Some(key) = chars.next() else { return; };
    if chars.next().is_some() { return; }
    if let Some(display) = calculator.press(key) {
        if let Some(visor) = elements.iter_mut().find(|e| e.id == "visor") {
            visor.label = display;
        }
    }
}

/// Abre uma janela Wayland e apresenta a cor de fundo até o compositor enviar Close.
pub fn run(title: &str, app_id: &str, width: u32, height: u32, clear: [f32; 4]) -> Result<(), Box<dyn Error>> {
    let paths = Paths::discover()?;
    // Os backends da Screen são inicializados uma vez por janela e vivem até
    // o encerramento. Falhas individuais viram warnings e não bloqueiam a UI.
    let _backends = super::hamster_backend_runtime::Backends::start(&paths.root, 0);
    let mut elements = match hamster_parse::load_frontend(&paths.vulkan) {
        Ok(parsed) => {
            for warning in &parsed.warnings {
                eprintln!("[Hamster] warning: {warning}");
            }
            if parsed.elements.is_empty() {
                eprintln!("[Hamster] warning: frontend sem elementos; mostrando apenas o fundo");
            }
            parsed.elements
        }
        Err(error) => {
            eprintln!("[Hamster] warning: não foi possível ler {}: {}; mostrando fundo vazio", paths.vulkan.display(), error);
            Vec::new()
        }
    };
    for warning in super::hamster_assets::carregar_cenas(&mut elements, &paths.root) {
        eprintln!("[Hamster] warning: {warning}");
    }
    let cenas_3d = elements.iter().filter(|e| e.gltf.0.is_some()).count();
    if cenas_3d > 0 {
        eprintln!("[Hamster] {cenas_3d} cena(s) 3D carregada(s)");
    }
    // Animação: se alguma cena traz canais, o laço troca o `blocking_dispatch`
    // ocioso por frame callbacks do compositor (um quadro por vsync).
    let animando = elements.iter().any(|e| {
        e.gltf
            .0
            .as_ref()
            .map(|c| c.scene.animation_count() > 0)
            .unwrap_or(false)
    });
    let anim_duracao = elements
        .iter()
        .filter_map(|e| e.gltf.0.as_ref())
        .filter_map(|c| c.scene.animation_duration(0))
        .fold(0.0f32, f32::max);
    let mut anim_time = 0.0f32;
    let mut anim_clock = std::time::Instant::now();
    if animando {
        eprintln!(
            "[Hamster] animação 3D ativa ({} animação(ões), {:.2}s)",
            elements
                .iter()
                .filter_map(|e| e.gltf.0.as_ref())
                .map(|c| c.scene.animation_count())
                .sum::<usize>(),
            anim_duracao
        );
    }
    let chrome = add_window_chrome(&mut elements);
    let mut ui = UiState::default();
    ui.responsive_enabled = true;
    ui.mobile_sidebars_hamburger = true;
    ui.mobile_docks_hamburger = true;
    let layers = LayerState::new(LayerMode::TwoD);
    let (layer_min, layer_max, _active_3d) = layers.apply_ui();
    ui.active_layer_min = layer_min;
    ui.active_layer_max = layer_max;

    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<wayland::App>(&conn)?;
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 1..=4, ())?;
    let seat = globals.bind::<WlSeat, _, _>(&qh, 1..=9, ()).ok();
    let wm_base: XdgWmBase = globals.bind(&qh, 1..=1, ())?;
    let surface = compositor.create_surface(&qh, ());
    let xdg_surface = wm_base.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg_surface.get_toplevel(&qh, ());
    toplevel.set_title(title.to_owned());
    toplevel.set_app_id(app_id.to_owned());
    toplevel.set_min_size(480, 320);
    surface.commit();

    let mut app = wayland::App {
        running: true, configured: false, width, height,
        seat, pointer: None, toplevel: Some(toplevel.clone()),
        pointer_x: 0.0, pointer_y: 0.0, pointer_down: false,
        last_pointer_x: 0.0, last_pointer_y: 0.0, drag_dx: 0.0, drag_dy: 0.0, scroll: 0.0,
        clicks: Vec::new(), maximized: false, redraw: true,
        frame_pending: false, frame_callback: None,
    };
    while !app.configured { queue.blocking_dispatch(&mut app)?; }
    let display_ptr = conn.backend().display_ptr() as *mut c_void;
    let surface_ptr = surface.id().as_ptr() as *mut c_void;
    let mut gpu = unsafe {
        gpu::Gpu::new(
            display_ptr,
            surface_ptr,
            (app.width, app.height),
            &paths.mesh3d_vert_spv,
            &paths.unlit_frag_spv,
        )?
    };
    let mut settings_open = false;
    let mut menu_open = false;
    let mut light_theme = false;
    let mut calculator = CalculatorState::default();
    let mut dock_drag: Option<DockDrag> = None;
    let mut camera_3d = CameraControles::default();
    let mut camera_drag = false;
    let original_colors: Vec<([f32; 4], [f32; 4])> = elements.iter().map(|e| (e.bg, e.fg)).collect();
    if animando && !app.frame_pending {
        app.frame_callback = Some(surface.frame(&qh, ()));
        app.frame_pending = true;
    }
    draw_frame(&mut gpu, &mut elements, &mut ui, &layers, &chrome, &original_colors, app.width, app.height, clear, settings_open, menu_open, light_theme, &camera_3d, anim_time)?;
    app.redraw = false;
    let colored_elements = elements.iter().filter(|e| e.w > 0.0 && e.h > 0.0 && e.bg[3] > 0.0).count();
    eprintln!("[Hamster] {} elementos carregados; {} com área e fundo visíveis ({}x{})", elements.len(), colored_elements, app.width, app.height);
    while app.running {
        queue.blocking_dispatch(&mut app)?;
        if !app.running { break; }
        if !app.redraw && app.clicks.is_empty() { continue; }
        app.redraw = false;
        // Relógio da animação 3D. Os frame callbacks mantêm ~1 quadro por vsync.
        if animando {
            let agora = std::time::Instant::now();
            let dt = agora.duration_since(anim_clock).as_secs_f32();
            anim_clock = agora;
            anim_time += dt.min(0.1);
            if anim_duracao > 0.0 {
                anim_time %= anim_duracao;
            }
        } else {
            anim_clock = std::time::Instant::now();
        }
        for (x, y) in std::mem::take(&mut app.clicks) {
            let scene = SceneView { elements: &elements, ui: Some(&ui), layers: Some(&layers), active_3d: false };
            if let Some(idx) = scene.hit_test(x, y) {
                if elements[idx].tag == Tag::Body3d && elements[idx].gltf.0.is_some() {
                    // Arrastar dentro do viewport orbita a câmera 3D.
                    camera_drag = true;
                    app.drag_dx = 0.0;
                    app.drag_dy = 0.0;
                    app.last_pointer_x = x;
                    app.last_pointer_y = y;
                    continue;
                }
                if elements[idx].dock.enabled && y <= elements[idx].y + (app.height as f32 * 0.03).max(20.0) {
                    let close_zone = elements[idx].dock.closable && x >= elements[idx].x + elements[idx].w - 24.0;
                    let collapse_offset = if elements[idx].dock.closable { 24.0 } else { 0.0 };
                    let collapse_zone = elements[idx].dock.collapsible
                        && x >= elements[idx].x + elements[idx].w - 48.0
                        && x < elements[idx].x + elements[idx].w - collapse_offset;
                    if close_zone {
                        elements[idx].dock.closed = true;
                        continue;
                    }
                    if collapse_zone {
                        elements[idx].dock.collapsed = !elements[idx].dock.collapsed;
                        elements[idx].open = !elements[idx].dock.collapsed;
                        continue;
                    }
                }
                if elements[idx].dock.enabled && (elements[idx].dock.movable || elements[idx].dock.resizable) {
                    let e = &elements[idx];
                    let borda = 8.0f32;
                    let resize_x = e.dock.resizable && x >= e.x + e.w - borda;
                    let resize_y = e.dock.resizable && y >= e.y + e.h - borda;
                    let move_panel = e.dock.movable && !resize_x && !resize_y && y <= e.y + (app.height as f32 * 0.03).max(20.0);
                    if resize_x || resize_y || move_panel {
                        let e = &mut elements[idx];
                        e.dock.floating = true;
                        e.dock.target_area.clear();
                        if e.dock.width <= 0.0 { e.dock.width = e.w / app.width.max(1) as f32 * 100.0; }
                        if e.dock.height <= 0.0 { e.dock.height = e.h / app.height.max(1) as f32 * 100.0; }
                        if e.dock.float_x == 0.0 { e.dock.float_x = e.x / app.width.max(1) as f32 * 100.0; }
                        if e.dock.float_y == 0.0 { e.dock.float_y = e.y / app.height.max(1) as f32 * 100.0; }
                        dock_drag = Some(DockDrag { index: idx, move_panel, resize_x, resize_y, last_x: x, last_y: y });
                        continue;
                    }
                }
                match elements[idx].generated_role {
                    GeneratedRole::WindowMobileMode => {
                        ui.layout_mode = super::hamster_types::LayoutMode::Mobile;
                        ui.mobile_sidebars_hamburger = true;
                        ui.mobile_docks_hamburger = true;
                        ui.sidebar_open_id = -1;
                        ui.sidebar_left_open_id = -1;
                        ui.sidebar_right_open_id = -1;
                        menu_open = false;
                    }
                    GeneratedRole::WindowDesktopMode => {
                        ui.layout_mode = super::hamster_types::LayoutMode::Desktop;
                        ui.mobile_sidebars_hamburger = false;
                        ui.mobile_docks_hamburger = false;
                        ui.sidebar_open_id = -1;
                        ui.sidebar_left_open_id = -1;
                        ui.sidebar_right_open_id = -1;
                    }
                    GeneratedRole::WindowLightTheme => light_theme = true,
                    GeneratedRole::WindowDarkTheme => light_theme = false,
                    GeneratedRole::ToggleBlockLeft => ui.hide_block_left = !ui.hide_block_left,
                    GeneratedRole::ToggleBlockRight => ui.hide_block_right = !ui.hide_block_right,
                    GeneratedRole::ToggleBlockTop => ui.hide_block_top = !ui.hide_block_top,
                    GeneratedRole::WindowMinimize => toplevel.set_minimized(),
                    GeneratedRole::WindowMaximize => {
                        if app.maximized { toplevel.unset_maximized(); } else { toplevel.set_maximized(); }
                        app.maximized = !app.maximized;
                        surface.commit();
                    }
                    GeneratedRole::WindowSettings => settings_open = !settings_open,
                    GeneratedRole::DockClose => {
                        if let Some(parent) = elements.iter().position(|e| e.id == elements[idx].generated_parent_id) {
                            elements[parent].dock.closed = true;
                        }
                    }
                    GeneratedRole::DockCollapse => {
                        if let Some(parent) = elements.iter().position(|e| e.id == elements[idx].generated_parent_id) {
                            elements[parent].dock.collapsed = !elements[parent].dock.collapsed;
                            elements[parent].open = !elements[parent].dock.collapsed;
                        }
                    }
                    GeneratedRole::DockTab => {
                        ui.active_dock_tabs.insert(elements[idx].direction.clone(), elements[idx].generated_parent_id.clone());
                    }
                    GeneratedRole::MobileMenu => menu_open = !menu_open,
                    GeneratedRole::MobileSidebarLeft | GeneratedRole::MobileSidebarRight => {
                        let right = elements[idx].generated_role == GeneratedRole::MobileSidebarRight;
                        toggle_mobile_panel(&elements, &mut ui, right, None);
                    }
                    GeneratedRole::None if matches!(elements[idx].tag, Tag::HamburgerLeft | Tag::HamburgerRight)
                        || (elements[idx].tag == Tag::HamburgerButton && (elements[idx].target_sidebar.len() > 0 || matches!(elements[idx].layout_block, super::hamster_types::LayoutBlock::Left | super::hamster_types::LayoutBlock::Right))) => {
                        let button = &elements[idx];
                        let explicit_right = button.tag == Tag::HamburgerRight || button.layout_block == super::hamster_types::LayoutBlock::Right;
                        let target = if button.target_sidebar.is_empty() { None } else {
                            elements.iter().position(|e| e.id == button.target_sidebar)
                        };
                        let right = if button.tag == Tag::HamburgerLeft { false }
                            else if explicit_right { true }
                            else { target.map_or(false, |i| element_is_right(&elements[i])) };
                        toggle_mobile_panel(&elements, &mut ui, right, target);
                    }
                    GeneratedRole::MobileMenuEntry => {
                        let source_id = elements[idx].generated_parent_id.clone();
                        if let Some(source) = elements.iter().position(|e| e.id == source_id && e.tag == Tag::DropdownButton) {
                            if let Some(dropdown) = elements.iter().position(|e| e.tag == Tag::Dropdown && e.trigger_id == source_id) {
                                ui.dropdown_open_id = if ui.dropdown_open_id == dropdown as i32 { -1 } else { dropdown as i32 };
                                elements[dropdown].open = ui.dropdown_open_id == dropdown as i32;
                            }
                            let _ = source;
                        }
                        menu_open = false;
                    }
                    GeneratedRole::WindowClose => app.running = false,
                    _ => {}
                }
                let element_id = elements[idx].id.clone();
                if let Some(action) = _backends.action_for(&element_id, "onclick") {
                    process_anubisstage_action(&action, &mut elements, &mut calculator);
                }
            }
        }
        if camera_drag {
            if app.pointer_down {
                if app.drag_dx != 0.0 || app.drag_dy != 0.0 {
                    camera_3d.yaw -= app.drag_dx * 0.008;
                    camera_3d.pitch =
                        (camera_3d.pitch + app.drag_dy * 0.008).clamp(-1.45, 1.45);
                    app.drag_dx = 0.0;
                    app.drag_dy = 0.0;
                }
            } else {
                camera_drag = false;
                app.drag_dx = 0.0;
                app.drag_dy = 0.0;
            }
        }
        if app.scroll != 0.0 {
            let scene = SceneView { elements: &elements, ui: Some(&ui), layers: Some(&layers), active_3d: false };
            if let Some(idx) = scene.hit_test(app.pointer_x, app.pointer_y) {
                if elements[idx].tag == Tag::Body3d && elements[idx].gltf.0.is_some() {
                    // Wayland entrega passos discretos grandes (~15 por clique);
                    // 0,02 deixa o zoom suave e evita saltar de 0,2× a 5×.
                    let passo = (1.0 + app.scroll * 0.02).clamp(0.2, 2.0);
                    camera_3d.zoom = (camera_3d.zoom * passo).clamp(0.2, 5.0);
                }
            }
            app.scroll = 0.0;
        }
        if !app.pointer_down {
            if let Some(drag) = dock_drag {
                let snap = elements.get(drag.index).map(|e| (e.dock.snap_enabled, e.dock.snap_distance,
                    e.dock.float_x, e.dock.float_y, e.dock.width, e.dock.height, e.tag));
                if let Some((true, snap_distance, fx, fy, fw, fh, Tag::DockPanel)) = snap {
                    let dist_px = if snap_distance > 0.0 { app.width as f32 * snap_distance / 100.0 } else { app.width as f32 * 0.015 };
                    let cx = (fx + fw * 0.5) * app.width as f32 / 100.0;
                    let cy = (fy + fh * 0.5) * app.height as f32 / 100.0;
                    let target = elements.iter().enumerate().find(|(_, area)| area.tag == Tag::DockArea
                        && area.dock.enabled && area.dock.accepts_panels && !area.dock.closed
                        && cx >= area.x - dist_px && cx <= area.x + area.w + dist_px
                        && cy >= area.y - dist_px && cy <= area.y + area.h + dist_px)
                        .map(|(_, area)| area.id.clone());
                    if let Some(target) = target {
                        if let Some(panel) = elements.get_mut(drag.index) {
                            panel.dock.target_area = target;
                            panel.dock.floating = false;
                        }
                    } else if let Some(panel) = elements.get_mut(drag.index) {
                        let dist = if snap_distance > 0.0 { snap_distance } else { 1.0 };
                        let max_x = (100.0 - panel.dock.width).max(0.0);
                        let max_y = (100.0 - panel.dock.height).max(0.0);
                        if panel.dock.float_x <= dist { panel.dock.float_x = 0.0; }
                        else if max_x - panel.dock.float_x <= dist { panel.dock.float_x = max_x; }
                        if panel.dock.float_y <= dist { panel.dock.float_y = 0.0; }
                        else if max_y - panel.dock.float_y <= dist { panel.dock.float_y = max_y; }
                    }
                }
            }
            dock_drag = None;
        } else if let Some(mut drag) = dock_drag {
            if let Some(e) = elements.get_mut(drag.index) {
                let dx = app.pointer_x - drag.last_x;
                let dy = app.pointer_y - drag.last_y;
                if drag.move_panel {
                    e.dock.float_x = (e.dock.float_x + dx / app.width.max(1) as f32 * 100.0).clamp(0.0, 100.0);
                    e.dock.float_y = (e.dock.float_y + dy / app.height.max(1) as f32 * 100.0).clamp(0.0, 100.0);
                }
                if drag.resize_x {
                    e.dock.width = (e.dock.width + dx / app.width.max(1) as f32 * 100.0).max(1.0);
                }
                if drag.resize_y {
                    e.dock.height = (e.dock.height + dy / app.height.max(1) as f32 * 100.0).max(1.0);
                }
                drag.last_x = app.pointer_x;
                drag.last_y = app.pointer_y;
                dock_drag = Some(drag);
            }
        }
        if !app.running { break; }
        if animando && !app.frame_pending {
            app.frame_callback = Some(surface.frame(&qh, ()));
            app.frame_pending = true;
        }
        draw_frame(&mut gpu, &mut elements, &mut ui, &layers, &chrome, &original_colors, app.width, app.height, clear, settings_open, menu_open, light_theme, &camera_3d, anim_time)?;
    }
    Ok(())
}
