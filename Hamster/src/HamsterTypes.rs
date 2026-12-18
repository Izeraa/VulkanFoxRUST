//! Hamster — tipos, constantes e enums da engine. Portado de Hamster_Types.h.
//!
//! Fonte única dos tipos que o parser, o render, o input e o Vulkan compartilham:
//! `Element` (o elemento renderizável), `UiState` (estado global da UI) e `Module`.
//! Este arquivo só declara; não tem lógica de engine.
//!
//! Diferenças em relação ao C (o Rust deixa de precisar de buffers fixos e máscaras):
//! - textos são `String`, e listas são `Vec` (os limites MAX_* continuam como constantes);
//! - as medidas explícitas do WolfTranslate (px, %, vw, vh, cm) são `Option<Measure>`, no lugar
//!   das máscaras layout_measure/percent/vw/vh_mask;
//! - dock, layout e mobile ganharam structs próprias, em vez de dezenas de campos soltos;
//! - a cena glTF é um `GltfHandle` (dono da cena; some sozinho quando o elemento é largado);
//! - o `HwContext` opaco não existe aqui: ele fica na janela (Hamster_Window).
//!
//! As camadas (1..=210, bandas 2D) estão em HamsterLayers.rs.

use std::{collections::HashMap, fmt};

use super::hamster_gltf::LoadedScene;

// ============================================================================
// < Constantes: limites gerais >
// ============================================================================

pub const MAX_ELEMENTS: usize = 256;
pub const MAX_VERTICES: usize = 4096;
pub const MAX_FRAMES: usize = 2;
pub const MAX_CHILDREN: usize = 64;
pub const MAX_MENU_ITEMS: usize = 64;
pub const MAX_TEXT: usize = 256;
pub const MAX_ID: usize = 128;
/// Tamanho do campo engine_action no C (32, contando o '\0')
pub const MAX_ACTION: usize = 32;
pub const MAX_MODULES: usize = 8;

/// Largura de tela (em px) abaixo da qual o layout vira mobile, se nada disser outra coisa
pub const DEFAULT_RESPONSIVE_BREAKPOINT: u32 = 720;

// ============================================================================
// < Enums >
// ============================================================================

/// Tag de elemento renderizável
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tag {
    Button,
    DropdownButton,
    HamburgerButton,
    HamburgerLeft,
    HamburgerRight,
    Dropdown,
    Sidebar,
    SidebarLeft,
    SidebarRight,
    Body,
    Text,
    Message,
    Div,
    Children,
    Head,
    Foot,
    Body3d,
    Layer,
    ConnectedBox,
    FlyingBox,
    FullBox,
    WindowControl,
    DockArea,
    DockPanel,
    SpecialDock,
    Timeline,
    /// Padrão (no C o valor 0 era Button; aqui um elemento novo ainda não tem tag)
    #[default]
    Unknown,
}

/// Propriedade de adaptação vinda do DogRock (`adaptation=...` no frontend).
/// Não é um elemento: diz como o elemento se adapta entre desktop e celular.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptationProperty {
    LeftAdaptation,
    RightAdaptation,
    LeftSideAdaptation,
    RightSideAdaptation,
    UpAdaptation,
    DownAdaptation,
    PanelAdaptation,
    MainAdaptation,
    FootAdaptation,
    BalloonAdaptation,
    DropdownDownAdaptation,
    DropdownUpAdaptation,
    DropdownLeftAdaptation,
    DropdownRightAdaptation,
    StackAdaptation,
    OverflowAdaptation,
    CollapseAdaptation,
    PriorityAdaptation,
    HoverAdaptation,
    SafeAreaAdaptation,
    KeyboardAdaptation,
    OrientationAdaptation,
}

