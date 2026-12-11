#![allow(unsafe_op_in_unsafe_fn)]

use std::error::Error;
use std::ffi::c_void;

use panda_vulkan::laser_owl::LaserNode;
use panda_vulkan::vulkan_txt::{parse_hex_color, VulkanDoc, WindowSpec, DEFAULT_APP_ID, DEFAULT_CLEAR};
use hambster_window::runtime_Hambster::{WaylandEngine, WaylandRuntime};
use hambster_window::principal;
use hambster_window::wayland_env;
use wayland_client::{
    globals::registry_queue_init,
    protocol::{wl_compositor::WlCompositor},
    Connection, Proxy,
};
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

// ----------------------------------------------------------------------------
// Wayland
// ----------------------------------------------------------------------------

pub mod wayland {
    use wayland_client::{
        globals::GlobalListContents,
        protocol::{wl_compositor::WlCompositor, wl_registry::WlRegistry, wl_surface::WlSurface},
        Connection, Dispatch, Proxy, QueueHandle,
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
                        state.width = width as u32;
                        state.height = height as u32;
                    }
                }
                xdg_toplevel::Event::Close => state.running = false,
                _ => {}
            }
        }
    }
}

// ----------------------------------------------------------------------------
// Vulkan (superfície Wayland + swapchain)
// ----------------------------------------------------------------------------

pub mod gpu {
    use std::error::Error;
    use std::ffi::c_void;

