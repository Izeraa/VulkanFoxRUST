//! WolfTree: árvore DOM-like que monta as peças da linguagem (declarações e montagem).
//!
//! Regras:
//! - O WolfTree só MONTA: não valida nem recusa nada. Quem programa decide o que vai aonde.
//! - A árvore é uma lista de nós (arena). O `NodeId` é a posição do nó em `Tree::nodes`,
//!   e pai e filhos se referem uns aos outros por `NodeId` (sem referências circulares).
//! - O id de cada elemento é `core.id` (Core, em WolfStormElements2D.rs); `Tree::by_id` aponta para o nó.
//! - O WolfTranslate lê esta árvore: `order` dá a ordem de percurso e `element` dá a peça.
//! - Ao montar, os filhos aninhados de cada elemento são movidos para nós próprios:
//!   o `element` de um nó fica sem filhos, e a hierarquia vive em `TreeNode::children`.

use std::collections::HashMap;

use super::wolfstorm_elements_2d::{Core, Element};

// ============================================================================
// < Nó e árvore >
// ============================================================================

/// Posição de um nó em `Tree::nodes`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NodeId(pub usize);

/// Um nó da árvore: guarda a peça (elemento) e sua posição na hierarquia
#[derive(Debug, Clone, PartialEq)]
pub struct TreeNode {
    pub node_id: NodeId,
    /// None apenas na raiz
    pub parent: Option<NodeId>,
    /// Filhos, na ordem em que foram declarados
    pub children: Vec<NodeId>,
    /// Profundidade na árvore (a raiz é 0)
    pub depth: u32,
    /// A peça (qualquer elemento)
    pub element: Element,
}

/// A árvore montada
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tree {
    /// Raiz da árvore (normalmente o Window)
    pub root: Option<NodeId>,
    /// Todos os nós. O NodeId de cada um é o seu índice aqui.
    pub nodes: Vec<TreeNode>,
    /// Índice por id: valor de `core.id` -> nó
    pub by_id: HashMap<String, NodeId>,
    /// Ordem de percurso em profundidade (pai antes dos filhos), usada pelo WolfTranslate
    pub order: Vec<NodeId>,
}

// ============================================================================
// < Acesso às peças >
// ============================================================================

