//! WolfStorm DSL: declaração dos elementos e atributos (somente campos, sem lógica).
//! Escopo principal: 2D. Os módulos de escopo comum ou a classificar estão marcados.

use std::ffi::c_void;
use std::ptr::NonNull;

// ============================================================================
// < Tamanhos padrão >
// ============================================================================

// Escopo: comum (2D e 3D)
// Tamanhos e limites padrão da DSL.

/// DPI padrão do sistema (usado para conversão de unidades físicas como cm/mm)
pub const DEFAULT_DPI: f32 = 300.0;

/// Constantes e dimensões padrão da DSL
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DefaultSizes {
    // ─── Limites da DSL ───
    pub max_children: usize,
    pub max_items: usize,
    pub max_layers: usize,
    pub max_id: usize,
    pub max_text: usize,
    pub max_action: usize,

    // ─── Tamanhos de buffers de atributos (em bytes/caracteres) ───
    pub attr_small: usize,
    pub attr_medium: usize,
    pub attr_large: usize,
    pub attr_xlarge: usize,

    // ─── Tamanhos de buffers CSS ───
    pub css_small: usize,
    pub css_medium: usize,
    pub css_large: usize,
    pub css_xlarge: usize,

    // ─── Dimensões padrão de elementos (valores base para o layout) ───
    pub default_button_width: f32,
    pub default_button_height: f32,
    pub default_font_size: f32,
    pub default_sidebar_width: f32,
    pub default_head_height: f32,
    pub default_foot_height: f32,
    pub default_gap: f32,
    pub default_padding: f32,
}

/// Instância global imutável para acesso rápido
pub const DEFAULT_SIZES: DefaultSizes = DefaultSizes {
    // Limites da DSL (espelho dos #define do C)
    max_children: 64,
    max_items: 64,
    max_layers: 16,
    max_id: 128,
    max_text: 256,
    max_action: 256,

    // Tamanhos de atributos
    attr_small: 16,
    attr_medium: 32,
    attr_large: 64,
    attr_xlarge: 128,

    // Tamanhos CSS
    css_small: 16,
    css_medium: 32,
    css_large: 64,
    css_xlarge: 128,

    // Dimensões padrão (usadas pelo WolfTranslate quando não especificado)
    default_button_width: 120.0,
    default_button_height: 40.0,
    default_font_size: 14.0,
    default_sidebar_width: 200.0,
    default_head_height: 48.0,
    default_foot_height: 32.0,
    default_gap: 8.0,
    default_padding: 8.0,
};

impl Default for DefaultSizes {
    fn default() -> Self {
        DEFAULT_SIZES
    }
}


// ============================================================================
// < Medidas e unidades (Length) >
// ============================================================================

// Escopo: comum (2D e 3D)
// Medidas e unidades (Length).


/// Unidade de medida para layout e posicionamento
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LengthUnit {
    Px,      // Pixels absolutos
    Percent, // Percentual do container pai
    Vw,      // Percentual da largura da viewport (padrão 2D)
    Vh,      // Percentual da altura da viewport (padrão 2D)
    Cm,      // Centímetros (físico, usado em games 3D e impressão)
}

/// Medida com valor e unidade
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    pub value: f32,
    pub unit: LengthUnit,
}

impl Length {
    pub fn px(value: f32) -> Self { Self { value, unit: LengthUnit::Px } }
    pub fn percent(value: f32) -> Self { Self { value, unit: LengthUnit::Percent } }
    pub fn vw(value: f32) -> Self { Self { value, unit: LengthUnit::Vw } }
    pub fn vh(value: f32) -> Self { Self { value, unit: LengthUnit::Vh } }
    pub fn cm(value: f32) -> Self { Self { value, unit: LengthUnit::Cm } }

    /// Resolve para pixels absolutos na tela
    pub fn to_pixels(&self, parent_size: f32, viewport_w: f32, viewport_h: f32, dpi: f32) -> f32 {
        match self.unit {
            LengthUnit::Px => self.value,
            LengthUnit::Percent => parent_size * self.value / 100.0,
            LengthUnit::Vw => viewport_w * self.value / 100.0,
            LengthUnit::Vh => viewport_h * self.value / 100.0,
            LengthUnit::Cm => self.value * dpi / 2.54,
        }
    }

    /// Resolve para pixels com DPI padrão (300)
    pub fn resolve(&self, parent_size: f32, viewport_w: f32, viewport_h: f32) -> f32 {
        self.to_pixels(parent_size, viewport_w, viewport_h, DEFAULT_DPI)
    }

    pub fn unit_str(&self) -> &'static str {
        match self.unit {
            LengthUnit::Px => "px",
            LengthUnit::Percent => "%",
            LengthUnit::Vw => "vw",
            LengthUnit::Vh => "vh",
            LengthUnit::Cm => "cm",
        }
    }
}