    use ash::{khr, vk};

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
        pool: vk::CommandPool,
        cmd: vk::CommandBuffer,
        image_available: vk::Semaphore,
        render_done: Vec<vk::Semaphore>,
        fence: vk::Fence,
        clear: [f32; 4],
    }

    impl Gpu {
        pub unsafe fn new(
            display: *mut c_void,
            wl_surface: *mut c_void,
            size: (u32, u32),
            clear: [f32; 4],
        ) -> Result<Self, Box<dyn Error>> {
            let entry = ash::Entry::load()?;

            let app_info = vk::ApplicationInfo::default()
                .application_name(c"PandaVulkan")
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
                pool,
                cmd,
                image_available,
                render_done: Vec::new(),
                fence,
                clear,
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
                .or_else(|| formats.first().copied())
                .ok_or("a surface não expõe nenhum formato")?;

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
            let new = self.swapchain_fn.create_swapchain(
                &vk::SwapchainCreateInfoKHR::default()
                    .surface(self.surface)
                    .min_image_count(image_count)
                    .image_format(format.format)
                    .image_color_space(format.color_space)
                    .image_extent(extent)
                    .image_array_layers(1)
                    .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_DST)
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
            self.images = self.swapchain_fn.get_swapchain_images(new)?;
            for _ in 0..self.images.len() {
                self.render_done
                    .push(self.device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?);
            }
            Ok(())
        }

        pub unsafe fn draw(&mut self, width: u32, height: u32) -> Result<(), Box<dyn Error>> {
            if width == 0 || height == 0 {
                return Ok(());
            }
            if (width, height) != (self.extent.width, self.extent.height) {
                self.recreate_swapchain(width, height)?;
            }

            self.device.wait_for_fences(&[self.fence], true, u64::MAX)?;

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

            self.device.cmd_clear_color_image(
                self.cmd,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &vk::ClearColorValue { float32: self.clear },
                &[range],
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
                let _ = self.device.device_wait_idle();
                self.device.destroy_fence(self.fence, None);
                self.device.destroy_semaphore(self.image_available, None);
                for semaphore in self.render_done.drain(..) {
                    self.device.destroy_semaphore(semaphore, None);
                }
                self.device.destroy_command_pool(self.pool, None);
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

// ----------------------------------------------------------------------------
// API pública
// ----------------------------------------------------------------------------

/// Cor de fundo (`background-color`) de um nó Laser_Owl; padrão: azul-escuro.
pub fn clear_color_of(node: &LaserNode) -> [f32; 4] {
    node.style
        .get("background-color")
        .and_then(parse_hex_color)
        .unwrap_or(DEFAULT_CLEAR)
}

/// Verifica, antes de qualquer chamada ao libwayland, se existe um compositor na sessão.
/// Devolve o caminho do socket ou uma mensagem que explica o que falta.
pub fn preflight() -> Result<std::path::PathBuf, String> {
    wayland_env::detect_socket().ok_or_else(|| {
        let tried: Vec<String> = wayland_env::candidate_sockets(
            std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
        )
        .iter()
        .map(|path| path.display().to_string())
        .collect();
        format!(
            "nenhum compositor Wayland encontrado (procurei em: {}). \
             Verifique WAYLAND_DISPLAY e XDG_RUNTIME_DIR.",
            tried.join(", ")
        )
    })
}

/// Abre a janela descrita por um `WindowSpec` e a mantém aberta até ser fechada.
pub fn open_spec(spec: &WindowSpec) -> Result<(), Box<dyn Error>> {
    preflight()?;

    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<wayland::App>(&conn)?;
    let qh = queue.handle();

    let compositor: WlCompositor = globals.bind(&qh, 1..=4, ())?;
    let wm_base: XdgWmBase = globals.bind(&qh, 1..=1, ())?;

    let surface = compositor.create_surface(&qh, ());
    let xdg_surface = wm_base.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg_surface.get_toplevel(&qh, ());
    toplevel.set_title(spec.title.clone());
    toplevel.set_app_id(spec.app_id.clone());
    surface.commit();

    let mut app = wayland::App {
        running: true,
        configured: false,
        width: spec.width,
        height: spec.height,
    };
    while !app.configured {
        queue.blocking_dispatch(&mut app)?;
    }

    let display_ptr = conn.backend().display_ptr() as *mut c_void;
    let surface_ptr = surface.id().as_ptr() as *mut c_void;
    // `gpu` é declarado depois dos objetos Wayland: é destruído antes deles.
    let mut gpu = unsafe { gpu::Gpu::new(display_ptr, surface_ptr, (app.width, app.height), spec.clear)? };

    while app.running {
        // TODO: trocar por poll + wl_surface.frame para não fazer um roundtrip por frame.
        queue.roundtrip(&mut app)?;
        unsafe { gpu.draw(app.width, app.height)? };
    }

    Ok(())
}

/// Runtime: carrega um `vulkan.txt` do disco e abre a janela.
pub fn open_from_vulkan_txt(path: &str) -> Result<(), Box<dyn Error>> {
    let doc = VulkanDoc::read_file(path)?;
    open_spec(&doc.window_spec())
}

/// Atalho para nós construídos em Rust (a cor de fundo vem do `background-color`).
pub fn open_window(title: &str, width: u32, height: u32, root: &LaserNode) -> Result<(), Box<dyn Error>> {
    open_spec(&WindowSpec {
        title: title.to_string(),
        app_id: DEFAULT_APP_ID.to_string(),
        width,
        height,
        clear: clear_color_of(root),
    })
}

/// Trumpet: implementação de `WaylandRuntime` (interface definida pelo `hambster_window`).
pub struct Trumpet;

impl WaylandRuntime for Trumpet {
    fn engine() -> WaylandEngine {
        WaylandEngine::Trumpet
    }

    fn is_real() -> bool {
        true
    }

    /// Abre a janela e bloqueia até ela ser fechada. Não há traço: devolve `vec![]`.
    fn run(spec: &WindowSpec) -> Result<Vec<String>, Box<dyn Error>> {
        open_spec(spec)?;
        Ok(Vec::new())
    }
}

/// Janela padrão (1280x720, `DEFAULT_APP_ID`, fundo `DEFAULT_CLEAR`).
pub fn default_spec() -> WindowSpec {
    WindowSpec {
        title: "PandaVulkan".to_string(),
        app_id: DEFAULT_APP_ID.to_string(),
        width: 1280,
        height: 720,
        clear: DEFAULT_CLEAR,
    }
}

/// Ponto de entrada da engine (usa a janela padrão).
pub fn initialize() -> Result<Vec<String>, Box<dyn Error>> {
    Trumpet::run(&default_spec())
}

/// 🐹 Programa completo do Hambster_Window (tela inicial, configurações, FrontEnd.txt,
/// Style.txt, BackEnD.bin e Extras.bin) usando SEMPRE a engine Trumpet para abrir a janela.
///
/// `args` são os argumentos da linha de comando (`--pasta`, `--sem-menu`, `--ajuda`...).
pub fn hambster(args: &[String]) -> std::process::ExitCode {
    principal(args, Some(WaylandEngine::Trumpet), &|_engine: WaylandEngine, spec: &WindowSpec| {
        Trumpet::run(spec)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use panda_vulkan::laser_owl::LaserTag;

    #[test]
    fn clear_color_comes_from_background_color() {
        let node = LaserNode::new(LaserTag::Window, "app", "window").with_style("background-color", "#ffffff");
        assert_eq!(clear_color_of(&node), [1.0, 1.0, 1.0, 1.0]);

        let plain = LaserNode::new(LaserTag::Window, "app", "window");
        assert_eq!(clear_color_of(&plain), DEFAULT_CLEAR);
    }

    #[test]
    fn trumpet_reports_itself_to_the_beaver() {
        assert_eq!(Trumpet::engine(), WaylandEngine::Trumpet);
        assert!(Trumpet::is_real());
        assert_eq!(default_spec().width, 1280);
    }

    #[test]
    fn preflight_explains_a_missing_compositor() {
        // Só verifica a mensagem quando não há compositor na máquina de teste.
        if let Err(message) = preflight() {
            assert!(message.contains("WAYLAND_DISPLAY"));
        }
    }
}
