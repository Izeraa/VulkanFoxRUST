/*

    🐹 : Hambster_Window : Objetivo :
    - Exibe a interface gráfica wayland.
    - Cria o Executável Linux (ELF) com as configurações:
    - Carrega as instruções de renderização geradas no arquivo "FrontEnd_Vulkan.txt" local VulkanFox/Libraries/.
    - Carrega as instruções de renderização geradas no arquivo "FrontEnd_Wayland.txt" local VulkanFox/Libraries/.
    - Carrega as instruções de renderização geradas no arquivo shaders "ghost.SPIR-V" local VulkanFox/Libraries/shaders/.
    - Carrega as instruções de renderização geradas no arquivo "Style.txt".
    - Carrega as instruções "BackEnD.bin" local VulkanFox/Libraries/.
    - Carrega as instruções "Extras.bin" local VulkanFox/Libraries/.
    - Carrega as instruções "Basic.bin" local VulkanFox/Libraries/.
    - Executar a aplicação compilada, gerenciar a lógica do aplicativo, processar eventos e realizar operações gráficas.
    - Processa as interações do usuário.
    - Inicializa os recursos Vulkan e os pipelines de renderização.
    - Estabelece comunicação com o compositor Wayland.
    - Gerencia janelas, superfícies e recursos gráficos.
    - Executa o processo de renderização gráfica.
    - Gerencia a lógica da aplicação e o fluxo de execução.
    - Executa funções e processa eventos.
    - Gerencia o estado da aplicação e seus componentes.
    - Coordena a comunicação entre o backend e o frontend.
    - Atualiza os componentes visuais quando o estado da aplicação é alterado.
    - Sincroniza a renderização do frontend com a execução do backend.
    🐹   Linux Executable (ELF)  Runtime Stage — Execution

    **Purpose:** Execute the compiled application, manage application logic, process events, and perform graphical operations.

    ### 1. Linux Executable (ELF)

    - Starts the native Linux application.
    - Initializes the application runtime.
    - Loads the required resources and dependencies.

    ### 2. Rust Runtime — Application Logic

    - Manages application logic and execution flow.
    - Executes functions and processes events.
    - Manages application state and components.
    - Coordinates communication between the backend and frontend.

    ### 3. Vulkan/Wayland Runtime — Graphical Execution

    - Loads the generated `vulkan.txt` rendering instructions.
    - Initializes Vulkan resources and rendering pipelines.
    - Communicates with the Wayland compositor.
    - Manages windows, surfaces, and graphical resources.
    - Executes the graphical rendering process.

    ### 4. Linux Application Interface

    - Displays the graphical interface.
    - Processes user interactions.
    - Updates visual components when application state changes.
    - Synchronizes frontend rendering with backend execution.
    
//! ## Organização
//!
//! * `runtime_beaver`   🦫 detecta arquitetura/ferramentas e escolhe a engine Wayland.
//! * `wayland_env`      localização do socket do compositor (`detect_socket`, `candidate_sockets`).
//! * `lion_dancing`     🦁 CSS -> Vulkan: propriedades, comandos e tabela de mapeamento.
//! * `laser_owl`        🦉 árvore de nós (`LaserNode`); reexporta `lion_dancing`.
//! * `laser_owl_markup` parser do `.txt` do Laser_Owl (blocos e declarações).
//! * `vulkan_txt`       **formato** do `vulkan.txt` + escrita, leitura e validação.
//! * `foxhat`           tradutor FoxHat -> Rust.
//! * `scene`, `marshalling`, `source_marshalling`: modelos simples de apoio.
//! * (arquivos à parte) `Wayland_Engine_Violin.rs` / `Wayland_Engine_Trumpet.rs`: runtime gráfico real (🎻 / 🎺).
//! * (arquivo à parte) `Wayland_Simulador_Engine_Guitar.rs`: camadas SIMULADAS (🎸 Guitar).
//!   As três implementam `runtime_beaver::WaylandRuntime`.
//! * montagem do ELF com `rustc`.
    ---
    # 6. Final Project Objective
    Develop a native Linux application framework for Wayland environments using tree custom declarative languages:

*/

#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(unexpected_cfgs)]

use hambster_tela::Configuracoes;
use panda_vulkan::vulkan_txt::WindowSpec;
use runtime_Hambster::WaylandEngine;
use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

#[allow(dead_code)]
pub trait Activatable {
    fn is_active() -> bool {
        true
    }
}

macro_rules! define_activatable {
    ($name:ident) => {
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
        pub struct $name;

        impl $name {
            pub fn new() -> Self {
                Self
            }

            pub fn name() -> &'static str {
                stringify!($name)
            }

            pub fn is_enabled() -> bool {
                true
            }
        }

        impl $crate::Activatable for $name {
            fn is_active() -> bool {
                true
            }
        }
    };
}

// ############################################################################
//              [ 🐹 Runtime - Wayland - Hambster ]
// ############################################################################

/// Detecta a arquitetura e as ferramentas Rust instaladas e **escolhe** qual
/// engine Wayland usar. `WaylandEngine` e o trait `WaylandRuntime` são definidos aqui:
/// as engines (Trumpet, Violin e Guitar) leem esta biblioteca. Este módulo só decide;
/// quem abre a janela é `hambster_janela`:
///
/// * rustc + rustup + cargo -> 🎺 Trumpet
/// * rustc + rustup         -> 🎻 Violin
/// * só a arquitetura       -> 🎸 Guitar (simulador)
pub mod runtime_Hambster {
    use panda_vulkan::vulkan_txt::WindowSpec;
    use std::process::Command;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WaylandEngine {
        /// 🎺 `Wayland_Engine_Trumpet`: runtime real, versão Cargo.
        Trumpet,
        /// 🎻 `Wayland_Engine_Violin`: runtime real, sem Cargo.
        Violin,
        /// 🎸 `Wayland_Simulador_Engine_Guitar`: renderizador "de mentira"
        /// (converte nós em linhas de log `wayland:*` / `vulkan:*`).
        Guitar,
    }

    impl WaylandEngine {
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Trumpet => "Wayland_Engine_Trumpet",
                Self::Violin => "Wayland_Engine_Violin",
                Self::Guitar => "Wayland_Simulador_Engine_Guitar",
            }
        }
    }

    /// Interface comum das três engines.
    ///
    /// `run` recebe o `WindowSpec` lido do `vulkan.txt` e devolve um traço (uma linha
    /// por passo). As engines reais abrem a janela, bloqueiam até ela ser fechada e
    /// devolvem um traço vazio; o simulador devolve o traço completo da sessão.
    pub trait WaylandRuntime {
        fn engine() -> WaylandEngine;

        /// `true` se a engine fala de verdade com o compositor e com a GPU.
        fn is_real() -> bool;

        fn run(spec: &WindowSpec) -> Result<Vec<String>, Box<dyn std::error::Error>>;
    }

    /// Resultado da sondagem do sistema. `None` = ferramenta ausente ou com erro.
    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Environment {
        pub arch: String,
        pub rustc: Option<String>,
        pub cargo: Option<String>,
        pub rustup: Option<String>,
    }

    impl Environment {
        pub fn has_rust_toolchain(&self) -> bool {
            self.rustc.is_some() && self.rustup.is_some()
        }
    }

    /// Roda `programa args...` e devolve o stdout sem espaços nas pontas.
    /// Programa ausente ou código de saída != 0 -> `None` (nunca dá pânico).
    fn probe(program: &str, args: &[&str]) -> Option<String> {
        let output = Command::new(program).args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// 🦀 Consulta `uname -m`, `rustc`, `cargo` e `rustup`.
    pub fn detect_environment() -> Environment {
        Environment {
            arch: probe("uname", &["-m"]).unwrap_or_else(|| std::env::consts::ARCH.to_string()),
            rustc: probe("rustc", &["--version"]),
            cargo: probe("cargo", &["--version"]),
            rustup: probe("rustup", &["--version"]),
        }
    }

    /// Escolhe a engine mais completa que o ambiente suporta (só `x86_64`).
    pub fn select_engine(env: &Environment) -> Option<WaylandEngine> {
        if env.arch != "x86_64" {
            return None;
        }
        Some(if env.has_rust_toolchain() {
            if env.cargo.is_some() {
                WaylandEngine::Trumpet
            } else {
                WaylandEngine::Violin
            }
        } else {
            WaylandEngine::Guitar
        })
    }

    pub fn select_engine_for_host() -> Option<WaylandEngine> {
        select_engine(&detect_environment())
    }
}

// ############################################################################
// 🔌 Wayland: localização do socket do compositor
// ############################################################################

/// Segue a regra da libwayland: `WAYLAND_DISPLAY` absoluto é usado como está;
/// relativo (ou ausente -> `wayland-0`) é procurado em `$XDG_RUNTIME_DIR`.
/// Como conveniência, `/run/user/<uid>` entra como alternativa.
pub mod wayland_env {
    use std::path::PathBuf;

    pub const DEFAULT_DISPLAY: &str = "wayland-0";

    fn current_uid() -> Option<u32> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find(|line| line.starts_with("Uid:"))?;
        line.split_whitespace().nth(1)?.parse().ok()
    }

    /// Caminhos possíveis do socket, do mais para o menos provável. Nunca é vazio.
    pub fn candidate_sockets(display: Option<&str>) -> Vec<PathBuf> {
        let name = match display.map(str::trim) {
            Some(name) if !name.is_empty() => name,
            _ => DEFAULT_DISPLAY,
        };

        let direct = PathBuf::from(name);
        if direct.is_absolute() {
            return vec![direct];
        }

        let mut out: Vec<PathBuf> = Vec::new();
        if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()) {
            out.push(PathBuf::from(dir).join(name));
        }
        if let Some(uid) = current_uid() {
            let fallback = PathBuf::from(format!("/run/user/{uid}")).join(name);
            if !out.contains(&fallback) {
                out.push(fallback);
            }
        }
        if out.is_empty() {
            out.push(direct);
        }
        out
    }

    /// Primeiro candidato que existe no disco, a partir de `WAYLAND_DISPLAY`.
    pub fn find_socket() -> Option<PathBuf> {
        let display = std::env::var("WAYLAND_DISPLAY").ok();
        candidate_sockets(display.as_deref())
            .into_iter()
            .find(|path| path.exists())
    }

    /// Nome usado pelas engines (Trumpet, Violin e Guitar). Igual a [`find_socket`].
    pub fn detect_socket() -> Option<PathBuf> {
        find_socket()
    }
}

// ############################################################################
// 🌊 Wayland: comandos, superfície e ponte Wayland/Vulkan
// ############################################################################
//
// O PandaVulkan só traduz as linguagens para comandos Vulkan. Quais comandos Wayland
// acompanham cada propriedade CSS é assunto do Hambster e das engines.

pub mod hambster_wayland {
    use panda_vulkan::lion_dancing::{CssProperty, VulkanCommand};

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub enum WaylandCommand {
        #[default]
        CreateSurface,
        ResizeSurface,
        ConfigureSurface,
        PresentFrame,
        Flush,
        BindRenderer,
    }

    impl WaylandCommand {
        pub fn as_str(self) -> &'static str {
            match self {
                Self::CreateSurface => "create_surface",
                Self::ResizeSurface => "resize_surface",
                Self::ConfigureSurface => "configure_surface",
                Self::PresentFrame => "present_frame",
                Self::Flush => "flush",
                Self::BindRenderer => "bind_renderer",
            }
        }
    }

    /// Comando Wayland que acompanha a propriedade CSS (`None` se ela só mexe no Vulkan).
    pub fn wayland_para(property: CssProperty) -> Option<WaylandCommand> {
        match property {
            CssProperty::Display => Some(WaylandCommand::PresentFrame),
            CssProperty::Position => Some(WaylandCommand::ConfigureSurface),
            CssProperty::Background => Some(WaylandCommand::BindRenderer),
            CssProperty::Visibility => Some(WaylandCommand::Flush),
            _ => None,
        }
    }

    #[derive(Debug, Default, Clone, PartialEq)]
    pub struct WaylandSurface {
        pub name: String,
        pub width: u32,
        pub height: u32,
        pub scale: f32,
        pub ready: bool,
    }

    impl WaylandSurface {
        pub fn new(name: impl Into<String>, width: u32, height: u32, scale: f32) -> Self {
            Self {
                name: name.into(),
                width,
                height,
                scale,
                ready: true,
            }
        }
    }

    #[derive(Debug, Default, Clone, PartialEq)]
    pub struct WaylandVulkanBridge {
        pub surface: WaylandSurface,
        pub wayland_commands: Vec<WaylandCommand>,
        pub vulkan_commands: Vec<VulkanCommand>,
    }

    impl WaylandVulkanBridge {
        pub fn new(surface: WaylandSurface) -> Self {
            Self {
                surface,
                wayland_commands: Vec::new(),
                vulkan_commands: Vec::new(),
            }
        }

        pub fn add_wayland_command(&mut self, command: WaylandCommand) {
            self.wayland_commands.push(command);
        }

        pub fn add_vulkan_command(&mut self, command: VulkanCommand) {
            self.vulkan_commands.push(command);
        }

        pub fn configure_surface(&mut self, width: u32, height: u32, scale: f32) {
            self.surface.width = width;
            self.surface.height = height;
            self.surface.scale = scale;
            self.add_wayland_command(WaylandCommand::ConfigureSurface);
            self.add_vulkan_command(VulkanCommand::SetRenderArea);
        }

        pub fn present_frame(&mut self) {
            self.add_wayland_command(WaylandCommand::PresentFrame);
            self.add_vulkan_command(VulkanCommand::PresentSurface);
        }
    }

    pub const WAYLAND_VULKAN_SEQUENCE: &[(&str, &str)] = &[
        ("create_surface", "bind_pipeline"),
        ("configure_surface", "set_render_area"),
        ("present_frame", "present_surface"),
        ("flush", "draw_frame"),
    ];
}

// ############################################################################
//              [ 🐹 MODEL - Wayland - Hambster ]
// ############################################################################

pub mod scene {
    define_activatable!(SceneTag);

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Widget {
        pub name: String,
        pub kind: String,
        pub width: u32,
        pub height: u32,
        pub style: std::collections::BTreeMap<String, String>,
        pub events: Vec<String>,
    }

    impl Widget {
        pub fn new(name: impl Into<String>, kind: impl Into<String>) -> Self {
            Self {
                name: name.into(),
                kind: kind.into(),
                width: 0,
                height: 0,
                style: std::collections::BTreeMap::new(),
                events: Vec::new(),
            }
        }

        pub fn with_size(mut self, width: u32, height: u32) -> Self {
            self.width = width;
            self.height = height;
            self
        }

        pub fn with_style(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
            self.style.insert(key.into(), value.into());
            self
        }

        pub fn with_event(mut self, event: impl Into<String>) -> Self {
            self.events.push(event.into());
            self
        }
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Scene {
        pub name: String,
        pub width: u32,
        pub height: u32,
        pub widgets: Vec<Widget>,
    }

    impl Scene {
        pub fn new(name: impl Into<String>) -> Self {
            Self {
                name: name.into(),
                width: 1280,
                height: 720,
                widgets: Vec::new(),
            }
        }

        pub fn with_size(mut self, width: u32, height: u32) -> Self {
            self.width = width;
            self.height = height;
            self
        }

        pub fn add_widget(&mut self, widget: Widget) {
            self.widgets.push(widget);
        }

        pub fn with_widget(mut self, widget: Widget) -> Self {
            self.add_widget(widget);
            self
        }

        pub fn layout(&self) -> Vec<String> {
            self.widgets
                .iter()
                .map(|widget| format!("{}:{} {}x{}", widget.kind, widget.name, widget.width, widget.height))
                .collect()
        }

        pub fn render_frame(&self) -> Vec<String> {
            let mut out = vec![format!("scene:{} {}x{}", self.name, self.width, self.height)];
            for widget in &self.widgets {
                out.push(format!(
                    "widget:{}:{} {}x{}",
                    widget.kind, widget.name, widget.width, widget.height
                ));
            }
            out
        }
    }

    pub type Window = Widget;
    pub type Button = Widget;

