#![crate_name = "panda_vulkan"]
#![crate_type = "lib"]

#[allow(dead_code)]
pub trait Activatable {
    fn is_active() -> bool {
        true
    }
}

#[macro_export]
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

pub mod panda_vulkan {
    define_activatable!(PandaVulkan);
}



pub const MARKUP_LANGUAGE_NAME: &str = "Laser_Owl";
pub const MARKUP_LANGUAGE_VERSION: &str = "0.2.0";
pub const CSS_LANGUAGE_NAME: &str = "Lion_Dancing";
pub const SCRIPT_LANGUAGE_NAME: &str = "FoxHat";

// ############################################################################
// 🦁 Lion_Dancing : propriedades CSS, comandos Vulkan e a tabela de mapeamento
// ############################################################################

pub mod lion_dancing {
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub enum CssProperty {
        #[default]
        BackgroundColor,
        Color,
        Width,
        Height,
        Opacity,
        BorderRadius,
        Display,
        Margin,
        Padding,
        Position,
        Background,
        Visibility,
    }

    impl CssProperty {
        /// Todas as propriedades suportadas, na ordem de declaração.
        pub const ALL: [CssProperty; 12] = [
            Self::BackgroundColor,
            Self::Color,
            Self::Width,
            Self::Height,
            Self::Opacity,
            Self::BorderRadius,
            Self::Display,
            Self::Margin,
            Self::Padding,
            Self::Position,
            Self::Background,
            Self::Visibility,
        ];

        /// Aceita `background-color`, `backgroundColor` ou `background_color`.
        pub fn parse(name: &str) -> Option<Self> {
            let normalized = to_kebab_case(name);
            Self::ALL
                .iter()
                .copied()
                .find(|property| property.as_str() == normalized)
        }

        pub fn as_str(self) -> &'static str {
            match self {
                Self::BackgroundColor => "background-color",
                Self::Color => "color",
                Self::Width => "width",
                Self::Height => "height",
                Self::Opacity => "opacity",
                Self::BorderRadius => "border-radius",
                Self::Display => "display",
                Self::Margin => "margin",
                Self::Padding => "padding",
                Self::Position => "position",
                Self::Background => "background",
                Self::Visibility => "visibility",
            }
        }
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub enum VulkanCommand {
        #[default]
        SetClearColor,
        SetBlendColor,
        SetViewportWidth,
        SetViewportHeight,
        SetBlendAlpha,
        SetRasterizerState,
        PresentSurface,
        SetScissorRect,
        SetViewportPadding,
        SetRenderArea,
        BindPipeline,
        DrawFrame,
    }

    impl VulkanCommand {
        pub fn as_str(self) -> &'static str {
            match self {
                Self::SetClearColor => "set_clear_color",
                Self::SetBlendColor => "set_blend_color",
                Self::SetViewportWidth => "set_viewport_width",
                Self::SetViewportHeight => "set_viewport_height",
                Self::SetBlendAlpha => "set_blend_alpha",
                Self::SetRasterizerState => "set_rasterizer_state",
                Self::PresentSurface => "present_surface",
                Self::SetScissorRect => "set_scissor_rect",
                Self::SetViewportPadding => "set_viewport_padding",
                Self::SetRenderArea => "set_render_area",
                Self::BindPipeline => "bind_pipeline",
                Self::DrawFrame => "draw_frame",
            }
        }
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct CssVulkanMapping {
        pub css_property: CssProperty,
        pub vulkan_command: VulkanCommand,
        /// Sem espaços em branco: vai direto para o `vulkan.txt`.
        pub target: &'static str,
    }

    impl CssVulkanMapping {
        pub const fn new(
            css_property: CssProperty,
            vulkan_command: VulkanCommand,
            target: &'static str,
        ) -> Self {
            Self {
                css_property,
                vulkan_command,
                target,
            }
        }
    }

    /// Fonte única da verdade do mapeamento CSS -> Vulkan.
    ///
    /// Atenção: é um mapeamento de *intenção*. Vulkan não tem box model; margens,
    /// bordas arredondadas e `display` dependem de um motor de layout e de shaders
    /// que ainda serão escritos (veja o LEIAME, "Próximos passos").
    pub const CSS_TO_VULKAN_MAP: &[CssVulkanMapping] = &[
        CssVulkanMapping::new(CssProperty::BackgroundColor, VulkanCommand::SetClearColor, "VkClearValue"),
        CssVulkanMapping::new(CssProperty::Color, VulkanCommand::SetBlendColor, "VkPipelineColorBlendAttachmentState"),
        CssVulkanMapping::new(CssProperty::Width, VulkanCommand::SetViewportWidth, "VkViewport.width"),
        CssVulkanMapping::new(CssProperty::Height, VulkanCommand::SetViewportHeight, "VkViewport.height"),
        CssVulkanMapping::new(CssProperty::Opacity, VulkanCommand::SetBlendAlpha, "VkPipelineColorBlendAttachmentState.alpha"),
        CssVulkanMapping::new(CssProperty::BorderRadius, VulkanCommand::SetRasterizerState, "VkPipelineRasterizationStateCreateInfo"),
        CssVulkanMapping::new(CssProperty::Display, VulkanCommand::PresentSurface, "VkSwapchainKHR"),
        CssVulkanMapping::new(CssProperty::Margin, VulkanCommand::SetScissorRect, "VkRect2D"),
        CssVulkanMapping::new(CssProperty::Padding, VulkanCommand::SetViewportPadding, "VkRect2D"),
        CssVulkanMapping::new(CssProperty::Position, VulkanCommand::SetRenderArea, "VkViewport+VkRect2D"),
        CssVulkanMapping::new(CssProperty::Background, VulkanCommand::BindPipeline, "VkPipeline"),
        CssVulkanMapping::new(CssProperty::Visibility, VulkanCommand::DrawFrame, "VkQueue"),
    ];

    /// Acha o mapeamento Vulkan de uma propriedade CSS.
    pub fn mapping_for(property: CssProperty) -> Option<&'static CssVulkanMapping> {
        CSS_TO_VULKAN_MAP
            .iter()
            .find(|mapping| mapping.css_property == property)
    }

    /// `backgroundColor` / `background_color` -> `background-color`.
    pub fn to_kebab_case(name: &str) -> String {
        let mut out = String::with_capacity(name.len() + 4);
        for (index, ch) in name.trim().chars().enumerate() {
            if ch.is_ascii_uppercase() {
                if index > 0 {
                    out.push('-');
                }
                out.push(ch.to_ascii_lowercase());
            } else if ch == '_' {
                out.push('-');
            } else {
                out.push(ch);
            }
        }
        out
    }
}

// ############################################################################
// 🦉 Laser_Owl : árvore de nós (tags, estilos, filhos)
// ############################################################################

