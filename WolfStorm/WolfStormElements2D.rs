//! WolfStorm DSL: elementos (somente campos, sem lógica).
//!
//! Regras:
//! - Todo elemento recebe `core` (id + atributos comuns).
//! - Elementos de bloco têm `children` e aceitam QUALQUER elemento: quem programa decide o que vai aonde.
//! - Elementos simples (folhas) não têm `children`.
//! - Não há tags nem validação de hierarquia.
//! - Texto e valores ficam nos atributos (ex.: `core.html.text`).

use super::wolfstorm_attributes_2d::{
    AdaptationAttributes,
    DockAttributes,
    EditAttributes,
    GestureAttributes,
    HtmlAttributes,
    InputAttributes,
    KeyframeAttributes,
    LayerAttributes,
    Length,
    MobileAttributes,
    PointerAttributes,
    RecordAttributes,
    ScriptAttributes,
    SelectionAttributes,
    SensorAttributes,
    StyleAttributes,
    ThemeAttributes,
    TimelineAttributes,
    TrackAttributes,
    ViewportAttributes,
    WidgetAttributes,
};

#[path = "WolfStormSpecialElements.rs"]
pub mod special_elements;
pub use self::special_elements::{
    BodyAPI, Fullscreen, FullscreenAPI, FullscreenOperation, Joystick, Keyboard, Mouse,
};

// ============================================================================
// < Base de todos os elementos >
// ============================================================================

/// Parte comum a todos os elementos.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Core {
    /// Identificador do elemento (todo elemento recebe um). HtmlAttributes não tem id.
    pub id: String,
    pub html: HtmlAttributes,
    pub style: StyleAttributes,
    pub script: ScriptAttributes,
    /// Input capabilities declared with `core.inputatt`.
    pub input: InputAttributes,
}


// ============================================================================
// < Janela e estrutura (blocos) >
// ============================================================================

/// Janela principal do programa
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Window {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub theme: ThemeAttributes,
    pub mobile: MobileAttributes,
    pub sensor: SensorAttributes,
}

