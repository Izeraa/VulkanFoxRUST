/// Renderizador "de mentira": converte nós em linhas de log `wayland:*`/`vulkan:*`.
pub mod linux_wayland_backend {
    use hambster_window::hambster_wayland::{wayland_para, WaylandCommand, WaylandSurface, WaylandVulkanBridge};
    use panda_vulkan::laser_owl::{mapping_for, CssProperty, LaserNode, VulkanCommand};

    #[derive(Debug, Clone, PartialEq)]
    pub struct WaylandWindow {
        pub title: String,
        pub width: u32,
        pub height: u32,
        pub scale: f32,
    }

    impl WaylandWindow {
        pub fn new(title: impl Into<String>, width: u32, height: u32, scale: f32) -> Self {
            Self {
                title: title.into(),
                width,
                height,
                scale,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct VulkanRenderTarget {
        pub surface_name: String,
        pub frame_index: u64,
        pub clear_color: [f32; 4],
        pub ready: bool,
    }

    impl VulkanRenderTarget {
        pub fn new(surface_name: impl Into<String>) -> Self {
            Self {
                surface_name: surface_name.into(),
                frame_index: 0,
                clear_color: [0.1, 0.2, 0.4, 1.0],
                ready: true,
            }
        }

        pub fn next_frame(&mut self) {
            self.frame_index += 1;
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct LinuxWaylandRenderer {
        pub window: WaylandWindow,
        pub surface: WaylandSurface,
        pub bridge: WaylandVulkanBridge,
        pub target: VulkanRenderTarget,
        surface_created: bool,
    }

    impl LinuxWaylandRenderer {
        pub fn new(title: impl Into<String>, width: u32, height: u32, scale: f32) -> Self {
            let window = WaylandWindow::new(title, width, height, scale);
            let surface = WaylandSurface::new(window.title.clone(), width, height, scale);
            let bridge = WaylandVulkanBridge::new(surface.clone());
            let target = VulkanRenderTarget::new(window.title.clone());

            Self {
                window,
                surface,
                bridge,
                target,
                surface_created: false,
            }
        }

        pub fn bind_node(&mut self, node: &LaserNode) {
            // a superfície é criada uma vez por janela, não por nó
            if !self.surface_created {
                self.bridge.add_wayland_command(WaylandCommand::CreateSurface);
                self.surface_created = true;
            }
            self.bridge.add_vulkan_command(VulkanCommand::BindPipeline);

            for (key, _value) in &node.style.properties {
                if let Some(css) = CssProperty::parse(key) {
                    if let Some(mapping) = mapping_for(css) {
                        self.bridge.add_vulkan_command(mapping.vulkan_command);
                    }
                    if let Some(command) = wayland_para(css) {
                        self.bridge.add_wayland_command(command);
                    }
                }
            }

            self.target.ready = true;
        }

        pub fn render(&mut self) -> Vec<String> {
            self.bridge
                .configure_surface(self.window.width, self.window.height, self.window.scale);
            self.bridge.present_frame();
            self.target.next_frame();

            vec![
                format!("wayland:create_surface:{}", self.window.title),
                format!("wayland:configure_surface:{}x{}", self.window.width, self.window.height),
                format!("vulkan:bind_pipeline:{}", self.target.surface_name),
                format!("vulkan:set_render_area:{}x{}", self.window.width, self.window.height),
                format!("vulkan:present_surface:{}", self.target.surface_name),
            ]
        }

        pub fn render_foxhat(&mut self, node: &LaserNode) -> Vec<String> {
            self.bind_node(node);
            let mut trace = self.render();

            for (key, value) in &node.style.properties {
                if let Some(binding) = panda_vulkan::ggcss(key) {
                    trace.push(format!(
                        "vulkan:{}:{}={}",
                        binding.command, binding.vulkan_target, value
                    ));
                }
            }
            for command in &node.commands {
                trace.push(format!("script:{}", command));
            }

            trace
        }
    }

    pub fn foxhat_real_program_demo() -> Vec<String> {
        use panda_vulkan::laser_owl::LaserTag;

        let mut renderer = LinuxWaylandRenderer::new("FoxHat Demo", 1280, 720, 1.0);

        let app = LaserNode::new(LaserTag::Window, "app", "window")
            .with_style("width", "1280px")
            .with_style("height", "720px")
            .with_style("background-color", "#0b1020");

        let button = LaserNode::new(LaserTag::Button, "start", "primary")
            .with_style("width", "100%")
            .with_style("height", "64px")
            .with_style("background-color", "#0055ff")
            .with_style("color", "#ffffff")
            .with_command("render_scene")
            .with_command("present_frame");

        let mut commands = renderer.render_foxhat(&app);
        commands.extend(renderer.render_foxhat(&button));
        commands
    }
}

/// Instância/swapchain/frames Vulkan simulados.
pub mod vulkan_trace {
    use super::linux_wayland_backend::LinuxWaylandRenderer;

    #[derive(Debug, Clone, PartialEq)]
    pub struct FramebufferRenderLoop {
        pub app_name: String,
        pub api_version: String,
        pub width: u32,
        pub height: u32,
        pub image_count: u32,
        pub present_mode: String,
        pub instance_created: bool,
        pub swapchain_ready: bool,
        pub frame_index: u64,
        pub running: bool,
    }

    impl FramebufferRenderLoop {
        pub fn new(renderer: &LinuxWaylandRenderer) -> Self {
            Self {
                app_name: renderer.window.title.clone(),
                api_version: "1.3.0".to_string(),
                width: renderer.window.width,
                height: renderer.window.height,
                image_count: 3,
                present_mode: "VK_PRESENT_MODE_FIFO_KHR".to_string(),
                instance_created: false,
                swapchain_ready: false,
                frame_index: 0,
                running: true,
            }
        }

        pub fn create_instance(&mut self) -> Result<(), String> {
            self.instance_created = true;
            Ok(())
        }

        pub fn create_swapchain(&mut self) -> Result<(), String> {
            if !self.instance_created {
                return Err("vulkan instance not created".to_string());
            }
            self.swapchain_ready = true;
            Ok(())
        }

        pub fn render_frame(&mut self) -> Vec<String> {
            if !self.swapchain_ready {
                return vec!["vk:error:swapchain not ready".to_string()];
            }
            self.frame_index += 1;
            let frame = self.frame_index;
            vec![
                format!("vk:framebuffer:acquire:{}", frame),
                format!("vk:framebuffer:render:{}", frame),
                format!("vk:framebuffer:present:{}", frame),
            ]
        }

        pub fn run(&mut self, frames: usize) -> Vec<String> {
            let mut trace = Vec::new();
            if let Err(err) = self.create_instance() {
                trace.push(format!("vulkan:instance:error:{}", err));
                return trace;
            }
            if let Err(err) = self.create_swapchain() {
                trace.push(format!("vulkan:swapchain:error:{}", err));
                return trace;
            }
            for _ in 0..frames {
                if !self.running {
                    break;
                }
                trace.extend(self.render_frame());
            }
            trace
        }
    }

    pub fn build_wayland_vulkan_pipeline(renderer: &LinuxWaylandRenderer) -> Vec<String> {
        let mut loop_state = FramebufferRenderLoop::new(renderer);
        let mut trace = vec![format!("wayland:surface=wayland_surface:{}", renderer.window.title)];
        trace.extend(loop_state.run(1));
        trace
    }
}

/// Passos do protocolo Wayland/xdg-shell registrados como texto (sem conexão real).
///
/// Funciona **sem compositor**: é justamente o caso em que o simulador entra no lugar
/// do runtime real. O socket, se existir, é só informativo e nunca é aberto.
pub mod wayland_trace {
    use std::path::PathBuf;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct WaylandWindow {
        pub title: String,
        pub width: u32,
        pub height: u32,
        pub app_id: String,
        pub socket_path: Option<PathBuf>,
        pub configured: bool,
        pub ack_serial: u32,
        pub protocol_trace: Vec<String>,
    }

    impl WaylandWindow {
        pub fn new(title: impl Into<String>, width: u32, height: u32) -> Self {
            Self {
                title: title.into(),
                width,
                height,
                app_id: "panda.vulkan.wayland.simulator".to_string(),
                socket_path: hambster_window::wayland_env::detect_socket(),
                configured: false,
                ack_serial: 0,
                protocol_trace: Vec::new(),
            }
        }

        pub fn with_app_id(mut self, app_id: impl Into<String>) -> Self {
            self.app_id = app_id.into();
            self
        }

        pub fn full_window_setup(&mut self) -> Vec<String> {
            let socket = match &self.socket_path {
                Some(path) => path.display().to_string(),
                None => "simulated".to_string(),
            };
            let steps = [
                format!("wl_display.connect({})", socket),
                "wl_registry.bind(compositor)".to_string(),
                "wl_registry.bind(xdg_wm_base)".to_string(),
                "wl_compositor.create_surface".to_string(),
                "xdg_wm_base.get_xdg_surface".to_string(),
                "xdg_surface.get_toplevel".to_string(),
                format!("xdg_toplevel.set_title({})", self.title),
                format!("xdg_toplevel.set_app_id({})", self.app_id),
                "wl_surface.commit".to_string(),
            ];
            self.protocol_trace.extend(steps);

            self.configured = true;
            self.ack_serial += 1;
            self.protocol_trace
                .push(format!("xdg_surface.ack_configure(serial={})", self.ack_serial));
            self.protocol_trace.push(format!(
                "xdg_surface.set_window_geometry(0,0,{},{})",
                self.width, self.height
            ));
            self.protocol_trace.push("wl_surface.commit".to_string());
            self.protocol_trace.push("wl_display.roundtrip".to_string());
            self.protocol_trace.clone()
        }
    }
}

/// 🎸 Guitar Runtime: ponto de entrada do simulador (par do `Wayland_Engine_Violin` real).
#[allow(non_snake_case)]
pub mod Wayland_Simulador_Engine_Guitar {
    use super::{linux_wayland_backend, vulkan_trace, wayland_trace};
    use hambster_window::runtime_Hambster::{WaylandEngine, WaylandRuntime};
    use panda_vulkan::vulkan_txt::WindowSpec;

    /// Sempre `false`: nada aqui fala com o compositor nem com a GPU.
    pub const IS_REAL: bool = false;
    pub const NAME: &str = "Wayland_Simulador_Engine_Guitar";

    /// 🎸 Guitar: implementação de `WaylandRuntime` (interface definida pelo `hambster_window`).
    pub struct Guitar;

    impl WaylandRuntime for Guitar {
        fn engine() -> WaylandEngine {
            WaylandEngine::Guitar
        }

        fn is_real() -> bool {
            IS_REAL
        }

        /// Simula a sessão com título, `app_id` e tamanho do `WindowSpec` e devolve o traço.
        fn run(spec: &WindowSpec) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            Ok(initialize_with(&spec.title, &spec.app_id, spec.width, spec.height))
        }
    }

    /// Sessão simulada com título, `app_id` e tamanho escolhidos.
    pub fn initialize_with(title: &str, app_id: &str, width: u32, height: u32) -> Vec<String> {
        let mut trace = vec![format!(
            "guitar:{} (simulado: nenhuma chamada real a Wayland/Vulkan)",
            NAME
        )];

        let mut window = wayland_trace::WaylandWindow::new(title, width, height).with_app_id(app_id);
        trace.extend(window.full_window_setup());

        let renderer = linux_wayland_backend::LinuxWaylandRenderer::new(title, width, height, 1.0);
        trace.extend(vulkan_trace::build_wayland_vulkan_pipeline(&renderer));
        trace.extend(linux_wayland_backend::foxhat_real_program_demo());
        trace
    }

    /// Executa a sessão simulada inteira (1280x720) e devolve o traço (uma linha por passo).
    pub fn initialize() -> Vec<String> {
        initialize_with("PandaVulkan Simulator", "panda.vulkan.wayland.simulator", 1280, 720)
    }

    /// `initialize()` + impressão no terminal.
    pub fn run() {
        for line in initialize() {
            println!("{}", line);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use hambster_window::hambster_wayland::WaylandCommand;
    use panda_vulkan::laser_owl::{LaserNode, LaserTag};

    #[test]
    fn simulated_renderer_trace_reflects_the_node() {
        let mut renderer = linux_wayland_backend::LinuxWaylandRenderer::new("t", 640, 480, 1.0);
        let node = LaserNode::new(LaserTag::Button, "b", "primary")
            .with_style("width", "100%")
            .with_command("go");

        let trace = renderer.render_foxhat(&node);
        assert!(trace.iter().any(|l| l == "vulkan:set_viewport_width:VkViewport.width=100%"));
        assert!(trace.iter().any(|l| l == "script:go"));

        renderer.render_foxhat(&node);
        let creates = renderer
            .bridge
            .wayland_commands
            .iter()
            .filter(|c| **c == WaylandCommand::CreateSurface)
            .count();
        assert_eq!(creates, 1, "a superfície é criada uma vez por janela");
    }

    #[test]
    fn simulated_vulkan_loop_needs_an_instance_first() {
        let renderer = linux_wayland_backend::LinuxWaylandRenderer::new("t", 64, 64, 1.0);
        let mut state = vulkan_trace::FramebufferRenderLoop::new(&renderer);
        assert!(state.create_swapchain().is_err());
        assert_eq!(state.run(2).len(), 6);
    }

    #[test]
    fn wayland_trace_works_without_a_compositor() {
        let mut window = wayland_trace::WaylandWindow::new("t", 320, 200).with_app_id("x.y");
        let trace = window.full_window_setup();

        assert!(window.configured);
        assert!(trace.iter().any(|l| l == "xdg_toplevel.set_app_id(x.y)"));
        assert!(trace.iter().any(|l| l == "xdg_surface.set_window_geometry(0,0,320,200)"));
        assert!(trace[0].starts_with("wl_display.connect("));
    }

    #[test]
    fn guitar_initialize_runs_the_whole_simulated_session() {
        assert!(!Wayland_Simulador_Engine_Guitar::IS_REAL);

        let trace = Wayland_Simulador_Engine_Guitar::initialize();
        assert!(trace[0].contains("simulado"));
        assert!(trace.iter().any(|l| l == "wl_surface.commit"));
        assert!(trace.iter().any(|l| l.starts_with("vk:framebuffer:present:")));
        assert!(trace.iter().any(|l| l == "script:render_scene"));
    }

    #[test]
    fn guitar_runs_through_the_beaver_interface() {
        use hambster_window::runtime_Hambster::{WaylandEngine, WaylandRuntime};
        use panda_vulkan::vulkan_txt::{WindowSpec, DEFAULT_CLEAR};
        use Wayland_Simulador_Engine_Guitar::Guitar;

        assert_eq!(Guitar::engine(), WaylandEngine::Guitar);
        assert!(!Guitar::is_real());

        let spec = WindowSpec {
            title: "meu app".to_string(),
            app_id: "x.y".to_string(),
            width: 320,
            height: 200,
            clear: DEFAULT_CLEAR,
        };
        let trace = Guitar::run(&spec).unwrap();
        assert!(trace.iter().any(|l| l == "xdg_toplevel.set_title(meu app)"));
        assert!(trace.iter().any(|l| l == "xdg_surface.set_window_geometry(0,0,320,200)"));
    }
}