impl Default for Length {
    /// Padrão: 0vw (unidade padrão 2D)
    fn default() -> Self {
        Self::vw(0.0)
    }
}


// ============================================================================
// < Atributos HTML (HtmlAttributes) >
// ============================================================================

// Escopo: 2D
// HtmlAttributes: atributos HTML-like.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HtmlAttributes {
    // ─── Globais ───
    pub r#type: String,
    pub text: String,
    pub name: String,
    pub css_class: String,
    pub style: String,
    pub title: String,
    pub lang: String,
    pub dir: String,
    pub hidden: String,
    pub tabindex: String,
    pub accesskey: String,
    pub contenteditable: String,
    pub draggable: String,
    pub spellcheck: String,
    pub translate: String,
    pub inert: String,
    pub inputmode: String,
    pub enterkeyhint: String,
    pub popover: String,
    pub slot: String,
    pub part: String,
    pub slime_element: String,

    // ─── Formulário / input ───
    pub value: String,
    pub placeholder: String,
    pub readonly: String,
    pub checked: String,
    pub multiple: String,
    pub min: String,
    pub max: String,
    pub step: String,
    pub minlength: String,
    pub maxlength: String,
    pub pattern: String,
    pub accept: String,
    pub capture: String,
    pub list: String,
    pub size: String,
    pub form: String,
    pub dirname: String,

    // ─── Links ───
    pub href: String,
    pub target: String,
    pub rel: String,
    pub download: String,
    pub hreflang: String,
    pub referrerpolicy: String,

    // ─── Mídia ───
    pub src: String,
    pub alt: String,
    pub width: String,
    pub height: String,
    pub loading: String,
    pub decoding: String,
    pub fetchpriority: String,
    pub crossorigin: String,
    pub usemap: String,
    pub ismap: String,
    pub srcset: String,
    pub sizes: String,
    pub controls: String,
    pub preload: String,
    pub poster: String,

    // ─── Tabela ───
    pub colspan: String,
    pub rowspan: String,
    pub scope: String,
    pub headers: String,

    // ─── Acessibilidade e dados ───
    pub role: String,
    pub aria_attrs: String,
    pub data_attrs: String,
}


// ============================================================================
// < Estilo (StyleAttributes) >
// ============================================================================