impl AdaptationProperty {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "LeftAdaptation" => Some(AdaptationProperty::LeftAdaptation),
            "RightAdaptation" => Some(AdaptationProperty::RightAdaptation),
            "LeftSideAdaptation" => Some(AdaptationProperty::LeftSideAdaptation),
            "RightSideAdaptation" => Some(AdaptationProperty::RightSideAdaptation),
            "UpAdaptation" => Some(AdaptationProperty::UpAdaptation),
            "DownAdaptation" => Some(AdaptationProperty::DownAdaptation),
            "PanelAdaptation" => Some(AdaptationProperty::PanelAdaptation),
            "MainAdaptation" => Some(AdaptationProperty::MainAdaptation),
            "FootAdaptation" => Some(AdaptationProperty::FootAdaptation),
            "BalloonAdaptation" => Some(AdaptationProperty::BalloonAdaptation),
            "DropdownDownAdaptation" => Some(AdaptationProperty::DropdownDownAdaptation),
            "DropdownUpAdaptation" => Some(AdaptationProperty::DropdownUpAdaptation),
            "DropdownLeftAdaptation" => Some(AdaptationProperty::DropdownLeftAdaptation),
            "DropdownRightAdaptation" => Some(AdaptationProperty::DropdownRightAdaptation),
            "StackAdaptation" => Some(AdaptationProperty::StackAdaptation),
            "OverflowAdaptation" => Some(AdaptationProperty::OverflowAdaptation),
            "CollapseAdaptation" => Some(AdaptationProperty::CollapseAdaptation),
            "PriorityAdaptation" => Some(AdaptationProperty::PriorityAdaptation),
            "HoverAdaptation" => Some(AdaptationProperty::HoverAdaptation),
            "SafeAreaAdaptation" => Some(AdaptationProperty::SafeAreaAdaptation),
            "KeyboardAdaptation" => Some(AdaptationProperty::KeyboardAdaptation),
            "OrientationAdaptation" => Some(AdaptationProperty::OrientationAdaptation),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutMode {
    #[default]
    Auto,
    Desktop,
    Mobile,
}

/// Bloco semântico de layout declarado pelo frontend para encaixar regiões da UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutBlock {
    #[default]
    Auto,
    Top,
    Left,
    Right,
    Bottom,
    Center,
}

/// Papel de um elemento gerado automaticamente pela engine.
/// No C: 1 = hamburger, 2 = controle da timeline, 3 = faixa da timeline;
/// 4, 5 e 6 são usados pelo desenho dos controles da janela (minimizar, maximizar, fechar).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GeneratedRole {
    #[default]
    None,
    Hamburger,
    TimelineControl,
    TimelineTrack,
    WindowMinimize,
    WindowMaximize,
    WindowSettings,
    WindowMobileMode,
    WindowDesktopMode,
    WindowLightTheme,
    WindowDarkTheme,
    ToggleBlockLeft,
    ToggleBlockRight,
    ToggleBlockTop,
    MobileMenu,
    MobileMenuEntry,
    MobileSidebarLeft,
    MobileSidebarRight,
    DockClose,
    DockCollapse,
    DockTab,
    WindowClose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineTrackType {
    #[default]
    None,
    Video,
    Audio,
}

// ============================================================================
// < Medidas explícitas (WolfTranslate: x, y, w, h) >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureUnit {
    Px,
    Percent,
    /// Percentual da largura da tela (padrão no 2D)
    Vw,
    /// Percentual da altura da tela (padrão no 2D)
    Vh,
    Cm,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure {
    pub value: f32,
    pub unit: MeasureUnit,
}

/// Medidas que o .txt pediu de forma explícita. None = não foi pedido.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LayoutBox {
    pub x: Option<Measure>,
    pub y: Option<Measure>,
    pub w: Option<Measure>,
    pub h: Option<Measure>,
    /// Raio do canto; sem unidade no frontend significa vw.
    pub radius: Option<Measure>,
    /// Tamanho da fonte; sem unidade no frontend significa vh.
    pub font: Option<Measure>,
}

/// Posição e tamanho próprios do modo mobile. None = usa o do desktop.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MobileBox {
    pub x: Option<Measure>,
    pub y: Option<Measure>,
    pub w: Option<Measure>,
    pub h: Option<Measure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlowDirection {
    Row,
    #[default]
    Column,
}

/// Regras simples de fluxo para posicionar os filhos de um contêiner.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Flow {
    pub direction: FlowDirection,
    pub gap: Option<Measure>,
    pub padding: Option<Measure>,
}