    pub fn build_scene_runtime(name: &str, width: u32, height: u32) -> Scene {
        let mut scene = Scene::new(name).with_size(width, height);
        scene.add_widget(Widget::new("app", "window").with_size(width, height));
        scene
    }
}

// ############################################################################
// 📚 Módulos-marcadores das etapas da arquitetura (ainda sem implementação)
// ############################################################################
// Nomes alterados para evitar sombrear `core` e `io`: `core_system`, `io_system`.

pub mod engine { define_activatable!(Engine); }
pub mod source_files { define_activatable!(MarkupSource); define_activatable!(VulkanOutput); }
pub mod parser { define_activatable!(Parser); }
pub mod compiler { define_activatable!(Compiler); }
pub mod vulkan { define_activatable!(VulkanBridge); }
pub mod ast { define_activatable!(Ast); }
pub mod tokens { define_activatable!(Tokens); }
pub mod runtime { define_activatable!(Runtime); }
pub mod render { define_activatable!(Render); }
pub mod io_system { define_activatable!(Io); }
pub mod core_system { define_activatable!(Core); }
pub mod entity { define_activatable!(Entity); }
pub mod mesh { define_activatable!(Mesh); }
pub mod material { define_activatable!(Material); }
pub mod camera { define_activatable!(Camera); }
pub mod pipeline { define_activatable!(Pipeline); }
pub mod resources { define_activatable!(Resources); }
pub mod command_buffer { define_activatable!(CommandBuffer); }
pub mod device { define_activatable!(Device); }
pub mod swapchain { define_activatable!(Swapchain); }
pub mod queue { define_activatable!(Queue); }
pub mod surface { define_activatable!(Surface); }
pub mod window { define_activatable!(Window); }
pub mod renderer { define_activatable!(Renderer); }
pub mod token_stage { define_activatable!(TokenStage); }
pub mod ast_stage { define_activatable!(AstStage); }
pub mod compile_stage { define_activatable!(CompileStage); }
pub mod vulkan_stage { define_activatable!(VulkanStage); }
pub mod parser_stage { define_activatable!(ParserStage); }
pub mod optimizer_stage { define_activatable!(OptimizerStage); }
pub mod generator_stage { define_activatable!(GeneratorStage); }
pub mod output_stage { define_activatable!(OutputStage); }

// ############################################################################
// 💿 Marshalling
// ############################################################################

pub mod marshalling {
    use super::Activatable;

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Source {
        pub name: String,
        pub kind: String,
        pub content: String,
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Output {
        pub name: String,
        pub kind: String,
        pub content: String,
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct SourceMarshal {
        pub items: Vec<Source>,
    }

    impl SourceMarshal {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn push(&mut self, item: Source) {
            self.items.push(item);
        }

        pub fn len(&self) -> usize {
            self.items.len()
        }

        pub fn is_empty(&self) -> bool {
            self.items.is_empty()
        }
    }

    impl Activatable for SourceMarshal {
        fn is_active() -> bool {
            true
        }
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct OutputMarshal {
        pub items: Vec<Output>,
    }

    impl OutputMarshal {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn push(&mut self, item: Output) {
            self.items.push(item);
        }

        pub fn len(&self) -> usize {
            self.items.len()
        }

        pub fn is_empty(&self) -> bool {
            self.items.is_empty()
        }
    }

    impl Activatable for OutputMarshal {
        fn is_active() -> bool {
            true
        }
    }
}

pub mod source_marshalling {
    use super::Activatable;

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct SourceToVulkan {
        pub source_name: String,
        pub target_name: String,
        pub payload: String,
    }

    impl SourceToVulkan {
        pub fn new(
            source_name: impl Into<String>,
            target_name: impl Into<String>,
            payload: impl Into<String>,
        ) -> Self {
            Self {
                source_name: source_name.into(),
                target_name: target_name.into(),
                payload: payload.into(),
            }
        }
    }

    impl Activatable for SourceToVulkan {
        fn is_active() -> bool {
            true
        }
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct OutputFromVulkan {
        pub output_name: String,
        pub generated_by: String,
        pub payload: String,
    }

    impl OutputFromVulkan {
        pub fn new(
            output_name: impl Into<String>,
            generated_by: impl Into<String>,
            payload: impl Into<String>,
        ) -> Self {
            Self {
                output_name: output_name.into(),
                generated_by: generated_by.into(),
                payload: payload.into(),
            }
        }
    }

    impl Activatable for OutputFromVulkan {
        fn is_active() -> bool {
            true
        }
    }
}

// ############################################################################
// 🖥️  Tela: xrandr, formato (desktop/celular) e configuracoes.txt
// ############################################################################
//
// Notas do projeto (tela inicial):
//   * ler o tamanho da tela com `xrandr` e adaptar a janela; guardar o resultado
//     num arquivo `configuracoes.txt` (numa variável do documento);
//   * largura > altura -> desktop; senão -> celular;
//   * todo programa começa com dois botões: [ iniciar programa ] e [ configurações ];
//   * configurações: tamanho da janela, resolução, processador (padrão), núcleos
//     (padrão), GPU e renderizador: vulkan | rust | c | opengl.
//
// Hoje só o renderizador `vulkan` (engines reais) e `rust` (simulador Guitar) existem;
// `c` e `opengl` são aceitos na configuração, mas caem em `vulkan` com um aviso.

pub mod hambster_tela {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    pub const ARQUIVO_CONFIG: &str = "configuracoes.txt";
    pub const RENDERIZADORES: [&str; 4] = ["vulkan", "rust", "c", "opengl"];

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Formato {
        Desktop,
        Celular,
    }

    impl Formato {
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Desktop => "desktop",
                Self::Celular => "celular",
            }
        }
    }

    /// Largura > altura -> desktop; senão -> celular.
    pub fn classificar(largura: u32, altura: u32) -> Formato {
        if largura > altura {
            Formato::Desktop
        } else {
            Formato::Celular
        }
    }

    /// Lê `current <largura> x <altura>` da primeira linha do `xrandr --current`.
    pub fn parse_xrandr(saida: &str) -> Option<(u32, u32)> {
        let depois = saida.split("current ").nth(1)?;
        let mut numeros = depois
            .split(|c: char| !c.is_ascii_digit())
            .filter(|parte| !parte.is_empty());
        let largura: u32 = numeros.next()?.parse().ok()?;
        let altura: u32 = numeros.next()?.parse().ok()?;
        Some((largura, altura))
    }

    /// Tamanho da tela segundo o `xrandr` (`None` se o programa não existir ou falhar).
    pub fn ler_tela() -> Option<(u32, u32)> {
        let saida = Command::new("xrandr").arg("--current").output().ok()?;
        if !saida.status.success() {
            return None;
        }
        parse_xrandr(&String::from_utf8_lossy(&saida.stdout))
    }

    /// Desktop: no máximo 1280x720. Celular: a tela inteira.
    pub fn ajustar_janela(tela: (u32, u32), formato: Formato) -> (u32, u32) {
        match formato {
            Formato::Desktop => (tela.0.min(1280), tela.1.min(720)),
            Formato::Celular => tela,
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Configuracoes {
        pub valores: BTreeMap<String, String>,
    }

    impl Configuracoes {
        pub fn padrao(tela: Option<(u32, u32)>) -> Self {
            let (formato, janela, texto_tela) = match tela {
                Some((largura, altura)) => {
                    let formato = classificar(largura, altura);
                    (
                        formato,
                        ajustar_janela((largura, altura), formato),
                        format!("{largura}x{altura}"),
                    )
                }
                None => (Formato::Desktop, (1280, 720), "desconhecida".to_string()),
            };

            let mut valores = BTreeMap::new();
            valores.insert("formato".to_string(), formato.as_str().to_string());
            valores.insert("tela".to_string(), texto_tela);
            valores.insert("janela_largura".to_string(), janela.0.to_string());
            valores.insert("janela_altura".to_string(), janela.1.to_string());
            valores.insert("processador".to_string(), "padrao".to_string());
            valores.insert("nucleos".to_string(), "padrao".to_string());
            valores.insert("gpu".to_string(), "padrao".to_string());
            valores.insert("renderizador".to_string(), "vulkan".to_string());
            Self { valores }
        }

        pub fn obter(&self, chave: &str) -> Option<&str> {
            self.valores.get(chave).map(|valor| valor.as_str())
        }

        pub fn definir(&mut self, chave: &str, valor: &str) -> Result<(), String> {
            let valor = valor.trim();
            let valido = match chave {
                "renderizador" => RENDERIZADORES.contains(&valor),
                "janela_largura" | "janela_altura" => valor.parse::<u32>().map(|n| n > 0).unwrap_or(false),
                "formato" | "tela" => {
                    return Err(format!("`{chave}` vem do xrandr e não pode ser alterado"));
                }
                _ => !valor.is_empty(),
            };
            if !valido {
                return Err(format!("valor inválido para `{chave}`: `{valor}`"));
            }
            self.valores.insert(chave.to_string(), valor.to_string());
            Ok(())
        }

        pub fn janela(&self) -> Option<(u32, u32)> {
            let largura = self.obter("janela_largura")?.parse().ok()?;
            let altura = self.obter("janela_altura")?.parse().ok()?;
            Some((largura, altura))
        }

        pub fn para_texto(&self) -> String {
            let mut texto = String::from("# configuracoes.txt (Hambster_Window)\n");
            for (chave, valor) in &self.valores {
                texto.push_str(&format!("{chave}={valor}\n"));
            }
            texto
        }

        /// Pares `chave=valor`; linhas vazias e iniciadas por `#` são ignoradas.
        pub fn de_texto(texto: &str) -> Self {
            let mut valores = BTreeMap::new();
            for linha in texto.lines() {
                let linha = linha.trim();
                if linha.is_empty() || linha.starts_with('#') {
                    continue;
                }
                if let Some((chave, valor)) = linha.split_once('=') {
                    valores.insert(chave.trim().to_string(), valor.trim().to_string());
                }
            }
            Self { valores }
        }

        /// Lê o arquivo sobre os valores padrão; se não existir, grava os padrões.
        pub fn ler_ou_criar(caminho: &Path, tela: Option<(u32, u32)>) -> Self {
            let mut config = Self::padrao(tela);
            match fs::read_to_string(caminho) {
                Ok(texto) => {
                    for (chave, valor) in Self::de_texto(&texto).valores {
                        if config.valores.contains_key(&chave) {
                            // `formato` e `tela` continuam vindo do xrandr; valores inválidos são ignorados
                            let _ = config.definir(&chave, &valor);
                        }
                    }
                }
                Err(_) => {
                    let _ = config.gravar(caminho);
                }
            }
            config
        }

        pub fn gravar(&self, caminho: &Path) -> Result<(), String> {
            fs::write(caminho, self.para_texto())
                .map_err(|erro| format!("não consegui gravar '{}': {erro}", caminho.display()))
        }
    }
}

// ############################################################################
// 🐭🎩 MouseHat : Interface principal gráfica : estrutura fundamental do programa gráfico
// ############################################################################
//
// Anotações do projeto, agora como regras:
//   * Esc Esc (dois Esc seguidos) abre, na própria interface gráfica, os botões
//     [ iniciar programa ] e [ configurações ], para apertar e configurar. Outro Esc Esc fecha.
//   * As configurações ainda NÃO estão disponíveis: tudo é padrão (a tela só mostra os valores).
//   * Minimizar, maximizar (ou restaurar) e fechar ficam no canto superior direito, como na
//     maioria dos sistemas Linux, nesta ordem, com o fechar na ponta direita.
//   * Cada botão clicado gera o código Vulkan dele (Laser_Owl -> instruções) com as coordenadas
//     atuais. As coordenadas se atualizam quando a janela muda de tamanho (maximizar, restaurar).
//
// Limite atual: as engines ainda não enviam Esc nem cliques do mouse. Por isso o simulador em
// terminal (`--mousehat` e `--mousehat-demo`) faz o papel delas. Quando as engines enviarem
// os eventos, basta chamar `Interface::esc(agora)` e `Interface::clique(x, y)`.

pub mod mousehat {
    use super::hambster_tela::Configuracoes;
    use super::scene::{Scene, Widget};
    use panda_vulkan::laser_owl_markup;
    use std::time::{Duration, Instant};

    pub const TAMANHO_CONTROLE: u32 = 32;
    pub const ESPACO_CONTROLES: u32 = 4;
    pub const MARGEM_CONTROLES: u32 = 4;
    /// Dois Esc dentro deste intervalo contam como "Esc Esc".
    pub const INTERVALO_ESC_ESC: Duration = Duration::from_millis(600);
    /// Falso por enquanto: tudo é padrão e a tela de configurações só mostra os valores.
    pub const CONFIGURACOES_DISPONIVEIS: bool = false;
    pub const AVISO_CONFIGURACOES: &str = "As configurações ainda não estão disponíveis: tudo é padrão.";

    /// Comandos do simulador usados por `--mousehat-demo`.
    pub const ROTEIRO_DEMO: [&str; 9] = [
        "esc esc",
        "botao configuracoes",
        "botao voltar",
        "botao iniciar",
        "esc esc",
        "botao maximizar",
        "botao restaurar",
        "botao minimizar",
        "botao fechar",
    ];

    // ------------------------------------------------------------------------
    // Geometria e botões
    // ------------------------------------------------------------------------

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Retangulo {
        pub x: u32,
        pub y: u32,
        pub largura: u32,
        pub altura: u32,
    }

    impl Retangulo {
        pub fn contem(&self, px: u32, py: u32) -> bool {
            px >= self.x && px < self.x + self.largura && py >= self.y && py < self.y + self.altura
        }

        pub fn centro(&self) -> (u32, u32) {
            (self.x + self.largura / 2, self.y + self.altura / 2)
        }
    }

    /// Um botão da interface: nome, rótulo, onde fica (coordenadas) e o evento que ele gera.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Elemento {
        pub nome: String,
        pub rotulo: String,
        pub area: Retangulo,
        pub evento: String,
    }

    impl Elemento {
        fn novo(nome: &str, rotulo: &str, area: Retangulo) -> Self {
            Self {
                nome: nome.to_string(),
                rotulo: rotulo.to_string(),
                area,
                evento: format!("click:{nome}"),
            }
        }
    }

    /// Minimizar, maximizar (ou restaurar) e fechar, no canto superior direito, nesta ordem
    /// da esquerda para a direita (como na maioria dos sistemas Linux). Com a janela
    /// `maximizada`, o do meio vira "restaurar".
    pub fn controles_da_janela(largura: u32, maximizada: bool) -> Vec<Elemento> {
        let tamanho = TAMANHO_CONTROLE;
        let passo = tamanho + ESPACO_CONTROLES;
        let fechar_x = largura.saturating_sub(MARGEM_CONTROLES + tamanho);
        let area = |x: u32| Retangulo {
            x,
            y: MARGEM_CONTROLES,
            largura: tamanho,
            altura: tamanho,
        };
        let (nome_do_meio, rotulo_do_meio) = if maximizada { ("restaurar", "❐") } else { ("maximizar", "□") };

        vec![
            Elemento::novo("minimizar", "–", area(fechar_x.saturating_sub(2 * passo))),
            Elemento::novo(nome_do_meio, rotulo_do_meio, area(fechar_x.saturating_sub(passo))),
            Elemento::novo("fechar", "✕", area(fechar_x)),
        ]
    }

    /// Os dois botões do menu, centralizados: [ iniciar programa ] e [ configurações ].
    pub fn botoes_do_menu(largura: u32, altura: u32) -> Vec<Elemento> {
        let largura_botao = (largura / 2).max(1);
        let altura_botao = (altura / 8).max(1);
        let x = largura.saturating_sub(largura_botao) / 2;
        let y = altura / 3;
        let folga = (altura / 32).max(1);
        let area = |y: u32| Retangulo {
            x,
            y,
            largura: largura_botao,
            altura: altura_botao,
        };

        vec![
            Elemento::novo("iniciar", "iniciar programa", area(y)),
            Elemento::novo("configuracoes", "configurações", area(y + altura_botao + folga)),
        ]
    }

    /// O botão [ voltar ] da tela de configurações, embaixo no centro.
    pub fn botao_voltar(largura: u32, altura: u32) -> Elemento {
        let largura_botao = (largura / 4).max(1);
        let altura_botao = (altura / 12).max(1);
        Elemento::novo(
            "voltar",
            "voltar",
            Retangulo {
                x: largura.saturating_sub(largura_botao) / 2,
                y: altura.saturating_sub(altura_botao + altura / 16),
                largura: largura_botao,
                altura: altura_botao,
            },
        )
    }

    // ------------------------------------------------------------------------
    // Código Vulkan do botão
    // ------------------------------------------------------------------------

    /// Código Vulkan (instruções do `vulkan.txt`) de um botão, com as coordenadas dele:
    /// monta um Laser_Owl com a janela e o botão (`position: x y largura altura`) e compila.
    pub fn codigo_vulkan_do_botao(elemento: &Elemento, janela: (u32, u32)) -> Result<Vec<String>, String> {
        let fonte = format!(
            "@title MouseHat\n\nwindow janela {{\n    width: {}px;\n    height: {}px;\n\n    button {} {{\n        width: {}px;\n        height: {}px;\n        position: {}px {}px {}px {}px;\n    }}\n}}\n",
            janela.0,
            janela.1,
            elemento.nome,
            elemento.area.largura,
            elemento.area.altura,
            elemento.area.x,
            elemento.area.y,
            elemento.area.largura,
            elemento.area.altura,
        );

        let doc = laser_owl_markup::compile(&fonte).map_err(|erros| erros.join("; "))?;
        let no = doc
            .nodes
            .iter()
            .find(|bloco| bloco.tag == "button")
            .ok_or("o botão não apareceu no documento")?;

        let mut linhas = vec![format!(
            "node {} {} {}",
            no.id,
            no.tag,
            no.parent.as_deref().unwrap_or("-")
        )];
        for item in &no.instructions {
            linhas.push(format!("  {} {} {}", item.command, item.target, item.value));
        }
        Ok(linhas)
    }

    // ------------------------------------------------------------------------
    // Esc Esc
    // ------------------------------------------------------------------------

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct DuploEsc {
        ultimo: Option<Instant>,
    }

    impl DuploEsc {
        /// Registra um Esc em `agora`. Devolve `true` no SEGUNDO Esc, se veio dentro de
        /// `INTERVALO_ESC_ESC` do primeiro. Esc isolados (mais espaçados) não valem.
        pub fn pressionar(&mut self, agora: Instant) -> bool {
            match self.ultimo {
                Some(antes) if agora.saturating_duration_since(antes) <= INTERVALO_ESC_ESC => {
                    self.ultimo = None;
                    true
                }
                _ => {
                    self.ultimo = Some(agora);
                    false
                }
            }
        }
    }

    // ------------------------------------------------------------------------
    // A interface
    // ------------------------------------------------------------------------

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Tela {
        /// Só o aplicativo (e os botões da janela).
        Aplicativo,
        /// Esc Esc: [ iniciar programa ] e [ configurações ].
        Menu,
        /// Configurações: ainda indisponíveis, tudo padrão.
        Configuracoes,
    }

    /// O que um Esc Esc ou um clique pede para quem usa a interface (a engine, o Hambster).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Saida {
        Minimizar,
        Maximizar,
        Restaurar,
        Fechar,
        Iniciar,
        AbriuConfiguracoes,
        Voltou,
        MenuAberto,
        MenuFechado,
    }

    #[derive(Debug, Clone)]
    pub struct Interface {
        pub tela: Tela,
        pub largura: u32,
        pub altura: u32,
        pub maximizada: bool,
        restaurada: (u32, u32),
        tela_cheia: (u32, u32),
        esc: DuploEsc,
        config: Configuracoes,
        /// Código Vulkan do último botão clicado, já com as coordenadas atuais.
        pub codigo_vulkan: Vec<String>,
    }

    impl Interface {
        /// `janela`: tamanho inicial; `tela_cheia`: tamanho ao maximizar (a tela do xrandr).
        pub fn novo(janela: (u32, u32), tela_cheia: (u32, u32), config: Configuracoes) -> Self {
            Self {
                tela: Tela::Aplicativo,
                largura: janela.0.max(1),
                altura: janela.1.max(1),
                maximizada: false,
                restaurada: janela,
                tela_cheia,
                esc: DuploEsc::default(),
                config,
                codigo_vulkan: Vec::new(),
            }
        }

        /// Todos os botões da tela atual, com as coordenadas. Os da janela vêm primeiro:
        /// se algo se sobrepõe, o clique vai para eles.
        pub fn elementos(&self) -> Vec<Elemento> {
            let mut itens = controles_da_janela(self.largura, self.maximizada);
            match self.tela {
                Tela::Aplicativo => {}
                Tela::Menu => itens.extend(botoes_do_menu(self.largura, self.altura)),
                Tela::Configuracoes => itens.push(botao_voltar(self.largura, self.altura)),
            }
            itens
        }

        pub fn elemento(&self, nome: &str) -> Option<Elemento> {
            self.elementos().into_iter().find(|elemento| elemento.nome == nome)
        }

        pub fn elemento_em(&self, x: u32, y: u32) -> Option<Elemento> {
            self.elementos().into_iter().find(|elemento| elemento.area.contem(x, y))
        }

        /// A tela atual como `Scene` (modelo de cena do Hambster).
        pub fn cena(&self) -> Scene {
            let nome = match self.tela {
                Tela::Aplicativo => "aplicativo",
                Tela::Menu => "menu",
                Tela::Configuracoes => "configuracoes",
            };
            let mut cena = Scene::new(nome).with_size(self.largura, self.altura);
            for elemento in self.elementos() {
                cena = cena.with_widget(
                    Widget::new(&elemento.nome, "button")
                        .with_size(elemento.area.largura, elemento.area.altura)
                        .with_event(&elemento.evento),
                );
            }
            cena
        }

        /// Opções da tela de configurações. Nenhuma está disponível: tudo é padrão.
        pub fn opcoes(&self) -> Vec<String> {
            self.config
                .valores
                .iter()
                .map(|(chave, valor)| format!("{chave} = {valor}   (indisponível)"))
                .collect()
        }

        pub fn zerar_esc(&mut self) {
            self.esc = DuploEsc::default();
        }

        /// Um Esc em `agora`. No segundo Esc seguido, abre o menu (ou fecha, se já estava aberto).
        pub fn esc(&mut self, agora: Instant) -> Option<Saida> {
            if !self.esc.pressionar(agora) {
                return None;
            }
            if self.tela == Tela::Aplicativo {
                self.tela = Tela::Menu;
                Some(Saida::MenuAberto)
            } else {
                self.tela = Tela::Aplicativo;
                Some(Saida::MenuFechado)
            }
        }

        /// Um clique em (x, y). Gera o código Vulkan do botão clicado (em `codigo_vulkan`),
        /// aplica a ação e, se o botão mudou de lugar, gera o código de novo com as coordenadas novas.
        pub fn clique(&mut self, x: u32, y: u32) -> Option<Saida> {
            let elemento = self.elemento_em(x, y)?;
            self.codigo_vulkan = self.codigo_de(&elemento);

            let saida = match elemento.nome.as_str() {
                "minimizar" => Saida::Minimizar,
                "maximizar" => {
                    self.restaurada = (self.largura, self.altura);
                    self.largura = self.tela_cheia.0.max(1);
                    self.altura = self.tela_cheia.1.max(1);
                    self.maximizada = true;
                    Saida::Maximizar
                }
                "restaurar" => {
                    self.largura = self.restaurada.0.max(1);
                    self.altura = self.restaurada.1.max(1);
                    self.maximizada = false;
                    Saida::Restaurar
                }
                "fechar" => Saida::Fechar,
                "iniciar" => {
                    self.tela = Tela::Aplicativo;
                    Saida::Iniciar
                }
                "configuracoes" => {
                    self.tela = Tela::Configuracoes;
                    Saida::AbriuConfiguracoes
                }
                "voltar" => {
                    self.tela = Tela::Menu;
                    Saida::Voltou
                }
                _ => return None,
            };

            // Depois da ação o botão pode ter ido para outro lugar (ou trocado de nome).
            let depois = match saida {
                Saida::Maximizar => "restaurar",
                Saida::Restaurar => "maximizar",
                _ => elemento.nome.as_str(),
            };
            if let Some(novo) = self.elemento(depois) {
                self.codigo_vulkan = self.codigo_de(&novo);
            }
            Some(saida)
        }

        /// A janela mudou de tamanho: os botões se reposicionam (o fechar acompanha a borda direita).
        pub fn redimensionar(&mut self, largura: u32, altura: u32) {
            self.largura = largura.max(1);
            self.altura = altura.max(1);
        }

        fn codigo_de(&self, elemento: &Elemento) -> Vec<String> {
            codigo_vulkan_do_botao(elemento, (self.largura, self.altura))
                .unwrap_or_else(|erro| vec![format!("erro: {erro}")])
        }
    }

    // ------------------------------------------------------------------------
    // Simulador em terminal (faz o papel das engines enquanto elas não enviam eventos)
    // ------------------------------------------------------------------------

    fn descrever_saida(saida: Saida) -> &'static str {
        match saida {
            Saida::Minimizar => "→ minimizar a janela",
            Saida::Maximizar => "→ maximizar (a janela ocupa a tela)",
            Saida::Restaurar => "→ restaurar o tamanho anterior",
            Saida::Fechar => "→ fechar a janela",
            Saida::Iniciar => "→ iniciar programa",
            Saida::AbriuConfiguracoes => "→ tela de configurações",
            Saida::Voltou => "→ voltou ao menu",
            Saida::MenuAberto => "→ Esc Esc: menu aberto",
            Saida::MenuFechado => "→ Esc Esc: menu fechado",
        }
    }

    /// Tela, janela, botões com coordenadas e o último código Vulkan, em linhas de texto.
    pub fn estado_em_texto(ui: &Interface) -> Vec<String> {
        let mut linhas = vec![format!(
            "tela: {:?}   janela: {}x{}{}",
            ui.tela,
            ui.largura,
            ui.altura,
            if ui.maximizada { " (maximizada)" } else { "" }
        )];

        for elemento in ui.elementos() {
            linhas.push(format!(
                "  [{}] {:<14} x={} y={}  {}x{}",
                elemento.rotulo, elemento.nome, elemento.area.x, elemento.area.y, elemento.area.largura, elemento.area.altura
            ));
        }

        if ui.tela == Tela::Configuracoes {
            linhas.push(format!("  {AVISO_CONFIGURACOES}"));
            for opcao in ui.opcoes() {
                linhas.push(format!("    {opcao}"));
            }
        }

        if !ui.codigo_vulkan.is_empty() {
            linhas.push("  código Vulkan do último botão:".to_string());
            for linha in &ui.codigo_vulkan {
                linhas.push(format!("    {linha}"));
            }
        }
        linhas
    }

    fn clicar_texto(ui: &mut Interface, x: &str, y: &str) -> String {
        match (x.parse::<u32>(), y.parse::<u32>()) {
            (Ok(px), Ok(py)) => match ui.clique(px, py) {
                Some(saida) => format!("clique em ({px},{py}): {}", descrever_saida(saida)),
                None => format!("clique em ({px},{py}): nenhum botão aqui"),
            },
            _ => format!("coordenadas inválidas: `{x} {y}` (use dois números)"),
        }
    }

    /// Executa um comando do simulador e devolve o texto a mostrar (resultado + estado):
    ///   `esc`            um Esc (no terminal, dois Esc seguidos são difíceis: use `esc esc`)
    ///   `esc esc`        Esc Esc: abre/fecha o menu
    ///   `clique X Y`     clique nas coordenadas (ou só `X Y`)
    ///   `botao NOME`     clique no centro do botão (ex.: `botao fechar`)
    ///   `tamanho L A`    a janela mudou de tamanho
    pub fn executar_comando(ui: &mut Interface, linha: &str, agora: Instant) -> Vec<String> {
        let partes: Vec<&str> = linha.split_whitespace().collect();
        let mut saida: Vec<String> = Vec::new();

        match partes.as_slice() {
            ["esc"] => match ui.esc(agora) {
                Some(resultado) => saida.push(descrever_saida(resultado).to_string()),
                None => saida.push(format!(
                    "Esc (1º): aperte Esc de novo em até {} ms (no terminal: `esc esc`)",
                    INTERVALO_ESC_ESC.as_millis()
                )),
            },
            ["esc", "esc"] => {
                ui.zerar_esc();
                let _ = ui.esc(agora);
                match ui.esc(agora + Duration::from_millis(1)) {
                    Some(resultado) => saida.push(descrever_saida(resultado).to_string()),
                    None => saida.push("Esc Esc não reconhecido".to_string()),
                }
            }
            ["clique", x, y] => saida.push(clicar_texto(ui, x, y)),
            [x, y] if x.parse::<u32>().is_ok() => saida.push(clicar_texto(ui, x, y)),
            ["botao", nome] => match ui.elemento(nome) {
                Some(elemento) => {
                    let (cx, cy) = elemento.area.centro();
                    saida.push(format!("botão `{nome}`: {}", clicar_texto(ui, &cx.to_string(), &cy.to_string())));
                }
                None => {
                    let nomes: Vec<String> = ui.elementos().into_iter().map(|e| e.nome).collect();
                    saida.push(format!("o botão `{nome}` não existe nesta tela (botões: {})", nomes.join(", ")));
                }
            },
            ["tamanho", largura, altura] => match (largura.parse::<u32>(), altura.parse::<u32>()) {
                (Ok(l), Ok(a)) => {
                    ui.redimensionar(l, a);
                    saida.push(format!("→ a janela agora tem {}x{}", ui.largura, ui.altura));
                }
                _ => saida.push("tamanho inválido (use `tamanho LARGURA ALTURA`)".to_string()),
            },
            _ => saida.push(format!(
                "comando desconhecido `{}`. Use: esc | esc esc | clique X Y | botao NOME | tamanho L A | sair",
                linha.trim()
            )),
        }

        saida.extend(estado_em_texto(ui));
        saida
    }

    /// Roda o simulador: o roteiro pronto (`demo`) ou comandos lidos de `ler` até `sair`
    /// (ou até 3 linhas vazias seguidas, que é o fim da entrada).
    pub fn rodar_simulador(
        config: &Configuracoes,
        janela: (u32, u32),
        tela_cheia: (u32, u32),
        demo: bool,
        ler: &mut dyn FnMut(&str) -> String,
    ) {
        let mut ui = Interface::novo(janela, tela_cheia, config.clone());
        println!("🐭🎩 MouseHat (simulador). Comandos: esc | esc esc | clique X Y | botao NOME | tamanho L A | sair");
        for linha in estado_em_texto(&ui) {
            println!("{linha}");
        }

        if demo {
            for comando in ROTEIRO_DEMO {
                println!("\nmousehat> {comando}");
                for linha in executar_comando(&mut ui, comando, Instant::now()) {
                    println!("{linha}");
                }
            }
            return;
        }

        let mut vazias = 0;
        loop {
            let linha = ler("\nmousehat> ");
            if linha.is_empty() {
                vazias += 1;
                if vazias >= 3 {
                    break;
                }
                continue;
            }
            vazias = 0;
            if linha == "sair" {
                break;
            }
            for saida in executar_comando(&mut ui, &linha, Instant::now()) {
                println!("{saida}");
            }
        }
    }
}

// ############################################################################
// 🔘 Menu no terminal (reserva, usa os mesmos botões do MouseHat)
// ############################################################################

pub mod hambster_menu {
    use super::hambster_tela::Configuracoes;
    use super::scene::{Scene, Widget};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Acao {
        Iniciar,
        Configurar,
        Sair,
    }