pub mod laser_owl {
    // Compatibilidade: `laser_owl::CssProperty`, `laser_owl::mapping_for`, etc.
    pub use super::lion_dancing::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LaserTag {
        Window,
        Panel,
        Button,
        Text,
        Canvas,
        FileInput,
    }

    impl LaserTag {
        /// Nome usado no `.txt` do Laser_Owl e no `vulkan.txt` (sem espaços).
        pub fn as_str(self) -> &'static str {
            match self {
                Self::Window => "window",
                Self::Panel => "panel",
                Self::Button => "button",
                Self::Text => "text",
                Self::Canvas => "canvas",
                Self::FileInput => "file-input",
            }
        }

        pub fn parse(name: &str) -> Option<Self> {
            match name.trim().to_ascii_lowercase().as_str() {
                "window" => Some(Self::Window),
                "panel" => Some(Self::Panel),
                "button" => Some(Self::Button),
                "text" => Some(Self::Text),
                "canvas" => Some(Self::Canvas),
                "file-input" | "file_input" => Some(Self::FileInput),
                _ => None,
            }
        }
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct LaserStyle {
        pub properties: Vec<(String, String)>,
    }

    impl LaserStyle {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) {
            let key = key.into();
            let value = value.into();
            if let Some(entry) = self.properties.iter_mut().find(|entry| entry.0 == key) {
                entry.1 = value;
            } else {
                self.properties.push((key, value));
            }
        }