// ============================================================================
// < Dock >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DockInfo {
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub rotation: f32,
    pub enabled: bool,
    pub movable: bool,
    pub resizable: bool,
    pub accepts_panels: bool,
    /// "top", "right"... (texto do .txt)
    pub region: String,
    /// "horizontal" ou "vertical"
    pub orientation: String,
    pub target_area: String,
    pub tab_group: String,
    pub tab_index: u32,
    pub active_tab: bool,
    pub floating: bool,
    /// Flutuante em vw/vh, mantendo a posição proporcional à janela.
    pub float_x: f32,
    pub float_y: f32,
    pub closable: bool,
    /// Estado de execução; não vem do arquivo declarativo.
    pub closed: bool,
    pub collapsible: bool,
    pub collapsed: bool,
    pub auto_hide: bool,
    pub split_ratio: f32,
    pub snap_enabled: bool,
    pub snap_distance: f32,
    pub panel_title: String,
    pub panel_icon: String,
    pub workspace: String,
}

// ============================================================================
// < Cena glTF do body3d >
// ============================================================================

/// Dono da cena glTF de um body3d. Clonar um elemento NÃO copia a cena (o clone fica vazio):
/// a cena pertence ao importador e tem um dono só.
#[derive(Default)]
pub struct GltfHandle(pub Option<LoadedScene>);

impl fmt::Debug for GltfHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Some(c) => write!(f, "GltfHandle({} primitivas)", c.primitive_count),
            None => write!(f, "GltfHandle(vazio)"),
        }
    }
}

impl Clone for GltfHandle {
    fn clone(&self) -> Self {
        GltfHandle(None)
    }
}

// ============================================================================
// < Elemento renderizável >
// Consumido pelo parser, pelo render, pelo input e pelo Vulkan.
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct Element {
    pub id: String,
    pub label: String,

    /// Fonte externa da cena 3D (caminho relativo ao app ou absoluto)
    pub asset_file: String,
    pub asset_format: String,
    pub gltf: GltfHandle,

    pub tag: Tag,
    /// A região da janela que organiza este elemento; o parser converte o texto para enum.
    pub layout_block: LayoutBlock,
    /// Índice do pai no arquivo FrontEnd; None identifica uma raiz.
    pub parent: Option<usize>,
    pub element_index: i32,
    pub layer: i32,

    // posição e tamanho finais (px)
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub fg: [f32; 4],
    pub bg: [f32; 4],
    pub font_size: f32,
    pub border_radius: f32,
    pub design_x: f32,
    pub design_y: f32,
    pub design_w: f32,
    pub design_h: f32,

    // medidas explícitas preservadas pelo WolfTranslate
    pub layout_parent_id: String,
    pub layout: LayoutBox,
    pub mobile: MobileBox,
    pub flow: Flow,

    pub dock: DockInfo,

    /// Propriedades de adaptação traduzidas pelo DogRock.
    pub adaptation: Vec<AdaptationProperty>,
    pub adaptation_priority: i32,

    /// Capacidade de entrada declarada no WolfStorm
    /// (`core.inputatt { .requires_keyboard = true }`, traduzida pelo
    /// DogRock como `requires_keyboard=true`). Não é regra de aparelho:
    /// ao receber foco, o elemento pede entrada de teclado ao runtime,
    /// que usa o teclado físico ou solicita o virtual à plataforma.
    pub requires_keyboard: bool,

    pub text_align: String,
    pub open: bool,
    pub auto_generated: bool,
    pub mobile_only: bool,
    pub generated_role: GeneratedRole,
    pub timeline_track_type: TimelineTrackType,
    pub generated_parent_id: String,

    pub direction: String,
    pub side: String,
    pub trigger_id: String,
    pub target_sidebar: String,
    /// Comando da engine (ex.: "layer:toggle:157"). No C cabia em 31 bytes.
    pub engine_action: String,

    // eventos (nome da ação)
    pub on_pointer_button: String,
    pub on_pointer_motion: String,
    pub on_pointer_enter: String,
    pub on_pointer_leave: String,
    pub on_keyboard_key: String,
    pub on_change: String,
    pub on_focus: String,
    pub on_blur: String,

    /// Índices dos filhos (até MAX_CHILDREN)
    pub child_ids: Vec<usize>,
    /// Índices dos itens de menu (até MAX_MENU_ITEMS)
    pub menu_item_ids: Vec<usize>,
    pub sort_key: u64,
}