    /// Modelo da tela inicial: dois botões, [ iniciar programa ] e [ configurações ]
    /// (os mesmos do menu do MouseHat, que abre com Esc Esc).
    pub fn tela_inicial(largura: u32, altura: u32) -> Scene {
        let mut cena = Scene::new("tela_inicial").with_size(largura, altura);
        for elemento in super::mousehat::botoes_do_menu(largura, altura) {
            cena = cena.with_widget(
                Widget::new(&elemento.nome, "button")
                    .with_size(elemento.area.largura, elemento.area.altura)
                    .with_event(&elemento.evento),
            );
        }
        cena
    }

    pub fn acao_do_botao(evento: &str) -> Option<Acao> {
        match evento {
            "click:iniciar" => Some(Acao::Iniciar),
            "click:configuracoes" => Some(Acao::Configurar),
            _ => None,
        }
    }

    pub fn acao_da_resposta(resposta: &str) -> Option<Acao> {
        match resposta.trim().to_lowercase().as_str() {
            "1" | "iniciar" => Some(Acao::Iniciar),
            "2" | "configuracoes" | "configurações" => Some(Acao::Configurar),
            "0" | "sair" => Some(Acao::Sair),
            _ => None,
        }
    }

    fn rotulo(nome: &str) -> &str {
        match nome {
            "iniciar" => "iniciar programa",
            "configuracoes" => "configurações",
            outro => outro,
        }
    }
    
    pub fn escolher(cena: &Scene, ler: &mut dyn FnMut(&str) -> String) -> Acao {
        println!("\n🐹 Hambster_Window");
        for (indice, widget) in cena.widgets.iter().enumerate() {
            println!("  [{}] {}", indice + 1, rotulo(&widget.name));
        }
        println!("  [0] sair");

        for _ in 0..5 {
            let resposta = ler("Escolha: ");
            if let Some(acao) = acao_da_resposta(&resposta) {
                return acao;
            }
            println!("opção inválida.");
        }
        Acao::Sair
    }

    /// As configurações ainda não estão disponíveis: mostra os valores (todos padrão) e não pergunta nada.
    pub fn configurar(config: &Configuracoes) {
        println!("\n⚙️  Configurações");
        println!("{}", super::mousehat::AVISO_CONFIGURACOES);
        for (chave, valor) in &config.valores {
            println!("  {chave} = {valor}   (padrão)");
        }
    }
}

// ############################################################################
// 📂 Arquivos: FrontEnd_Vulkan.txt + FrontEnd_Wayland.txt + Style.txt + shaders + BackEnD.bin + Extras.bin + Basic.bin
// ############################################################################

pub mod hambster_arquivos {
    use super::hambster_spirv::{self, Shader};
    use super::hambster_wayland_txt::WaylandDoc;
    use panda_vulkan::vulkan_txt::VulkanDoc;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// Nome antigo do FrontEnd (ainda aceito, com um aviso).
    pub const FRONTEND: &str = "FrontEnd.txt";
    /// Instruções de renderização Vulkan (Laser_Owl).
    pub const FRONTEND_VULKAN: &str = "FrontEnd_Vulkan.txt";
    /// Instruções Wayland (superfície, renderizador, apresentação do quadro).
    pub const FRONTEND_WAYLAND: &str = "FrontEnd_Wayland.txt";
    /// Binário com funções básicas. Mesmo protocolo do BackEnD.bin.
    pub const BASIC: &str = "Basic.bin";
    pub const STYLE: &str = "Style.txt";
    pub const BACKEND: &str = "BackEnD.bin";
    pub const EXTRAS: &str = "Extras.bin";
    /// Binário que declara a struct `Filebox` (uso futuro). Mesmo protocolo do BackEnD.bin.
    pub const EAGLEHEART: &str = "EagleHeart.bin";

    #[derive(Debug, Clone)]
    pub struct Pacote {
        /// FrontEnd_Vulkan.txt (Laser_Owl) com o Style.txt (Lion_Dancing) aplicado por cima.
        pub documento: VulkanDoc,
        pub backend: Option<PathBuf>,
        pub extras: Option<PathBuf>,
        pub eagleheart: Option<PathBuf>,
        pub basic: Option<PathBuf>,
        /// FrontEnd_Wayland.txt, se existir e estiver certo.
        pub wayland: Option<WaylandDoc>,
        /// shaders/ghost.SPIR-V, se existir e estiver certo.
        pub shader: Option<Shader>,
        pub avisos: Vec<String>,
    }

    /// Raiz `VulkanFox/`: onde o executável está (o `windows.bin` fica dentro de `VulkanFox/`),
    /// se houver `Libraries/` ao lado dele; senão `<pasta atual>/VulkanFox`, se houver `Libraries/`.
    pub fn raiz_vulkanfox(pasta_do_executavel: Option<&Path>, atual: &Path) -> Option<PathBuf> {
        if let Some(pasta) = pasta_do_executavel {
            if pasta.join("Libraries").is_dir() {
                return Some(pasta.to_path_buf());
            }
        }
        let candidata = atual.join("VulkanFox");
        if candidata.join("Libraries").is_dir() {
            return Some(candidata);
        }
        None
    }

    /// `VulkanFox/Libraries`: de onde o windows.bin carrega FrontEnd, Style, BackEnd, Extras e EagleHeart.
    pub fn pasta_libraries(raiz: &Path) -> PathBuf {
        raiz.join("Libraries")
    }

    /// `VulkanFox/Screen/<n>`: uma tela, com seus próprios FrontEnd, Style, BackEnd e Extras.
    pub fn pasta_da_tela(raiz: &Path, tela: &str) -> PathBuf {
        raiz.join("Screen").join(tela)
    }

    fn existe_nao_vazio(caminho: &Path) -> bool {
        fs::metadata(caminho)
            .map(|meta| meta.is_file() && meta.len() > 0)
            .unwrap_or(false)
    }

    /// Aplica o estilo sobre o documento do FrontEnd:
    /// * `meta` do estilo só entra se o FrontEnd não tiver a chave;
    /// * nó do estilo com o mesmo id (ou a janela do estilo sobre a janela do FrontEnd)
    ///   recebe as instruções no FIM, e a última instrução vale (o estilo vence);
    /// * qualquer outro nó entra no fim (sem pai, se o pai não existir).
    pub fn combinar(front: &VulkanDoc, style: &VulkanDoc) -> Result<VulkanDoc, String> {
        let mut doc = front.clone();

        for (chave, valor) in &style.meta {
            if doc.meta_value(chave).is_none() {
                doc.set_meta(chave, valor);
            }
        }

        for no in &style.nodes {
            let mut destino = doc.nodes.iter().position(|bloco| bloco.id == no.id);
            if destino.is_none() && no.tag == "window" {
                destino = doc.nodes.iter().position(|bloco| bloco.tag == "window");
            }

            match destino {
                Some(indice) => doc.nodes[indice].instructions.extend(no.instructions.iter().cloned()),
                None => {
                    let mut novo = no.clone();
                    let pai_existe = novo
                        .parent
                        .as_ref()
                        .map(|pai| doc.nodes.iter().any(|bloco| &bloco.id == pai))
                        .unwrap_or(true);
                    if !pai_existe {
                        novo.parent = None;
                    }
                    doc.nodes.push(novo);
                }
            }
        }

        doc.validate()?;
        Ok(doc)
    }

    /// A janela do documento já declara largura ou altura?
    pub fn define_tamanho(doc: &VulkanDoc) -> bool {
        let janela = doc
            .nodes
            .iter()
            .find(|bloco| bloco.tag == "window")
            .or_else(|| doc.nodes.first());

        janela
            .map(|bloco| {
                bloco
                    .instructions
                    .iter()
                    .any(|item| item.command == "set_viewport_width" || item.command == "set_viewport_height")
            })
            .unwrap_or(false)
    }

    fn achar_binario(pasta: &Path, nome: &str, avisar: bool, avisos: &mut Vec<String>) -> Option<PathBuf> {
        let caminho = pasta.join(nome);
        if !caminho.exists() {
            if avisar {
                avisos.push(format!("{nome} não encontrado: executando sem ele"));
            }
            return None;
        }
        if !existe_nao_vazio(&caminho) {
            avisos.push(format!("{nome} está vazio: ignorado"));
            return None;
        }
        fs::canonicalize(&caminho).ok()
    }

    pub fn carregar(pasta: &Path) -> Result<Pacote, String> {
        let mut avisos = Vec::new();

        // FrontEnd_Vulkan.txt (ou o nome antigo FrontEnd.txt)
        let (nome_front, caminho_front) = if pasta.join(FRONTEND_VULKAN).exists() {
            (FRONTEND_VULKAN, pasta.join(FRONTEND_VULKAN))
        } else if pasta.join(FRONTEND).exists() {
            avisos.push(format!("{FRONTEND} é o nome antigo: use {FRONTEND_VULKAN}"));
            (FRONTEND, pasta.join(FRONTEND))
        } else {
            (FRONTEND_VULKAN, pasta.join(FRONTEND_VULKAN))
        };
        let front = VulkanDoc::read_file(&caminho_front.to_string_lossy())
            .map_err(|erro| format!("{nome_front}: {erro} (gere com o Laser_Owl)"))?;

        let caminho_style = pasta.join(STYLE);
        let documento = if existe_nao_vazio(&caminho_style) {
            let style = VulkanDoc::read_file(&caminho_style.to_string_lossy())
                .map_err(|erro| format!("{STYLE}: {erro}"))?;
            combinar(&front, &style).map_err(|erro| format!("{STYLE}: {erro}"))?
        } else {
            avisos.push(format!("{STYLE} não encontrado: usando só o {nome_front}"));
            front
        };
        documento.validate().map_err(|erro| format!("{nome_front}: {erro}"))?;

        // FrontEnd_Wayland.txt
        let caminho_wayland = pasta.join(FRONTEND_WAYLAND);
        let wayland = if existe_nao_vazio(&caminho_wayland) {
            match WaylandDoc::read_file(&caminho_wayland.to_string_lossy()) {
                Ok(doc) => Some(doc),
                Err(erro) => {
                    avisos.push(format!("{FRONTEND_WAYLAND}: {erro}"));
                    None
                }
            }
        } else {
            avisos.push(format!("{FRONTEND_WAYLAND} não encontrado: usando só as instruções Vulkan"));
            None
        };

        // shaders/ghost.SPIR-V
        let caminho_shader = pasta.join(hambster_spirv::PASTA).join(hambster_spirv::GHOST);
        let shader = if caminho_shader.exists() {
            match hambster_spirv::carregar(&caminho_shader) {
                Ok(shader) => Some(shader),
                Err(erro) => {
                    avisos.push(erro);
                    None
                }
            }
        } else {
            avisos.push(format!(
                "{}/{} não encontrado: sem shader",
                hambster_spirv::PASTA,
                hambster_spirv::GHOST
            ));
            None
        };

        let backend = achar_binario(pasta, BACKEND, true, &mut avisos);
        let extras = achar_binario(pasta, EXTRAS, false, &mut avisos);
        let basic = achar_binario(pasta, BASIC, false, &mut avisos);
        let eagleheart = achar_binario(pasta, EAGLEHEART, false, &mut avisos);

        Ok(Pacote {
            documento,
            backend,
            extras,
            eagleheart,
            basic,
            wayland,
            shader,
            avisos,
        })
    }
}

// ############################################################################
// 🧩 Dependências das libs: ler, achar as repetidas e usar UMA só (sem conflito)
// ############################################################################
//
// Cada lib compilada pela opção [16] leva as próprias dependências em
//   VulkanFox/Libraries/Packages/<lib>/Packages/target/<perfil>/deps/lib<crate>-<hash>.rlib
// Violin e Trumpet, por exemplo, baixam as mesmas crates (ash, wayland-client...). Se o rustc
// enxerga a mesma crate em duas pastas `-L`, dá E0464 (vários candidatos). Este bloco:
//   1) lê as dependências de todas as libs;
//   2) agrupa por crate: mesma crate e MESMO hash em várias libs = REPETIDA, usa só a primeira;
//      mesma crate com hashes DIFERENTES = CONFLITO de verdade (versão ou features diferentes):
//      avisa e se recusa a unir;
//   3) `--dependencias-unir` copia UMA rlib de cada crate para
//      VulkanFox/Libraries/Packages/deps_unicas/, a pasta única do `-L` (o Rust_Compilator a usa primeiro);
//   4) também acha a mesma LIB em vários lugares (Packages, Cargo, pasta atual, projeto/) e usa só a primeira.
//
// Usar:  ./Hambster_Window --dependencias [--perfil debug|release]          só mostra o relatório
//        ./Hambster_Window --dependencias-unir [--perfil debug|release]     relatório + cria deps_unicas

pub mod hambster_dependencias {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::{Path, PathBuf};

    /// Pasta com UMA cópia de cada crate, dentro de `VulkanFox/Libraries/Packages/`.
    pub const PASTA_DEPS_UNICAS: &str = "deps_unicas";

    /// Uma crate compilada (`lib<crate>-<hash>.rlib`) e de qual lib ela veio.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Rlib {
        pub crate_nome: String,
        pub hash: String,
        pub caminho: PathBuf,
        pub origem: String,
    }

    /// A mesma crate com hashes diferentes: não dá para escolher uma sem risco.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Conflito {
        pub crate_nome: String,
        pub versoes: Vec<Rlib>,
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Plano {
        /// Uma por crate: é a que vale.
        pub escolhidas: Vec<Rlib>,
        /// Mesma crate e mesmo hash em outra lib: ignoradas, sem problema.
        pub repetidas: Vec<Rlib>,
        pub conflitos: Vec<Conflito>,
    }

    /// `libash-3f2a9c.rlib` -> `("ash", "3f2a9c")`. Outros arquivos -> `None`.
    pub fn separar_nome(arquivo: &str) -> Option<(String, String)> {
        let sem_extensao = arquivo.strip_prefix("lib")?.strip_suffix(".rlib")?;
        let (nome, hash) = sem_extensao.rsplit_once('-')?;
        if nome.is_empty() || hash.is_empty() {
            return None;
        }
        Some((nome.to_string(), hash.to_string()))
    }

    pub fn packages(vulkanfox: &Path) -> PathBuf {
        vulkanfox.join("Libraries").join("Packages")
    }

    /// (lib, pasta deps) de cada lib que tem dependências compiladas, em ordem alfabética.
    pub fn pastas_deps(vulkanfox: &Path, perfil: &str) -> Vec<(String, PathBuf)> {
        let mut pastas = Vec::new();
        if let Ok(entradas) = fs::read_dir(packages(vulkanfox)) {
            for entrada in entradas.flatten() {
                let nome = entrada.file_name().to_string_lossy().into_owned();
                let deps = entrada
                    .path()
                    .join("Packages")
                    .join("target")
                    .join(perfil)
                    .join("deps");
                if nome != PASTA_DEPS_UNICAS && deps.is_dir() {
                    pastas.push((nome, deps));
                }
            }
        }
        pastas.sort();
        pastas
    }

    /// As `.rlib` de uma pasta deps, em ordem (crate, hash).
    pub fn ler_rlibs(pasta: &Path, origem: &str) -> Vec<Rlib> {
        let mut rlibs = Vec::new();
        if let Ok(entradas) = fs::read_dir(pasta) {
            for entrada in entradas.flatten() {
                let arquivo = entrada.file_name().to_string_lossy().into_owned();
                if let Some((crate_nome, hash)) = separar_nome(&arquivo) {
                    rlibs.push(Rlib {
                        crate_nome,
                        hash,
                        caminho: entrada.path(),
                        origem: origem.to_string(),
                    });
                }
            }
        }
        rlibs.sort_by(|a, b| (&a.crate_nome, &a.hash).cmp(&(&b.crate_nome, &b.hash)));
        rlibs
    }

    /// Agrupa por crate. A primeira (na ordem recebida) vale; igual a ela = repetida; hash
    /// diferente = conflito.
    pub fn planejar(todas: Vec<Rlib>) -> Plano {
        let mut grupos: BTreeMap<String, Vec<Rlib>> = BTreeMap::new();
        for rlib in todas {
            grupos.entry(rlib.crate_nome.clone()).or_default().push(rlib);
        }

        let mut plano = Plano::default();
        for (crate_nome, grupo) in grupos {
            let mut resto = grupo.into_iter();
            let primeira = match resto.next() {
                Some(primeira) => primeira,
                None => continue,
            };

            let mut diferentes: Vec<Rlib> = Vec::new();
            for outra in resto {
                if outra.hash == primeira.hash {
                    plano.repetidas.push(outra);
                } else {
                    diferentes.push(outra);
                }
            }

            if !diferentes.is_empty() {
                let mut versoes = vec![primeira.clone()];
                versoes.extend(diferentes);
                plano.conflitos.push(Conflito { crate_nome, versoes });
            }
            plano.escolhidas.push(primeira);
        }
        plano
    }

    /// Lê as dependências de todas as libs (`perfil`: "debug" ou "release") e planeja.
    pub fn ler_dependencias(vulkanfox: &Path, perfil: &str) -> Plano {
        let mut todas = Vec::new();
        for (lib, pasta) in pastas_deps(vulkanfox, perfil) {
            todas.extend(ler_rlibs(&pasta, &lib));
        }
        planejar(todas)
    }

    /// Copia UMA rlib de cada crate escolhida para `destino`, apagando antes as `.rlib` antigas
    /// de lá (a pasta única nunca pode ter duas cópias da mesma crate). Recusa se houver conflito.
    pub fn unificar(plano: &Plano, destino: &Path) -> Result<usize, String> {
        if !plano.conflitos.is_empty() {
            return Err(format!(
                "{} crate(s) com hashes diferentes: resolva os conflitos antes de unir",
                plano.conflitos.len()
            ));
        }

        fs::create_dir_all(destino).map_err(|erro| format!("não consegui criar {}: {erro}", destino.display()))?;
        if let Ok(entradas) = fs::read_dir(destino) {
            for entrada in entradas.flatten() {
                let caminho = entrada.path();
                if caminho.extension().and_then(|ext| ext.to_str()) == Some("rlib") {
                    let _ = fs::remove_file(caminho);
                }
            }
        }

        let mut copiadas = 0;
        for rlib in &plano.escolhidas {
            let nome = rlib.caminho.file_name().ok_or("rlib sem nome de arquivo")?;
            fs::copy(&rlib.caminho, destino.join(nome))
                .map_err(|erro| format!("não consegui copiar {}: {erro}", rlib.caminho.display()))?;
            copiadas += 1;
        }
        Ok(copiadas)
    }

    // ------------------------------------------------------------------------
    // A mesma LIB em vários lugares
    // ------------------------------------------------------------------------

    /// Onde `lib<nome>.rlib` pode estar, em ordem de prioridade; devolve só os que existem.
    pub fn candidatas(vulkanfox: &Path, atual: &Path, nome: &str) -> Vec<PathBuf> {
        let arquivo = format!("lib{nome}.rlib");
        [
            vulkanfox.join("Libraries").join("Packages").join(nome).join(&arquivo),
            vulkanfox.join("Libraries").join("Cargo").join(nome).join(&arquivo),
            atual.join(&arquivo),
            atual.join("projeto").join(&arquivo),
        ]
        .into_iter()
        .filter(|caminho| caminho.is_file())
        .collect()
    }

    /// Uma lib: a cópia que vale e as que foram deixadas de lado.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct EscolhaLib {
        pub nome: String,
        pub usada: PathBuf,
        pub descartadas: Vec<PathBuf>,
    }

    /// Nomes de libs vistos em `Libraries/Packages`, `Libraries/Cargo`, na pasta atual e em `projeto/`.
    fn nomes_de_libs(vulkanfox: &Path, atual: &Path) -> BTreeSet<String> {
        let mut nomes = BTreeSet::new();

        for pasta in [packages(vulkanfox), vulkanfox.join("Libraries").join("Cargo")] {
            if let Ok(entradas) = fs::read_dir(pasta) {
                for entrada in entradas.flatten() {
                    let nome = entrada.file_name().to_string_lossy().into_owned();
                    if entrada.path().is_dir() && nome != PASTA_DEPS_UNICAS {
                        nomes.insert(nome);
                    }
                }
            }
        }

        for pasta in [atual.to_path_buf(), atual.join("projeto")] {
            if let Ok(entradas) = fs::read_dir(pasta) {
                for entrada in entradas.flatten() {
                    let arquivo = entrada.file_name().to_string_lossy().into_owned();
                    if let Some(nome) = arquivo.strip_prefix("lib").and_then(|resto| resto.strip_suffix(".rlib")) {
                        if !nome.is_empty() {
                            nomes.insert(nome.to_string());
                        }
                    }
                }
            }
        }
        nomes
    }