/// Região superior do layout (não é a tag <head>)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Head {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Região inferior do layout
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Foot {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Região central do layout
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Região principal do aplicativo, o meio da tela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Main {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Barra lateral
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sidebar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Bloco genérico (caixa)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DivBox {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Caixa com título que agrupa elementos
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GroupBox {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Agrupa campos de formulário
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Form {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Área com rolagem
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScrollArea {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Divisor redimensionável entre dois ou mais filhos
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Splitter {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Várias vistas do mesmo documento lado a lado
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SplitView {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Conjunto de abas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tabs {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Uma aba (conteúdo)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TabPage {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Lista de seções recolhíveis
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Accordion {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Uma seção recolhível
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccordionItem {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Bloco que abre e fecha ao clicar
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dropdown {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Botão que abre um menu lateral ou lista
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hamburger {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Janela de diálogo (modal ou não)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dialog {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Bloco que aparece sobre o resto da interface
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Popup {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}


// ============================================================================
// < Texto e conteúdo simples >
// ============================================================================

/// Texto simples
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Text {
    pub core: Core,
}

/// Mensagem ou aviso
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Message {
    pub core: Core,
}

/// Rótulo de outro elemento
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Label {
    pub core: Core,
}

/// Link para outro lugar ou ação
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Link {
    pub core: Core,
}

/// Ícone
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Icon {
    pub core: Core,
}

/// Linha separadora
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Separator {
    pub core: Core,
}

/// Espaço vazio flexível
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Spacer {
    pub core: Core,
}

/// Dica que aparece ao passar o mouse
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tooltip {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Notificação temporária
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Toast {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}


// ============================================================================
// < Botões e formulários >
// ============================================================================

/// Botão
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Button {
    pub core: Core,
}

/// Campo de entrada de uma linha
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Input {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Campo de busca
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchBox {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Campo de texto de várias linhas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextArea {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Editor de texto/código
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Editor {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub language: String,
    pub show_line_numbers: bool,
    pub word_wrap: bool,
}

/// Caixa de marcação
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Checkbox {
    pub core: Core,
}

/// Opção exclusiva dentro de um grupo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RadioButton {
    pub core: Core,
}

/// Interruptor liga/desliga
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Toggle {
    pub core: Core,
}

/// Controle deslizante
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Slider {
    pub core: Core,
    pub widget: WidgetAttributes,
}

/// Campo numérico com setas e arrastar
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Spinner {
    pub core: Core,
    pub widget: WidgetAttributes,
}

/// Lista suspensa de opções
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Select {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Uma opção do Select
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SelectOption {
    pub core: Core,
    pub selection: SelectionAttributes,
}

/// Barra de progresso
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Progress {
    pub core: Core,
    pub widget: WidgetAttributes,
}

/// Indicador de carregamento
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LoadingIndicator {
    pub core: Core,
}

/// Botão giratório
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Knob {
    pub core: Core,
    pub widget: WidgetAttributes,
}

/// Seletor de cor
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColorPicker {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Seletor de data
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DatePicker {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Seletor de arquivo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileInput {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Barra de rolagem
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScrollBar {
    pub core: Core,
    pub widget: WidgetAttributes,
}


// ============================================================================
// < Multimídia e gráficos >
// ============================================================================

/// Imagem
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Image {
    pub core: Core,
}

/// Vídeo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Video {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Áudio
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Audio {
    pub core: Core,
}

/// Forma de onda de áudio
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Waveform {
    pub core: Core,
}

/// Medidor de nível de áudio
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AudioMeter {
    pub core: Core,
}

/// Gráfico de dados
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chart {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub chart_type: String,
}

/// Histograma de imagem
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Histogram {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}


// ============================================================================
// < Listas e árvores >
// ============================================================================

/// Lista
#[derive(Debug, Clone, PartialEq, Default)]
pub struct List {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Item de lista
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListItem {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Árvore hierárquica (ex.: outliner de cena)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TreeView {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Nó da árvore
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TreeItem {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}


// ============================================================================
// < Tabelas >
// ============================================================================

/// Tabela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Table {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Legenda da tabela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableCaption {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Grupo de colunas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableColumnGroup {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Definição de uma coluna
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableColumn {
    pub core: Core,
}

/// Cabeçalho da tabela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableHead {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Corpo da tabela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableBody {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Rodapé da tabela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableFoot {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Linha da tabela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableRow {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Célula de cabeçalho
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableHeaderCell {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Célula de dados
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableCell {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}


// ============================================================================
// < Menus e barras >
// ============================================================================

/// Barra de menus (File, Edit, View...)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuBar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Menu
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Menu {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Item de menu (pode ter submenu nos filhos)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuItem {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Separador entre itens de menu
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuItemSeparator {
    pub core: Core,
}

/// Menu de contexto (botão direito)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContextMenu {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Barra de ferramentas (pode virar janela flutuante)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Toolbar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub dock: DockAttributes,
}

/// Barra de status
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatusBar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Espaço dinâmico da barra de status
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatusBarSlot {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}


// ============================================================================
// < Docking e workspace >
// ============================================================================

/// Layout salvo (ex.: "video", "photo", "audio")
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Workspace {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Região que aceita painéis
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DockArea {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub dock: DockAttributes,
}

/// Painel encaixável e arrastável
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DockPanel {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub dock: DockAttributes,
}

/// Dock especial
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpecialDock {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub dock: DockAttributes,
}


// ============================================================================
// < Canvas, viewport e réguas >
// ============================================================================

/// Área central com zoom e pan (2D)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Canvas {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub show_rulers: bool,
    pub show_guides: bool,
    pub pointer: PointerAttributes,
    pub gesture: GestureAttributes,
}

/// Janela que mostra a cena 3D (referência por id)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Viewport {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub viewport: ViewportAttributes,
    pub record: RecordAttributes,
    pub pointer: PointerAttributes,
    pub gesture: GestureAttributes,
}

/// Régua
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ruler {
    pub core: Core,
    pub vertical: bool,
    pub unit: String,
}

/// Guia de alinhamento
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Guide {
    pub core: Core,
    pub vertical: bool,
    pub position: Length,
}

/// Miniatura de navegação do documento
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Navigator {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}


// ============================================================================
// < Timeline >
// ============================================================================

/// Linha do tempo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Timeline {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub timeline: TimelineAttributes,
}

/// Faixa da timeline
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineTrack {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub track: TrackAttributes,
}

/// Clipe dentro de uma faixa
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineClip {
    pub core: Core,
    pub start: f32,
    pub duration: f32,
    pub source: String,
}

/// Keyframe visual
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimelineKeyframe {
    pub core: Core,
    pub keyframe: KeyframeAttributes,
}


// ============================================================================
// < Painéis de editor >
// ============================================================================

/// Painel que muda conforme a seleção
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PropertyInspector {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Grade de propriedades
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PropertyGrid {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Linha de propriedade (rótulo + controle)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PropertyRow {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Lista de camadas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayerList {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Uma camada
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayerItem {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub layer: LayerAttributes,
    pub selection: SelectionAttributes,
}

/// Histórico de ações (undo/redo)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HistoryList {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Navegador de arquivos e assets
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AssetBrowser {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
    pub edit: EditAttributes,
}

/// Console de log/comandos
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Console {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Editor de nós (grafos de materiais etc.)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NodeEditor {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Paleta de cores
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColorSwatches {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Editor de gradiente
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GradientEditor {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Editor de curvas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CurveEditor {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Área que recebe itens arrastados
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropZone {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub edit: EditAttributes,
}



// ============================================================================
// < Elementos de celular >
// ============================================================================

/// Barra superior de aplicativo de celular
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AppBar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub mobile: MobileAttributes,
}

/// Barra de navegação inferior de celular
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BottomNavigation {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub mobile: MobileAttributes,
    pub selection: SelectionAttributes,
}

/// Item da barra de navegação inferior
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BottomNavigationItem {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Menu lateral de navegação de celular
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NavigationDrawer {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub mobile: MobileAttributes,
    pub gesture: GestureAttributes,
}

/// Painel de celular que sobe a partir da parte inferior da tela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BottomSheet {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub mobile: MobileAttributes,
    pub gesture: GestureAttributes,
}

/// Lista de ações de celular que sobe a partir da parte inferior da tela
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActionSheet {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub mobile: MobileAttributes,
}

/// Botão de ação flutuante de celular
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FloatingActionButton {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Cartão de conteúdo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Páginas ou cartões que deslizam para o lado
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Carousel {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub gesture: GestureAttributes,
    pub selection: SelectionAttributes,
}

/// Indicador de página atual, geralmente em pontos
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageIndicator {
    pub core: Core,
    pub selection: SelectionAttributes,
}

/// Etiqueta pequena e tocável
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chip {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub selection: SelectionAttributes,
}

/// Controle dividido em opções exclusivas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SegmentedControl {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Foto ou imagem de perfil
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Avatar {
    pub core: Core,
}

/// Contador ou aviso pequeno sobre outro elemento
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Badge {
    pub core: Core,
}


// ============================================================================
// < Elementos de layout, HTML, PC, celular e uso comum >
// ============================================================================

/// Linha de elementos, um ao lado do outro
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Coluna de elementos, um embaixo do outro
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Column {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Grade de elementos em linhas e colunas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GridLayout {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Título de texto
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Heading {
    pub core: Core,
}

/// Parágrafo de texto
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Paragraph {
    pub core: Core,
}

/// Caminho de navegação
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Breadcrumb {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Navegação por páginas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pagination {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Grade de dados editável
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DataGrid {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
    pub edit: EditAttributes,
}

/// Faixa de ferramentas agrupadas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ribbon {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}

/// Busca rápida de comandos
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CommandPalette {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Barra de tarefas do sistema
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Taskbar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Item que desliza para o lado para mostrar ações
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SwipeableItem {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub gesture: GestureAttributes,
}

/// Área que atualiza ao puxar para baixo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PullToRefresh {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub mobile: MobileAttributes,
    pub gesture: GestureAttributes,
}

/// Campo de código PIN ou de confirmação
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PinInput {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Mapa
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MapView {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub gesture: GestureAttributes,
}

/// Visão da câmera
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CameraView {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub mobile: MobileAttributes,
    pub sensor: SensorAttributes,
}

/// Leitor de QR code
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QRScanner {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub mobile: MobileAttributes,
    pub sensor: SensorAttributes,
}

/// Calendário
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Calendar {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Seletor de hora
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimePicker {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Campo de senha
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PasswordInput {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
}

/// Passos de um processo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stepper {
    pub core: Core,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
    pub selection: SelectionAttributes,
}

/// Avaliação, geralmente com estrelas
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rating {
    pub core: Core,
    pub selection: SelectionAttributes,
}

/// Bloco de carregamento
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skeleton {
    pub core: Core,
}

/// Estado vazio, quando não há conteúdo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EmptyState {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    /// Aceita qualquer elemento (limite: DefaultSizes.max_children)
    pub children: Vec<Element>,
}


// ============================================================================
// < Elementos direcionais diferentes >
// ============================================================================

/// Menu hamburger do lado esquerdo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HamburgerLeft {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Menu hamburger do lado direito
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HamburgerRight {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Menu hamburger de cima
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HamburgerUp {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Menu hamburger de baixo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HamburgerDown {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Dropdown que abre para a esquerda
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropdownLeft {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Dropdown que abre para a direita
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropdownRight {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Dropdown que abre para cima
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropdownUp {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Dropdown que abre para baixo
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DropdownDown {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Barra lateral esquerda
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SidebarLeft {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

/// Barra lateral direita
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SidebarRight {
    pub core: Core,
    /// Adaptation properties for this element; empty uses the translator preset.
    pub adaptation: AdaptationAttributes,
    pub children: Vec<Element>,
}

// ============================================================================
// < Element: qualquer elemento do WolfStorm >
// ============================================================================

/// Qualquer elemento. É o tipo usado em `children`.
#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    // ─── Janela e estrutura (blocos) ───
    Window(Window),
    Head(Head),
    Foot(Foot),
    Body(Body),
    Main(Main),
    BodyAPI(BodyAPI),
    Fullscreen(Fullscreen),
    FullscreenAPI(FullscreenAPI),
    Mouse(Mouse),
    Keyboard(Keyboard),
    Joystick(Joystick),
    Sidebar(Sidebar),
    DivBox(DivBox),
    GroupBox(GroupBox),
    Form(Form),
    ScrollArea(ScrollArea),
    Splitter(Splitter),
    SplitView(SplitView),
    Tabs(Tabs),
    TabPage(TabPage),
    Accordion(Accordion),
    AccordionItem(AccordionItem),
    Dropdown(Dropdown),
    Hamburger(Hamburger),
    Dialog(Dialog),
    Popup(Popup),

    // ─── Texto e conteúdo simples ───
    Text(Text),
    Message(Message),
    Label(Label),
    Link(Link),
    Icon(Icon),
    Separator(Separator),
    Spacer(Spacer),
    Tooltip(Tooltip),
    Toast(Toast),

    // ─── Botões e formulários ───
    Button(Button),
    Input(Input),
    SearchBox(SearchBox),
    TextArea(TextArea),
    Editor(Editor),
    Checkbox(Checkbox),
    RadioButton(RadioButton),
    Toggle(Toggle),
    Slider(Slider),
    Spinner(Spinner),
    Select(Select),
    SelectOption(SelectOption),
    Progress(Progress),
    LoadingIndicator(LoadingIndicator),
    Knob(Knob),
    ColorPicker(ColorPicker),
    DatePicker(DatePicker),
    FileInput(FileInput),
    ScrollBar(ScrollBar),

    // ─── Multimídia e gráficos ───
    Image(Image),
    Video(Video),
    Audio(Audio),
    Waveform(Waveform),
    AudioMeter(AudioMeter),
    Chart(Chart),
    Histogram(Histogram),

    // ─── Listas e árvores ───
    List(List),
    ListItem(ListItem),
    TreeView(TreeView),
    TreeItem(TreeItem),

    // ─── Tabelas ───
    Table(Table),
    TableCaption(TableCaption),
    TableColumnGroup(TableColumnGroup),
    TableColumn(TableColumn),
    TableHead(TableHead),
    TableBody(TableBody),
    TableFoot(TableFoot),
    TableRow(TableRow),
    TableHeaderCell(TableHeaderCell),
    TableCell(TableCell),

    // ─── Menus e barras ───
    MenuBar(MenuBar),
    Menu(Menu),
    MenuItem(MenuItem),
    MenuItemSeparator(MenuItemSeparator),
    ContextMenu(ContextMenu),
    Toolbar(Toolbar),
    StatusBar(StatusBar),
    StatusBarSlot(StatusBarSlot),

    // ─── Docking e workspace ───
    Workspace(Workspace),
    DockArea(DockArea),
    DockPanel(DockPanel),
    SpecialDock(SpecialDock),

    // ─── Canvas, viewport e réguas ───
    Canvas(Canvas),
    Viewport(Viewport),
    Ruler(Ruler),
    Guide(Guide),
    Navigator(Navigator),

    // ─── Timeline ───
    Timeline(Timeline),
    TimelineTrack(TimelineTrack),
    TimelineClip(TimelineClip),
    TimelineKeyframe(TimelineKeyframe),

    // ─── Painéis de editor ───
    PropertyInspector(PropertyInspector),
    PropertyGrid(PropertyGrid),
    PropertyRow(PropertyRow),
    LayerList(LayerList),
    LayerItem(LayerItem),
    HistoryList(HistoryList),
    AssetBrowser(AssetBrowser),
    Console(Console),
    NodeEditor(NodeEditor),
    ColorSwatches(ColorSwatches),
    GradientEditor(GradientEditor),
    CurveEditor(CurveEditor),
    DropZone(DropZone),

    // ─── Elementos de celular ───
    AppBar(AppBar),
    BottomNavigation(BottomNavigation),
    BottomNavigationItem(BottomNavigationItem),
    NavigationDrawer(NavigationDrawer),
    BottomSheet(BottomSheet),
    ActionSheet(ActionSheet),
    FloatingActionButton(FloatingActionButton),
    Card(Card),
    Carousel(Carousel),
    PageIndicator(PageIndicator),
    Chip(Chip),
    SegmentedControl(SegmentedControl),
    Avatar(Avatar),
    Badge(Badge),

    // ─── Layout, HTML, PC, celular e uso comum ───
    Row(Row),
    Column(Column),
    GridLayout(GridLayout),
    Heading(Heading),
    Paragraph(Paragraph),
    Breadcrumb(Breadcrumb),
    Pagination(Pagination),
    DataGrid(DataGrid),
    Ribbon(Ribbon),
    CommandPalette(CommandPalette),
    Taskbar(Taskbar),
    SwipeableItem(SwipeableItem),
    PullToRefresh(PullToRefresh),
    PinInput(PinInput),
    MapView(MapView),
    CameraView(CameraView),
    QRScanner(QRScanner),
    Calendar(Calendar),
    TimePicker(TimePicker),
    PasswordInput(PasswordInput),
    Stepper(Stepper),
    Rating(Rating),
    Skeleton(Skeleton),
    EmptyState(EmptyState),
    // ─── Elementos direcionais diferentes ───
    HamburgerLeft(HamburgerLeft),
    HamburgerRight(HamburgerRight),
    HamburgerUp(HamburgerUp),
    HamburgerDown(HamburgerDown),
    DropdownLeft(DropdownLeft),
    DropdownRight(DropdownRight),
    DropdownUp(DropdownUp),
    DropdownDown(DropdownDown),
    SidebarLeft(SidebarLeft),
    SidebarRight(SidebarRight),
}