        pub fn get(&self, key: &str) -> Option<&str> {
            self.properties
                .iter()
                .find(|entry| entry.0 == key)
                .map(|entry| entry.1.as_str())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct LaserNode {
        pub tag: LaserTag,
        pub id: String,
        pub class: String,
        pub style: LaserStyle,
        pub commands: Vec<String>,
        pub children: Vec<LaserNode>,
    }

    impl LaserNode {
        pub fn new(tag: LaserTag, id: impl Into<String>, class: impl Into<String>) -> Self {
            Self {
                tag,
                id: id.into(),
                class: class.into(),
                style: LaserStyle::new(),
                commands: Vec::new(),
                children: Vec::new(),
            }
        }

        pub fn with_style(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
            self.style.insert(key, value);
            self
        }

        pub fn with_command(mut self, command: impl Into<String>) -> Self {
            self.commands.push(command.into());
            self
        }

        pub fn with_child(mut self, child: LaserNode) -> Self {
            self.children.push(child);
            self
        }

        pub fn add_child(&mut self, child: LaserNode) {
            self.children.push(child);
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CssToVulkanBinding {
    pub css_property: String,
    pub vulkan_target: String,
    pub command: String,
}

impl CssToVulkanBinding {
    pub fn new(
        css_property: impl Into<String>,
        vulkan_target: impl Into<String>,
        command: impl Into<String>,
    ) -> Self {
        Self {
            css_property: css_property.into(),
            vulkan_target: vulkan_target.into(),
            command: command.into(),
        }
    }
}

/// Busca o binding Vulkan de uma propriedade CSS (kebab-case, camelCase ou snake_case).
pub fn ggcss(css_property: &str) -> Option<CssToVulkanBinding> {
    let property = laser_owl::CssProperty::parse(css_property)?;
    let mapping = laser_owl::mapping_for(property)?;

    Some(CssToVulkanBinding::new(
        property.as_str(),
        mapping.target,
        mapping.vulkan_command.as_str(),
    ))
}

// ############################################################################
// 🦊🎩 FoxHat: JavaScript-like -> Rust
// ############################################################################

pub mod foxhat {
    use super::laser_owl::LaserNode;

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct JsRustRule {
        pub js_pattern: String,
        pub rust_pattern: String,
        pub description: String,
    }

    impl JsRustRule {
        pub fn new(
            js_pattern: impl Into<String>,
            rust_pattern: impl Into<String>,
            description: impl Into<String>,
        ) -> Self {
            Self {
                js_pattern: js_pattern.into(),
                rust_pattern: rust_pattern.into(),
                description: description.into(),
            }
        }
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct JsToRustTranslator {
        /// Tabela de referência (documentação). O tradutor atual reconhece só
        /// `querySelector`/`getElementById`, `.style.x =` e `.onclick =`; tudo o
        /// mais é listado em `translate_checked` como "ignorado".
        pub rules: Vec<JsRustRule>,
    }

    const RUST_KEYWORDS: &[&str] = &[
        "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
        "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
        "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
        "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "try",
        "type", "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
    ];

    /// O que o tradutor aprendeu sobre uma variável de `document.querySelector(...)`.
    #[derive(Debug, Clone)]
    struct NodeSpec {
        tag: &'static str,
        id: String,
        class_name: &'static str,
        styles: Vec<(String, String)>,
        commands: Vec<String>,
    }

    impl NodeSpec {
        fn from_selector(selector: &str) -> Self {
            let (tag, class_name) = infer_tag(selector);
            Self {
                tag,
                id: selector
                    .trim_start_matches(|c: char| c == '#' || c == '.')
                    .to_string(),
                class_name,
                styles: Vec::new(),
                commands: Vec::new(),
            }
        }

        fn set_style(&mut self, key: String, value: String) {
            if let Some(entry) = self.styles.iter_mut().find(|entry| entry.0 == key) {
                entry.1 = value;
            } else {
                self.styles.push((key, value));
            }
        }

        fn style(&self, key: &str) -> Option<&str> {
            self.styles
                .iter()
                .find(|entry| entry.0 == key)
                .map(|entry| entry.1.as_str())
        }

        /// Quem recebe um clique é um botão, qualquer que seja o nome do seletor.
        fn effective_tag(&self) -> &'static str {
            if self.tag == "Panel" && !self.commands.is_empty() {
                "Button"
            } else {
                self.tag
            }
        }
    }

    fn unquote(value: &str) -> &str {
        let value = value.trim().trim_end_matches(';').trim();
        value.trim_matches(|c: char| c == '"' || c == '\'' || c == '`')
    }

    fn escape_rust_str(value: &str) -> String {
        value.replace('\\', "\\\\").replace('"', "\\\"")
    }

    fn rust_ident(name: &str) -> String {
        let mut ident: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
            .collect();

        if ident.is_empty() || ident.starts_with(|c: char| c.is_ascii_digit()) {
            ident.insert(0, '_');
        }
        if RUST_KEYWORDS.contains(&ident.as_str()) {
            ident.push_str("_node");
        }
        ident
    }

    fn parse_px(value: &str) -> Option<u32> {
        super::vulkan_txt::parse_px(value)
    }

    /// Escolhe a `LaserTag` e a classe CSS a partir do seletor.
    fn infer_tag(selector: &str) -> (&'static str, &'static str) {
        let lowered = selector.trim().to_ascii_lowercase();
        let name = lowered.trim_start_matches(|c: char| c == '#' || c == '.');

        if matches!(name, "app" | "window" | "root") {
            ("Window", "window")
        } else if name.contains("canvas") {
            ("Canvas", "primary")
        } else if name.contains("text") || name.contains("label") || name.contains("title") {
            ("Text", "primary")
        } else if name.contains("button") || name.contains("btn") {
            ("Button", "primary")
        } else {
            ("Panel", "primary")
        }
    }

    fn is_punctuation_only(line: &str) -> bool {
        line.chars().all(|c| "{}();,".contains(c))
    }

    /// `const btn = document.querySelector("#start");` -> `("btn", "#start")`.
    fn parse_selector_declaration(line: &str) -> Option<(String, String)> {
        let rest = line
            .strip_prefix("const ")
            .or_else(|| line.strip_prefix("let "))
            .or_else(|| line.strip_prefix("var "))?;
        let (var_name, init) = rest.split_once('=')?;
        let init = init.trim();

        let selector = if let Some(args) = init.strip_prefix("document.querySelector(") {
            unquote(args.trim_end_matches(';').trim().trim_end_matches(')')).to_string()
        } else if let Some(args) = init.strip_prefix("document.getElementById(") {
            format!(
                "#{}",
                unquote(args.trim_end_matches(';').trim().trim_end_matches(')'))
            )
        } else {
            return None;
        };

        Some((var_name.trim().to_string(), selector))
    }

    /// `btn.style.backgroundColor = "#fff";` -> `("btn", "background-color", "#fff")`.
    fn parse_style_assignment(line: &str) -> Option<(String, String, String)> {
        let (target, value) = line.split_once('=')?;
        let (var_name, property) = target.trim().split_once(".style.")?;

        Some((
            var_name.trim().to_string(),
            super::laser_owl::to_kebab_case(property),
            unquote(value).to_string(),
        ))
    }

    /// `btn.onclick = () => { render(); };` -> `("btn", "render")`.
    fn parse_onclick(line: &str) -> Option<(String, String)> {
        let (target, body) = line.split_once('=')?;
        let var_name = target.trim().strip_suffix(".onclick")?;

        let inner = body.split_once("=>").map(|(_, rest)| rest).unwrap_or(body);
        let inner = inner.split_once('{').map(|(_, rest)| rest).unwrap_or(inner);
        let name: String = inner
            .trim()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();

        let command = if name.is_empty() { "click".to_string() } else { name };
        Some((var_name.trim().to_string(), command))
    }

    impl JsToRustTranslator {
        pub fn new() -> Self {
            Self {
                rules: vec![
                    JsRustRule::new("document.querySelector(", "LaserNode::new(", "DOM-like selection"),
                    JsRustRule::new(".style.", ".with_style(\"", "style property"),
                    JsRustRule::new("onclick", "with_command", "event binding"),
                ],
            }
        }

        /// Traduz e devolve também os avisos (linhas ignoradas, variáveis não declaradas).
        pub fn translate_checked(&self, js_source: &str) -> (String, Vec<String>) {
            let mut order: Vec<String> = Vec::new();
            let mut nodes: std::collections::BTreeMap<String, NodeSpec> =
                std::collections::BTreeMap::new();
            let mut diagnostics: Vec<String> = Vec::new();

            for (index, raw_line) in js_source.lines().enumerate() {
                let line_no = index + 1;
                let line = raw_line.trim();
                if line.is_empty() || line.starts_with("//") || is_punctuation_only(line) {
                    continue;
                }

                if let Some((var_name, selector)) = parse_selector_declaration(line) {
                    if !order.contains(&var_name) {
                        order.push(var_name.clone());
                    }
                    nodes.insert(var_name, NodeSpec::from_selector(&selector));
                    continue;
                }

                if let Some((var_name, command)) = parse_onclick(line) {
                    match nodes.get_mut(&var_name) {
                        Some(spec) => spec.commands.push(command),
                        None => diagnostics.push(format!(
                            "line {}: `{}` was not declared with document.querySelector",
                            line_no, var_name
                        )),
                    }
                    continue;
                }

                if let Some((var_name, property, value)) = parse_style_assignment(line) {
                    match nodes.get_mut(&var_name) {
                        Some(spec) => spec.set_style(property, value),
                        None => diagnostics.push(format!(
                            "line {}: `{}` was not declared with document.querySelector",
                            line_no, var_name
                        )),
                    }
                    continue;
                }

                diagnostics.push(format!(
                    "line {}: unsupported FoxHat statement ignored: `{}`",
                    line_no, line
                ));
            }

            let (width, height) = order
                .iter()
                .filter_map(|name| nodes.get(name))
                .find(|spec| spec.tag == "Window")
                .map(|spec| {
                    (
                        spec.style("width").and_then(parse_px).unwrap_or(1280),
                        spec.style("height").and_then(parse_px).unwrap_or(720),
                    )
                })
                .unwrap_or((1280, 720));

            let mut lines: Vec<String> = vec![
                "use panda_vulkan::laser_owl::{LaserNode, LaserTag};".to_string(),
                "use wayland_simulador_engine_guitar::linux_wayland_backend::LinuxWaylandRenderer;".to_string(),
                String::new(),
                "pub fn build_ui() -> Vec<LaserNode> {".to_string(),
            ];

            let mut idents: Vec<String> = Vec::new();
            for name in &order {
                let spec = &nodes[name];

                let base = rust_ident(name);
                let mut ident = base.clone();
                let mut suffix = 2;
                while idents.contains(&ident) {
                    ident = format!("{}_{}", base, suffix);
                    suffix += 1;
                }

                let mut expr = format!(
                    "LaserNode::new(LaserTag::{}, \"{}\", \"{}\")",
                    spec.effective_tag(),
                    escape_rust_str(&spec.id),
                    spec.class_name
                );
                for (key, value) in &spec.styles {
                    expr.push_str(&format!(
                        "\n        .with_style(\"{}\", \"{}\")",
                        escape_rust_str(key),
                        escape_rust_str(value)
                    ));
                }
                for command in &spec.commands {
                    expr.push_str(&format!(
                        "\n        .with_command(\"{}\")",
                        escape_rust_str(command)
                    ));
                }

                lines.push(format!("    let {} = {};", ident, expr));
                idents.push(ident);
            }

            lines.push(format!("    vec![{}]", idents.join(", ")));
            lines.push("}".to_string());
            lines.push(String::new());
            lines.push("fn main() {".to_string());
            lines.push(format!(
                "    let mut renderer = LinuxWaylandRenderer::new(\"FoxHat\", {}, {}, 1.0);",
                width, height
            ));
            lines.push("    for node in build_ui() {".to_string());
            lines.push("        for line in renderer.render_foxhat(&node) {".to_string());
            lines.push("            println!(\"{line}\");".to_string());
            lines.push("        }".to_string());
            lines.push("    }".to_string());
            lines.push("}".to_string());
            lines.push(String::new());

            (lines.join("\n"), diagnostics)
        }

        pub fn translate(&self, js_source: &str) -> String {
            self.translate_checked(js_source).0
        }

        pub fn translate_lines(&self, js_source: &str) -> String {
            self.translate(js_source)
        }
    }

    pub fn translate_js_to_rust(js_source: &str) -> String {
        JsToRustTranslator::new().translate(js_source)
    }

    pub fn js_to_rust(js_source: &str) -> String {
        translate_js_to_rust(js_source)
    }

    pub fn js_to_rust_file(input_file: &str, output_file: &str) -> Result<String, String> {
        let source = std::fs::read_to_string(input_file)
            .map_err(|err| format!("failed to read FoxHat input file '{}': {err}", input_file))?;

        let rust_code = js_to_rust(&source);
        std::fs::write(output_file, &rust_code)
            .map_err(|err| format!("failed to write Rust output file '{}': {err}", output_file))?;

        Ok(rust_code)
    }

    pub fn foxhat_file_to_rust(input_file: &str, output_file: &str) -> Result<String, String> {
        js_to_rust_file(input_file, output_file)
    }

    pub fn sample_node() -> LaserNode {
        LaserNode::new(super::laser_owl::LaserTag::Button, "start", "primary")
            .with_style("width", "100%")
            .with_style("background-color", "#0055ff")
            .with_command("render")
    }

    pub fn example_js_script() -> &'static str {
        r##"
        const btn = document.querySelector("#start");
        btn.style.width = "100%";
        btn.style.backgroundColor = "#0055ff";
        btn.onclick = () => { render(); };
        "##
    }

    pub fn example_rust_translation() -> String {
        JsToRustTranslator::new().translate(example_js_script())
    }

    pub fn example_translation_pair() -> (String, String) {
        (example_js_script().trim().to_string(), example_rust_translation())
    }

    pub fn real_program_example() -> String {
        let js = r##"
        const app = document.querySelector("#app");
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

        translate_js_to_rust(js)
    }
}

pub use self::foxhat::{
    foxhat_file_to_rust, js_to_rust, js_to_rust_file, translate_js_to_rust, JsRustRule,
    JsToRustTranslator,
};


// ############################################################################
// 📄 vulkan.txt: o formato, o escritor, o leitor e a validação
// ############################################################################

/// Formato `vulkan.txt` (versão 1). Orientado a linhas, em UTF-8:
///
/// ```text
/// PANDA-VULKAN 1
/// meta title Minha janela
/// meta app_id panda.exemplo
/// node app window -
///   set_viewport_width VkViewport.width 1280px
///   set_viewport_height VkViewport.height 720px
///   set_clear_color VkClearValue #0b1020
/// node start button app
///   set_viewport_width VkViewport.width 100%
///   bind_handler click render
/// ```
///
/// * 1ª linha: `PANDA-VULKAN <versão>`.
/// * `meta <chave> <valor...>`: configuração do documento/janela.
/// * `node <id> <tag> <pai|->`: abre um bloco; o pai (`-` = raiz) deve ter sido
///   declarado antes. Os ids são únicos.
/// * Linhas indentadas dentro do bloco: `<comando> <alvo> <valor...>`; o valor é
///   o resto da linha, então pode conter `:` e `;`.
/// * Linhas vazias e linhas iniciadas por `//` são ignoradas.
pub mod vulkan_txt {
    use super::laser_owl::{mapping_for, CssProperty, LaserNode};

    pub const MAGIC: &str = "PANDA-VULKAN";
    pub const VERSION: u32 = 1;
    pub const DEFAULT_FILE_NAME: &str = "vulkan.txt";

    pub const DEFAULT_WIDTH: u32 = 1280;
    pub const DEFAULT_HEIGHT: u32 = 720;
    pub const DEFAULT_CLEAR: [f32; 4] = [0.043, 0.063, 0.125, 1.0];
    pub const DEFAULT_TITLE: &str = "PandaVulkan";
    pub const DEFAULT_APP_ID: &str = "panda.vulkan.window";

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Instruction {
        pub command: String,
        pub target: String,
        pub value: String,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct NodeBlock {
        pub id: String,
        pub tag: String,
        pub parent: Option<String>,
        pub instructions: Vec<Instruction>,
    }

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct VulkanDoc {
        pub meta: Vec<(String, String)>,
        pub nodes: Vec<NodeBlock>,
    }

    /// O que o runtime precisa para abrir a janela.
    #[derive(Debug, Clone, PartialEq)]
    pub struct WindowSpec {
        pub title: String,
        pub app_id: String,
        pub width: u32,
        pub height: u32,
        pub clear: [f32; 4],
    }

    fn clean_token(raw: &str) -> String {
        let token: String = raw
            .trim()
            .chars()
            .map(|c| if c.is_whitespace() { '_' } else { c })
            .collect();
        if token.is_empty() || token == "-" {
            "_".to_string()
        } else {
            token
        }
    }

    fn clean_value(raw: &str) -> String {
        raw.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Separa a primeira palavra do resto da linha.
    fn split_token(text: &str) -> (&str, &str) {
        let text = text.trim_start();
        match text.find(char::is_whitespace) {
            Some(index) => (&text[..index], text[index..].trim()),
            None => (text, ""),
        }
    }

    /// `1280px` ou `1280` -> `1280`. `%`, `0`, negativos, NaN e infinito -> `None`.
    pub fn parse_px(value: &str) -> Option<u32> {
        let trimmed = value.trim();
        let number = trimmed.strip_suffix("px").unwrap_or(trimmed).trim();
        let parsed: f32 = number.parse().ok()?;
        if parsed.is_finite() && parsed >= 1.0 {
            Some(parsed as u32)
        } else {
            None
        }
    }

    /// `#rrggbb` ou `#rgb` -> RGBA em [0, 1].
    pub fn parse_hex_color(value: &str) -> Option<[f32; 4]> {
        let hex = value.trim().strip_prefix('#')?;
        let expanded: String = match hex.len() {
            3 => hex.chars().flat_map(|c| [c, c]).collect(),
            6 => hex.to_string(),
            _ => return None,
        };
        let n = u32::from_str_radix(&expanded, 16).ok()?;
        Some([
            ((n >> 16) & 0xff) as f32 / 255.0,
            ((n >> 8) & 0xff) as f32 / 255.0,
            (n & 0xff) as f32 / 255.0,
            1.0,
        ])
    }

    fn last_value<'a>(block: Option<&'a NodeBlock>, command: &str) -> Option<&'a str> {
        block.and_then(|b| {
            b.instructions
                .iter()
                .rev()
                .find(|i| i.command == command)
                .map(|i| i.value.as_str())
        })
    }

    impl VulkanDoc {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn set_meta(&mut self, key: &str, value: &str) {
            let key = clean_token(key);
            let value = clean_value(value);
            if let Some(entry) = self.meta.iter_mut().find(|entry| entry.0 == key) {
                entry.1 = value;
            } else {
                self.meta.push((key, value));
            }
        }

        pub fn meta_value(&self, key: &str) -> Option<&str> {
            self.meta
                .iter()
                .find(|entry| entry.0 == key)
                .map(|entry| entry.1.as_str())
        }

        pub fn node(&self, id: &str) -> Option<&NodeBlock> {
            self.nodes.iter().find(|block| block.id == id)
        }

        /// Gera o documento a partir de árvores `LaserNode`. Propriedades que o
        /// Laser_Owl não conhece e ids repetidos viram erros (nada é descartado).
        pub fn from_nodes(roots: &[LaserNode]) -> Result<Self, Vec<String>> {
            let mut doc = Self::default();
            let mut errors = Vec::new();
            for root in roots {
                doc.push_tree(root, None, &mut errors);
            }
            if errors.is_empty() {
                Ok(doc)
            } else {
                Err(errors)
            }
        }

        fn push_tree(&mut self, node: &LaserNode, parent: Option<&str>, errors: &mut Vec<String>) {
            let id = clean_token(&node.id);
            if self.nodes.iter().any(|block| block.id == id) {
                errors.push(format!("duplicate node id `{}`", id));
            }

            let mut instructions = Vec::new();
            for (key, value) in &node.style.properties {
                match CssProperty::parse(key).and_then(mapping_for) {
                    Some(mapping) => instructions.push(Instruction {
                        command: mapping.vulkan_command.as_str().to_string(),
                        target: mapping.target.to_string(),
                        value: clean_value(value),
                    }),
                    None => errors.push(format!("node `{}`: unsupported property `{}`", id, key)),
                }
            }
            for command in &node.commands {
                instructions.push(Instruction {
                    command: "bind_handler".to_string(),
                    target: "click".to_string(),
                    value: clean_value(command),
                });
            }

            self.nodes.push(NodeBlock {
                id: id.clone(),
                tag: node.tag.as_str().to_string(),
                parent: parent.map(str::to_string),
                instructions,
            });
            for child in &node.children {
                self.push_tree(child, Some(&id), errors);
            }
        }

        /// Ids únicos e pais declarados antes dos filhos.
        pub fn validate(&self) -> Result<(), String> {
            for (index, block) in self.nodes.iter().enumerate() {
                let before = &self.nodes[..index];
                if before.iter().any(|other| other.id == block.id) {
                    return Err(format!("duplicate node id `{}`", block.id));
                }
                if let Some(parent) = &block.parent {
                    if !before.iter().any(|other| &other.id == parent) {
                        return Err(format!(
                            "parent `{}` of node `{}` is not declared before it",
                            parent, block.id
                        ));
                    }
                }
            }
            Ok(())
        }

        pub fn to_text(&self) -> String {
            let mut out = String::new();
            out.push_str(&format!("{} {}\n", MAGIC, VERSION));
            for (key, value) in &self.meta {
                out.push_str(format!("meta {} {}", key, value).trim_end());
                out.push('\n');
            }
            for block in &self.nodes {
                out.push_str(&format!(
                    "node {} {} {}\n",
                    block.id,
                    block.tag,
                    block.parent.as_deref().unwrap_or("-")
                ));
                for item in &block.instructions {
                    out.push_str(
                        format!("  {} {} {}", item.command, item.target, item.value).trim_end(),
                    );
                    out.push('\n');
                }
            }
            out
        }

        pub fn parse(text: &str) -> Result<Self, String> {
            let mut doc = Self::default();
            let mut header_seen = false;

            for (index, raw) in text.lines().enumerate() {
                let line_no = index + 1;
                let line = raw.trim();
                if line.is_empty() || line.starts_with("//") {
                    continue;
                }

                if !header_seen {
                    let (magic, rest) = split_token(line);
                    if magic != MAGIC {
                        return Err(format!(
                            "line {}: expected header `{} {}`",
                            line_no, MAGIC, VERSION
                        ));
                    }
                    match rest.parse::<u32>() {
                        Ok(VERSION) => {}
                        Ok(other) => {
                            return Err(format!("line {}: unsupported version {}", line_no, other))
                        }
                        Err(_) => return Err(format!("line {}: invalid version `{}`", line_no, rest)),
                    }
                    header_seen = true;
                    continue;
                }

                let (word, rest) = split_token(line);
                match word {
                    "meta" => {
                        let (key, value) = split_token(rest);
                        if key.is_empty() {
                            return Err(format!("line {}: `meta` needs a key", line_no));
                        }
                        doc.meta.push((key.to_string(), value.to_string()));
                    }
                    "node" => {
                        let parts: Vec<&str> = rest.split_whitespace().collect();
                        if parts.len() != 3 {
                            return Err(format!(
                                "line {}: expected `node <id> <tag> <parent|->`",
                                line_no
                            ));
                        }
                        doc.nodes.push(NodeBlock {
                            id: parts[0].to_string(),
                            tag: parts[1].to_string(),
                            parent: if parts[2] == "-" {
                                None
                            } else {
                                Some(parts[2].to_string())
                            },
                            instructions: Vec::new(),
                        });
                    }
                    _ => {
                        let (target, value) = split_token(rest);
                        if target.is_empty() {
                            return Err(format!(
                                "line {}: expected `<command> <target> <value>`",
                                line_no
                            ));
                        }
                        match doc.nodes.last_mut() {
                            Some(block) => block.instructions.push(Instruction {
                                command: word.to_string(),
                                target: target.to_string(),
                                value: value.to_string(),
                            }),
                            None => {
                                return Err(format!("line {}: instruction outside a node", line_no))
                            }
                        }
                    }
                }
            }

            if !header_seen {
                return Err("empty document: missing PANDA-VULKAN header".to_string());
            }
            doc.validate()?;
            Ok(doc)
        }

        /// Lê as dimensões, o título e a cor de fundo da janela (1º nó `window`,
        /// ou o 1º nó). Valores ausentes ou em `%` usam os padrões.
        pub fn window_spec(&self) -> WindowSpec {
            let window = self
                .nodes
                .iter()
                .find(|block| block.tag == "window")
                .or_else(|| self.nodes.first());

            WindowSpec {
                title: self.meta_value("title").unwrap_or(DEFAULT_TITLE).to_string(),
                app_id: self.meta_value("app_id").unwrap_or(DEFAULT_APP_ID).to_string(),
                width: last_value(window, "set_viewport_width")
                    .and_then(parse_px)
                    .unwrap_or(DEFAULT_WIDTH),
                height: last_value(window, "set_viewport_height")
                    .and_then(parse_px)
                    .unwrap_or(DEFAULT_HEIGHT),
                clear: last_value(window, "set_clear_color")
                    .and_then(parse_hex_color)
                    .unwrap_or(DEFAULT_CLEAR),
            }
        }

        pub fn write_file(&self, path: &str) -> Result<(), String> {
            std::fs::write(path, self.to_text())
                .map_err(|err| format!("failed to write '{}': {err}", path))
        }

        pub fn read_file(path: &str) -> Result<Self, String> {
            let text = std::fs::read_to_string(path)
                .map_err(|err| format!("failed to read '{}': {err}", path))?;
            Self::parse(&text)
        }
    }
}

// ############################################################################
// 🦉 Laser_Owl  : parser do `.txt`
// ############################################################################

/// Sintaxe do Laser_Owl (`.txt`):
///
/// ```text
/// // comentário (linha inteira)
/// @title Minha janela
/// @app_id panda.exemplo
///
/// window app {
///     width: 1280px;
///     height: 720px;
///     background-color: #0b1020;
///
///     button start.primary {
///         width: 100%;
///     }
/// }
/// ```
///
/// * Cabeçalho `tag id[.classe] {` na mesma linha; tags: `window`, `panel`,
///   `button`, `text`, `canvas`, `file-input`. Blocos aninham.
/// * Declarações `propriedade: valor;` (o `;` é opcional no fim da linha).
/// * `@chave valor` define metadados do documento.
/// * Declarações soltas, fora de qualquer bloco, vão para um `window root` implícito
///   (compatível com o formato antigo, só de propriedades).
/// * Limitação: valores não podem conter `;`, `{` ou `}`.
pub mod laser_owl_markup {
    use super::laser_owl::{to_kebab_case, CssProperty, LaserNode, LaserTag};
    use super::vulkan_txt::VulkanDoc;

    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    pub struct MarkupDocument {
        pub meta: Vec<(String, String)>,
        pub roots: Vec<LaserNode>,
    }

    fn parse_header(header: &str, counter: &mut usize) -> Result<LaserNode, String> {
        let mut parts = header.split_whitespace();
        let tag_name = parts
            .next()
            .ok_or_else(|| "missing tag before `{`".to_string())?;
        let tag = LaserTag::parse(tag_name).ok_or_else(|| format!("unknown tag `{}`", tag_name))?;

        let ident = match parts.next() {
            Some(text) => text.to_string(),
            None => {
                *counter += 1;
                format!("{}{}", tag.as_str(), *counter)
            }
        };
        if let Some(extra) = parts.next() {
            return Err(format!("unexpected `{}` in block header", extra));
        }

        let default_class = if tag == LaserTag::Window { "window" } else { "primary" };
        let (id, class) = match ident.split_once('.') {
            Some((id, class)) => (id.to_string(), class.to_string()),
            None => (ident.clone(), default_class.to_string()),
        };
        if id.is_empty() {
            return Err("block id is empty".to_string());
        }
        Ok(LaserNode::new(tag, id, class))
    }

    fn apply_declaration(node: &mut LaserNode, declaration: &str) -> Result<(), String> {
        let (property, value) = declaration
            .split_once(':')
            .ok_or_else(|| format!("expected `property: value`, found `{}`", declaration.trim()))?;
        let property = property.trim();
        let value = value.trim();

        if CssProperty::parse(property).is_none() {
            return Err(format!("unsupported property `{}`", property));
        }
        if value.is_empty() {
            return Err(format!("property `{}` has no value", property));
        }
        node.style.insert(to_kebab_case(property), value);
        Ok(())
    }

    fn flush_declaration(
        buffer: &mut String,
        stack: &mut Vec<LaserNode>,
        implicit: &mut Option<LaserNode>,
        line_no: usize,
        errors: &mut Vec<String>,
    ) {
        let declaration = std::mem::take(buffer);
        if declaration.trim().is_empty() {
            return;
        }
        let target: &mut LaserNode = match stack.last_mut() {
            Some(node) => node,
            None => implicit.get_or_insert_with(|| LaserNode::new(LaserTag::Window, "root", "window")),
        };
        if let Err(err) = apply_declaration(target, &declaration) {
            errors.push(format!("line {}: {}", line_no, err));
        }
    }

    /// Texto Laser_Owl -> árvore de nós + metadados. Todos os erros são coletados.
    pub fn parse(source: &str) -> Result<MarkupDocument, Vec<String>> {
        let mut doc = MarkupDocument::default();
        let mut errors: Vec<String> = Vec::new();
        let mut stack: Vec<LaserNode> = Vec::new();
        let mut implicit: Option<LaserNode> = None;
        let mut counter = 0usize;

        for (index, raw) in source.lines().enumerate() {
            let line_no = index + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }

            if let Some(directive) = line.strip_prefix('@') {
                let (key, value) = match directive.split_once(char::is_whitespace) {
                    Some((key, value)) => (key.trim(), value.trim()),
                    None => (directive.trim(), ""),
                };
                if key.is_empty() || value.is_empty() {
                    errors.push(format!("line {}: expected `@key value`", line_no));
                } else {
                    doc.meta.push((key.to_string(), value.to_string()));
                }
                continue;
            }

            let mut buffer = String::new();
            for ch in line.chars() {
                match ch {
                    '{' => {
                        match parse_header(&buffer, &mut counter) {
                            Ok(node) => stack.push(node),
                            Err(err) => {
                                errors.push(format!("line {}: {}", line_no, err));
                                // mantém as chaves balanceadas para não gerar erros em cascata
                                stack.push(LaserNode::new(LaserTag::Panel, "_error", "primary"));
                            }
                        }
                        buffer.clear();
                    }
                    ';' => {
                        flush_declaration(&mut buffer, &mut stack, &mut implicit, line_no, &mut errors);
                    }
                    '}' => {
                        flush_declaration(&mut buffer, &mut stack, &mut implicit, line_no, &mut errors);
                        match stack.pop() {
                            Some(node) => match stack.last_mut() {
                                Some(parent) => parent.add_child(node),
                                None => doc.roots.push(node),
                            },
                            None => errors.push(format!("line {}: unmatched `}}`", line_no)),
                        }
                    }
                    _ => buffer.push(ch),
                }
            }
            // fim da linha: declaração sem `;`
            flush_declaration(&mut buffer, &mut stack, &mut implicit, line_no, &mut errors);
        }

        if !stack.is_empty() {
            errors.push(format!("{} block(s) left open at end of file", stack.len()));
        }
        if let Some(node) = implicit {
            doc.roots.insert(0, node);
        }

        if errors.is_empty() {
            Ok(doc)
        } else {
            Err(errors)
        }
    }

    /// Texto Laser_Owl -> documento `vulkan.txt` já validado.
    pub fn compile(source: &str) -> Result<VulkanDoc, Vec<String>> {
        let markup = parse(source)?;
        let mut doc = VulkanDoc::from_nodes(&markup.roots)?;
        for (key, value) in &markup.meta {
            doc.set_meta(key, value);
        }
        doc.validate().map_err(|err| vec![err])?;
        Ok(doc)
    }
}

/// Laser_Owl (`.txt`) -> texto do `vulkan.txt`.
pub fn laser_owl_to_vulkan(source: &str) -> Result<String, Vec<String>> {
    laser_owl_markup::compile(source).map(|doc| doc.to_text())
}

/// Mensagens de erro do Laser_Owl (vazio = sem problemas).
pub fn laser_owl_diagnostics(source: &str) -> Vec<String> {
    match laser_owl_markup::compile(source) {
        Ok(_) => Vec::new(),
        Err(errors) => errors,
    }
}

/// Lê um `.txt` do Laser_Owl e grava o `vulkan.txt` (use `vulkan_txt::DEFAULT_FILE_NAME`).
pub fn laser_owl_txt_to_vulkan_file(input_file: &str, output_file: &str) -> Result<String, String> {
    let source = std::fs::read_to_string(input_file)
        .map_err(|err| format!("failed to read Laser_Owl input file '{}': {err}", input_file))?;

    let output = laser_owl_to_vulkan(&source).map_err(|errors| errors.join("\n"))?;
    std::fs::write(output_file, &output)
        .map_err(|err| format!("failed to write Vulkan output file '{}': {err}", output_file))?;

    Ok(output)
}

pub fn foxhat_txt_to_rust(input_file: &str, output_file: &str) -> Result<String, String> {
    foxhat::foxhat_file_to_rust(input_file, output_file)
}

// ############################################################################
// Testes
// ############################################################################

#[cfg(test)]
mod tests {

    use super::*;

    const SAMPLE: &str = "\
@title Demo
@app_id panda.demo

window app {
    width: 800px;
    height: 600px;
    background-color: #0b1020;

    button start.primary {
        width: 100%;
        backgroundColor: #0055ff
    }
}
";

    #[test]
    fn foxhat_gera_rust_que_usa_a_engine_guitar_atual() {
        let rust = translate_js_to_rust(foxhat::example_js_script());
        assert!(rust.contains("use wayland_simulador_engine_guitar::linux_wayland_backend::LinuxWaylandRenderer;"));
        assert!(!rust.contains("wayland_simulator_runtime"));
        assert!(rust.contains("fn main()"));
    }

    #[test]
    fn activatable_types_are_active() {
        assert!(panda_vulkan::PandaVulkan::is_active());
        assert_eq!(panda_vulkan::PandaVulkan::name(), "PandaVulkan");
        assert!(engine::Engine::is_enabled());
        assert!(core_system::Core::is_active());
    }

    #[test]
    fn css_aliases_resolve_to_the_same_property() {
        use laser_owl::CssProperty;

        assert_eq!(CssProperty::parse("backgroundColor"), Some(CssProperty::BackgroundColor));
        assert_eq!(CssProperty::parse("background-color"), Some(CssProperty::BackgroundColor));
        assert_eq!(CssProperty::parse("border_radius"), Some(CssProperty::BorderRadius));
        assert_eq!(CssProperty::parse("nope"), None);
    }

    #[test]
    fn every_css_property_has_a_vulkan_mapping_without_spaces() {
        for property in laser_owl::CssProperty::ALL {
            let mapping = laser_owl::mapping_for(property).expect("missing mapping");
            assert!(
                !mapping.target.contains(char::is_whitespace),
                "target of {} has whitespace",
                property.as_str()
            );
        }
        assert_eq!(laser_owl::CSS_TO_VULKAN_MAP.len(), laser_owl::CssProperty::ALL.len());
    }

    #[test]
    fn ggcss_finds_bindings() {
        let binding = ggcss("backgroundColor").expect("known property");
        assert_eq!(binding.css_property, "background-color");
        assert_eq!(binding.command, "set_clear_color");
        assert!(ggcss("bogus").is_none());
    }

    #[test]
    fn laser_style_insert_replaces_existing_keys() {
        let mut style = laser_owl::LaserStyle::new();
        style.insert("width", "1px");
        style.insert("width", "2px");
        assert_eq!(style.properties, vec![("width".to_string(), "2px".to_string())]);
        assert_eq!(style.get("width"), Some("2px"));
    }

    #[test]
    fn legacy_flat_declarations_still_compile() {
        let out = laser_owl_to_vulkan("width: 100px; height: 20px;\n// comment\nbackgroundColor: #fff;")
            .expect("valid source");
        assert_eq!(
            out,
            "PANDA-VULKAN 1\n\
             node root window -\n\
             \x20 set_viewport_width VkViewport.width 100px\n\
             \x20 set_viewport_height VkViewport.height 20px\n\
             \x20 set_clear_color VkClearValue #fff\n"
        );
    }

    #[test]
    fn markup_blocks_nest_and_carry_metadata() {
        let doc = laser_owl_markup::compile(SAMPLE).expect("valid markup");

        assert_eq!(doc.meta_value("title"), Some("Demo"));
        assert_eq!(doc.nodes.len(), 2);
        assert_eq!(doc.nodes[0].id, "app");
        assert_eq!(doc.nodes[0].parent, None);
        assert_eq!(doc.nodes[1].id, "start");
        assert_eq!(doc.nodes[1].tag, "button");
        assert_eq!(doc.nodes[1].parent.as_deref(), Some("app"));
        assert_eq!(doc.nodes[1].instructions.len(), 2);
    }

    #[test]
    fn markup_reports_every_problem() {
        let errors = laser_owl_diagnostics("window a {\n  bogus: 1;\n  width\n}\nblob b {\n}\n}");
        assert_eq!(errors.len(), 4, "{:?}", errors);
        assert!(errors.iter().any(|e| e.contains("unsupported property `bogus`")));
        assert!(errors.iter().any(|e| e.contains("expected `property: value`")));
        assert!(errors.iter().any(|e| e.contains("unknown tag `blob`")));
        assert!(errors.iter().any(|e| e.contains("unmatched")));
        assert!(laser_owl_diagnostics("width: 1px;").is_empty());
    }

    #[test]
    fn vulkan_txt_round_trips() {
        let doc = laser_owl_markup::compile(SAMPLE).expect("valid markup");
        let text = doc.to_text();
        let parsed = vulkan_txt::VulkanDoc::parse(&text).expect("own output must parse");
        assert_eq!(parsed.nodes, doc.nodes);
        assert_eq!(parsed.meta_value("app_id"), Some("panda.demo"));
        assert_eq!(parsed.to_text(), text);
    }

    #[test]
    fn vulkan_txt_rejects_broken_documents() {
        use vulkan_txt::VulkanDoc;

        assert!(VulkanDoc::parse("").is_err());
        assert!(VulkanDoc::parse("NOT-PANDA 1\n").is_err());
        assert!(VulkanDoc::parse("PANDA-VULKAN 99\n").is_err());
        assert!(VulkanDoc::parse("PANDA-VULKAN 1\n  set_clear_color VkClearValue #fff\n").is_err());
        assert!(VulkanDoc::parse("PANDA-VULKAN 1\nnode a button ghost\n").is_err());
        assert!(VulkanDoc::parse("PANDA-VULKAN 1\nnode a window -\nnode a window -\n").is_err());
    }

    #[test]
    fn values_keep_colons_and_semicolon_free_text() {
        let text = "PANDA-VULKAN 1\nnode a window -\n  bind_handler click open:file now\n";
        let doc = vulkan_txt::VulkanDoc::parse(text).expect("valid");
        assert_eq!(doc.nodes[0].instructions[0].value, "open:file now");
    }

    #[test]
    fn window_spec_reads_size_title_and_color() {
        let doc = laser_owl_markup::compile(SAMPLE).expect("valid markup");
        let spec = doc.window_spec();

        assert_eq!(spec.title, "Demo");
        assert_eq!(spec.app_id, "panda.demo");
        assert_eq!((spec.width, spec.height), (800, 600));
        assert!((spec.clear[2] - 32.0 / 255.0).abs() < 1e-6);

        let empty = vulkan_txt::VulkanDoc::parse("PANDA-VULKAN 1\n").expect("valid").window_spec();
        assert_eq!((empty.width, empty.height), (1280, 720));
        assert_eq!(empty.title, vulkan_txt::DEFAULT_TITLE);
    }

    #[test]
    fn hex_colors_and_pixels_are_parsed() {
        use vulkan_txt::{parse_hex_color, parse_px};

        assert_eq!(parse_hex_color("#ffffff"), Some([1.0, 1.0, 1.0, 1.0]));
        assert_eq!(parse_hex_color("#000"), Some([0.0, 0.0, 0.0, 1.0]));
        assert_eq!(parse_hex_color("#0055ff").map(|c| c[2]), Some(1.0));
        assert_eq!(parse_hex_color("blue"), None);

        assert_eq!(parse_px("1280px"), Some(1280));
        assert_eq!(parse_px("640"), Some(640));
        assert_eq!(parse_px("100%"), None);
        assert_eq!(parse_px("0"), None);
    }

    #[test]
    fn nodes_built_in_rust_compile_to_vulkan_txt() {
        use laser_owl::{LaserNode, LaserTag};

        let tree = LaserNode::new(LaserTag::Window, "app", "window")
            .with_style("width", "640px")
            .with_child(LaserNode::new(LaserTag::Button, "go", "primary").with_command("render"));
        let doc = vulkan_txt::VulkanDoc::from_nodes(&[tree]).expect("valid tree");

        assert_eq!(doc.nodes[1].parent.as_deref(), Some("app"));
        assert_eq!(doc.nodes[1].instructions[0].command, "bind_handler");

        let bad = LaserNode::new(LaserTag::Panel, "x", "primary").with_style("font-size", "12px");
        assert!(vulkan_txt::VulkanDoc::from_nodes(&[bad]).is_err());
    }

    #[test]
    fn foxhat_translates_the_example_program() {
        let rust = foxhat::js_to_rust(foxhat::example_js_script());

        assert!(rust.contains("LaserNode::new(LaserTag::Button, \"start\", \"primary\")"));
        assert!(rust.contains(".with_style(\"width\", \"100%\")"));
        assert!(rust.contains(".with_style(\"background-color\", \"#0055ff\")"));
        assert!(rust.contains(".with_command(\"render\")"));
        assert!(rust.contains("fn main()"));
    }

    #[test]
    fn foxhat_output_depends_on_the_input() {
        let rust = foxhat::real_program_example();

        assert!(rust.contains("LaserNode::new(LaserTag::Window, \"app\", \"window\")"));
        assert!(rust.contains("LinuxWaylandRenderer::new(\"FoxHat\", 1280, 720, 1.0)"));
        assert!(rust.contains("vec![app, btn]"));
    }

    #[test]
    fn foxhat_styles_apply_to_any_declared_variable() {
        let rust = foxhat::js_to_rust(
            "const a = document.querySelector(\"#app\");\n\
             const b = document.querySelector(\"#go\");\n\
             a.style.width = \"800px\";\n\
             b.onclick = () => { launch(); };",
        );

        assert!(rust.contains("LinuxWaylandRenderer::new(\"FoxHat\", 800, 720, 1.0)"));
        assert!(rust.contains(".with_command(\"launch\")"));
        assert!(rust.contains("LaserTag::Button, \"go\""));
    }

    #[test]
    fn foxhat_reports_what_it_ignores() {
        let (_, diagnostics) = foxhat::JsToRustTranslator::new().translate_checked(
            "const a = document.querySelector(\"#app\");\n\
             function helper() {\n\
             ghost.style.width = \"1px\";\n\
             a.style.width = \"2px\";",
        );
        assert_eq!(diagnostics.len(), 2, "{:?}", diagnostics);
        assert!(diagnostics[0].contains("unsupported FoxHat statement"));
        assert!(diagnostics[1].contains("`ghost` was not declared"));
    }

    #[test]
    fn foxhat_identifiers_never_collide() {
        let rust = foxhat::js_to_rust(
            "const my-a = document.querySelector(\"#one\");\n\
             const my_a = document.querySelector(\"#two\");",
        );
        assert!(rust.contains("let my_a = "));
        assert!(rust.contains("let my_a_2 = "));
        assert!(rust.contains("vec![my_a, my_a_2]"));
    }

    #[test]
    fn files_round_trip_through_disk() {
        let dir = std::env::temp_dir().join(format!("panda_vulkan_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let input = dir.join("app.txt");
        let output = dir.join(vulkan_txt::DEFAULT_FILE_NAME);

        std::fs::write(&input, SAMPLE).expect("write input");
        let text = laser_owl_txt_to_vulkan_file(input.to_str().unwrap(), output.to_str().unwrap())
            .expect("compile file");
        let doc = vulkan_txt::VulkanDoc::read_file(output.to_str().unwrap()).expect("read back");
        assert_eq!(doc.to_text(), text);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn lion_dancing_and_laser_owl_share_the_same_types() {
        assert_eq!(
            lion_dancing::CssProperty::parse("color"),
            laser_owl::CssProperty::parse("color")
        );
        assert_eq!(MARKUP_LANGUAGE_NAME, "Laser_Owl");
        assert_eq!(CSS_LANGUAGE_NAME, "Lion_Dancing");
    }

}