    /// Para cada lib encontrada, a cópia que vale (a de maior prioridade) e as descartadas.
    pub fn escolher_libs(vulkanfox: &Path, atual: &Path) -> Vec<EscolhaLib> {
        let mut escolhas = Vec::new();
        for nome in nomes_de_libs(vulkanfox, atual) {
            let mut caminhos = candidatas(vulkanfox, atual, &nome);
            if caminhos.is_empty() {
                continue;
            }
            let usada = caminhos.remove(0);
            escolhas.push(EscolhaLib {
                nome,
                usada,
                descartadas: caminhos,
            });
        }
        escolhas
    }

    // ------------------------------------------------------------------------
    // Relatório
    // ------------------------------------------------------------------------

    pub fn relatorio(libs: &[EscolhaLib], plano: &Plano, perfil: &str) -> Vec<String> {
        let mut linhas = vec![format!("Bibliotecas ({} encontradas):", libs.len())];
        for lib in libs {
            linhas.push(format!("  {:<36} usa {}", lib.nome, lib.usada.display()));
            for descartada in &lib.descartadas {
                linhas.push(format!("  {:<36}   ignorada (repetida): {}", "", descartada.display()));
            }
        }

        linhas.push(format!(
            "\nDependências das libs ({perfil}): {} crate(s), {} repetida(s) ignorada(s), {} conflito(s)",
            plano.escolhidas.len(),
            plano.repetidas.len(),
            plano.conflitos.len()
        ));
        for rlib in &plano.escolhidas {
            linhas.push(format!("  {:<28} {}  (de {})", rlib.crate_nome, rlib.hash, rlib.origem));
        }
        for rlib in &plano.repetidas {
            linhas.push(format!(
                "  repetida, não usada: {} {} (de {})",
                rlib.crate_nome, rlib.hash, rlib.origem
            ));
        }
        for conflito in &plano.conflitos {
            linhas.push(format!("  CONFLITO em `{}`: hashes diferentes", conflito.crate_nome));
            for versao in &conflito.versoes {
                linhas.push(format!("      {} (de {}): {}", versao.hash, versao.origem, versao.caminho.display()));
            }
        }
        linhas
    }

    /// `--dependencias` (só relatório) e `--dependencias-unir` (relatório + pasta única).
    pub fn executar(vulkanfox: &Path, atual: &Path, perfil: &str, unir: bool) -> Result<(), String> {
        let libs = escolher_libs(vulkanfox, atual);
        let plano = ler_dependencias(vulkanfox, perfil);
        for linha in relatorio(&libs, &plano, perfil) {
            println!("{linha}");
        }

        if !plano.conflitos.is_empty() {
            return Err(format!(
                "{} conflito(s): a mesma crate com hashes diferentes. Apague {}/Libraries/Packages e compile tudo de novo na ordem (opção [20] do Rust_Compilator)",
                plano.conflitos.len(),
                vulkanfox.display()
            ));
        }

        if unir {
            let destino = packages(vulkanfox).join(PASTA_DEPS_UNICAS);
            let copiadas = unificar(&plano, &destino)?;
            println!("\n{copiadas} crate(s) em {} (uma cópia de cada).", destino.display());
            println!("Use só esta pasta:  -L dependency={}", destino.display());
        }
        Ok(())
    }
}

// ############################################################################
// 🌊 FrontEnd_Wayland.txt: instruções Wayland (formato PANDA-WAYLAND)
// ############################################################################
//
// Formato de texto, parecido com o vulkan.txt:
//   PANDA-WAYLAND 1
//   meta title Hambster Window
//   meta app_id panda.hambster.window
//
//   node app window -
//     configure_surface xdg_toplevel 1280x720
//     bind_renderer wl_surface vulkan
//     present_frame wl_surface 1
//   node iniciar button app
//     configure_surface wl_subsurface 20px 30px 320px 64px
//
// É gerado a partir do código Vulkan (FrontEnd_Vulkan.txt) pelo caminho inverso da tabela
// CSS -> Vulkan: cada instrução Vulkan volta à propriedade CSS e, se ela tem comando Wayland
// (`wayland_para`), vira uma instrução Wayland. A janela ganha sempre a configuração da superfície,
// o renderizador e a apresentação do quadro.

pub mod hambster_wayland_txt {
    use super::hambster_wayland::{wayland_para, WaylandCommand};
    use panda_vulkan::lion_dancing::{CssProperty, CSS_TO_VULKAN_MAP};
    use panda_vulkan::vulkan_txt::VulkanDoc;
    use std::fs;

    pub const MAGIC: &str = "PANDA-WAYLAND";
    pub const VERSAO: u32 = 1;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Instrucao {
        pub comando: String,
        pub alvo: String,
        pub valor: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Bloco {
        pub id: String,
        pub tag: String,
        pub pai: Option<String>,
        pub instrucoes: Vec<Instrucao>,
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct WaylandDoc {
        pub meta: Vec<(String, String)>,
        pub blocos: Vec<Bloco>,
    }

    impl WaylandDoc {
        pub fn meta_valor(&self, chave: &str) -> Option<&str> {
            self.meta
                .iter()
                .find(|(nome, _)| nome == chave)
                .map(|(_, valor)| valor.as_str())
        }

        pub fn total_instrucoes(&self) -> usize {
            self.blocos.iter().map(|bloco| bloco.instrucoes.len()).sum()
        }

        pub fn to_text(&self) -> String {
            let mut texto = format!("{MAGIC} {VERSAO}\n");
            for (chave, valor) in &self.meta {
                texto.push_str(&format!("meta {chave} {valor}\n"));
            }
            for bloco in &self.blocos {
                texto.push_str(&format!(
                    "\nnode {} {} {}\n",
                    bloco.id,
                    bloco.tag,
                    bloco.pai.as_deref().unwrap_or("-")
                ));
                for item in &bloco.instrucoes {
                    texto.push_str(&format!("  {} {} {}\n", item.comando, item.alvo, item.valor));
                }
            }
            texto
        }

        /// Lê o texto. Linhas vazias e iniciadas por `//` são ignoradas.
        pub fn parse(texto: &str) -> Result<Self, String> {
            let mut linhas = texto
                .lines()
                .enumerate()
                .map(|(indice, linha)| (indice + 1, linha))
                .filter(|(_, linha)| {
                    let aparada = linha.trim();
                    !aparada.is_empty() && !aparada.starts_with("//")
                });

            let (numero, cabecalho) = linhas.next().ok_or("arquivo vazio")?;
            let esperado = format!("{MAGIC} {VERSAO}");
            if cabecalho.trim() != esperado {
                return Err(format!(
                    "linha {numero}: esperado `{esperado}`, achei `{}`",
                    cabecalho.trim()
                ));
            }

            let mut doc = WaylandDoc::default();
            for (numero, linha) in linhas {
                let recuada = linha.starts_with(' ') || linha.starts_with('\t');
                let aparada = linha.trim();

                if recuada {
                    let bloco = doc
                        .blocos
                        .last_mut()
                        .ok_or_else(|| format!("linha {numero}: instrução antes de um `node`"))?;
                    let mut partes = aparada.split_whitespace();
                    let comando = partes.next().unwrap_or_default().to_string();
                    let alvo = partes
                        .next()
                        .ok_or_else(|| format!("linha {numero}: falta o alvo da instrução `{comando}`"))?
                        .to_string();
                    let valor = partes.collect::<Vec<_>>().join(" ");
                    bloco.instrucoes.push(Instrucao { comando, alvo, valor });
                } else if let Some(resto) = aparada.strip_prefix("meta ") {
                    let (chave, valor) = resto.split_once(' ').unwrap_or((resto, ""));
                    doc.meta.push((chave.to_string(), valor.trim().to_string()));
                } else if let Some(resto) = aparada.strip_prefix("node ") {
                    let partes: Vec<&str> = resto.split_whitespace().collect();
                    if partes.len() != 3 {
                        return Err(format!("linha {numero}: use `node id tag pai` (pai `-` = raiz)"));
                    }
                    doc.blocos.push(Bloco {
                        id: partes[0].to_string(),
                        tag: partes[1].to_string(),
                        pai: if partes[2] == "-" { None } else { Some(partes[2].to_string()) },
                        instrucoes: Vec::new(),
                    });
                } else {
                    return Err(format!("linha {numero}: não entendi `{aparada}`"));
                }
            }
            Ok(doc)
        }

        pub fn read_file(caminho: &str) -> Result<Self, String> {
            let texto = fs::read_to_string(caminho).map_err(|erro| format!("não consegui ler '{caminho}': {erro}"))?;
            Self::parse(&texto)
        }

        pub fn write_file(&self, caminho: &str) -> Result<(), String> {
            fs::write(caminho, self.to_text()).map_err(|erro| format!("não consegui gravar '{caminho}': {erro}"))
        }
    }

    /// A propriedade CSS de uma instrução Vulkan (caminho inverso da tabela CSS -> Vulkan).
    pub fn propriedade_de(comando: &str, alvo: &str) -> Option<CssProperty> {
        CSS_TO_VULKAN_MAP
            .iter()
            .find(|mapeamento| mapeamento.vulkan_command.as_str() == comando && mapeamento.target == alvo)
            .map(|mapeamento| mapeamento.css_property)
    }

    fn alvo_wayland(comando: WaylandCommand) -> &'static str {
        match comando {
            WaylandCommand::ConfigureSurface => "wl_subsurface",
            _ => "wl_surface",
        }
    }

    /// As instruções Wayland de um documento Vulkan.
    pub fn de_vulkan(doc: &VulkanDoc) -> WaylandDoc {
        let janela = doc.window_spec();
        let mut wayland = WaylandDoc {
            meta: vec![
                ("title".to_string(), janela.title.clone()),
                ("app_id".to_string(), janela.app_id.clone()),
            ],
            blocos: Vec::new(),
        };

        let mut janela_feita = false;
        for no in &doc.nodes {
            let mut instrucoes = Vec::new();

            if no.tag == "window" && !janela_feita {
                janela_feita = true;
                instrucoes.push(Instrucao {
                    comando: WaylandCommand::ConfigureSurface.as_str().to_string(),
                    alvo: "xdg_toplevel".to_string(),
                    valor: format!("{}x{}", janela.width, janela.height),
                });
                instrucoes.push(Instrucao {
                    comando: WaylandCommand::BindRenderer.as_str().to_string(),
                    alvo: "wl_surface".to_string(),
                    valor: "vulkan".to_string(),
                });
                instrucoes.push(Instrucao {
                    comando: WaylandCommand::PresentFrame.as_str().to_string(),
                    alvo: "wl_surface".to_string(),
                    valor: "1".to_string(),
                });
            }

            for item in &no.instructions {
                if let Some(comando) = propriedade_de(&item.command, &item.target).and_then(wayland_para) {
                    instrucoes.push(Instrucao {
                        comando: comando.as_str().to_string(),
                        alvo: alvo_wayland(comando).to_string(),
                        valor: item.value.clone(),
                    });
                }
            }

            wayland.blocos.push(Bloco {
                id: no.id.clone(),
                tag: no.tag.clone(),
                pai: no.parent.clone(),
                instrucoes,
            });
        }
        wayland
    }
}

// ############################################################################
// 👻 Shaders: ghost.SPIR-V em VulkanFox/Libraries/shaders/
// ############################################################################
//
// O Hambster carrega o shader e confere o formato (número mágico, tamanho múltiplo de 4 e
// instruções bem formadas). As engines ainda não recebem shaders: hoje elas só desenham a cor de
// fundo. `ghost_padrao` monta um fragment shader mínimo (cor azul semitransparente, SPIR-V 1.0),
// usado quando você ainda não tem o seu compilado (glslc/glslangValidator).

pub mod hambster_spirv {
    use std::fs;
    use std::path::Path;

    pub const MAGIC: u32 = 0x0723_0203;
    pub const PASTA: &str = "shaders";
    pub const GHOST: &str = "ghost.SPIR-V";

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Shader {
        pub nome: String,
        pub palavras: Vec<u32>,
        /// (maior, menor): SPIR-V 1.0 = (1, 0).
        pub versao: (u8, u8),
        /// O `Bound` do cabeçalho: todo id é menor que ele.
        pub limite_ids: u32,
        pub instrucoes: usize,
    }

    impl Shader {
        /// Confere e lê os bytes (little ou big endian, como o número mágico indicar).
        pub fn de_bytes(nome: &str, bytes: &[u8]) -> Result<Shader, String> {
            if bytes.len() < 20 {
                return Err(format!("{nome}: pequeno demais para SPIR-V ({} bytes)", bytes.len()));
            }
            if bytes.len() % 4 != 0 {
                return Err(format!("{nome}: o tamanho ({} bytes) não é múltiplo de 4", bytes.len()));
            }

            let em_little: Vec<u32> = bytes
                .chunks_exact(4)
                .map(|palavra| u32::from_le_bytes([palavra[0], palavra[1], palavra[2], palavra[3]]))
                .collect();

            let palavras: Vec<u32> = if em_little[0] == MAGIC {
                em_little
            } else if em_little[0].swap_bytes() == MAGIC {
                em_little.iter().map(|palavra| palavra.swap_bytes()).collect()
            } else {
                return Err(format!(
                    "{nome}: não é SPIR-V (número mágico 0x{:08x}, esperado 0x{MAGIC:08x})",
                    em_little[0]
                ));
            };

            let instrucoes = contar_instrucoes(&palavras).map_err(|erro| format!("{nome}: {erro}"))?;
            Ok(Shader {
                nome: nome.to_string(),
                versao: (((palavras[1] >> 16) & 0xff) as u8, ((palavras[1] >> 8) & 0xff) as u8),
                limite_ids: palavras[3],
                instrucoes,
                palavras,
            })
        }
    }

    /// Percorre as instruções (a primeira palavra de cada uma traz o tamanho) e confere que fecham
    /// exatamente no fim do arquivo. Devolve quantas são.
    pub fn contar_instrucoes(palavras: &[u32]) -> Result<usize, String> {
        let mut indice = 5; // depois do cabeçalho: mágico, versão, gerador, limite de ids, esquema
        let mut total = 0;
        while indice < palavras.len() {
            let tamanho = (palavras[indice] >> 16) as usize;
            if tamanho == 0 {
                return Err(format!("instrução de tamanho 0 na palavra {indice}"));
            }
            if indice + tamanho > palavras.len() {
                return Err(format!("a instrução da palavra {indice} passa do fim do arquivo"));
            }
            indice += tamanho;
            total += 1;
        }
        Ok(total)
    }

    pub fn carregar(caminho: &Path) -> Result<Shader, String> {
        let bytes = fs::read(caminho).map_err(|erro| format!("não consegui ler {}: {erro}", caminho.display()))?;
        let nome = caminho
            .file_name()
            .map(|nome| nome.to_string_lossy().into_owned())
            .unwrap_or_default();
        Shader::de_bytes(&nome, &bytes)
    }

    fn instrucao(opcode: u16, operandos: &[u32]) -> Vec<u32> {
        let mut palavras = vec![((operandos.len() as u32 + 1) << 16) | opcode as u32];
        palavras.extend_from_slice(operandos);
        palavras
    }

    /// Texto SPIR-V: UTF-8 com NUL no fim, preenchido até um múltiplo de 4 bytes.
    fn texto(nome: &str) -> Vec<u32> {
        let mut bytes = nome.as_bytes().to_vec();
        bytes.push(0);
        while bytes.len() % 4 != 0 {
            bytes.push(0);
        }
        bytes
            .chunks(4)
            .map(|palavra| u32::from_le_bytes([palavra[0], palavra[1], palavra[2], palavra[3]]))
            .collect()
    }

    /// Fragment shader mínimo: escreve uma cor constante em `layout(location = 0) out vec4`.
    ///   OpCapability Shader · OpMemoryModel Logical GLSL450
    ///   OpEntryPoint Fragment %main "main" %saida · OpExecutionMode %main OriginUpperLeft
    ///   OpDecorate %saida Location 0 · tipos, constantes e a função com OpStore + OpReturn
    pub fn ghost_palavras() -> Vec<u32> {
        const MAIN: u32 = 1;
        const SAIDA: u32 = 2;
        const VOID: u32 = 3;
        const TIPO_FN: u32 = 4;
        const FLOAT: u32 = 5;
        const VEC4: u32 = 6;
        const PTR_SAIDA: u32 = 7;
        const C_R: u32 = 8;
        const C_G: u32 = 9;
        const C_B: u32 = 10;
        const C_A: u32 = 11;
        const COR: u32 = 12;
        const ROTULO: u32 = 13;
        const LIMITE: u32 = 14;

        let mut palavras = vec![MAGIC, 0x0001_0000, 0, LIMITE, 0];
        palavras.extend(instrucao(17, &[1])); // OpCapability Shader
        palavras.extend(instrucao(14, &[0, 1])); // OpMemoryModel Logical GLSL450

        let mut entrada = vec![4, MAIN]; // Fragment
        entrada.extend(texto("main"));
        entrada.push(SAIDA);
        palavras.extend(instrucao(15, &entrada)); // OpEntryPoint

        palavras.extend(instrucao(16, &[MAIN, 7])); // OpExecutionMode OriginUpperLeft
        palavras.extend(instrucao(71, &[SAIDA, 30, 0])); // OpDecorate Location 0
        palavras.extend(instrucao(19, &[VOID])); // OpTypeVoid
        palavras.extend(instrucao(33, &[TIPO_FN, VOID])); // OpTypeFunction
        palavras.extend(instrucao(22, &[FLOAT, 32])); // OpTypeFloat 32
        palavras.extend(instrucao(23, &[VEC4, FLOAT, 4])); // OpTypeVector
        palavras.extend(instrucao(32, &[PTR_SAIDA, 3, VEC4])); // OpTypePointer Output
        palavras.extend(instrucao(59, &[PTR_SAIDA, SAIDA, 3])); // OpVariable Output
        for (id, valor) in [(C_R, 0.0f32), (C_G, 0.33), (C_B, 1.0), (C_A, 0.5)] {
            palavras.extend(instrucao(43, &[FLOAT, id, valor.to_bits()])); // OpConstant
        }
        palavras.extend(instrucao(44, &[VEC4, COR, C_R, C_G, C_B, C_A])); // OpConstantComposite
        palavras.extend(instrucao(54, &[VOID, MAIN, 0, TIPO_FN])); // OpFunction
        palavras.extend(instrucao(248, &[ROTULO])); // OpLabel
        palavras.extend(instrucao(62, &[SAIDA, COR])); // OpStore
        palavras.extend(instrucao(253, &[])); // OpReturn
        palavras.extend(instrucao(56, &[])); // OpFunctionEnd
        palavras
    }

    /// Os bytes (little endian) do `ghost_palavras`, prontos para gravar em `ghost.SPIR-V`.
    pub fn ghost_padrao() -> Vec<u8> {
        ghost_palavras().iter().flat_map(|palavra| palavra.to_le_bytes()).collect()
    }
}

// ############################################################################
// 🗂️  Conf: cria os arquivos de conf/ (FrontEnd, Style, BackEnd, Extras, EagleHeart)
// ############################################################################
//
// `Hambster_Window --criar-conf` monta a pasta `conf/` (a que a opção [19] do Rust_Compilator copia
// para VulkanFox/Libraries/). Cada arquivo sai de uma FONTE que você pode editar:
//
//   Html.txt       (Laser_Owl)     -> FrontEnd_Vulkan.txt + FrontEnd_Wayland.txt
//   style.txt      (Lion_Dancing)  -> Style.txt
//                  (ghost.SPIR-V)  -> shaders/ghost.SPIR-V (shader mínimo, se não existir)
//   backend.txt    (FoxHat)        -> BackEnD.rs  -> BackEnD.bin   (rustc)
//   Extras.rs                      -> Extras.bin                   (rustc)
//   Basic.rs                       -> Basic.bin                    (rustc)
//   EagleHeart.rs  (declara Filebox)-> EagleHeart.bin              (rustc)
//
// As fontes só são criadas (com um exemplo) se ainda não existirem; as saídas são refeitas sempre.
// `--forcar` recria as fontes com o exemplo. `--sem-compilar` não roda o rustc (sem os .bin).
// O BackEnD.bin usa a engine Guitar: precisa de panda_vulkan, hambster_window e
// wayland_simulador_engine_guitar já compilados em VulkanFox/Libraries/Packages (opção [20]).

pub mod hambster_conf {
    use super::hambster_spirv;
    use super::hambster_wayland_txt;
    use panda_vulkan::foxhat::JsToRustTranslator;
    use panda_vulkan::laser_owl_markup;
    use panda_vulkan::laser_owl_to_vulkan;
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    pub const PASTA_CONF: &str = "conf";
    pub const ARQUIVOS_CONF: [&str; 8] = [
        "FrontEnd_Vulkan.txt",
        "FrontEnd_Wayland.txt",
        "Style.txt",
        "shaders/ghost.SPIR-V",
        "BackEnD.bin",
        "Extras.bin",
        "Basic.bin",
        "EagleHeart.bin",
    ];

    pub const HTML_FONTE: &str = "Html.txt";
    pub const STYLE_FONTE: &str = "style.txt";
    pub const BACKEND_FONTE: &str = "backend.txt";
    pub const EXTRAS_FONTE: &str = "Extras.rs";
    pub const BASIC_FONTE: &str = "Basic.rs";
    pub const EAGLEHEART_FONTE: &str = "EagleHeart.rs";

    pub const HTML_PADRAO: &str = r##"// Laser_Owl (HTML-like): vira conf/FrontEnd_Vulkan.txt e conf/FrontEnd_Wayland.txt
@title Hambster Window
@app_id panda.hambster.window

window app {
    width: 1280px;
    height: 720px;
    background-color: #0b1020;

    button iniciar {
        width: 320px;
        height: 64px;
        background-color: #0055ff;
    }
}
"##;

    pub const STYLE_PADRAO: &str = r##"// Lion_Dancing (CSS): vira conf/Style.txt. O estilo vale por cima do FrontEnd.
background-color: #0b1020;
"##;

    pub const BACKEND_PADRAO: &str = r##"const app = document.querySelector("#app");
app.style.width = "1280px";
app.style.height = "720px";
app.style.backgroundColor = "#0b1020";

const btn = document.querySelector("#start");
btn.style.width = "100%";
btn.style.height = "64px";
btn.style.backgroundColor = "#0055ff";
btn.style.color = "#ffffff";
btn.onclick = () => { render(); };
"##;