// Escopo: 2D
// StyleAttributes: propriedades de estilo (CSS-like).

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StyleAttributes {
    // ─── Fonte e texto ───
    pub font_family: String,
    pub font_size: String,
    pub font_weight: String,
    pub font_style: String,
    pub font_variant: String,
    pub font_stretch: String,
    pub font: String,
    pub line_height: String,
    pub letter_spacing: String,
    pub word_spacing: String,
    pub text_align: String,
    pub text_align_last: String,
    pub text_indent: String,
    pub text_justify: String,
    pub text_transform: String,
    pub text_wrap: String,
    pub font_variant_caps: String,
    pub font_kerning: String,
    pub font_feature_settings: String,
    pub font_display: String,
    pub text_rendering: String,
    pub vertical_align: String,
    pub color: String,
    pub text_decoration: String,
    pub text_decoration_color: String,
    pub text_decoration_style: String,
    pub text_decoration_thickness: String,
    pub text_shadow: String,
    pub text_emphasis: String,
    pub text_overflow: String,
    pub webkit_text_stroke: String,
    pub webkit_text_fill_color: String,

    // ─── Layout e posicionamento ───
    pub display: String,
    pub position: String,
    pub top: String,
    pub right: String,
    pub bottom: String,
    pub left: String,
    pub z_index: i32,
    pub float_dir: String,
    pub clear: String,
    pub box_sizing: String,

    // ─── Flexbox ───
    pub flex_direction: String,
    /// Bloco responsivo da janela: bloco_esquerdo, bloco_direito ou bloco_cima.
    pub layout_block: String,
    pub flex_wrap: String,
    pub justify_content: String,
    pub align_items: String,
    pub align_content: String,
    pub align_self: String,
    pub flex_grow: String,
    pub flex_shrink: String,
    pub flex_basis: String,
    pub flex: String,
    pub order: String,
    pub gap: String,
    pub row_gap: String,
    pub column_gap_css: String,

    // ─── Grid ───
    pub grid_template_columns: String,
    pub grid_template_rows: String,
    pub grid_template_areas: String,
    pub grid_column: String,
    pub grid_row: String,
    pub grid_area: String,
    pub grid_auto_flow: String,
    pub grid_auto_columns: String,
    pub grid_auto_rows: String,
    pub justify_items: String,
    pub place_items: String,
    pub place_content: String,
    pub place_self: String,

    // ─── Dimensões ───
    pub width: String,
    pub height: String,
    pub min_width: String,
    pub max_width: String,
    pub min_height: String,
    pub max_height: String,
    pub aspect_ratio: String,

    // ─── Espaçamento ───
    pub padding: String,
    pub padding_top: String,
    pub padding_right: String,
    pub padding_bottom: String,
    pub padding_left: String,
    pub margin: String,
    pub margin_top: String,
    pub margin_right: String,
    pub margin_bottom: String,
    pub margin_left: String,

    // ─── Borda ───
    pub border: String,
    pub border_top: String,
    pub border_right: String,
    pub border_bottom: String,
    pub border_left: String,
    pub border_color: String,
    pub border_width: String,
    pub border_style: String,
    pub border_radius: String,
    pub border_top_left_radius: String,
    pub border_top_right_radius: String,
    pub border_bottom_left_radius: String,
    pub border_bottom_right_radius: String,
    pub outline: String,
    pub outline_offset: String,
    pub box_shadow: String,

    // ─── Fundo ───
    pub background_color: String,
    pub background: String,
    pub background_image: String,
    pub background_size: String,
    pub background_position: String,
    pub background_repeat: String,
    pub background_clip: String,

    // ─── Transformações ───
    pub opacity: String,
    pub transform: String,
    pub transform_origin: String,
    pub rotate: String,
    pub scale: String,
    pub translate_x: String,
    pub translate_y: String,
    pub perspective: String,
    pub backface_visibility: String,

    // ─── Transições ───
    pub transition: String,
    pub transition_property: String,
    pub transition_duration: String,
    pub transition_timing_function: String,
    pub transition_delay: String,

    // ─── Animações ───
    pub animation: String,
    pub animation_name: String,
    pub animation_duration: String,
    pub animation_timing_function: String,
    pub animation_delay: String,
    pub animation_iteration_count: String,
    pub animation_direction: String,
    pub animation_fill_mode: String,
    pub animation_play_state: String,

    // ─── Overflow e quebra de texto ───
    pub overflow: String,
    pub overflow_x: String,
    pub overflow_y: String,
    pub overflow_wrap: String,
    pub word_break: String,
    pub white_space: String,
    pub webkit_line_clamp: i32,

    // ─── Interação ───
    pub cursor: String,
    pub user_select_enabled: bool,
    pub user_select: String,
    pub caret_color: String,
    pub pointer_events: String,
    pub resize: String,

    // ─── Listas ───
    pub list_style_type: String,
    pub list_style_position: String,
    pub list_style_image: String,

    // ─── Colunas ───
    pub column_count: i32,
    pub column_width: String,
    pub column_gap: String,
    pub column_rule: String,
    pub column_span: String,

    // ─── Visibilidade e filtros ───
    pub visibility: String,
    pub content: String,
    pub filter: String,
    pub backdrop_filter: String,
    pub mix_blend_mode: String,
    pub isolation: String,
    pub will_change: String,

    // ─── Direção do texto ───
    pub direction: String,
    pub writing_mode: String,
    pub unicode_bidi: String,
    pub hyphens: String,
}


// ============================================================================
// < Eventos / Script (ScriptAttributes) >
// ============================================================================