impl Element {
    /// Parte comum (id, html, style, script) de qualquer elemento
    pub fn core(&self) -> &Core {
        match self {
            Element::Window(e) => &e.core,
            Element::Head(e) => &e.core,
            Element::Foot(e) => &e.core,
            Element::Body(e) => &e.core,
            Element::BodyApi(e) => &e.core,
            Element::Fullscreen(e) => &e.core,
            Element::FullscreenApi(e) => &e.core,
            Element::Sidebar(e) => &e.core,
            Element::DivBox(e) => &e.core,
            Element::GroupBox(e) => &e.core,
            Element::Form(e) => &e.core,
            Element::ScrollArea(e) => &e.core,
            Element::Splitter(e) => &e.core,
            Element::SplitView(e) => &e.core,
            Element::Tabs(e) => &e.core,
            Element::TabPage(e) => &e.core,
            Element::Accordion(e) => &e.core,
            Element::AccordionItem(e) => &e.core,
            Element::Dropdown(e) => &e.core,
            Element::Hamburger(e) => &e.core,
            Element::Dialog(e) => &e.core,
            Element::Popup(e) => &e.core,
            Element::Text(e) => &e.core,
            Element::Message(e) => &e.core,
            Element::Label(e) => &e.core,
            Element::Link(e) => &e.core,
            Element::Icon(e) => &e.core,
            Element::Separator(e) => &e.core,
            Element::Spacer(e) => &e.core,
            Element::Tooltip(e) => &e.core,
            Element::Toast(e) => &e.core,
            Element::Button(e) => &e.core,
            Element::Input(e) => &e.core,
            Element::SearchBox(e) => &e.core,
            Element::TextArea(e) => &e.core,
            Element::Editor(e) => &e.core,
            Element::Checkbox(e) => &e.core,
            Element::RadioButton(e) => &e.core,
            Element::Toggle(e) => &e.core,
            Element::Slider(e) => &e.core,
            Element::Spinner(e) => &e.core,
            Element::Select(e) => &e.core,
            Element::SelectOption(e) => &e.core,
            Element::Progress(e) => &e.core,
            Element::LoadingIndicator(e) => &e.core,
            Element::Knob(e) => &e.core,
            Element::ColorPicker(e) => &e.core,
            Element::DatePicker(e) => &e.core,
            Element::FileInput(e) => &e.core,
            Element::ScrollBar(e) => &e.core,
            Element::Image(e) => &e.core,
            Element::Video(e) => &e.core,
            Element::Audio(e) => &e.core,
            Element::Waveform(e) => &e.core,
            Element::AudioMeter(e) => &e.core,
            Element::Chart(e) => &e.core,
            Element::Histogram(e) => &e.core,
            Element::List(e) => &e.core,
            Element::ListItem(e) => &e.core,
            Element::TreeView(e) => &e.core,
            Element::TreeItem(e) => &e.core,
            Element::Table(e) => &e.core,
            Element::TableCaption(e) => &e.core,
            Element::TableColumnGroup(e) => &e.core,
            Element::TableColumn(e) => &e.core,
            Element::TableHead(e) => &e.core,
            Element::TableBody(e) => &e.core,
            Element::TableFoot(e) => &e.core,
            Element::TableRow(e) => &e.core,
            Element::TableHeaderCell(e) => &e.core,
            Element::TableCell(e) => &e.core,
            Element::MenuBar(e) => &e.core,
            Element::Menu(e) => &e.core,
            Element::MenuItem(e) => &e.core,
            Element::MenuItemSeparator(e) => &e.core,
            Element::ContextMenu(e) => &e.core,
            Element::Toolbar(e) => &e.core,
            Element::StatusBar(e) => &e.core,
            Element::StatusBarSlot(e) => &e.core,
            Element::Workspace(e) => &e.core,
            Element::DockArea(e) => &e.core,
            Element::DockPanel(e) => &e.core,
            Element::SpecialDock(e) => &e.core,
            Element::Canvas(e) => &e.core,
            Element::Viewport(e) => &e.core,
            Element::Ruler(e) => &e.core,
            Element::Guide(e) => &e.core,
            Element::Navigator(e) => &e.core,
            Element::Timeline(e) => &e.core,
            Element::TimelineTrack(e) => &e.core,
            Element::TimelineClip(e) => &e.core,
            Element::TimelineKeyframe(e) => &e.core,
            Element::PropertyInspector(e) => &e.core,
            Element::PropertyGrid(e) => &e.core,
            Element::PropertyRow(e) => &e.core,
            Element::LayerList(e) => &e.core,
            Element::LayerItem(e) => &e.core,
            Element::HistoryList(e) => &e.core,
            Element::AssetBrowser(e) => &e.core,
            Element::Console(e) => &e.core,
            Element::NodeEditor(e) => &e.core,
            Element::ColorSwatches(e) => &e.core,
            Element::GradientEditor(e) => &e.core,
            Element::CurveEditor(e) => &e.core,
            Element::DropZone(e) => &e.core,
        }
    }