    pub const EXTRAS_PADRAO: &str = r##"// Extras.bin: ainda sem extras. Segue o protocolo do backend no stdout:
// `estado chave=valor`, `log texto` e `sair`.
use std::io::{self, BufRead};

fn main() {
    println!("log Extras.bin: nenhum extra implementado ainda");
    for linha in io::stdin().lock().lines() {
        match linha {
            Ok(texto) if texto.trim() == "sair" => break,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    println!("sair");
}
"##;

    pub const BASIC_PADRAO: &str = r##"// Basic.bin: funções básicas (ainda sem nenhuma). Segue o protocolo do backend no stdout:
// `estado chave=valor`, `log texto` e `sair`.
use std::io::{self, BufRead};

fn main() {
    println!("log Basic.bin: nenhuma função básica implementada ainda");
    for linha in io::stdin().lock().lines() {
        match linha {
            Ok(texto) if texto.trim() == "sair" => break,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    println!("sair");
}
"##;

    pub const EAGLEHEART_PADRAO: &str = r##"// EagleHeart.bin: declara a struct `Filebox` (uso futuro) e segue o protocolo do backend no stdout:
// `estado chave=valor`, `log texto` e `sair`.
#![allow(dead_code)]

use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

/// Filebox: lista as pastas de VulkanFox/Filebox (Category/Subject/Models/{src, Music, ETC}).
#[derive(Debug, Clone)]
pub struct Filebox {
    raiz: PathBuf,
}

impl Filebox {
    pub fn em(raiz: PathBuf) -> Self {
        Self { raiz }
    }

    pub fn categorias(&self) -> Vec<String> {
        subpastas(&self.raiz)
    }

    pub fn assuntos(&self, categoria: &str) -> Vec<String> {
        subpastas(&self.raiz.join(categoria))
    }
}

fn subpastas(pasta: &Path) -> Vec<String> {
    let mut nomes = Vec::new();
    if let Ok(entradas) = fs::read_dir(pasta) {
        for entrada in entradas.flatten() {
            if entrada.path().is_dir() {
                nomes.push(entrada.file_name().to_string_lossy().into_owned());
            }
        }
    }
    nomes.sort();
    nomes
}

fn main() {
    // O EagleHeart.bin fica em VulkanFox/Libraries/: o Filebox está em VulkanFox/Filebox.
    let raiz = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|pasta| pasta.join("..").join("Filebox")))
        .unwrap_or_else(|| PathBuf::from("Filebox"));

    let filebox = Filebox::em(raiz.clone());
    println!("estado filebox_raiz={}", raiz.display());
    println!("estado filebox_categorias={}", filebox.categorias().len());
    println!("log EagleHeart.bin: Filebox declarada (uso futuro)");

    for linha in io::stdin().lock().lines() {
        match linha {
            Ok(texto) if texto.trim() == "sair" => break,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    println!("sair");
}
"##;

    /// O que foi feito, linha a linha, e quantos erros houve.
    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Relatorio {
        pub linhas: Vec<String>,
        pub erros: usize,
    }

    impl Relatorio {
        fn ok(&mut self, texto: String) {
            self.linhas.push(format!("  ok     {texto}"));
        }

        fn aviso(&mut self, texto: String) {
            self.linhas.push(format!("  aviso  {texto}"));
        }

        fn erro(&mut self, texto: String) {
            self.erros += 1;
            self.linhas.push(format!("  ERRO   {texto}"));
        }
    }

    /// Cria a fonte com o exemplo, se ainda não existir (ou sempre, com `forcar`).
    /// Devolve `true` se escreveu.
    pub fn escrever_fonte(caminho: &Path, padrao: &str, forcar: bool) -> Result<bool, String> {
        if caminho.exists() && !forcar {
            return Ok(false);
        }
        fs::write(caminho, padrao).map_err(|erro| format!("não consegui gravar {}: {erro}", caminho.display()))?;
        Ok(true)
    }

    fn preparar_fonte(conf: &Path, nome: &str, padrao: &str, forcar: bool, rel: &mut Relatorio) -> bool {
        match escrever_fonte(&conf.join(nome), padrao, forcar) {
            Ok(true) => {
                rel.ok(format!("{nome}: criado com um exemplo (pode editar)"));
                true
            }
            Ok(false) => {
                rel.ok(format!("{nome}: mantido"));
                true
            }
            Err(erro) => {
                rel.erro(erro);
                false
            }
        }
    }

    pub fn tem_rustc() -> bool {
        Command::new("rustc")
            .arg("--version")
            .output()
            .map(|saida| saida.status.success())
            .unwrap_or(false)
    }

    /// `rustc --edition 2021 -O <fonte> -o <saida> <extra...>`.
    pub fn compilar_rs(fonte: &Path, saida: &Path, extra: &[String]) -> Result<(), String> {
        let mut cmd = Command::new("rustc");
        cmd.args(["--edition", "2021", "-O"]).arg(fonte).arg("-o").arg(saida).args(extra);
        match cmd.status() {
            Ok(status) if status.success() => Ok(()),
            Ok(_) => Err(format!("o rustc falhou ao compilar {}", fonte.display())),
            Err(erro) => Err(format!("não consegui rodar o rustc: {erro}")),
        }
    }

    /// Argumentos do rustc para compilar o BackEnD.rs gerado pelo FoxHat: ele usa o `panda_vulkan` e a
    /// engine Guitar. `Err` lista as libs que faltam em `VulkanFox/Libraries/Packages`.
    pub fn argumentos_do_backend(vulkanfox: &Path) -> Result<Vec<String>, Vec<String>> {
        let pacotes = vulkanfox.join("Libraries").join("Packages");
        let lib = |nome: &str| pacotes.join(nome).join(format!("lib{nome}.rlib"));

        let panda = lib("panda_vulkan");
        let hambster = lib("hambster_window");
        let guitar = lib("wayland_simulador_engine_guitar");

        let faltando: Vec<String> = [
            ("panda_vulkan", &panda),
            ("hambster_window", &hambster),
            ("wayland_simulador_engine_guitar", &guitar),
        ]
        .iter()
        .filter(|(_, caminho)| !caminho.is_file())
        .map(|(nome, _)| nome.to_string())
        .collect();
        if !faltando.is_empty() {
            return Err(faltando);
        }

        Ok(vec![
            "--extern".to_string(),
            format!("panda_vulkan={}", panda.display()),
            "--extern".to_string(),
            format!("wayland_simulador_engine_guitar={}", guitar.display()),
            "-L".to_string(),
            format!("dependency={}", pacotes.join("panda_vulkan").display()),
            "-L".to_string(),
            format!("dependency={}", pacotes.join("hambster_window").display()),
            "-L".to_string(),
            format!("dependency={}", pacotes.join("wayland_simulador_engine_guitar").display()),
        ])
    }

    fn gerar_frontend(conf: &Path, rel: &mut Relatorio) {
        let saida_vulkan = conf.join("FrontEnd_Vulkan.txt");
        let saida_wayland = conf.join("FrontEnd_Wayland.txt");

        match fs::read_to_string(conf.join(HTML_FONTE)) {
            Err(erro) => rel.erro(format!("{HTML_FONTE}: {erro}")),
            Ok(texto) => match laser_owl_markup::compile(&texto) {
                Ok(doc) => {
                    match doc.write_file(&saida_vulkan.to_string_lossy()) {
                        Ok(()) => rel.ok(format!("{HTML_FONTE} (Laser_Owl) -> FrontEnd_Vulkan.txt")),
                        Err(erro) => rel.erro(erro),
                    }

                    let wayland = hambster_wayland_txt::de_vulkan(&doc);
                    match wayland.write_file(&saida_wayland.to_string_lossy()) {
                        Ok(()) => rel.ok(format!(
                            "{HTML_FONTE} -> FrontEnd_Wayland.txt ({} instruções Wayland)",
                            wayland.total_instrucoes()
                        )),
                        Err(erro) => rel.erro(erro),
                    }
                }
                Err(erros) => {
                    for erro in erros {
                        rel.erro(format!("{HTML_FONTE}: {erro}"));
                    }
                }
            },
        }
    }

    /// shaders/ghost.SPIR-V: cria o shader mínimo se não existir (ou com `forcar`); se existir,
    /// só confere o formato.
    fn gerar_shader(conf: &Path, forcar: bool, rel: &mut Relatorio) {
        let pasta = conf.join(hambster_spirv::PASTA);
        let caminho = pasta.join(hambster_spirv::GHOST);
        if let Err(erro) = fs::create_dir_all(&pasta) {
            rel.erro(format!("não consegui criar {}: {erro}", pasta.display()));
            return;
        }

        if caminho.exists() && !forcar {
            match hambster_spirv::carregar(&caminho) {
                Ok(shader) => rel.ok(format!(
                    "shaders/{}: mantido (SPIR-V {}.{}, {} instruções)",
                    hambster_spirv::GHOST,
                    shader.versao.0,
                    shader.versao.1,
                    shader.instrucoes
                )),
                Err(erro) => rel.erro(erro),
            }
            return;
        }

        match fs::write(&caminho, hambster_spirv::ghost_padrao()) {
            Ok(()) => rel.ok(format!(
                "shaders/{}: criado (fragment shader mínimo; troque pelo seu, compilado com o glslc)",
                hambster_spirv::GHOST
            )),
            Err(erro) => rel.erro(format!("não consegui gravar {}: {erro}", caminho.display())),
        }
    }

    fn gerar_style(conf: &Path, rel: &mut Relatorio) {
        let saida = conf.join("Style.txt");
        match fs::read_to_string(conf.join(STYLE_FONTE)) {
            Err(erro) => rel.erro(format!("{STYLE_FONTE}: {erro}")),
            Ok(texto) => match laser_owl_to_vulkan(&texto) {
                Ok(codigo) => match fs::write(&saida, codigo) {
                    Ok(()) => rel.ok(format!("{STYLE_FONTE} (Lion_Dancing) -> Style.txt")),
                    Err(erro) => rel.erro(format!("não consegui gravar {}: {erro}", saida.display())),
                },
                Err(erros) => {
                    for erro in erros {
                        rel.erro(format!("{STYLE_FONTE}: {erro}"));
                    }
                }
            },
        }
    }

    fn gerar_backend(conf: &Path, vulkanfox: &Path, compilar: bool, rel: &mut Relatorio) {
        let rust = conf.join("BackEnD.rs");
        let binario = conf.join("BackEnD.bin");

        let texto = match fs::read_to_string(conf.join(BACKEND_FONTE)) {
            Ok(texto) => texto,
            Err(erro) => {
                rel.erro(format!("{BACKEND_FONTE}: {erro}"));
                return;
            }
        };

        let (codigo, avisos) = JsToRustTranslator::new().translate_checked(&texto);
        for aviso in avisos {
            rel.aviso(format!("{BACKEND_FONTE}: {aviso}"));
        }
        if let Err(erro) = fs::write(&rust, codigo) {
            rel.erro(format!("não consegui gravar {}: {erro}", rust.display()));
            return;
        }
        rel.ok(format!("{BACKEND_FONTE} (FoxHat) -> BackEnD.rs"));

        if !compilar {
            rel.aviso("BackEnD.bin não criado (sem compilar)".to_string());
            return;
        }
        match argumentos_do_backend(vulkanfox) {
            Err(faltando) => rel.aviso(format!(
                "BackEnD.bin não criado: faltam {} em {}/Libraries/Packages (compile as libs: opção [20] do Rust_Compilator)",
                faltando.join(", "),
                vulkanfox.display()
            )),
            Ok(extra) => match compilar_rs(&rust, &binario, &extra) {
                Ok(()) => rel.ok("BackEnD.rs -> BackEnD.bin".to_string()),
                Err(erro) => rel.erro(erro),
            },
        }
    }

    /// Extras.rs e EagleHeart.rs: programas só com a biblioteca padrão.
    fn gerar_programa(conf: &Path, fonte: &str, padrao: &str, saida: &str, forcar: bool, compilar: bool, rel: &mut Relatorio) {
        if !preparar_fonte(conf, fonte, padrao, forcar, rel) {
            return;
        }
        if !compilar {
            rel.aviso(format!("{saida} não criado (sem compilar)"));
            return;
        }
        match compilar_rs(&conf.join(fonte), &conf.join(saida), &[]) {
            Ok(()) => rel.ok(format!("{fonte} -> {saida}")),
            Err(erro) => rel.erro(erro),
        }
    }

    /// Cria `conf/` com as cinco saídas. `compilar` = rodar o rustc para os três `.bin`.
    pub fn criar_conf(conf: &Path, vulkanfox: &Path, forcar: bool, compilar: bool) -> Relatorio {
        let mut rel = Relatorio::default();
        rel.linhas.push(format!("Criando os arquivos de {}:", conf.display()));

        if let Err(erro) = fs::create_dir_all(conf) {
            rel.erro(format!("não consegui criar {}: {erro}", conf.display()));
            return rel;
        }

        let mut compilar = compilar;
        if compilar && !tem_rustc() {
            rel.aviso("rustc não encontrado: os .bin não serão criados".to_string());
            compilar = false;
        }

        if preparar_fonte(conf, HTML_FONTE, HTML_PADRAO, forcar, &mut rel) {
            gerar_frontend(conf, &mut rel);
        }
        if preparar_fonte(conf, STYLE_FONTE, STYLE_PADRAO, forcar, &mut rel) {
            gerar_style(conf, &mut rel);
        }
        gerar_shader(conf, forcar, &mut rel);
        if preparar_fonte(conf, BACKEND_FONTE, BACKEND_PADRAO, forcar, &mut rel) {
            gerar_backend(conf, vulkanfox, compilar, &mut rel);
        }
        gerar_programa(conf, EXTRAS_FONTE, EXTRAS_PADRAO, "Extras.bin", forcar, compilar, &mut rel);
        gerar_programa(conf, BASIC_FONTE, BASIC_PADRAO, "Basic.bin", forcar, compilar, &mut rel);
        gerar_programa(conf, EAGLEHEART_FONTE, EAGLEHEART_PADRAO, "EagleHeart.bin", forcar, compilar, &mut rel);

        rel.linhas.push("\nArquivos de conf/:".to_string());
        for nome in ARQUIVOS_CONF {
            let situacao = if conf.join(nome).is_file() { "pronto" } else { "faltando" };
            rel.linhas.push(format!("  {nome:<16} {situacao}"));
        }
        rel
    }

    /// `--criar-conf`: cria e mostra o relatório.
    pub fn executar(conf: &Path, vulkanfox: &Path, forcar: bool, compilar: bool) -> Result<(), String> {
        let rel = criar_conf(conf, vulkanfox, forcar, compilar);
        for linha in &rel.linhas {
            println!("{linha}");
        }
        if rel.erros > 0 {
            return Err(format!("{} erro(s) ao criar {}", rel.erros, conf.display()));
        }
        println!("\nPróximo passo: Rust_Compilator, opção [19] (copia conf/ para VulkanFox/Libraries/).");
        Ok(())
    }
}

// ############################################################################
// 📦 Filebox: variável que lista e lê as pastas de VulkanFox/Filebox (uso futuro)
// ############################################################################
//
//   VulkanFox/Filebox/<Category>/<Subject>/Models/{src, Music, ETC}   (`...` = etc.: há mais)
//
// Filebox é um tipo de variável, pedida só quando for preciso. A struct "oficial" será declarada
// no `EagleHeart.bin`. Por enquanto o Hambster só DECLARA o tipo e a variável (em `iniciar_programa`,
// com `_filebox`): ela ainda não é usada, mas já está no lugar para o uso futuro.

pub mod hambster_filebox {
    use std::fs;
    use std::path::{Path, PathBuf};

    pub const PASTA: &str = "Filebox";

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Filebox {
        raiz: PathBuf,
    }

    impl Filebox {
        /// `vulkanfox` é a pasta `VulkanFox/`; a raiz do Filebox é `VulkanFox/Filebox`.
        pub fn em(vulkanfox: &Path) -> Self {
            Self {
                raiz: vulkanfox.join(PASTA),
            }
        }

        pub fn raiz(&self) -> &Path {
            &self.raiz
        }

        /// Nomes das subpastas de `raiz/<relativo>`, em ordem. Pasta ausente -> lista vazia.
        pub fn listar(&self, relativo: &Path) -> Vec<String> {
            let mut nomes = Vec::new();
            if let Ok(entradas) = fs::read_dir(self.raiz.join(relativo)) {
                for entrada in entradas.flatten() {
                    if entrada.path().is_dir() {
                        nomes.push(entrada.file_name().to_string_lossy().into_owned());
                    }
                }
            }
            nomes.sort();
            nomes
        }

        pub fn categorias(&self) -> Vec<String> {
            self.listar(Path::new(""))
        }

        pub fn assuntos(&self, categoria: &str) -> Vec<String> {
            self.listar(Path::new(categoria))
        }
    }
}

// ############################################################################
// ⚙️  Backend: BackEnD.bin e Extras.bin como processos filhos
// ############################################################################
//
// Protocolo (uma linha por mensagem, no stdout do processo filho):
//
//   estado chave=valor     atualiza o estado da aplicação
//   log texto              mensagem de log (qualquer outra linha também vira log)
//   sair                   o backend terminou
//
// Chaves de estado que mudam a janela antes dela abrir:
// `titulo`, `app_id`, `largura`, `altura` e `cor` (#rrggbb).
//
// Limite atual: as engines abrem a janela e só voltam quando ela fecha. Por isso o
// estado do backend é aplicado ANTES de abrir a janela e relido DEPOIS de fechá-la;
// atualizar a janela com a execução ainda em andamento exige um gancho de frame/eventos
// nas engines (Trumpet/Violin).

pub mod hambster_backend {
    use panda_vulkan::vulkan_txt::{parse_hex_color, WindowSpec};
    use std::collections::BTreeMap;
    use std::io::{BufRead, BufReader, Write};
    use std::path::Path;
    use std::process::{Child, ChildStdin, Command, Stdio};
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::thread;
    use std::time::{Duration, Instant};

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Mensagem {
        Estado(String, String),
        Log(String),
        Sair,
    }

    pub fn interpretar_linha(linha: &str) -> Mensagem {
        let linha = linha.trim();
        if linha == "sair" {
            return Mensagem::Sair;
        }
        if let Some(resto) = linha.strip_prefix("estado ") {
            if let Some((chave, valor)) = resto.split_once('=') {
                return Mensagem::Estado(chave.trim().to_string(), valor.trim().to_string());
            }
        }
        Mensagem::Log(linha.strip_prefix("log ").unwrap_or(linha).to_string())
    }

    pub struct Processo {
        pub nome: String,
        filho: Child,
        stdin: Option<ChildStdin>,
        recebidas: Receiver<Mensagem>,
    }

    impl Processo {
        pub fn iniciar(nome: &str, caminho: &Path) -> Result<Self, String> {
            let mut filho = Command::new(caminho)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
                .map_err(|erro| {
                    format!(
                        "não consegui executar {nome} ({}): {erro} (falta `chmod +x`?)",
                        caminho.display()
                    )
                })?;

            let saida = filho
                .stdout
                .take()
                .ok_or_else(|| format!("{nome}: sem acesso ao stdout"))?;
            let stdin = filho.stdin.take();

            let (envio, recebidas) = mpsc::channel();
            thread::spawn(move || {
                for linha in BufReader::new(saida).lines().map_while(Result::ok) {
                    if envio.send(interpretar_linha(&linha)).is_err() {
                        break;
                    }
                }
            });

            Ok(Self {
                nome: nome.to_string(),
                filho,
                stdin,
                recebidas,
            })
        }

        /// Mensagens já recebidas, sem esperar.
        pub fn drenar(&self) -> Vec<Mensagem> {
            self.recebidas.try_iter().collect()
        }

        /// Espera mensagens até `limite` (ou até o processo fechar o stdout).
        pub fn aguardar(&self, limite: Instant) -> Vec<Mensagem> {
            let mut mensagens = Vec::new();
            loop {
                let agora = Instant::now();
                if agora >= limite {
                    break;
                }
                match self.recebidas.recv_timeout(limite - agora) {
                    Ok(mensagem) => mensagens.push(mensagem),
                    Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            mensagens
        }

        /// Manda uma linha para o stdin do processo (eventos do frontend).
        pub fn enviar(&mut self, linha: &str) -> Result<(), String> {
            let stdin = self.stdin.as_mut().ok_or("stdin já fechado")?;
            writeln!(stdin, "{linha}")
                .and_then(|_| stdin.flush())
                .map_err(|erro| erro.to_string())
        }

        pub fn encerrar(&mut self) {
            self.stdin.take(); // fecha o stdin: avisa o filho que acabou
            thread::sleep(Duration::from_millis(50));
            if matches!(self.filho.try_wait(), Ok(None)) {
                let _ = self.filho.kill();
            }
            let _ = self.filho.wait();
        }
    }

    impl Drop for Processo {
        fn drop(&mut self) {
            self.encerrar();
        }
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct Estado {
        pub valores: BTreeMap<String, String>,
        pub logs: Vec<String>,
        pub sair: bool,
    }

    impl Estado {
        /// Aplica uma mensagem. Devolve `true` se um valor de estado mudou.
        pub fn aplicar(&mut self, mensagem: Mensagem) -> bool {
            match mensagem {
                Mensagem::Estado(chave, valor) => {
                    let mudou = self.valores.get(&chave) != Some(&valor);
                    self.valores.insert(chave, valor);
                    mudou
                }
                Mensagem::Log(texto) => {
                    self.logs.push(texto);
                    false
                }
                Mensagem::Sair => {
                    self.sair = true;
                    false
                }
            }
        }
    }

    fn numero(texto: &str) -> Option<u32> {
        texto
            .trim()
            .trim_end_matches("px")
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|valor| *valor > 0)
    }

    /// Aplica `titulo`, `app_id`, `largura`, `altura` e `cor` do estado na janela.
    /// Devolve um aviso para cada valor inválido.
    pub fn aplicar_ao_spec(estado: &Estado, spec: &mut WindowSpec) -> Vec<String> {
        let mut avisos = Vec::new();

        if let Some(titulo) = estado.valores.get("titulo") {
            spec.title = titulo.clone();
        }
        if let Some(app_id) = estado.valores.get("app_id") {
            spec.app_id = app_id.clone();
        }
        if let Some(valor) = estado.valores.get("largura") {
            match numero(valor) {
                Some(largura) => spec.width = largura,
                None => avisos.push(format!("estado largura={valor} inválido")),
            }
        }
        if let Some(valor) = estado.valores.get("altura") {
            match numero(valor) {
                Some(altura) => spec.height = altura,
                None => avisos.push(format!("estado altura={valor} inválido")),
            }
        }
        if let Some(valor) = estado.valores.get("cor") {
            match parse_hex_color(valor) {
                Some(cor) => spec.clear = cor,
                None => avisos.push(format!("estado cor={valor} inválido (use #rrggbb)")),
            }
        }

        avisos
    }
}

// ############################################################################
// 🪟 Janela: escolhe a engine Wayland
// ############################################################################
//
// Esta parte faz parte da BIBLIOTECA: não importa as engines (as engines é que
// importam esta biblioteca). Quem de fato chama Trumpet/Violin/Guitar é o módulo
// `hambster_engines`, que só existe no executável (`--cfg principal`).

pub mod hambster_janela {
    use super::runtime_Hambster::{select_engine_for_host, WaylandEngine};
    use super::wayland_env;

    pub fn engine_por_nome(nome: &str) -> Option<WaylandEngine> {
        match nome.trim().to_lowercase().as_str() {
            "trumpet" => Some(WaylandEngine::Trumpet),
            "violin" => Some(WaylandEngine::Violin),
            "guitar" => Some(WaylandEngine::Guitar),
            _ => None,
        }
    }

    /// Engine pedida (ou a que o ambiente permite). Engines reais precisam de um
    /// compositor Wayland: sem socket, cai no simulador Guitar.
    pub fn escolher(forcada: Option<WaylandEngine>) -> Option<WaylandEngine> {
        let base = forcada.or_else(select_engine_for_host);
        match base {
            Some(engine) if engine != WaylandEngine::Guitar && wayland_env::detect_socket().is_none() => {
                Some(WaylandEngine::Guitar)
            }
            outra => outra,
        }
    }
}

// principal:inicio
/// Só no executável: liga as engines ao Hambster.
#[cfg(principal)]
pub mod hambster_engines {
    use super::runtime_Hambster::WaylandEngine;
    // As engines implementam o trait da BIBLIOTECA (libhambster_window.rlib), não a cópia
    // que este executável também carrega: por isso o trait vem de `hambster_window`.
    use hambster_window::runtime_Hambster::WaylandRuntime;
    use panda_vulkan::vulkan_txt::WindowSpec;
    use wayland_engine_trumpet::Trumpet;
    use wayland_engine_violin::Violin;
    use wayland_simulador_engine_guitar::Wayland_Simulador_Engine_Guitar::Guitar;

    pub fn executar(engine: WaylandEngine, spec: &WindowSpec) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        match engine {
            WaylandEngine::Trumpet => Trumpet::run(spec),
            WaylandEngine::Violin => Violin::run(spec),
            WaylandEngine::Guitar => Guitar::run(spec),
        }
    }
}
// principal:fim

// ############################################################################
// ▶️  Programa principal
// ############################################################################

/// Como a janela é aberta: o executável despacha para qualquer engine; Violin e Trumpet
/// passam uma função que abre só a deles (veja `principal`).
pub type AbrirJanela = dyn Fn(WaylandEngine, &WindowSpec) -> Result<Vec<String>, Box<dyn std::error::Error>>;

struct Opcoes {
    /// `--pasta`: se ausente, vale `VulkanFox/Libraries` (ou `VulkanFox/Screen/<n>` com `--tela`).
    pasta: Option<PathBuf>,
    /// `--tela <n>`: usa `VulkanFox/Screen/<n>`.
    tela: Option<String>,
    engine: Option<WaylandEngine>,
    menu: bool,
    aguardar_ms: u64,
    /// `--mousehat`: simulador da interface gráfica no terminal (Esc Esc, botões, código Vulkan).
    mousehat: bool,
    /// `--mousehat-demo`: o mesmo, com um roteiro pronto.
    mousehat_demo: bool,
    /// `--dependencias`: relatório das dependências das libs (repetidas e conflitos).
    dependencias: bool,
    /// `--dependencias-unir`: o mesmo, e cria `deps_unicas` com uma cópia de cada crate.
    dependencias_unir: bool,
    /// `--perfil debug|release`: de qual perfil ler as dependências (padrão: debug).
    perfil: String,
    /// `--criar-conf`: cria os arquivos de conf/ (FrontEnd, Style, BackEnD, Extras, EagleHeart).
    criar_conf: bool,
    /// `--conf <dir>`: pasta dos arquivos (padrão: ./conf).
    conf: Option<PathBuf>,
    /// `--forcar`: recria as fontes de conf/ com o exemplo, mesmo se já existirem.
    forcar: bool,
    /// `--sem-compilar`: com `--criar-conf`, não roda o rustc (sem os .bin).
    sem_compilar: bool,
}

fn ajuda() -> String {
    "\
Hambster_Window: janela Wayland + Vulkan a partir de FrontEnd_Vulkan.txt, FrontEnd_Wayland.txt, Style.txt,
shaders/ghost.SPIR-V, BackEnD.bin, Extras.bin, Basic.bin e EagleHeart.bin.

Uso: Hambster_Window [opções]
  --pasta <dir>      pasta com os arquivos (padrão: VulkanFox/Libraries, ao lado do windows.bin
                     ou em ./VulkanFox; sem VulkanFox, a pasta atual)
  --tela <n>         usa VulkanFox/Screen/<n> (FrontEnd, Style, BackEnd e Extras daquela tela)
  --engine <nome>    trumpet | violin | guitar (padrão: escolhida pelo ambiente)
  --sem-menu         pula a tela inicial e abre direto
  --mousehat         simulador da interface gráfica no terminal: Esc Esc, botões da janela
                     (minimizar, maximizar/restaurar, fechar) e o código Vulkan de cada botão
  --mousehat-demo    o mesmo, com um roteiro pronto
  --criar-conf       cria os arquivos de conf/ (FrontEnd_Vulkan.txt, FrontEnd_Wayland.txt, Style.txt,
                     shaders/ghost.SPIR-V, BackEnD.bin, Extras.bin, Basic.bin, EagleHeart.bin) a partir
                     das fontes Html.txt, style.txt, backend.txt, Extras.rs, Basic.rs e EagleHeart.rs
                     (criadas com um exemplo se não existirem)
  --conf <dir>       pasta do --criar-conf (padrão: conf)
  --forcar           com --criar-conf: recria as fontes com o exemplo
  --sem-compilar     com --criar-conf: não roda o rustc (só as traduções, sem os .bin)
  --dependencias     lê as dependências das libs de VulkanFox/Libraries/Packages, mostra as repetidas
                     (usa só uma) e os conflitos (mesma crate, hashes diferentes)
  --dependencias-unir   o mesmo e cria VulkanFox/Libraries/Packages/deps_unicas (uma cópia de cada crate)
  --perfil <p>       debug (padrão) ou release: perfil das dependências lidas
  --espera <ms>      tempo para o backend enviar o estado inicial (padrão: 300)
  --ajuda            mostra esta ajuda"
        .to_string()
}

fn ler_opcoes(args: &[String]) -> Result<Opcoes, String> {
    let mut opcoes = Opcoes {
        pasta: None,
        tela: None,
        engine: None,
        menu: true,
        aguardar_ms: 300,
        mousehat: false,
        mousehat_demo: false,
        dependencias: false,
        dependencias_unir: false,
        perfil: "debug".to_string(),
        criar_conf: false,
        conf: None,
        forcar: false,
        sem_compilar: false,
    };

    let mut indice = 0;
    while indice < args.len() {
        match args[indice].as_str() {
            "--pasta" => {
                indice += 1;
                opcoes.pasta = Some(PathBuf::from(args.get(indice).ok_or("--pasta precisa de um diretório")?));
            }
            "--tela" => {
                indice += 1;
                opcoes.tela = Some(args.get(indice).ok_or("--tela precisa do número da tela")?.clone());
            }
            "--engine" => {
                indice += 1;
                let nome = args.get(indice).ok_or("--engine precisa de um nome")?;
                opcoes.engine = Some(
                    hambster_janela::engine_por_nome(nome)
                        .ok_or_else(|| format!("engine desconhecida `{nome}` (trumpet | violin | guitar)"))?,
                );
            }
            "--sem-menu" => opcoes.menu = false,
            "--mousehat" => opcoes.mousehat = true,
            "--mousehat-demo" => opcoes.mousehat_demo = true,
            "--criar-conf" => opcoes.criar_conf = true,
            "--conf" => {
                indice += 1;
                opcoes.conf = Some(PathBuf::from(args.get(indice).ok_or("--conf precisa de uma pasta")?));
            }
            "--forcar" => opcoes.forcar = true,
            "--sem-compilar" => opcoes.sem_compilar = true,
            "--dependencias" => opcoes.dependencias = true,
            "--dependencias-unir" => opcoes.dependencias_unir = true,
            "--perfil" => {
                indice += 1;
                let perfil = args.get(indice).ok_or("--perfil precisa de debug ou release")?;
                if perfil != "debug" && perfil != "release" {
                    return Err(format!("perfil desconhecido `{perfil}` (debug | release)"));
                }
                opcoes.perfil = perfil.clone();
            }
            "--espera" => {
                indice += 1;
                opcoes.aguardar_ms = args
                    .get(indice)
                    .and_then(|texto| texto.parse::<u64>().ok())
                    .ok_or("--espera precisa de um número de milissegundos")?;
            }
            outra => return Err(format!("opção desconhecida `{outra}`\n\n{}", ajuda())),
        }
        indice += 1;
    }

    Ok(opcoes)
}

fn ler(pergunta: &str) -> String {
    print!("{pergunta}");
    let _ = io::stdout().flush();
    let mut linha = String::new();
    let _ = io::stdin().read_line(&mut linha);
    linha.trim().to_string()
}

/// Carrega os arquivos, sobe o backend, aplica o estado e abre a janela.
fn iniciar_programa(
    opcoes: &Opcoes,
    config: &Configuracoes,
    pasta: &Path,
    vulkanfox: Option<&Path>,
    fixa: Option<WaylandEngine>,
    abrir: &AbrirJanela,
) -> Result<(), String> {
    // Filebox: declarada agora, usada no futuro (lista e lê VulkanFox/Filebox).
    let _filebox = vulkanfox.map(hambster_filebox::Filebox::em);

    // 1) FrontEnd_Vulkan.txt + FrontEnd_Wayland.txt + Style.txt + shader (+ caminhos do BackEnD.bin, Extras.bin, Basic.bin e EagleHeart.bin)
    let pacote = hambster_arquivos::carregar(pasta)?;
    for aviso in &pacote.avisos {
        eprintln!("aviso: {aviso}");
    }

    let mut spec = pacote.documento.window_spec();

    // O FrontEnd_Wayland.txt manda no título e no app_id da janela (são coisas do Wayland)
    if let Some(wayland) = &pacote.wayland {
        if let Some(titulo) = wayland.meta_valor("title") {
            spec.title = titulo.to_string();
        }
        if let Some(app_id) = wayland.meta_valor("app_id") {
            spec.app_id = app_id.to_string();
        }
        println!(
            "wayland: {} bloco(s), {} instrução(ões) Wayland",
            wayland.blocos.len(),
            wayland.total_instrucoes()
        );
    }
    if let Some(shader) = &pacote.shader {
        println!(
            "shader: {} (SPIR-V {}.{}, {} instruções)",
            shader.nome, shader.versao.0, shader.versao.1, shader.instrucoes
        );
    }
    if !hambster_arquivos::define_tamanho(&pacote.documento) {
        if let Some((largura, altura)) = config.janela() {
            spec.width = largura;
            spec.height = altura;
        }
    }

    // 2) Backend, extras e EagleHeart: processos filhos que enviam o estado da aplicação
    let mut processos: Vec<hambster_backend::Processo> = Vec::new();
    let candidatos = [
        (hambster_arquivos::BACKEND, pacote.backend.as_ref()),
        (hambster_arquivos::EXTRAS, pacote.extras.as_ref()),
        (hambster_arquivos::BASIC, pacote.basic.as_ref()),
        (hambster_arquivos::EAGLEHEART, pacote.eagleheart.as_ref()),
    ];
    for (nome, caminho) in candidatos {
        if let Some(caminho) = caminho {
            match hambster_backend::Processo::iniciar(nome, caminho) {
                Ok(processo) => processos.push(processo),
                Err(erro) => eprintln!("aviso: {erro}"),
            }
        }
    }

    let mut estado = hambster_backend::Estado::default();
    let limite = Instant::now() + Duration::from_millis(opcoes.aguardar_ms);
    for processo in &processos {
        for mensagem in processo.aguardar(limite) {
            estado.aplicar(mensagem);
        }
    }
    for aviso in hambster_backend::aplicar_ao_spec(&estado, &mut spec) {
        eprintln!("aviso: {aviso}");
    }

    // 3) Engine
    let renderizador = config.obter("renderizador").unwrap_or("vulkan");
    if renderizador == "c" || renderizador == "opengl" {
        eprintln!("aviso: renderizador `{renderizador}` ainda não existe; usando vulkan.");
    }
    let forcada = opcoes
        .engine
        .or(if renderizador == "rust" { Some(WaylandEngine::Guitar) } else { None });
    let engine = match fixa {
        Some(engine) => engine,
        None => hambster_janela::escolher(forcada).ok_or("arquitetura não suportada (só x86_64)")?,
    };

    println!("janela: \"{}\" ({}) {}x{}", spec.title, spec.app_id, spec.width, spec.height);
    println!("engine: {}", engine.as_str());
    println!("backend: {} processo(s)", processos.len());

    // 4) Janela: bloqueia até ser fechada
    let resultado = abrir(engine, &spec);

    // 5) Estado final do backend
    for processo in &processos {
        for mensagem in processo.drenar() {
            estado.aplicar(mensagem);
        }
    }
    for (chave, valor) in &estado.valores {
        println!("estado: {chave} = {valor}");
    }
    for texto in &estado.logs {
        println!("backend: {texto}");
    }
    for processo in &mut processos {
        processo.encerrar();
    }

    match resultado {
        Ok(traco) => {
            for linha in traco {
                println!("{linha}");
            }
            Ok(())
        }
        Err(erro) => Err(format!("a engine {} falhou: {erro}", engine.as_str())),
    }
}

/// Programa completo (tela inicial, configurações, FrontEnd/Style/BackEnd, janela).
/// `fixa` força a engine (usado por Violin e Trumpet); `abrir` abre a janela.
pub fn executar_com(args: &[String], fixa: Option<WaylandEngine>, abrir: &AbrirJanela) -> Result<(), String> {
    let opcoes = ler_opcoes(args)?;

    // Onde estão os arquivos: --pasta, ou VulkanFox/Screen/<n> (--tela), ou VulkanFox/Libraries
    // (ao lado do windows.bin ou em ./VulkanFox), ou a pasta atual.
    let atual = env::current_dir().map_err(|erro| format!("não consegui obter a pasta atual: {erro}"))?;
    let pasta_do_executavel = env::current_exe().ok().and_then(|exe| exe.parent().map(|pai| pai.to_path_buf()));
    let vulkanfox = hambster_arquivos::raiz_vulkanfox(pasta_do_executavel.as_deref(), &atual);

    if opcoes.criar_conf {
        let conf = opcoes.conf.clone().unwrap_or_else(|| atual.join(hambster_conf::PASTA_CONF));
        let raiz = vulkanfox.clone().unwrap_or_else(|| atual.join("VulkanFox"));
        return hambster_conf::executar(&conf, &raiz, opcoes.forcar, !opcoes.sem_compilar);
    }

    if opcoes.dependencias || opcoes.dependencias_unir {
        let raiz = vulkanfox.clone().unwrap_or_else(|| atual.join("VulkanFox"));
        return hambster_dependencias::executar(&raiz, &atual, &opcoes.perfil, opcoes.dependencias_unir);
    }
    let pasta = match (&opcoes.pasta, &opcoes.tela, &vulkanfox) {
        (Some(pasta), _, _) => pasta.clone(),
        (None, Some(tela), Some(raiz)) => hambster_arquivos::pasta_da_tela(raiz, tela),
        (None, Some(_), None) => {
            return Err("--tela precisa da pasta VulkanFox (com Libraries/ ao lado do executável ou em ./VulkanFox)".into());
        }
        (None, None, Some(raiz)) => hambster_arquivos::pasta_libraries(raiz),
        (None, None, None) => atual.clone(),
    };

    let tela = hambster_tela::ler_tela();
    let caminho_config = pasta.join(hambster_tela::ARQUIVO_CONFIG);
    let config = Configuracoes::ler_ou_criar(&caminho_config, tela);

    if opcoes.mousehat || opcoes.mousehat_demo {
        let janela = config.janela().unwrap_or((1280, 720));
        let tela_cheia = tela.unwrap_or(janela);
        let mut perguntar = |pergunta: &str| ler(pergunta);
        mousehat::rodar_simulador(&config, janela, tela_cheia, opcoes.mousehat_demo, &mut perguntar);
        return Ok(());
    }

    if opcoes.menu {
        let (largura, altura) = config.janela().unwrap_or((1280, 720));
        let cena = hambster_menu::tela_inicial(largura, altura);
        let mut perguntar = |pergunta: &str| ler(pergunta);

        loop {
            match hambster_menu::escolher(&cena, &mut perguntar) {
                hambster_menu::Acao::Iniciar => break,
                hambster_menu::Acao::Configurar => hambster_menu::configurar(&config),
                hambster_menu::Acao::Sair => return Ok(()),
            }
        }
    }

    iniciar_programa(&opcoes, &config, &pasta, vulkanfox.as_deref(), fixa, abrir)
}

/// Ponto de entrada para quem usa o Hambster como biblioteca (`fn main` das engines etc.).
pub fn principal(args: &[String], fixa: Option<WaylandEngine>, abrir: &AbrirJanela) -> ExitCode {
    if args.iter().any(|arg| arg == "--ajuda" || arg == "-h" || arg == "--help") {
        println!("{}", ajuda());
        return ExitCode::SUCCESS;
    }

    match executar_com(args, fixa, abrir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("Erro: {mensagem}");
            ExitCode::FAILURE
        }
    }
}

// principal:inicio
/// Executável (ELF): só existe com `--cfg principal`.
#[cfg(principal)]
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    principal(&args, None, &hambster_engines::executar)
}
// principal:fim

// ############################################################################
// Testes
// ############################################################################

#[cfg(test)]
mod tests {
    use super::*;
    use panda_vulkan::vulkan_txt::VulkanDoc;

    #[test]
    fn scene_render_frame_lists_all_widgets() {
        let scene = scene::build_scene_runtime("demo", 800, 600);
        assert_eq!(
            scene.render_frame(),
            vec!["scene:demo 800x600".to_string(), "widget:window:app 800x600".to_string()]
        );
    }

    #[test]
    fn marshalling_collects_sources_and_outputs() {
        let mut sources = marshalling::SourceMarshal::new();
        assert!(sources.is_empty());
        sources.push(marshalling::Source::default());
        assert_eq!(sources.len(), 1);

        let mut outputs = marshalling::OutputMarshal::new();
        outputs.push(marshalling::Output::default());
        assert_eq!(outputs.len(), 1);
    }

    #[test]
    fn beaver_picks_the_richest_available_engine() {
        use runtime_Hambster::{select_engine, Environment};

        let some = |text: &str| Some(text.to_string());
        let mut env = Environment {
            arch: "x86_64".to_string(),
            rustc: some("rustc 1.80.0"),
            cargo: some("cargo 1.80.0"),
            rustup: some("rustup 1.27.0"),
        };
        assert_eq!(select_engine(&env), Some(WaylandEngine::Trumpet));

        env.cargo = None;
        assert_eq!(select_engine(&env), Some(WaylandEngine::Violin));

        env.rustup = None;
        assert_eq!(select_engine(&env), Some(WaylandEngine::Guitar));

        env.arch = "aarch64".to_string();
        assert_eq!(select_engine(&env), None);
    }

    // ------------------------------------------------------------------------
    // Wayland (vieram do PandaVulkan)
    // ------------------------------------------------------------------------

    #[test]
    fn wayland_display_resolution_follows_libwayland() {
        let absolute = wayland_env::candidate_sockets(Some("/tmp/custom-wayland"));
        assert_eq!(absolute, vec![std::path::PathBuf::from("/tmp/custom-wayland")]);

        let relative = wayland_env::candidate_sockets(Some("wayland-1"));
        assert!(relative[0].ends_with("wayland-1"));

        let default = wayland_env::candidate_sockets(None);
        assert!(default[0].ends_with("wayland-0"));
    }

    #[test]
    fn detect_socket_is_the_same_as_find_socket() {
        assert_eq!(wayland_env::detect_socket(), wayland_env::find_socket());
    }

    #[test]
    fn wayland_candidates_are_never_empty() {
        assert!(!wayland_env::candidate_sockets(Some("")).is_empty());
        assert!(!wayland_env::candidate_sockets(Some("   ")).is_empty());
    }

    #[test]
    fn wayland_runtime_trait_e_implementavel() {
        use runtime_Hambster::{WaylandEngine, WaylandRuntime};

        struct Fake;
        impl WaylandRuntime for Fake {
            fn engine() -> WaylandEngine {
                WaylandEngine::Guitar
            }
            fn is_real() -> bool {
                false
            }
            fn run(
                _spec: &WindowSpec,
            ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
                Ok(vec!["ok".to_string()])
            }
        }

        assert_eq!(Fake::engine().as_str(), "Wayland_Simulador_Engine_Guitar");
        assert!(!Fake::is_real());
    }

    #[test]
    fn wayland_para_so_existe_para_quatro_propriedades() {
        use hambster_wayland::{wayland_para, WaylandCommand};
        use panda_vulkan::lion_dancing::CssProperty;

        assert_eq!(wayland_para(CssProperty::Display), Some(WaylandCommand::PresentFrame));
        assert_eq!(wayland_para(CssProperty::Position), Some(WaylandCommand::ConfigureSurface));
        assert_eq!(wayland_para(CssProperty::Background), Some(WaylandCommand::BindRenderer));
        assert_eq!(wayland_para(CssProperty::Visibility), Some(WaylandCommand::Flush));
        assert_eq!(wayland_para(CssProperty::Width), None);
        assert_eq!(wayland_para(CssProperty::BackgroundColor), None);
    }

    #[test]
    fn ponte_wayland_vulkan_registra_os_comandos() {
        use hambster_wayland::{WaylandCommand, WaylandSurface, WaylandVulkanBridge};
        use panda_vulkan::lion_dancing::VulkanCommand;

        let mut ponte = WaylandVulkanBridge::new(WaylandSurface::new("janela", 100, 50, 1.0));
        ponte.configure_surface(640, 480, 2.0);
        ponte.present_frame();

        assert_eq!((ponte.surface.width, ponte.surface.height), (640, 480));
        assert_eq!(
            ponte.wayland_commands,
            vec![WaylandCommand::ConfigureSurface, WaylandCommand::PresentFrame]
        );
        assert_eq!(
            ponte.vulkan_commands,
            vec![VulkanCommand::SetRenderArea, VulkanCommand::PresentSurface]
        );
        assert_eq!(WaylandCommand::BindRenderer.as_str(), "bind_renderer");
    }

    // ------------------------------------------------------------------------
    // Tela, configuracoes e menu
    // ------------------------------------------------------------------------

    #[test]
    fn largura_maior_que_altura_e_desktop() {
        assert_eq!(hambster_tela::classificar(1920, 1080), hambster_tela::Formato::Desktop);
        assert_eq!(hambster_tela::classificar(1080, 1920), hambster_tela::Formato::Celular);
        assert_eq!(hambster_tela::classificar(1000, 1000), hambster_tela::Formato::Celular);
    }

    #[test]
    fn xrandr_devolve_o_tamanho_atual() {
        let saida = "Screen 0: minimum 16 x 16, current 1920 x 1080, maximum 32767 x 32767\n\
                     eDP-1 connected primary 1920x1080+0+0\n";
        assert_eq!(hambster_tela::parse_xrandr(saida), Some((1920, 1080)));
        assert_eq!(hambster_tela::parse_xrandr("sem informacao"), None);
    }

    #[test]
    fn janela_se_adapta_ao_formato() {
        use hambster_tela::{ajustar_janela, Formato};
        assert_eq!(ajustar_janela((2560, 1440), Formato::Desktop), (1280, 720));
        assert_eq!(ajustar_janela((1024, 600), Formato::Desktop), (1024, 600));
        assert_eq!(ajustar_janela((1080, 2340), Formato::Celular), (1080, 2340));
    }

    #[test]
    fn configuracoes_padrao_seguem_a_tela() {
        let config = Configuracoes::padrao(Some((1080, 1920)));
        assert_eq!(config.obter("formato"), Some("celular"));
        assert_eq!(config.obter("tela"), Some("1080x1920"));
        assert_eq!(config.janela(), Some((1080, 1920)));
        assert_eq!(config.obter("renderizador"), Some("vulkan"));

        let sem_tela = Configuracoes::padrao(None);
        assert_eq!(sem_tela.janela(), Some((1280, 720)));
    }

    #[test]
    fn configuracoes_validam_e_fazem_ida_e_volta() {
        let mut config = Configuracoes::padrao(Some((1920, 1080)));
        assert!(config.definir("renderizador", "opengl").is_ok());
        assert!(config.definir("renderizador", "directx").is_err());
        assert!(config.definir("janela_largura", "0").is_err());
        assert!(config.definir("janela_largura", "800").is_ok());
        assert!(config.definir("formato", "celular").is_err());

        let texto = config.para_texto();
        assert_eq!(Configuracoes::de_texto(&texto), config);
    }

    #[test]
    fn configuracoes_sao_gravadas_e_relidas_do_disco() {
        let dir = std::env::temp_dir().join(format!("hambster_config_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let caminho = dir.join(hambster_tela::ARQUIVO_CONFIG);

        let criada = Configuracoes::ler_ou_criar(&caminho, Some((1920, 1080)));
        assert!(caminho.is_file());

        std::fs::write(&caminho, "renderizador=rust\njanela_largura=640\njanela_altura=480\nformato=celular\n").unwrap();
        let lida = Configuracoes::ler_ou_criar(&caminho, Some((1920, 1080)));
        assert_eq!(lida.obter("renderizador"), Some("rust"));
        assert_eq!(lida.janela(), Some((640, 480)));
        assert_eq!(lida.obter("formato"), criada.obter("formato")); // vem do xrandr, não do arquivo

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn tela_inicial_tem_dois_botoes() {
        let cena = hambster_menu::tela_inicial(1280, 720);
        assert_eq!(cena.widgets.len(), 2);
        assert!(cena.widgets.iter().all(|widget| widget.kind == "button"));
        assert_eq!(
            hambster_menu::acao_do_botao(&cena.widgets[0].events[0]),
            Some(hambster_menu::Acao::Iniciar)
        );
        assert_eq!(
            hambster_menu::acao_do_botao(&cena.widgets[1].events[0]),
            Some(hambster_menu::Acao::Configurar)
        );
    }

    #[test]
    fn menu_entende_numeros_e_nomes() {
        use hambster_menu::{acao_da_resposta, Acao};
        assert_eq!(acao_da_resposta("1"), Some(Acao::Iniciar));
        assert_eq!(acao_da_resposta(" Iniciar "), Some(Acao::Iniciar));
        assert_eq!(acao_da_resposta("2"), Some(Acao::Configurar));
        assert_eq!(acao_da_resposta("configurações"), Some(Acao::Configurar));
        assert_eq!(acao_da_resposta("0"), Some(Acao::Sair));
        assert_eq!(acao_da_resposta("talvez"), None);
    }

    #[test]
    fn menu_sai_depois_de_respostas_invalidas() {
        let cena = hambster_menu::tela_inicial(1280, 720);
        let mut vazio = |_: &str| String::new();
        assert_eq!(hambster_menu::escolher(&cena, &mut vazio), hambster_menu::Acao::Sair);
    }

    #[test]
    fn configuracoes_so_mostram_os_padroes() {
        // não há perguntas nem alterações: as configurações ainda não estão disponíveis
        let config = Configuracoes::padrao(Some((1920, 1080)));
        let antes = config.clone();
        hambster_menu::configurar(&config);
        assert_eq!(config, antes);
        assert!(!mousehat::CONFIGURACOES_DISPONIVEIS);
    }

    // ------------------------------------------------------------------------
    // MouseHat
    // ------------------------------------------------------------------------

    fn interface_de_exemplo() -> mousehat::Interface {
        mousehat::Interface::novo((800, 600), (1920, 1080), Configuracoes::padrao(Some((1920, 1080))))
    }

    #[test]
    fn botoes_da_janela_ficam_no_canto_superior_direito() {
        use mousehat::{controles_da_janela, MARGEM_CONTROLES, TAMANHO_CONTROLE};

        let controles = controles_da_janela(800, false);
        let nomes: Vec<&str> = controles.iter().map(|e| e.nome.as_str()).collect();
        assert_eq!(nomes, vec!["minimizar", "maximizar", "fechar"]);

        // o fechar é o mais à direita, encostado na margem, no alto
        let fechar = controles[2].area;
        assert_eq!(fechar.x + fechar.largura + MARGEM_CONTROLES, 800);
        assert_eq!(fechar.y, MARGEM_CONTROLES);
        assert!(controles[0].area.x < controles[1].area.x && controles[1].area.x < controles[2].area.x);
        assert!(controles
            .iter()
            .all(|e| e.area.largura == TAMANHO_CONTROLE && e.area.altura == TAMANHO_CONTROLE));

        // maximizada: o do meio vira restaurar
        assert_eq!(controles_da_janela(800, true)[1].nome, "restaurar");
    }

    #[test]
    fn esc_esc_abre_e_fecha_o_menu() {
        let t0 = Instant::now();
        let mut ui = interface_de_exemplo();
        assert_eq!(ui.tela, mousehat::Tela::Aplicativo);

        assert_eq!(ui.esc(t0), None); // 1º Esc
        assert_eq!(ui.esc(t0 + Duration::from_millis(300)), Some(mousehat::Saida::MenuAberto));
        assert_eq!(ui.tela, mousehat::Tela::Menu);
        assert!(ui.elemento("iniciar").is_some() && ui.elemento("configuracoes").is_some());

        // outro Esc Esc fecha
        assert_eq!(ui.esc(t0 + Duration::from_secs(2)), None);
        assert_eq!(
            ui.esc(t0 + Duration::from_secs(2) + Duration::from_millis(100)),
            Some(mousehat::Saida::MenuFechado)
        );
        assert_eq!(ui.tela, mousehat::Tela::Aplicativo);
    }

    #[test]
    fn esc_separados_demais_nao_contam() {
        let t0 = Instant::now();
        let mut ui = interface_de_exemplo();
        assert_eq!(ui.esc(t0), None);
        assert_eq!(ui.esc(t0 + Duration::from_millis(900)), None);
        assert_eq!(ui.tela, mousehat::Tela::Aplicativo);
    }

    #[test]
    fn menu_e_configuracoes_pelos_botoes_com_tudo_padrao() {
        use mousehat::{Saida, Tela};

        let t0 = Instant::now();
        let mut ui = interface_de_exemplo();
        ui.esc(t0);
        ui.esc(t0 + Duration::from_millis(10));

        let (cx, cy) = ui.elemento("configuracoes").unwrap().area.centro();
        assert_eq!(ui.clique(cx, cy), Some(Saida::AbriuConfiguracoes));
        assert_eq!(ui.tela, Tela::Configuracoes);

        // tudo padrão e indisponível
        let opcoes = ui.opcoes();
        assert!(!opcoes.is_empty());
        assert!(opcoes.iter().all(|opcao| opcao.contains("indisponível")));

        let (vx, vy) = ui.elemento("voltar").unwrap().area.centro();
        assert_eq!(ui.clique(vx, vy), Some(Saida::Voltou));
        assert_eq!(ui.tela, Tela::Menu);

        let (ix, iy) = ui.elemento("iniciar").unwrap().area.centro();
        assert_eq!(ui.clique(ix, iy), Some(Saida::Iniciar));
        assert_eq!(ui.tela, Tela::Aplicativo);
    }

    #[test]
    fn clique_fora_dos_botoes_nao_faz_nada() {
        let mut ui = interface_de_exemplo();
        assert_eq!(ui.clique(400, 300), None);
        assert!(ui.codigo_vulkan.is_empty());
    }

    #[test]
    fn clique_no_botao_gera_o_codigo_vulkan_dele() {
        let mut ui = interface_de_exemplo();
        let fechar = ui.elemento("fechar").unwrap().area;
        let (x, y) = fechar.centro();
        assert_eq!(ui.clique(x, y), Some(mousehat::Saida::Fechar));

        let codigo = ui.codigo_vulkan.join("\n");
        assert!(codigo.starts_with("node fechar button"), "{codigo}");
        assert!(codigo.contains("set_viewport_width"), "{codigo}");
        assert!(
            codigo.contains(&format!("{}px {}px {}px {}px", fechar.x, fechar.y, fechar.largura, fechar.altura)),
            "{codigo}"
        );
    }

    #[test]
    fn maximizar_e_restaurar_atualizam_as_coordenadas_e_o_codigo_vulkan() {
        use mousehat::Saida;

        let mut ui = interface_de_exemplo();
        let antes = ui.elemento("maximizar").unwrap().area;
        let (x, y) = antes.centro();
        assert_eq!(ui.clique(x, y), Some(Saida::Maximizar));
        assert!(ui.maximizada);
        assert_eq!((ui.largura, ui.altura), (1920, 1080));

        // o botão seguiu a borda direita: nome novo, coordenadas novas, código Vulkan novo
        let depois = ui.elemento("restaurar").unwrap().area;
        assert!(depois.x > antes.x);
        let codigo = ui.codigo_vulkan.join("\n");
        assert!(codigo.contains("restaurar"), "{codigo}");
        assert!(
            codigo.contains(&format!("{}px {}px {}px {}px", depois.x, depois.y, depois.largura, depois.altura)),
            "{codigo}"
        );

        // restaurar volta ao tamanho e ao lugar de antes
        let (rx, ry) = depois.centro();
        assert_eq!(ui.clique(rx, ry), Some(Saida::Restaurar));
        assert!(!ui.maximizada);
        assert_eq!((ui.largura, ui.altura), (800, 600));
        assert_eq!(ui.elemento("maximizar").unwrap().area, antes);
    }

    #[test]
    fn redimensionar_move_os_botoes_da_janela() {
        let mut ui = interface_de_exemplo();
        let antes = ui.elemento("fechar").unwrap().area.x;
        ui.redimensionar(1000, 500);
        assert_eq!(ui.elemento("fechar").unwrap().area.x, antes + 200);
    }

    #[test]
    fn cena_do_mousehat_lista_os_botoes_com_eventos() {
        let t0 = Instant::now();
        let mut ui = interface_de_exemplo();
        assert_eq!(ui.cena().widgets.len(), 3); // só os botões da janela
        ui.esc(t0);
        ui.esc(t0 + Duration::from_millis(10));
        let cena = ui.cena();
        assert_eq!(cena.widgets.len(), 5);
        assert!(cena.widgets.iter().all(|widget| widget.kind == "button"));
        assert!(cena.widgets.iter().any(|widget| widget.events == vec!["click:fechar".to_string()]));
    }

    #[test]
    fn simulador_do_mousehat_entende_os_comandos() {
        let t0 = Instant::now();
        let mut ui = interface_de_exemplo();

        let texto = mousehat::executar_comando(&mut ui, "esc esc", t0);
        assert!(texto.iter().any(|linha| linha.contains("menu aberto")));
        assert_eq!(ui.tela, mousehat::Tela::Menu);

        let texto = mousehat::executar_comando(&mut ui, "botao configuracoes", t0);
        assert!(texto.iter().any(|linha| linha.contains("configurações")));
        assert!(texto.iter().any(|linha| linha.contains("indisponível")));

        let texto = mousehat::executar_comando(&mut ui, "botao inexistente", t0);
        assert!(texto[0].contains("não existe"));

        mousehat::executar_comando(&mut ui, "tamanho 1000 500", t0);
        assert_eq!((ui.largura, ui.altura), (1000, 500));

        let texto = mousehat::executar_comando(&mut ui, "banana", t0);
        assert!(texto[0].contains("desconhecido"));
    }

    #[test]
    fn roteiro_de_demonstracao_roda_inteiro() {
        let t0 = Instant::now();
        let mut ui = interface_de_exemplo();
        let mut tudo: Vec<String> = Vec::new();
        for comando in mousehat::ROTEIRO_DEMO {
            tudo.extend(mousehat::executar_comando(&mut ui, comando, t0));
        }
        assert!(tudo.iter().any(|linha| linha.contains("maximizar (a janela ocupa a tela)")));
        assert!(tudo.iter().any(|linha| linha.contains("restaurar o tamanho anterior")));
        assert!(tudo.iter().any(|linha| linha.contains("fechar a janela")));
    }

    // ------------------------------------------------------------------------
    // Dependências repetidas: usar só uma, sem conflito
    // ------------------------------------------------------------------------

    fn criar_rlib(pasta: &Path, arquivo: &str) {
        std::fs::create_dir_all(pasta).unwrap();
        std::fs::write(pasta.join(arquivo), arquivo.as_bytes()).unwrap();
    }

    fn deps_da_lib(base: &Path, lib: &str) -> PathBuf {
        base.join("Libraries/Packages").join(lib).join("Packages/target/debug/deps")
    }

    #[test]
    fn nome_da_rlib_separa_crate_e_hash() {
        use hambster_dependencias::separar_nome;
        assert_eq!(separar_nome("libash-3f2a9c.rlib"), Some(("ash".to_string(), "3f2a9c".to_string())));
        assert_eq!(
            separar_nome("libwayland_client-0123abc.rlib"),
            Some(("wayland_client".to_string(), "0123abc".to_string()))
        );
        assert_eq!(separar_nome("libpanda_vulkan.rlib"), None); // sem hash: não é dependência
        assert_eq!(separar_nome("libash-3f2a9c.rmeta"), None);
        assert_eq!(separar_nome("ash-3f2a9c.rlib"), None);
    }

    #[test]
    fn repetidas_usam_so_uma_e_hash_diferente_e_conflito() {
        use hambster_dependencias::{ler_dependencias, unificar};

        let dir = pasta_temporaria("hambster_deps");
        let base = dir.join("VulkanFox");
        // Trumpet e Violin baixaram as mesmas crates; no wayland_client os hashes diferem
        criar_rlib(&deps_da_lib(&base, "wayland_engine_trumpet"), "libash-aaa111.rlib");
        criar_rlib(&deps_da_lib(&base, "wayland_engine_trumpet"), "libwayland_client-ccc333.rlib");
        criar_rlib(&deps_da_lib(&base, "wayland_engine_violin"), "libash-aaa111.rlib");
        criar_rlib(&deps_da_lib(&base, "wayland_engine_violin"), "libwayland_client-bbb222.rlib");

        let plano = ler_dependencias(&base, "debug");
        assert_eq!(plano.escolhidas.len(), 2); // uma de cada crate
        assert_eq!(plano.repetidas.len(), 1); // a ash do Violin é igual à do Trumpet: ignorada
        assert_eq!(plano.repetidas[0].origem, "wayland_engine_violin");
        assert_eq!(plano.conflitos.len(), 1);
        assert_eq!(plano.conflitos[0].crate_nome, "wayland_client");
        assert_eq!(plano.conflitos[0].versoes.len(), 2);

        // com conflito não une nada
        let destino = base.join("Libraries/Packages/deps_unicas");
        assert!(unificar(&plano, &destino).is_err());
        assert!(!destino.exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn unificar_deixa_uma_copia_de_cada_crate() {
        use hambster_dependencias::{ler_dependencias, ler_rlibs, unificar};

        let dir = pasta_temporaria("hambster_unica");
        let base = dir.join("VulkanFox");
        for lib in ["wayland_engine_trumpet", "wayland_engine_violin"] {
            criar_rlib(&deps_da_lib(&base, lib), "libash-aaa111.rlib");
            criar_rlib(&deps_da_lib(&base, lib), "libwayland_client-bbb222.rlib");
        }
        let destino = base.join("Libraries/Packages/deps_unicas");
        criar_rlib(&destino, "libvelha-000000.rlib"); // sobra de uma unificação antiga

        let plano = ler_dependencias(&base, "debug");
        assert!(plano.conflitos.is_empty());
        assert_eq!(plano.repetidas.len(), 2);
        assert_eq!(unificar(&plano, &destino).unwrap(), 2);

        let nomes: Vec<String> = ler_rlibs(&destino, "unica").into_iter().map(|rlib| rlib.crate_nome).collect();
        assert_eq!(nomes, vec!["ash".to_string(), "wayland_client".to_string()]);

        // rodar de novo não duplica nada
        assert_eq!(unificar(&plano, &destino).unwrap(), 2);
        assert_eq!(ler_rlibs(&destino, "unica").len(), 2);

        // a pasta única não conta como lib nem entra na leitura das dependências
        assert_eq!(ler_dependencias(&base, "debug").escolhidas.len(), 2);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn mesma_lib_em_varios_lugares_usa_so_a_de_maior_prioridade() {
        use hambster_dependencias::{candidatas, escolher_libs};

        let dir = pasta_temporaria("hambster_libs");
        let base = dir.join("VulkanFox");
        criar_rlib(&base.join("Libraries/Packages/minha"), "libminha.rlib");
        criar_rlib(&base.join("Libraries/Cargo/minha"), "libminha.rlib");
        criar_rlib(&dir, "libminha.rlib");
        criar_rlib(&dir, "libso_na_pasta.rlib");

        assert_eq!(candidatas(&base, &dir, "minha").len(), 3);

        let libs = escolher_libs(&base, &dir);
        let minha = libs.iter().find(|lib| lib.nome == "minha").unwrap();
        assert!(minha.usada.ends_with("Libraries/Packages/minha/libminha.rlib"));
        assert_eq!(minha.descartadas.len(), 2);

        let so = libs.iter().find(|lib| lib.nome == "so_na_pasta").unwrap();
        assert!(so.descartadas.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn relatorio_de_dependencias_mostra_repetidas_e_conflitos() {
        use hambster_dependencias::{planejar, relatorio, Rlib};

        let rlib = |crate_nome: &str, hash: &str, origem: &str| Rlib {
            crate_nome: crate_nome.to_string(),
            hash: hash.to_string(),
            caminho: PathBuf::from(format!("{origem}/lib{crate_nome}-{hash}.rlib")),
            origem: origem.to_string(),
        };
        let plano = planejar(vec![
            rlib("ash", "a1", "trumpet"),
            rlib("ash", "a1", "violin"),
            rlib("log", "l1", "trumpet"),
            rlib("log", "l2", "violin"),
        ]);
        let texto = relatorio(&[], &plano, "debug").join("\n");
        assert!(texto.contains("2 crate(s), 1 repetida(s) ignorada(s), 1 conflito(s)"), "{texto}");
        assert!(texto.contains("CONFLITO em `log`"), "{texto}");
    }

    // ------------------------------------------------------------------------
    // conf/: FrontEnd, Style, BackEnd, Extras e EagleHeart
    // ------------------------------------------------------------------------

    #[test]
    fn fontes_de_conf_so_sao_escritas_se_faltarem_ou_com_forcar() {
        use hambster_conf::escrever_fonte;

        let dir = pasta_temporaria("hambster_fonte");
        let arquivo = dir.join("Html.txt");

        assert_eq!(escrever_fonte(&arquivo, "um", false), Ok(true)); // criou
        assert_eq!(escrever_fonte(&arquivo, "dois", false), Ok(false)); // mantém o que você editou
        assert_eq!(std::fs::read_to_string(&arquivo).unwrap(), "um");
        assert_eq!(escrever_fonte(&arquivo, "dois", true), Ok(true)); // --forcar
        assert_eq!(std::fs::read_to_string(&arquivo).unwrap(), "dois");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn criar_conf_gera_frontend_style_backend_e_as_fontes() {
        use hambster_conf::criar_conf;

        let dir = pasta_temporaria("hambster_conf");
        let conf = dir.join("conf");
        let base = dir.join("VulkanFox");

        let rel = criar_conf(&conf, &base, false, false);
        assert_eq!(rel.erros, 0, "{:?}", rel.linhas);
        for arquivo in [
            "Html.txt",
            "style.txt",
            "backend.txt",
            "Extras.rs",
            "Basic.rs",
            "EagleHeart.rs",
            "FrontEnd_Vulkan.txt",
            "FrontEnd_Wayland.txt",
            "Style.txt",
            "BackEnD.rs",
            "shaders/ghost.SPIR-V",
        ] {
            assert!(conf.join(arquivo).is_file(), "faltou {arquivo}");
        }
        assert!(!conf.join("BackEnD.bin").exists()); // sem compilar não há .bin

        // o BackEnD.rs gerado pelo FoxHat usa a engine Guitar atual
        let backend = std::fs::read_to_string(conf.join("BackEnD.rs")).unwrap();
        assert!(backend.contains("fn main()"));
        assert!(backend.contains("wayland_simulador_engine_guitar"));

        // o Hambster lê o que foi gerado: FrontEnd + Style
        let pacote = hambster_arquivos::carregar(&conf).unwrap();
        assert_eq!(pacote.documento.window_spec().width, 1280);
        assert!(pacote.wayland.is_some() && pacote.shader.is_some());
        assert_eq!(pacote.shader.as_ref().unwrap().limite_ids, 14);
        assert!(pacote.backend.is_none());
        assert!(pacote.avisos.iter().any(|aviso| aviso.contains(hambster_arquivos::BACKEND)));

        // editar a fonte e rodar de novo: a saída acompanha e a fonte editada é mantida
        std::fs::write(conf.join("Html.txt"), "window app {\n    width: 640px;\n    height: 480px;\n}\n").unwrap();
        assert_eq!(criar_conf(&conf, &base, false, false).erros, 0);
        assert_eq!(hambster_arquivos::carregar(&conf).unwrap().documento.window_spec().width, 640);

        // --forcar volta ao exemplo
        assert_eq!(criar_conf(&conf, &base, true, false).erros, 0);
        assert_eq!(hambster_arquivos::carregar(&conf).unwrap().documento.window_spec().width, 1280);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn criar_conf_acusa_fonte_com_erro() {
        use hambster_conf::criar_conf;

        let dir = pasta_temporaria("hambster_conf_erro");
        let conf = dir.join("conf");
        std::fs::create_dir_all(&conf).unwrap();
        std::fs::write(conf.join("style.txt"), "propriedade-que-nao-existe: 1;\n").unwrap();

        let rel = criar_conf(&conf, &dir.join("VulkanFox"), false, false);
        assert!(rel.erros >= 1, "{:?}", rel.linhas);
        assert!(rel.linhas.iter().any(|linha| linha.contains("style.txt")), "{:?}", rel.linhas);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn backend_so_compila_com_as_libs_do_guitar() {
        use hambster_conf::argumentos_do_backend;

        let dir = pasta_temporaria("hambster_args_backend");
        let base = dir.join("VulkanFox");

        let faltando = argumentos_do_backend(&base).unwrap_err();
        assert_eq!(faltando.len(), 3);

        for lib in ["panda_vulkan", "hambster_window", "wayland_simulador_engine_guitar"] {
            criar_rlib(&base.join("Libraries/Packages").join(lib), &format!("lib{lib}.rlib"));
        }
        let args = argumentos_do_backend(&base).unwrap();
        assert_eq!(args.iter().filter(|arg| *arg == "--extern").count(), 2);
        assert!(args.iter().any(|arg| arg.starts_with("wayland_simulador_engine_guitar=")));
        assert!(args.iter().any(|arg| arg.starts_with("dependency=") && arg.ends_with("hambster_window")));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn programas_padrao_do_conf_seguem_o_protocolo_do_backend() {
        // Extras e EagleHeart imprimem só linhas do protocolo (`estado`, `log` e `sair`)
        for fonte in [hambster_conf::EXTRAS_PADRAO, hambster_conf::BASIC_PADRAO, hambster_conf::EAGLEHEART_PADRAO] {
            assert!(fonte.contains("fn main()"));
            assert!(fonte.contains("println!(\"sair\")"));
        }
        assert!(hambster_conf::EAGLEHEART_PADRAO.contains("pub struct Filebox"));
        assert!(hambster_conf::EAGLEHEART_PADRAO.contains("estado filebox_raiz="));
    }

    // ------------------------------------------------------------------------
    // FrontEnd_Wayland.txt, shader SPIR-V e Basic.bin
    // ------------------------------------------------------------------------

    #[test]
    fn wayland_txt_ida_e_volta_e_erros() {
        use hambster_wayland_txt::{WaylandDoc, VERSAO};

        let doc = hambster_wayland_txt::de_vulkan(&front_de_exemplo());
        assert!(doc.meta_valor("title").is_some());
        let texto = doc.to_text();
        assert!(texto.starts_with(&format!("PANDA-WAYLAND {VERSAO}\n")));
        assert_eq!(WaylandDoc::parse(&texto).unwrap(), doc);

        assert!(WaylandDoc::parse("").is_err());
        assert!(WaylandDoc::parse("PANDA-VULKAN 1\n").is_err()); // outro formato
        assert!(WaylandDoc::parse("PANDA-WAYLAND 1\n  configure_surface a b\n").unwrap_err().contains("antes de um `node`"));
        assert!(WaylandDoc::parse("PANDA-WAYLAND 1\nnode so_dois campos\n").is_err());
        assert!(WaylandDoc::parse("PANDA-WAYLAND 1\nlixo\n").unwrap_err().contains("não entendi"));
    }

    #[test]
    fn wayland_txt_vem_das_instrucoes_vulkan() {
        let vulkan = front_de_exemplo();
        let wayland = hambster_wayland_txt::de_vulkan(&vulkan);

        // um bloco por nó, com o mesmo id e pai
        assert_eq!(wayland.blocos.len(), vulkan.nodes.len());
        assert_eq!(wayland.blocos[0].id, vulkan.nodes[0].id);

        // a janela sempre ganha superfície, renderizador e quadro
        let janela = wayland.blocos.iter().find(|bloco| bloco.tag == "window").unwrap();
        let comandos: Vec<&str> = janela.instrucoes.iter().map(|item| item.comando.as_str()).collect();
        assert!(comandos.len() >= 3, "{comandos:?}");
        assert!(janela.instrucoes.iter().any(|item| item.alvo == "xdg_toplevel" && item.valor == "800x600"));
        assert!(janela.instrucoes.iter().any(|item| item.valor == "vulkan"));

        // título e app_id vêm da janela
        let spec = vulkan.window_spec();
        assert_eq!(wayland.meta_valor("title"), Some(spec.title.as_str()));
        assert_eq!(wayland.meta_valor("app_id"), Some(spec.app_id.as_str()));
    }

    #[test]
    fn propriedade_de_faz_o_caminho_inverso_da_tabela() {
        use panda_vulkan::lion_dancing::{mapping_for, CssProperty};

        let mapeamento = mapping_for(CssProperty::Width).unwrap();
        let achada = hambster_wayland_txt::propriedade_de(mapeamento.vulkan_command.as_str(), mapeamento.target);
        assert!(achada.is_some());
        assert!(hambster_wayland_txt::propriedade_de("comando_que_nao_existe", "alvo").is_none());
    }

    #[test]
    fn shader_ghost_padrao_e_um_spirv_bem_formado() {
        use hambster_spirv::{contar_instrucoes, ghost_padrao, ghost_palavras, Shader, MAGIC};

        let palavras = ghost_palavras();
        assert_eq!(palavras[0], MAGIC);
        assert_eq!(palavras[1], 0x0001_0000); // SPIR-V 1.0
        assert_eq!(palavras[3], 14); // limite de ids
        assert_eq!(contar_instrucoes(&palavras), Ok(21));

        // nenhum id usado passa do limite de ids
        let mut maior = 0;
        let mut indice = 5;
        while indice < palavras.len() {
            let tamanho = (palavras[indice] >> 16) as usize;
            if tamanho > 1 && (palavras[indice] & 0xffff) == 43 {
                maior = maior.max(palavras[indice + 2]); // OpConstant: o id é o segundo operando
            }
            indice += tamanho;
        }
        assert!(maior < palavras[3]);

        let bytes = ghost_padrao();
        assert_eq!(bytes.len(), palavras.len() * 4);
        let shader = Shader::de_bytes("ghost.SPIR-V", &bytes).unwrap();
        assert_eq!(shader.versao, (1, 0));
        assert_eq!(shader.instrucoes, 21);
        assert_eq!(shader.palavras, palavras);
    }

    #[test]
    fn shader_invalido_e_recusado_com_o_motivo() {
        use hambster_spirv::{ghost_padrao, Shader};

        assert!(Shader::de_bytes("a", &[0u8; 8]).unwrap_err().contains("pequeno demais"));

        let mut bytes = ghost_padrao();
        bytes.push(0);
        assert!(Shader::de_bytes("a", &bytes).unwrap_err().contains("múltiplo de 4"));

        let mut ruim = ghost_padrao();
        ruim[0] = 0;
        assert!(Shader::de_bytes("a", &ruim).unwrap_err().contains("não é SPIR-V"));

        // instrução que passa do fim: corta o último byte útil trocando o tamanho da última instrução
        let mut passa = ghost_padrao();
        let ultima = passa.len() - 4;
        passa[ultima + 2] = 9; // tamanho 9 palavras onde só há 1
        assert!(Shader::de_bytes("a", &passa).unwrap_err().contains("passa do fim"));
    }

    #[test]
    fn shader_big_endian_tambem_e_lido() {
        use hambster_spirv::{ghost_padrao, Shader};

        let invertido: Vec<u8> = ghost_padrao()
            .chunks(4)
            .flat_map(|palavra| [palavra[3], palavra[2], palavra[1], palavra[0]])
            .collect();
        let shader = Shader::de_bytes("be", &invertido).unwrap();
        assert_eq!(shader.versao, (1, 0));
    }

    #[test]
    fn carregar_usa_os_arquivos_novos_e_aceita_o_nome_antigo() {
        let dir = pasta_temporaria("hambster_nomes");

        // só o nome antigo: funciona, com um aviso
        front_de_exemplo().write_file(&dir.join("FrontEnd.txt").to_string_lossy()).unwrap();
        let antigo = hambster_arquivos::carregar(&dir).unwrap();
        assert!(antigo.avisos.iter().any(|aviso| aviso.contains("nome antigo")));
        assert!(antigo.wayland.is_none() && antigo.shader.is_none());

        // o nome novo vale; wayland e shader são lidos; um shader quebrado vira aviso
        front_de_exemplo().write_file(&dir.join(hambster_arquivos::FRONTEND_VULKAN).to_string_lossy()).unwrap();
        hambster_wayland_txt::de_vulkan(&front_de_exemplo())
            .write_file(&dir.join(hambster_arquivos::FRONTEND_WAYLAND).to_string_lossy())
            .unwrap();
        std::fs::create_dir_all(dir.join("shaders")).unwrap();
        std::fs::write(dir.join("shaders/ghost.SPIR-V"), b"isto nao e spirv!!!!").unwrap();
        let novo = hambster_arquivos::carregar(&dir).unwrap();
        assert!(!novo.avisos.iter().any(|aviso| aviso.contains("nome antigo")));
        assert!(novo.wayland.is_some());
        assert!(novo.shader.is_none());
        assert!(novo.avisos.iter().any(|aviso| aviso.contains("não é SPIR-V")));

        std::fs::write(dir.join("shaders/ghost.SPIR-V"), hambster_spirv::ghost_padrao()).unwrap();
        assert!(hambster_arquivos::carregar(&dir).unwrap().shader.is_some());

        // Basic.bin é opcional, como o Extras.bin
        assert!(novo.basic.is_none());
        std::fs::write(dir.join(hambster_arquivos::BASIC), b"x").unwrap();
        assert!(hambster_arquivos::carregar(&dir).unwrap().basic.is_some());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn opcoes_do_criar_conf_na_linha_de_comando() {
        let args: Vec<String> = ["--criar-conf", "--conf", "minha_conf", "--forcar", "--sem-compilar"]
            .iter()
            .map(|texto| texto.to_string())
            .collect();
        let opcoes = ler_opcoes(&args).unwrap();
        assert!(opcoes.criar_conf && opcoes.forcar && opcoes.sem_compilar);
        assert_eq!(opcoes.conf, Some(PathBuf::from("minha_conf")));

        assert!(ler_opcoes(&["--conf".to_string()]).is_err());
        let padrao = ler_opcoes(&["--criar-conf".to_string()]).unwrap();
        assert_eq!(padrao.conf, None);
        assert!(!padrao.forcar && !padrao.sem_compilar);
    }

    #[test]
    fn opcoes_de_dependencias_na_linha_de_comando() {
        let opcoes = ler_opcoes(&["--dependencias".to_string()]).unwrap();
        assert!(opcoes.dependencias && !opcoes.dependencias_unir);
        assert_eq!(opcoes.perfil, "debug");

        let unir = ler_opcoes(&["--dependencias-unir".to_string(), "--perfil".to_string(), "release".to_string()]).unwrap();
        assert!(unir.dependencias_unir);
        assert_eq!(unir.perfil, "release");

        assert!(ler_opcoes(&["--perfil".to_string(), "meio".to_string()]).is_err());
        assert!(ler_opcoes(&["--perfil".to_string()]).is_err());
    }

    #[test]
    fn opcoes_do_mousehat_na_linha_de_comando() {
        let opcoes = ler_opcoes(&["--mousehat".to_string()]).unwrap();
        assert!(opcoes.mousehat && !opcoes.mousehat_demo);
        let demo = ler_opcoes(&["--mousehat-demo".to_string()]).unwrap();
        assert!(demo.mousehat_demo);
    }

    // ------------------------------------------------------------------------
    // FrontEnd.txt + Style.txt
    // ------------------------------------------------------------------------

    fn front_de_exemplo() -> VulkanDoc {
        panda_vulkan::laser_owl_markup::compile(
            "window app {\n    width: 800px;\n    height: 600px;\n    background-color: #0b1020;\n}\n",
        )
        .expect("o FrontEnd de exemplo deve compilar")
    }

    fn style_de_exemplo() -> VulkanDoc {
        let texto = panda_vulkan::laser_owl_to_vulkan("background-color: #ff0000;")
            .expect("o estilo de exemplo deve compilar");
        VulkanDoc::parse(&texto).expect("o estilo gerado deve ser lido de volta")
    }

    #[test]
    fn estilo_vence_o_frontend_na_janela() {
        let front = front_de_exemplo();
        assert!(front.window_spec().clear[0] < 0.1);

        let combinado = hambster_arquivos::combinar(&front, &style_de_exemplo()).unwrap();
        let janela = combinado.window_spec();
        assert!(janela.clear[0] > 0.99 && janela.clear[1] < 0.01); // vermelho do Style.txt
        assert_eq!((janela.width, janela.height), (800, 600)); // tamanho continua do FrontEnd
        assert_eq!(combinado.nodes.len(), front.nodes.len());
    }

    #[test]
    fn define_tamanho_olha_a_janela() {
        assert!(hambster_arquivos::define_tamanho(&front_de_exemplo()));
        assert!(!hambster_arquivos::define_tamanho(&style_de_exemplo()));
    }

    #[test]
    fn carregar_pede_o_frontend_e_avisa_do_resto() {
        let dir = std::env::temp_dir().join(format!("hambster_arquivos_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let erro = hambster_arquivos::carregar(&dir).unwrap_err();
        assert!(erro.contains(hambster_arquivos::FRONTEND_VULKAN));

        front_de_exemplo().write_file(&dir.join(hambster_arquivos::FRONTEND_VULKAN).to_string_lossy()).unwrap();
        let pacote = hambster_arquivos::carregar(&dir).unwrap();
        assert!(pacote.backend.is_none());
        assert!(pacote.extras.is_none());
        assert!(pacote.avisos.iter().any(|aviso| aviso.contains(hambster_arquivos::STYLE)));
        assert!(pacote.avisos.iter().any(|aviso| aviso.contains(hambster_arquivos::BACKEND)));

        std::fs::remove_dir_all(&dir).ok();
    }

    // ------------------------------------------------------------------------
    // Backend
    // ------------------------------------------------------------------------

    #[test]
    fn linhas_do_backend_viram_mensagens() {
        use hambster_backend::{interpretar_linha, Mensagem};
        assert_eq!(
            interpretar_linha("estado titulo = Olá mundo"),
            Mensagem::Estado("titulo".to_string(), "Olá mundo".to_string())
        );
        assert_eq!(interpretar_linha("log pronto"), Mensagem::Log("pronto".to_string()));
        assert_eq!(interpretar_linha("qualquer coisa"), Mensagem::Log("qualquer coisa".to_string()));
        assert_eq!(interpretar_linha("estado semigual"), Mensagem::Log("estado semigual".to_string()));
        assert_eq!(interpretar_linha("sair"), Mensagem::Sair);
    }

    #[test]
    fn estado_avisa_quando_o_valor_muda() {
        use hambster_backend::{Estado, Mensagem};
        let mut estado = Estado::default();
        assert!(estado.aplicar(Mensagem::Estado("a".into(), "1".into())));
        assert!(!estado.aplicar(Mensagem::Estado("a".into(), "1".into())));
        assert!(estado.aplicar(Mensagem::Estado("a".into(), "2".into())));
        assert!(!estado.aplicar(Mensagem::Log("oi".into())));
        assert_eq!(estado.logs, vec!["oi".to_string()]);
        assert!(!estado.sair);
        estado.aplicar(Mensagem::Sair);
        assert!(estado.sair);
    }

    #[test]
    fn estado_do_backend_muda_a_janela() {
        use hambster_backend::{aplicar_ao_spec, Estado, Mensagem};

        let mut estado = Estado::default();
        for (chave, valor) in [
            ("titulo", "Meu app"),
            ("largura", "640px"),
            ("altura", "zero"),
            ("cor", "#ff0000"),
        ] {
            estado.aplicar(Mensagem::Estado(chave.to_string(), valor.to_string()));
        }

        let mut spec = front_de_exemplo().window_spec();
        let avisos = aplicar_ao_spec(&estado, &mut spec);

        assert_eq!(spec.title, "Meu app");
        assert_eq!(spec.width, 640);
        assert_eq!(spec.height, 600); // `zero` é inválido: mantém o valor do FrontEnd
        assert!(spec.clear[0] > 0.99);
        assert_eq!(avisos.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn processo_filho_envia_estado_e_log() {
        use hambster_backend::{Mensagem, Processo};
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("hambster_backend_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("BackEnD.bin");
        std::fs::write(&script, "#!/bin/sh\necho 'estado titulo=Olá'\necho 'log pronto'\necho sair\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let processo = Processo::iniciar("BackEnD.bin", &script).unwrap();
        let mensagens = processo.aguardar(Instant::now() + Duration::from_secs(5));

        assert!(mensagens.contains(&Mensagem::Estado("titulo".to_string(), "Olá".to_string())));
        assert!(mensagens.contains(&Mensagem::Log("pronto".to_string())));
        assert!(mensagens.contains(&Mensagem::Sair));

        drop(processo);
        std::fs::remove_dir_all(&dir).ok();
    }

    // ------------------------------------------------------------------------
    // Engine
    // ------------------------------------------------------------------------

    #[test]
    fn engine_e_escolhida_pelo_nome() {
        assert_eq!(hambster_janela::engine_por_nome("Trumpet"), Some(WaylandEngine::Trumpet));
        assert_eq!(hambster_janela::engine_por_nome(" violin "), Some(WaylandEngine::Violin));
        assert_eq!(hambster_janela::engine_por_nome("guitar"), Some(WaylandEngine::Guitar));
        assert_eq!(hambster_janela::engine_por_nome("banjo"), None);
    }

    #[cfg(principal)]
    #[test]
    fn simulador_guitar_roda_pela_interface_comum() {
        let spec = front_de_exemplo().window_spec();
        let traco = hambster_engines::executar(WaylandEngine::Guitar, &spec).unwrap();
        assert!(!traco.is_empty());
    }

    #[test]
    fn executar_com_abre_a_janela_na_engine_fixa() {
        use std::cell::Cell;

        let dir = std::env::temp_dir().join(format!("hambster_executar_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        front_de_exemplo()
            .write_file(&dir.join(hambster_arquivos::FRONTEND_VULKAN).to_string_lossy())
            .unwrap();

        let abertas = Cell::new(0);
        let abrir = |engine: WaylandEngine,
                     spec: &WindowSpec|
         -> Result<Vec<String>, Box<dyn std::error::Error>> {
            assert_eq!(engine, WaylandEngine::Violin);
            assert_eq!((spec.width, spec.height), (800, 600));
            abertas.set(abertas.get() + 1);
            Ok(vec!["aberta".to_string()])
        };

        let args = vec![
            "--pasta".to_string(),
            dir.to_string_lossy().to_string(),
            "--sem-menu".to_string(),
        ];
        executar_com(&args, Some(WaylandEngine::Violin), &abrir).unwrap();
        assert_eq!(abertas.get(), 1);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn opcoes_da_linha_de_comando() {
        let args: Vec<String> = ["--pasta", "dados", "--engine", "guitar", "--sem-menu", "--espera", "50"]
            .iter()
            .map(|texto| texto.to_string())
            .collect();
        let opcoes = ler_opcoes(&args).unwrap();
        assert_eq!(opcoes.pasta, Some(PathBuf::from("dados")));
        assert_eq!(opcoes.tela, None);
        assert_eq!(opcoes.engine, Some(WaylandEngine::Guitar));
        assert!(!opcoes.menu);
        assert_eq!(opcoes.aguardar_ms, 50);

        assert!(ler_opcoes(&["--engine".to_string(), "banjo".to_string()]).is_err());
        assert!(ler_opcoes(&["--nada".to_string()]).is_err());
        assert!(ler_opcoes(&["--pasta".to_string()]).is_err());
        assert!(ler_opcoes(&["--tela".to_string()]).is_err());

        let com_tela = ler_opcoes(&["--tela".to_string(), "1".to_string()]).unwrap();
        assert_eq!(com_tela.tela, Some("1".to_string()));
        assert_eq!(com_tela.pasta, None);
    }

    // ------------------------------------------------------------------------
    // VulkanFox: Libraries, Screen, EagleHeart e Filebox
    // ------------------------------------------------------------------------

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("{nome}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn raiz_vulkanfox_vem_do_executavel_ou_da_pasta_atual() {
        let dir = pasta_temporaria("hambster_raiz");

        // nada criado ainda
        assert_eq!(hambster_arquivos::raiz_vulkanfox(Some(&dir), &dir), None);

        // ./VulkanFox/Libraries na pasta atual
        let local = dir.join("VulkanFox");
        std::fs::create_dir_all(local.join("Libraries")).unwrap();
        assert_eq!(hambster_arquivos::raiz_vulkanfox(None, &dir), Some(local.clone()));

        // Libraries ao lado do executável (windows.bin dentro de VulkanFox/) tem prioridade
        let exe_dir = dir.join("outra");
        std::fs::create_dir_all(exe_dir.join("Libraries")).unwrap();
        assert_eq!(hambster_arquivos::raiz_vulkanfox(Some(&exe_dir), &dir), Some(exe_dir.clone()));

        assert_eq!(hambster_arquivos::pasta_libraries(&local), local.join("Libraries"));
        assert_eq!(hambster_arquivos::pasta_da_tela(&local, "2"), local.join("Screen").join("2"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn carregar_aceita_eagleheart_como_opcional() {
        let dir = pasta_temporaria("hambster_eagle");
        front_de_exemplo()
            .write_file(&dir.join(hambster_arquivos::FRONTEND_VULKAN).to_string_lossy())
            .unwrap();

        let sem = hambster_arquivos::carregar(&dir).unwrap();
        assert!(sem.eagleheart.is_none());
        assert!(!sem.avisos.iter().any(|aviso| aviso.contains(hambster_arquivos::EAGLEHEART)));

        std::fs::write(dir.join(hambster_arquivos::EAGLEHEART), b"x").unwrap();
        let com = hambster_arquivos::carregar(&dir).unwrap();
        assert!(com.eagleheart.is_some());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn filebox_lista_categorias_e_assuntos() {
        let dir = pasta_temporaria("hambster_filebox");
        let base = dir.join("VulkanFox");
        std::fs::create_dir_all(base.join("Filebox/Musica/Rock/Models/src")).unwrap();
        std::fs::create_dir_all(base.join("Filebox/Musica/Jazz/Models")).unwrap();
        std::fs::create_dir_all(base.join("Filebox/Video")).unwrap();
        std::fs::write(base.join("Filebox/solto.txt"), b"x").unwrap();

        let filebox = hambster_filebox::Filebox::em(&base);
        assert_eq!(filebox.raiz(), base.join("Filebox"));
        assert_eq!(filebox.categorias(), vec!["Musica".to_string(), "Video".to_string()]);
        assert_eq!(filebox.assuntos("Musica"), vec!["Jazz".to_string(), "Rock".to_string()]);
        assert!(filebox.assuntos("Inexistente").is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }
}