// Escopo: 2D
// ScriptAttributes: nomes das ações disparadas por cada evento.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScriptAttributes {
    // ─── Mouse ───
    pub onclick: String,
    pub ondblclick: String,
    pub onmousedown: String,
    pub onmouseup: String,
    pub onmousemove: String,
    pub onmouseover: String,
    pub onmouseout: String,
    pub onmouseenter: String,
    pub onmouseleave: String,
    pub oncontextmenu: String,
    pub onwheel: String,

    // ─── Ponteiro ───
    pub onpointerdown: String,
    pub onpointerup: String,
    pub onpointermove: String,
    pub onpointerover: String,
    pub onpointerout: String,
    pub onpointerenter: String,
    pub onpointerleave: String,
    pub onpointercancel: String,

    // ─── Toque ───
    pub ontouchstart: String,
    pub ontouchend: String,
    pub ontouchmove: String,
    pub ontouchcancel: String,

    // ─── Teclado ───
    pub onkeydown: String,
    pub onkeyup: String,
    pub onkeypress: String,

    // ─── Formulário ───
    pub oninput: String,
    pub onchange: String,
    pub onsubmit: String,
    pub onreset: String,

    // ─── Foco ───
    pub onfocus: String,
    pub onblur: String,
    pub onfocusin: String,
    pub onfocusout: String,
    pub onselect: String,
    pub oninvalid: String,
    pub onsearch: String,

    // ─── Janela e documento ───
    pub onload: String,
    pub onerror: String,
    pub onscroll: String,
    pub onresize: String,
    pub onbeforeunload: String,
    pub onunload: String,
    pub onhashchange: String,
    pub onpopstate: String,
    pub onabort: String,

    // ─── Área de transferência ───
    pub oncopy: String,
    pub oncut: String,
    pub onpaste: String,

    // ─── Arrastar e soltar ───
    pub ondrag: String,
    pub ondragstart: String,
    pub ondragend: String,
    pub ondragenter: String,
    pub ondragleave: String,
    pub ondragover: String,
    pub ondrop: String,

    // ─── Animação ───
    pub onanimationstart: String,
    pub onanimationend: String,
    pub onanimationiteration: String,
    pub onanimationcancel: String,

    // ─── Transição ───
    pub ontransitionstart: String,
    pub ontransitionrun: String,
    pub ontransitionend: String,
    pub ontransitioncancel: String,

    // ─── Multimídia ───
    pub onplay: String,
    pub onpause: String,
    pub onended: String,
    pub onvolumechange: String,
    pub ontimeupdate: String,
    pub oncanplay: String,
    pub oncanplaythrough: String,
    pub onloadeddata: String,
    pub onloadedmetadata: String,
    pub onwaiting: String,
    pub onseeking: String,
    pub onseeked: String,

    // ─── Gestos (reconhecidos pela Hamster) ───
    pub ontap: String,
    pub ondoubletap: String,
    pub onlongpress: String,
    pub onlongpressend: String,
    pub onswipe: String,
    pub onswipeleft: String,
    pub onswiperight: String,
    pub onswipeup: String,
    pub onswipedown: String,
    pub ondragmove: String,
    pub onpinch: String,
    pub onpinchin: String,
    pub onpinchout: String,
    pub onzoomstart: String,
    pub onzoom: String,
    pub onzoomend: String,
    pub onrotate: String,
    pub onrotatestart: String,
    pub onrotateend: String,
    pub onmultitouchstart: String,
    pub onmultitouchmove: String,
    pub onmultitouchend: String,

    // ─── Sensores ───
    pub onaccelerometer: String,
    pub ongyroscope: String,
    pub onorientationchange: String,
    pub oncompass: String,
    pub onproximity: String,
    pub onlightchange: String,
    pub onmotion: String,
    pub onshake: String,

    // ─── Celular (teclado virtual) ───
    pub onkeyboardshow: String,
    pub onkeyboardhide: String,

    // ─── Sistema e aplicativo ───
    pub onbackbutton: String,
    pub onappresume: String,
    pub onappbackground: String,
    pub onbatterychange: String,
    pub onnetworkchange: String,
    pub onfullscreenchange: String,
    pub onpermissionschange: String,
    pub ondeviceconnect: String,
    pub ondeviceorientation: String,

    // ─── Editor: edição e seleção ───
    pub onundo: String,
    pub onredo: String,
    pub onselectionchange: String,

    // ─── Editor: painéis ───
    pub ondock: String,
    pub onundock: String,
    pub onpanelclose: String,
    pub onpanelresize: String,

    // ─── Editor: timeline e gravação ───
    pub onplayheadchange: String,
    pub onrecordstart: String,
    pub onrecordstop: String,
    pub onframe: String,
}


// ============================================================================
// < Dock (DockAttributes) >
// ============================================================================

// Escopo: 2D
// FoxDock: regiões e atributos de encaixe (metadados de autoria 2D).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockRegion {
    #[default]
    None,
    Top,
    Bottom,
    Left,
    Right,
    Center,
    Head,
    Foot,
    Special,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DockAttributes {
    pub region: DockRegion,
    pub orientation: DockOrientation,
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub rotation_degrees: f32,
    pub enabled: bool,
    pub movable: bool,
    pub resizable: bool,
    pub accepts_panels: bool,
    pub target_area: String,

    // ─── Abas no mesmo encaixe ───
    pub tab_group: String,
    pub tab_index: u32,
    /// Esta aba está ativa dentro do grupo
    pub active_tab: bool,

    // ─── Painel flutuante ───
    pub floating: bool,
    pub float_x: f32,
    pub float_y: f32,

    // ─── Comportamento do painel ───
    pub closable: bool,
    pub collapsible: bool,
    pub collapsed: bool,
    pub auto_hide: bool,

    // ─── Divisão entre painéis vizinhos ───
    /// Proporção da divisão (0.0 a 1.0)
    pub split_ratio: f32,

    // ─── Encaixe magnético ───
    pub snap_enabled: bool,
    pub snap_distance: f32,

    // ─── Identidade do painel ───
    pub panel_title: String,
    pub panel_icon: String,
    /// Nome do layout salvo/restaurado
    pub workspace: String,
}


// ============================================================================
// < Ações e transformações (ActionAttributes) >
// ============================================================================

// Escopo: 2D
// Ações e transformações (enums). A struct Action_ATT ainda será definida.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionAttributes {
    Mover,
    Arrastar,
    Resize,
    DockPaste,
    DockCut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XTransformAttributes {
    Rotate,
    Inverte,
}


// ============================================================================
// < Ponteiro e toque (PointerAttributes) >
// ============================================================================