impl Element {
    pub fn has_adaptation(&self, property: AdaptationProperty) -> bool {
        self.adaptation.contains(&property)
    }
}

// ============================================================================
// < Estado global da UI >
// ============================================================================

/// Ids são índices de elementos; -1 = nenhum
#[derive(Debug, Clone, PartialEq)]
pub struct UiState {
    pub dropdown_open_id: i32,
    /// Painel mobile aberto em cada borda; os dois lados podem ficar abertos juntos.
    pub sidebar_left_open_id: i32,
    pub sidebar_right_open_id: i32,
    /// Compatibilidade com ações antigas que usavam um único identificador de sidebar.
    pub sidebar_open_id: i32,
    pub sidebar_closed_id: i32,
    pub layout_mode: LayoutMode,
    pub mobile_mode: bool,
    pub timeline_video_added: bool,
    pub timeline_audio_added: bool,
    pub layout_width: u32,
    pub layout_height: u32,
    pub design_view_width: u32,
    pub design_view_height: u32,
    pub responsive_breakpoint: u32,
    pub active_layer_min: u32,
    pub active_layer_max: u32,
    pub responsive_enabled: bool,
    pub mobile_sidebars_hamburger: bool,
    pub mobile_docks_hamburger: bool,
    pub hide_block_left: bool,
    pub hide_block_right: bool,
    pub hide_block_top: bool,
    /// No C começava em 0; aqui começa em -1 (nenhum), para a primeira tecla Tab ir ao elemento 0
    pub focused_id: i32,
    pub hovered_id: i32,
    pub active_dock_tabs: HashMap<String, String>,
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            dropdown_open_id: -1,
            sidebar_left_open_id: -1,
            sidebar_right_open_id: -1,
            sidebar_open_id: -1,
            sidebar_closed_id: -1,
            layout_mode: LayoutMode::Auto,
            mobile_mode: false,
            timeline_video_added: false,
            timeline_audio_added: false,
            layout_width: 0,
            layout_height: 0,
            design_view_width: 0,
            design_view_height: 0,
            responsive_breakpoint: DEFAULT_RESPONSIVE_BREAKPOINT,
            active_layer_min: 0,
            active_layer_max: 0,
            responsive_enabled: false,
            mobile_sidebars_hamburger: false,
            mobile_docks_hamburger: false,
            hide_block_left: false,
            hide_block_right: false,
            hide_block_top: false,
            focused_id: -1,
            hovered_id: -1,
            active_dock_tabs: HashMap::new(),
        }
    }
}

// ============================================================================
// < Módulo dinâmico >
// ============================================================================

/// Módulo carregado em tempo de execução (ex.: backend dinâmico).
/// O `handle` do C (dlopen) fica para quando o carregador for escolhido
/// (ex.: a crate `libloading`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Module {
    pub name: String,
    pub module_id: u32,
    pub loaded: bool,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn elemento_novo_nao_tem_tag_nem_medidas() {
        let e = Element::default();
        assert_eq!(e.tag, Tag::Unknown);
        assert!(e.layout.x.is_none() && e.mobile.w.is_none());
        assert!(e.child_ids.is_empty() && e.gltf.0.is_none());
    }

    #[test]
    fn ui_nova_comeca_sem_nada_aberto() {
        let ui = UiState::default();
        assert_eq!((ui.dropdown_open_id, ui.sidebar_open_id), (-1, -1));
        assert_eq!((ui.focused_id, ui.hovered_id), (-1, -1));
        assert_eq!(ui.responsive_breakpoint, 720);
    }

    #[test]
    fn medida_guarda_valor_e_unidade() {
        let m = Measure { value: 8.0, unit: MeasureUnit::Vw };
        let caixa = LayoutBox { w: Some(m), ..LayoutBox::default() };
        assert_eq!(caixa.w, Some(m));
        assert!(caixa.h.is_none());
    }

    #[test]
    fn limites_do_c_foram_mantidos() {
        assert_eq!((MAX_ELEMENTS, MAX_CHILDREN, MAX_ID, MAX_TEXT), (256, 64, 128, 256));
    }
}