    /// Separa o elemento dos seus filhos aninhados (os filhos são movidos, não copiados).
    /// Elementos simples não têm filhos e voltam como estão.
    pub fn separar(self) -> (Element, Vec<Element>) {
        match self {
            Element::Window(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Window(e), filhos)
            }
            Element::Head(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Head(e), filhos)
            }
            Element::Foot(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Foot(e), filhos)
            }
            Element::Body(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Body(e), filhos)
            }
            Element::BodyApi(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::BodyApi(e), filhos)
            }
            Element::Sidebar(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Sidebar(e), filhos)
            }
            Element::DivBox(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::DivBox(e), filhos)
            }
            Element::GroupBox(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::GroupBox(e), filhos)
            }
            Element::Form(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Form(e), filhos)
            }
            Element::ScrollArea(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::ScrollArea(e), filhos)
            }
            Element::Splitter(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Splitter(e), filhos)
            }
            Element::SplitView(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::SplitView(e), filhos)
            }
            Element::Tabs(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Tabs(e), filhos)
            }
            Element::TabPage(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TabPage(e), filhos)
            }
            Element::Accordion(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Accordion(e), filhos)
            }
            Element::AccordionItem(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::AccordionItem(e), filhos)
            }
            Element::Dropdown(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Dropdown(e), filhos)
            }
            Element::Hamburger(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Hamburger(e), filhos)
            }
            Element::Dialog(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Dialog(e), filhos)
            }
            Element::Popup(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Popup(e), filhos)
            }
            Element::Select(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Select(e), filhos)
            }
            Element::List(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::List(e), filhos)
            }
            Element::ListItem(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::ListItem(e), filhos)
            }
            Element::TreeView(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TreeView(e), filhos)
            }
            Element::TreeItem(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TreeItem(e), filhos)
            }
            Element::Table(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Table(e), filhos)
            }
            Element::TableCaption(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableCaption(e), filhos)
            }
            Element::TableColumnGroup(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableColumnGroup(e), filhos)
            }
            Element::TableHead(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableHead(e), filhos)
            }
            Element::TableBody(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableBody(e), filhos)
            }
            Element::TableFoot(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableFoot(e), filhos)
            }
            Element::TableRow(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableRow(e), filhos)
            }
            Element::TableHeaderCell(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableHeaderCell(e), filhos)
            }
            Element::TableCell(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TableCell(e), filhos)
            }
            Element::MenuBar(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::MenuBar(e), filhos)
            }
            Element::Menu(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Menu(e), filhos)
            }
            Element::MenuItem(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::MenuItem(e), filhos)
            }
            Element::ContextMenu(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::ContextMenu(e), filhos)
            }
            Element::Toolbar(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Toolbar(e), filhos)
            }
            Element::StatusBar(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::StatusBar(e), filhos)
            }
            Element::StatusBarSlot(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::StatusBarSlot(e), filhos)
            }
            Element::Workspace(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Workspace(e), filhos)
            }
            Element::DockArea(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::DockArea(e), filhos)
            }
            Element::DockPanel(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::DockPanel(e), filhos)
            }
            Element::SpecialDock(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::SpecialDock(e), filhos)
            }
            Element::Canvas(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Canvas(e), filhos)
            }
            Element::Viewport(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Viewport(e), filhos)
            }
            Element::Timeline(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::Timeline(e), filhos)
            }
            Element::TimelineTrack(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::TimelineTrack(e), filhos)
            }
            Element::PropertyInspector(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::PropertyInspector(e), filhos)
            }
            Element::PropertyGrid(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::PropertyGrid(e), filhos)
            }
            Element::PropertyRow(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::PropertyRow(e), filhos)
            }
            Element::LayerList(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::LayerList(e), filhos)
            }
            Element::LayerItem(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::LayerItem(e), filhos)
            }
            Element::HistoryList(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::HistoryList(e), filhos)
            }
            Element::AssetBrowser(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::AssetBrowser(e), filhos)
            }
            Element::NodeEditor(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::NodeEditor(e), filhos)
            }
            Element::DropZone(mut e) => {
                let filhos = std::mem::take(&mut e.children);
                (Element::DropZone(e), filhos)
            }
            outro => (outro, Vec::new()),
        }
    }
}

// ============================================================================
// < Montagem >
// ============================================================================

impl Tree {
    /// Monta a árvore a partir do elemento raiz (normalmente o Window).
    /// Não valida nada: cada peça entra onde quem programa a colocou.
    pub fn montar(raiz: Element) -> Tree {
        let mut arvore = Tree::default();
        let id = arvore.adicionar(raiz, None, 0);
        arvore.root = Some(id);
        arvore
    }

    fn adicionar(&mut self, elemento: Element, pai: Option<NodeId>, profundidade: u32) -> NodeId {
        let (elemento, filhos) = elemento.separar();
        let id = NodeId(self.nodes.len());
        let chave = elemento.core().id.clone();

        self.nodes.push(TreeNode {
            node_id: id,
            parent: pai,
            children: Vec::new(),
            depth: profundidade,
            element: elemento,
        });
        self.order.push(id);
        if !chave.is_empty() {
            // id repetido: vale o primeiro
            self.by_id.entry(chave).or_insert(id);
        }

        for filho in filhos {
            let filho_id = self.adicionar(filho, Some(id), profundidade + 1);
            self.nodes[id.0].children.push(filho_id);
        }
        id
    }

    /// Acha um nó pelo id do elemento (`core.id`)
    pub fn achar(&self, id: &str) -> Option<&TreeNode> {
        self.by_id.get(id).map(|n| &self.nodes[n.0])
    }
}