// Escopo: 2D
// PointerAttributes: leitura de toque e pressão (mouse, ponteiro, toque).
// Os eventos de mouse/ponteiro/toque ficam em ScriptAttributes.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PointerAttributes {
    /// Permite ou bloqueia interação por toque
    pub touch_enabled: bool,
    /// Intensidade da pressão detectada
    pub touch_pressure: f32,
    /// Área aproximada de contato do dedo
    pub touch_radius: f32,
    /// Tenta ignorar contatos acidentais da palma da mão
    pub palm_rejection: bool,
}


// ============================================================================
// < Gestos (GestureAttributes) >
// ============================================================================

// Escopo: 2D
// GestureAttributes: configuração dos gestos de mão (swipe, pinch, rotate, multitouch).
// Os eventos reconhecidos (ontap, onswipe, onpinch...) ficam em ScriptAttributes.

/// Direção permitida para o gesto
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GestureDirection {
    Horizontal,
    Vertical,
    #[default]
    All,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct GestureAttributes {
    /// Quais gestos são permitidos no elemento (ex.: "manipulation")
    pub touch_action: String,
    /// Ativa ou desativa o reconhecimento de gestos
    pub gesture_enabled: bool,
    /// Distância mínima para reconhecer um gesto
    pub gesture_threshold: f32,
    /// Velocidade mínima de um movimento
    pub gesture_velocity: f32,
    /// Direção permitida
    pub gesture_direction: GestureDirection,
    /// Tempo máximo para reconhecer um gesto
    pub gesture_timeout: f32,
    /// Distância que o dedo pode se mover sem ser considerado um arrasto
    pub touch_slop: f32,
    /// Quantidade de dedos necessária para o gesto
    pub touch_count: u8,
    /// Resposta tátil (ex.: "light")
    pub haptic_feedback: String,
}


// ============================================================================
// < Sensores (SensorAttributes) >
// ============================================================================

// Escopo: 2D
// SensorAttributes: quais sensores do aparelho o aplicativo declara usar.
// Os eventos (onaccelerometer, ongyroscope...) ficam em ScriptAttributes.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SensorAttributes {
    pub enabled: bool,
    pub accelerometer: bool,
    pub gyroscope: bool,
    pub compass: bool,
    pub proximity: bool,
    pub light: bool,
    pub update_rate: f32,
}


// ============================================================================
// < Input capabilities (InputAttributes) >
// ============================================================================

// Scope: 2D
// InputAttributes: what input an element needs to perform its intended
// interaction. This is a capability, not a device or operating-system
// selector: the runtime inspects the input methods actually available
// (physical keyboard, virtual keyboard, attached keyboard) instead of
// assuming them from the device category.
//
// Author syntax: core.inputatt { .requires_keyboard = true }
// The public property name is `requires-keyboard`; the typed field is
// `requires_keyboard`. It is separate from KeyboardAdaptation, which
// only adapts layout while a virtual keyboard is visible.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InputAttributes {
    /// The element needs keyboard input. When it receives focus, the
    /// runtime routes keyboard events to it and may request a virtual
    /// keyboard from the platform when no physical keyboard is present.
    /// It does not require a physical keyboard to exist.
    pub requires_keyboard: bool,
}


// ============================================================================
// < Celular (MobileAttributes) >
// ============================================================================

// Escopo: 2D
// MobileAttributes: adaptação da interface ao celular.
// Os eventos (onkeyboardshow, onkeyboardhide...) ficam em ScriptAttributes.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MobileOrientation {
    #[default]
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MobileAttributes {
    // ─── Posição e tamanho ───
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Ativa o comportamento específico de celular
    pub enabled: bool,

    // ─── Orientação ───
    pub orientation: MobileOrientation,
    /// Rotação da tela em graus
    pub screen_rotation: f32,

    // ─── Área segura ───
    pub safe_area_top: f32,
    pub safe_area_bottom: f32,
    pub safe_area_left: f32,
    pub safe_area_right: f32,

    // ─── Tela ───
    pub screen_width: f32,
    pub screen_height: f32,
    /// Relação entre pixels físicos e lógicos
    pub device_pixel_ratio: f32,

    // ─── Teclado virtual ───
    pub keyboard_visible: bool,
    pub keyboard_height: f32,
}


// ============================================================================
// < Editor (viewport, widgets, camadas, timeline, gravação, tema) >
// ============================================================================
// Escopo: 2D
// Atributos de editor (estilo Photoshop). Os elementos recebem estas structs
// dentro deles. Referências ao 3D são feitas apenas por id (String).

