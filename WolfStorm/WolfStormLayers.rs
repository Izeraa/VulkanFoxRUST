//! WolfStorm DSL: camadas de organização dos elementos (somente declarações, sem lógica).
//!
//! Regras (documentação passada, tratada como sugestão):
//! - As 210 camadas servem para ORGANIZAR os elementos: controlam a ordem de desenho e separam
//!   responsabilidades (3D, 2D, overlay, texto...). Não são 210 passes de GPU.
//! - O modo de operação ativo define quais camadas são renderizadas.
//! - Os elementos não carregam número de camada: quem agrupa os elementos é a `Layer`.
//! - Faixas: 3D 1..=150 | 2D 151..=200 | Edit3D 1..=200 | 1D 201 | LightApps 202..=210.

use super::wolfstorm_elements_2d::{Core, Element};
use super::wolfstorm_attributes_2d::LayerAttributes;

// ============================================================================
// < Faixas de camadas >
// ============================================================================

pub const LAYER_MIN: u16 = 1;
pub const LAYER_3D_MIN: u16 = 1;
pub const LAYER_3D_MAX: u16 = 150;
pub const LAYER_2D_MIN: u16 = 151;
pub const LAYER_2D_MAX: u16 = 200;
pub const LAYER_EDIT3D_MIN: u16 = 1;
pub const LAYER_EDIT3D_MAX: u16 = 200;
pub const LAYER_1D: u16 = 201;
pub const LAYER_LIGHT_MIN: u16 = 202;
pub const LAYER_LIGHT_MAX: u16 = 210;
pub const LAYER_MAX: u16 = 210;
/// Quantidade total de camadas
pub const LAYER_COUNT: u16 = 210;

// ============================================================================
// < Tipos e modos >
// ============================================================================

/// A que faixa uma camada pertence
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayerKind {
    #[default]
    Invalid,
    /// 1..=150
    ThreeD,
    /// 151..=200
    TwoD,
    /// 201
    OneD,
    /// 202..=210
    LightApp,
}

/// Modo de operação: define quais camadas ficam ativas
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OperationMode {
    /// Jogos 3D: camadas 1..=150
    ThreeD,
    /// Apps HTML-like: camadas 151..=200
    #[default]
    TwoD,
    /// Edição 3D: camadas 1..=200 (nos documentos antigos aparece como 200L e como 3DMAX)
    Edit3D,
    /// MiniApp: camada 201
    OneD,
    /// LightApps: camadas 202..=210 (nos documentos antigos aparece como 9L)
    NineL,
}

// ============================================================================
// < Bandas semânticas (camadas com nome) >
// ============================================================================

/// Camadas que têm um significado fixo. O valor é o número da camada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum LayerBand {
    // ─── 2D ───
    Shadow = 151,
    /// head e foot
    Chrome = 152,
    /// div e body
    Struct = 153,
    StructTop = 154,
    Sidebar = 156,
    /// button, input...
    Element = 157,
    /// image, canvas...
    Box = 158,
    Content = 159,
    /// dropdown e hamburger
    Trigger = 166,
    Popover = 167,
    Overlay = 173,
    Backdrop = 174,
    Modal = 175,
    Text = 183,
    TextPopover = 184,
    TextOverlay = 185,
    TextModal = 186,
    Tooltip = 191,
    Toast = 192,
    AppMin = 196,
    Debug = 200,

    // ─── 1D ───
    MiniApp = 201,

    // ─── LightApps ───
    LightAppBase = 202,
    LightApp02 = 203,
    LightApp03 = 204,
    LightApp04 = 205,
    LightApp05 = 206,
    LightApp07 = 208,
    LightApp08 = 209,
    LightApp09 = 210,
}

// ============================================================================
// < Camada e estrutura da janela >
// ============================================================================

/// Descrição de uma posição da tabela de 210 camadas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayerSlot {
    pub number: u16,
    pub kind: LayerKind,
    /// Nome da camada (ex.: "layer_157")
    pub name: String,
    /// Banda semântica, quando existe
    pub band: Option<LayerBand>,
}

/// Container de camada: agrupa os elementos que pertencem a ela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layer {
    pub core: Core,
    /// Número da camada (único, de 1 a 210)
    pub number: u16,
    pub layer: LayerAttributes,
    /// Camada em solo: só ela é desenhada
    pub solo: bool,
    /// Elementos desta camada (aceita qualquer elemento)
    pub children: Vec<Element>,
}

/// Camadas de uma janela e modo ativo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WindowLayers {
    pub mode: OperationMode,
    /// Limite por janela: DefaultSizes.max_layers
    pub layers: Vec<Layer>,
}