// ─── Viewport: ponte entre o 2D e o 3D ───

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewportRenderMode {
    #[default]
    Shaded,
    Wireframe,
    Solid,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewportAttributes {
    /// Id da cena 3D exibida
    pub scene: String,
    /// Id da câmera usada
    pub camera: String,
    /// Id do alvo de renderização
    pub render_target: String,
    pub render_mode: ViewportRenderMode,
    pub show_grid: bool,
    pub show_gizmo: bool,
    pub background: String,
}

// ─── Widgets de editor (sliders, spinners, color picker...) ───

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WidgetAttributes {
    // Numéricos (diferentes dos min/max/step/value em String do HtmlAttributes)
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub precision: u8,
    /// Spinner: arrastar com o mouse altera o valor
    pub drag_to_change: bool,
}

// ─── Seleção ───

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SelectionAttributes {
    pub selectable: bool,
    pub selected: bool,
    pub multi_select: bool,
}

// ─── Camadas ───

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayerAttributes {
    pub layer_visible: bool,
    pub layer_locked: bool,
    /// Modo de mesclagem da camada
    pub layer_blend: String,
}

// ─── Edição: atalhos e arrastar/soltar de assets ───

#[derive(Debug, Clone, PartialEq, Default)]
pub struct EditAttributes {
    pub shortcut: String,
    /// Tipo do item arrastado (ex.: "model", "texture")
    pub drag_type: String,
    /// Tipos aceitos ao soltar
    pub drop_accept: String,
}

// ─── Timeline, faixas e keyframes ───

#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeyframeAttributes {
    pub time: f32,
    pub value: f32,
    pub easing: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrackAttributes {
    pub track: String,
    pub track_mute: bool,
    pub track_solo: bool,
    pub track_lock: bool,
    pub keyframes: Vec<KeyframeAttributes>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineAttributes {
    pub duration: f32,
    pub fps: f32,
    pub playhead: f32,
    pub time_start: f32,
    pub time_end: f32,
    pub r#loop: bool,
    pub zoom: f32,
}

// ─── Gravação ───

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecordAttributes {
    pub record_fps: f32,
    pub record_width: u32,
    pub record_height: u32,
    pub record_format: String,
}

// ─── Tema e escala da interface ───

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiDensity {
    Compact,
    #[default]
    Normal,
    Comfortable,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThemeAttributes {
    pub ui_scale: f32,
    pub theme: String,
    pub density: UiDensity,
}


// ============================================================================
// < Janela Wayland (WaylandAttributes) >
// ============================================================================

// Escopo: backend de janela (a classificar 2D/3D)


#[derive(Debug, Clone, PartialEq, Default)]
pub struct WaylandAttributes {
    pub x: f32,
    pub y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub width: f32,
    pub height: f32,
    pub wl_surface: Option<NonNull<c_void>>,
    pub xdg_positioner: Option<NonNull<c_void>>,
    pub anchor: i32,
}


// ============================================================================
// < Renderização Vulkan (VulkanAttributes) >
// ============================================================================

// Escopo: backend de renderização (a classificar 2D/3D)

#[derive(Debug, Clone, PartialEq, Default)]
pub struct VulkanAttributes {
    pub z: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation: f32,
    pub viewport_x: f32,
    pub viewport_y: f32,
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub rect_x: i32,
    pub rect_y: i32,
    pub rect_w: i32,
    pub rect_h: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub extent_w: i32,
    pub extent_h: i32,
}

// ============================================================================
// < Balloon adaptation (BalloonAttributes) >
// ============================================================================

// Scope: 2D
// BalloonAttributes: the BalloonAdaptation property. The element floats
// above the screen like a balloon: near its anchor on desktop, opened by
// touch and able to grow into a larger panel on mobile.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BalloonAttributes {
    /// Enables the balloon behavior.
    pub enabled: bool,
    /// ID of the element this balloon is anchored to; empty means its parent.
    pub anchor: String,
    /// How the balloon opens, for example "hover", "click", "touch" or "focus".
    pub trigger: String,
    /// Preferred placement, for example "up", "down", "left" or "right".
    pub placement: String,
    /// On mobile, allows the balloon to grow into a larger panel.
    pub expand_on_mobile: bool,
}

// ============================================================================
// < Adaptation properties (AdaptationAttributes) >
// ============================================================================

// Scope: 2D
// Adaptation properties are not elements. They say how an element that
// needs adaptation changes between desktop and mobile. Not every element
// needs one: simple leaves usually receive none.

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
    pub fn name(self) -> &'static str {
        match self {
            AdaptationProperty::LeftAdaptation => "LeftAdaptation",
            AdaptationProperty::RightAdaptation => "RightAdaptation",
            AdaptationProperty::LeftSideAdaptation => "LeftSideAdaptation",
            AdaptationProperty::RightSideAdaptation => "RightSideAdaptation",
            AdaptationProperty::UpAdaptation => "UpAdaptation",
            AdaptationProperty::DownAdaptation => "DownAdaptation",
            AdaptationProperty::PanelAdaptation => "PanelAdaptation",
            AdaptationProperty::MainAdaptation => "MainAdaptation",
            AdaptationProperty::FootAdaptation => "FootAdaptation",
            AdaptationProperty::BalloonAdaptation => "BalloonAdaptation",
            AdaptationProperty::DropdownDownAdaptation => "DropdownDownAdaptation",
            AdaptationProperty::DropdownUpAdaptation => "DropdownUpAdaptation",
            AdaptationProperty::DropdownLeftAdaptation => "DropdownLeftAdaptation",
            AdaptationProperty::DropdownRightAdaptation => "DropdownRightAdaptation",
            AdaptationProperty::StackAdaptation => "StackAdaptation",
            AdaptationProperty::OverflowAdaptation => "OverflowAdaptation",
            AdaptationProperty::CollapseAdaptation => "CollapseAdaptation",
            AdaptationProperty::PriorityAdaptation => "PriorityAdaptation",
            AdaptationProperty::HoverAdaptation => "HoverAdaptation",
            AdaptationProperty::SafeAreaAdaptation => "SafeAreaAdaptation",
            AdaptationProperty::KeyboardAdaptation => "KeyboardAdaptation",
            AdaptationProperty::OrientationAdaptation => "OrientationAdaptation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AdaptationAttributes {
    /// Properties explicitly chosen for this element. Empty means the
    /// translator preset for the element kind applies.
    pub properties: Vec<AdaptationProperty>,
    /// Lower priority elements disappear first when space tightens.
    pub priority: i32,
}

/// Default adaptation preset for elements that need adaptation.
/// Elements not listed here receive no adaptation property by default.
pub fn default_adaptation_properties(element_kind: &str) -> &'static [AdaptationProperty] {
    match element_kind {
        "Window" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "Head" => &[AdaptationProperty::UpAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "Foot" => &[AdaptationProperty::FootAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "Body" => &[AdaptationProperty::MainAdaptation],
        "Main" => &[AdaptationProperty::MainAdaptation],
        "Sidebar" => &[AdaptationProperty::LeftAdaptation],
        "DivBox" => &[AdaptationProperty::StackAdaptation],
        "GroupBox" => &[AdaptationProperty::CollapseAdaptation],
        "Form" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::KeyboardAdaptation],
        "ScrollArea" => &[AdaptationProperty::OverflowAdaptation],
        "Splitter" => &[AdaptationProperty::StackAdaptation],
        "SplitView" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::OrientationAdaptation],
        "Tabs" => &[AdaptationProperty::OverflowAdaptation],
        "TabPage" => &[AdaptationProperty::StackAdaptation],
        "Accordion" => &[AdaptationProperty::CollapseAdaptation],
        "AccordionItem" => &[AdaptationProperty::CollapseAdaptation],
        "Dropdown" => &[AdaptationProperty::DropdownDownAdaptation],
        "Hamburger" => &[AdaptationProperty::UpAdaptation],
        "Dialog" => &[AdaptationProperty::BalloonAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "Popup" => &[AdaptationProperty::BalloonAdaptation],
        "Tooltip" => &[AdaptationProperty::BalloonAdaptation, AdaptationProperty::HoverAdaptation],
        "Toast" => &[AdaptationProperty::BalloonAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "Input" => &[AdaptationProperty::KeyboardAdaptation],
        "SearchBox" => &[AdaptationProperty::KeyboardAdaptation],
        "TextArea" => &[AdaptationProperty::KeyboardAdaptation],
        "Editor" => &[AdaptationProperty::KeyboardAdaptation, AdaptationProperty::OverflowAdaptation],
        "Select" => &[AdaptationProperty::DropdownDownAdaptation],
        "DatePicker" => &[AdaptationProperty::BalloonAdaptation],
        "ColorPicker" => &[AdaptationProperty::BalloonAdaptation],
        "FileInput" => &[AdaptationProperty::BalloonAdaptation],
        "Video" => &[AdaptationProperty::OrientationAdaptation],
        "Chart" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::OrientationAdaptation],
        "Histogram" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::OrientationAdaptation],
        "List" => &[AdaptationProperty::OverflowAdaptation],
        "TreeView" => &[AdaptationProperty::CollapseAdaptation, AdaptationProperty::OverflowAdaptation],
        "Table" => &[AdaptationProperty::OverflowAdaptation, AdaptationProperty::PriorityAdaptation],
        "MenuBar" => &[AdaptationProperty::OverflowAdaptation, AdaptationProperty::PanelAdaptation],
        "Menu" => &[AdaptationProperty::PanelAdaptation],
        "ContextMenu" => &[AdaptationProperty::PanelAdaptation],
        "Toolbar" => &[AdaptationProperty::OverflowAdaptation, AdaptationProperty::PriorityAdaptation],
        "StatusBar" => &[AdaptationProperty::FootAdaptation, AdaptationProperty::OverflowAdaptation],
        "Workspace" => &[AdaptationProperty::MainAdaptation, AdaptationProperty::OrientationAdaptation],
        "DockArea" => &[AdaptationProperty::StackAdaptation],
        "DockPanel" => &[AdaptationProperty::PanelAdaptation, AdaptationProperty::CollapseAdaptation],
        "SpecialDock" => &[AdaptationProperty::PanelAdaptation],
        "Canvas" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "Viewport" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "Navigator" => &[AdaptationProperty::BalloonAdaptation],
        "Timeline" => &[AdaptationProperty::OverflowAdaptation, AdaptationProperty::PriorityAdaptation],
        "PropertyInspector" => &[AdaptationProperty::RightSideAdaptation, AdaptationProperty::CollapseAdaptation],
        "PropertyGrid" => &[AdaptationProperty::StackAdaptation],
        "LayerList" => &[AdaptationProperty::LeftSideAdaptation, AdaptationProperty::CollapseAdaptation],
        "HistoryList" => &[AdaptationProperty::RightSideAdaptation, AdaptationProperty::CollapseAdaptation],
        "AssetBrowser" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::OverflowAdaptation],
        "Console" => &[AdaptationProperty::DownAdaptation, AdaptationProperty::KeyboardAdaptation],
        "NodeEditor" => &[AdaptationProperty::OrientationAdaptation, AdaptationProperty::OverflowAdaptation],
        "ColorSwatches" => &[AdaptationProperty::OverflowAdaptation],
        "GradientEditor" => &[AdaptationProperty::StackAdaptation],
        "CurveEditor" => &[AdaptationProperty::OrientationAdaptation],
        "AppBar" => &[AdaptationProperty::UpAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "BottomNavigation" => &[AdaptationProperty::FootAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "NavigationDrawer" => &[AdaptationProperty::LeftAdaptation],
        "BottomSheet" => &[AdaptationProperty::DownAdaptation, AdaptationProperty::BalloonAdaptation],
        "ActionSheet" => &[AdaptationProperty::BalloonAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "FloatingActionButton" => &[AdaptationProperty::BalloonAdaptation, AdaptationProperty::SafeAreaAdaptation],
        "Card" => &[AdaptationProperty::StackAdaptation],
        "Carousel" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::OrientationAdaptation],
        "Chip" => &[AdaptationProperty::OverflowAdaptation],
        "SegmentedControl" => &[AdaptationProperty::OverflowAdaptation],
        "Row" => &[AdaptationProperty::StackAdaptation],
        "Column" => &[AdaptationProperty::StackAdaptation],
        "GridLayout" => &[AdaptationProperty::StackAdaptation, AdaptationProperty::PriorityAdaptation],
        "Breadcrumb" => &[AdaptationProperty::OverflowAdaptation],
        "Pagination" => &[AdaptationProperty::OverflowAdaptation],
        "DataGrid" => &[AdaptationProperty::OverflowAdaptation, AdaptationProperty::PriorityAdaptation],
        "Ribbon" => &[AdaptationProperty::OverflowAdaptation, AdaptationProperty::PanelAdaptation],
        "CommandPalette" => &[AdaptationProperty::BalloonAdaptation, AdaptationProperty::KeyboardAdaptation],
        "Taskbar" => &[AdaptationProperty::FootAdaptation, AdaptationProperty::OverflowAdaptation],
        "SwipeableItem" => &[AdaptationProperty::HoverAdaptation],
        "PullToRefresh" => &[AdaptationProperty::OverflowAdaptation],
        "PinInput" => &[AdaptationProperty::KeyboardAdaptation],
        "MapView" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "CameraView" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "QRScanner" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "Calendar" => &[AdaptationProperty::StackAdaptation],
        "TimePicker" => &[AdaptationProperty::BalloonAdaptation],
        "PasswordInput" => &[AdaptationProperty::KeyboardAdaptation],
        "EmptyState" => &[AdaptationProperty::StackAdaptation],
        "HamburgerLeft" => &[AdaptationProperty::LeftAdaptation],
        "HamburgerRight" => &[AdaptationProperty::RightAdaptation],
        "HamburgerUp" => &[AdaptationProperty::UpAdaptation],
        "HamburgerDown" => &[AdaptationProperty::DownAdaptation],
        "DropdownLeft" => &[AdaptationProperty::DropdownLeftAdaptation],
        "DropdownRight" => &[AdaptationProperty::DropdownRightAdaptation],
        "DropdownUp" => &[AdaptationProperty::DropdownUpAdaptation],
        "DropdownDown" => &[AdaptationProperty::DropdownDownAdaptation],
        "SidebarLeft" => &[AdaptationProperty::LeftSideAdaptation],
        "SidebarRight" => &[AdaptationProperty::RightSideAdaptation],
        "BodyAPI" => &[AdaptationProperty::MainAdaptation],
        "Fullscreen" => &[AdaptationProperty::SafeAreaAdaptation, AdaptationProperty::OrientationAdaptation],
        "FullscreenAPI" => &[AdaptationProperty::SafeAreaAdaptation],
        "Mouse" => &[AdaptationProperty::BalloonAdaptation],
        "Keyboard" => &[AdaptationProperty::BalloonAdaptation],
        "Joystick" => &[AdaptationProperty::BalloonAdaptation],
        _ => &[],
    }
}
