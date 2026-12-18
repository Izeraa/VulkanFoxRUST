//! Hamster — input: cliques, teclas, foco e estado de animações. Portado de Hamster_Input.c/h.
//!
//! Este módulo NÃO conhece Wayland nem Vulkan. Quem recebe os eventos do sistema (o módulo
//! Wayland) chama `dispatch_click` / `dispatch_key` depois do hit-test.
//!
//! No C, tudo ia ao `HwContext` por funções de acesso (hw_switch_screen, hw_stop...). Aqui o
//! que o input NÃO possui — trocar de screen, minimizar, fechar, mudar o modo da UI — fica
//! atrás do trait `InputHost`, que a janela implementa. Os logs também passam por
//! `InputHost::log`, para a janela decidir para onde vão (terminal, build.log, nada) e não
//! encher o syslog.
//!
//! Só o que o C realmente implementava foi portado. O cabeçalho do C declarava, mas nenhum
//! .c implementava: dispatch_event (capturing/bubbling), dispatch_pointer_button,
//! add/remove_event_listener, focus_element, is_focusable, animate*, stop_animation. Os
//! TIPOS dessas funções estão aqui (Event, EventListener, Animation...) para quando forem
//! escritas; `tick_animations` continua como no C: um espaço reservado que não faz nada.

use super::hamster_layers::{ActionResult, LayerState};
use super::hamster_types::{Element, GeneratedRole, Tag, UiState};

pub const MAX_EVENT_LISTENERS: usize = 256;
pub const MAX_ANIMATIONS: usize = 64;
pub const MAX_FOCUSABLE: usize = 256;

/// keysyms do XKB usados aqui
pub const KEY_TAB: u32 = 0xff09;
pub const KEY_ISO_LEFT_TAB: u32 = 0xfe20;
pub const KEY_ESCAPE: u32 = 0xff1b;

// ============================================================================
// < Eventos (tipos) >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    PointerEnter,
    PointerLeave,
    PointerMove,
    PointerButton,
    KeyDown,
    KeyUp,
    Focus,
    Blur,
    Change,
    Custom,
}

/// Fases de propagação (como no DOM)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventPhase {
    /// Da raiz até o alvo
    Capturing,
    /// No próprio alvo
    Target,
    /// Do alvo até a raiz
    Bubbling,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub kind: EventType,
    /// Elemento que originou o evento
    pub target_id: i32,
    /// Elemento sendo processado agora
    pub current_id: i32,
    pub phase: EventPhase,
    pub x: f32,
    pub y: f32,
    pub key: u32,
    pub button: u32,
    pub default_prevented: bool,
    pub propagation_stopped: bool,
}

/// Registro de um listener. `element_id` -1 = global (ou removido).
pub struct EventListener {
    pub kind: EventType,
    pub element_id: i32,
    /// true = fase de captura
    pub capture: bool,
    pub handler: Box<dyn FnMut(&Event)>,
}

// ============================================================================
// < Animações (tipos) >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimType {
    None,
    FadeIn,
    FadeOut,
    SlideLeft,
    SlideRight,
    SlideUp,
    SlideDown,
    ScaleIn,
    ScaleOut,
    ColorBlend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    InQuad,
    OutQuad,
    InOutQuad,
    InCubic,
    OutCubic,
    InOutCubic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animation {
    pub element_id: i32,
    pub kind: AnimType,
    pub easing: Easing,
    pub duration_ms: f32,
    pub elapsed_ms: f32,
    /// x, y, w, h  OU  r, g, b, a
    pub start_value: [f32; 4],
    pub end_value: [f32; 4],
    pub active: bool,
    pub looping: bool,
}

// ============================================================================
// < Estado do input >
// ============================================================================

/// Lista de elementos focáveis (reservada; o foco atual está em `UiState::focused_id`)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FocusManager {
    pub focusable_ids: Vec<i32>,
    pub focused_index: i32,
    /// Precisa recalcular a lista?
    pub dirty: bool,
}

#[derive(Default)]
pub struct InputState {
    pub listeners: Vec<EventListener>,
    pub focus: FocusManager,
    pub animations: Vec<Animation>,
}

// ============================================================================
// < O que o input pede à janela >
// ============================================================================

pub trait InputHost {
    /// Troca de screen (SPA). false se não foi possível.
    fn switch_screen(&mut self, numero: u32) -> bool;
    fn minimize_window(&mut self);
    fn toggle_maximize_window(&mut self);
    /// Fecha a aplicação
    fn stop(&mut self);
    fn go_to_home(&mut self);
    fn go_to_config(&mut self);
    /// ui_mode:auto
    fn auto_mode(&mut self);
    /// ui_mode:pc
    fn pc_mode(&mut self);
    /// ui_mode:cell
    fn cell_mode(&mut self);
    /// As camadas mudaram por um comando "layer:..." (a janela refaz a faixa/3D da UI)
    fn layers_changed(&mut self);
    /// O elemento focado declarou `requires_keyboard` no WolfStorm:
    /// a janela/plataforma decide como atender — teclado físico já
    /// presente, ou solicitar o teclado virtual quando ela oferece um.
    /// Padrão: nada (ainda sem integração de plataforma).
    fn request_keyboard(&mut self, _element_id: &str) {}
    /// Mensagem de depuração
    fn log(&mut self, _mensagem: &str) {}
}

/// Tudo o que o input lê e altera num despacho
pub struct InputContext<'a> {
    pub elements: &'a mut [Element],
    pub ui: &'a mut UiState,
    pub layers: &'a mut LayerState,
    pub input: &'a mut InputState,
    pub host: &'a mut dyn InputHost,
}

// ============================================================================
// < Listeners e animações >
// ============================================================================

impl InputState {
    /// Registra um listener e devolve o id (posição). None se a tabela estiver cheia.
    pub fn register_listener(&mut self, listener: EventListener) -> Option<usize> {
        if self.listeners.len() >= MAX_EVENT_LISTENERS {
            return None;
        }
        self.listeners.push(listener);
        Some(self.listeners.len() - 1)
    }

    /// Marca como removido (element_id = -1). O id continua ocupando a posição.
    pub fn unregister_listener(&mut self, id: usize) {
        if let Some(l) = self.listeners.get_mut(id) {
            l.element_id = -1;
        }
    }

    /// Guarda a animação e devolve o índice. None se a tabela estiver cheia.
    pub fn add_animation(&mut self, anim: Animation) -> Option<usize> {
        if self.animations.len() >= MAX_ANIMATIONS {
            return None;
        }
        self.animations.push(anim);
        Some(self.animations.len() - 1)
    }

    /// Como no C, ainda não faz nada (espaço reservado)
    pub fn tick_animations(&mut self, _delta_ms: f32) {}

    pub fn animation_count(&self) -> usize {
        self.animations.len()
    }
}

// ============================================================================
// < Foco >
// ============================================================================

impl InputContext<'_> {
    /// Tab: foca o próximo elemento (volta ao início)
    pub fn focus_next(&mut self) -> bool {
        let n = self.elements.len() as i32;
        if n == 0 {
            return false;
        }
        self.ui.focused_id = (self.ui.focused_id + 1) % n;
        self.note_focused_keyboard();
        true
    }

    /// Shift+Tab: foca o anterior. De "nenhum foco" (-1) vai para o último.
    pub fn focus_prev(&mut self) -> bool {
        let n = self.elements.len() as i32;
        if n == 0 {
            return false;
        }
        self.ui.focused_id = if self.ui.focused_id <= 0 {
            n - 1
        } else {
            self.ui.focused_id - 1
        };
        self.note_focused_keyboard();
        true
    }

    pub fn set_focus(&mut self, element_id: i32) {
        self.ui.focused_id = element_id;
        self.note_focused_keyboard();
    }

    /// Se o elemento focado declarou `requires_keyboard`, pede a
    /// entrada de teclado à janela/plataforma. Não é regra de aparelho:
    /// quem decide entre teclado físico e virtual é a plataforma.
    fn note_focused_keyboard(&mut self) {
        let focused = self.ui.focused_id;
        if focused < 0 {
            return;
        }
        if let Some(element) = self.elements.get(focused as usize) {
            if element.requires_keyboard {
                let id = element.id.clone();
                self.host.request_keyboard(&id);
                self.log(&format!("[input] {} requires_keyboard: entrada de teclado solicitada", id));
            }
        }
    }

    /// -1 se nenhum
    pub fn focus(&self) -> i32 {
        self.ui.focused_id
    }

    // ------------------------------------------------------------------------
    // Dropdown e sidebar
    // ------------------------------------------------------------------------

    pub fn toggle_dropdown(&mut self, element_id: i32) {
        self.ui.dropdown_open_id = if self.ui.dropdown_open_id == element_id {
            -1
        } else {
            element_id
        };
    }

    /// Abre/fecha um painel. Esquerda e direita mantêm estados independentes.
    pub fn toggle_sidebar(&mut self, element_id: i32) {
        let Some(target) = self.elements.get(element_id.max(0) as usize) else { return; };
        let direita = target.layout_block == super::hamster_types::LayoutBlock::Right
            || target.tag == Tag::SidebarRight
            || (target.tag != Tag::SidebarLeft && (target.side == "right" || target.dock.region == "right"));
        let aberta = if direita { &mut self.ui.sidebar_right_open_id } else { &mut self.ui.sidebar_left_open_id };
        *aberta = if *aberta == element_id { -1 } else { element_id };
        self.ui.sidebar_open_id = if *aberta >= 0 {
            element_id
        } else if direita {
            self.ui.sidebar_left_open_id
        } else {
            self.ui.sidebar_right_open_id
        };
        for (i, e) in self.elements.iter_mut().enumerate() {
            let dock_lateral = e.dock.enabled
                && (e.dock.region == "left" || e.dock.region == "right")
                && matches!(e.tag, Tag::DockArea | Tag::DockPanel | Tag::SpecialDock);
            if matches!(e.tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight) || dock_lateral {
                let e_direita = e.layout_block == super::hamster_types::LayoutBlock::Right || e.tag == Tag::SidebarRight
                    || (e.tag != Tag::SidebarLeft && (e.side == "right" || e.dock.region == "right"));
                e.open = i as i32 == if e_direita { self.ui.sidebar_right_open_id } else { self.ui.sidebar_left_open_id };
            }
        }
    }

    // ------------------------------------------------------------------------
    // Clique
    // ------------------------------------------------------------------------

    fn log(&mut self, mensagem: &str) {
        self.host.log(mensagem);
    }

    /// "screen:N" em onclick. true = o texto era uma ação de screen (válida ou não).
    fn screen_action(&mut self, acao: &str) -> bool {
        let Some(numero) = acao.strip_prefix("screen:") else {
            return false;
        };
        let texto = numero.trim_start();
        if texto.is_empty() || texto.starts_with('-') {
            self.log(&format!("[input] onclick screen inválido: '{}'", acao));
            return true;
        }
        match texto.parse::<u32>() {
            Err(_) => self.log(&format!("[input] onclick screen inválido: '{}'", acao)),
            Ok(n) => {
                if self.host.switch_screen(n) {
                    self.log(&format!("[input] onclick → screen {}", n));
                } else {
                    self.log(&format!("[input] não foi possível abrir a screen {}", n));
                }
            }
        }
        true
    }

    /// Clique no elemento `element_id` (o índice que o hit-test achou)
    pub fn dispatch_click(&mut self, element_id: i32) {
        let count = self.elements.len() as i32;
        if element_id < 0 || element_id >= count {
            return;
        }
        let idx = element_id as usize;
        let e = self.elements[idx].clone();

        // comandos de camada (layer:mode:3d, layer:toggle:157, ...) vindos de engine_action
        match self.layers.action(&e.engine_action) {
            ActionResult::Ok => {
                self.host.layers_changed();
                return;
            }
            ActionResult::Invalid => {
                self.log(&format!("[input] comando de camada inválido: '{}'", e.engine_action));
                return;
            }
            ActionResult::NotMine => {}
        }

        // a navegação declarada no onclick tem precedência sobre os ids reservados
        if self.screen_action(&e.on_pointer_button) {
            return;
        }

        // controles da janela inseridos automaticamente em toda screen
        if e.tag == Tag::WindowControl && e.auto_generated {
            match e.generated_role {
                GeneratedRole::WindowMinimize => self.host.minimize_window(),
                GeneratedRole::WindowMaximize => self.host.toggle_maximize_window(),
                GeneratedRole::WindowSettings => self.host.go_to_config(),
                GeneratedRole::WindowClose => self.host.stop(),
                _ => {}
            }
            return;
        }

        match e.engine_action.as_str() {
            "timeline:add_video" => {
                self.ui.timeline_video_added = true;
                return;
            }
            "timeline:add_audio" => {
                self.ui.timeline_audio_added = true;
                return;
            }
            "timeline:record" | "timeline:cut" => {
                self.log(&format!(
                    "[input] ação visual da timeline: {} (backend não conectado)",
                    e.engine_action
                ));
                return;
            }
            "ui_mode:auto" => {
                self.host.auto_mode();
                return;
            }
            "ui_mode:pc" => {
                self.host.pc_mode();
                return;
            }
            "ui_mode:cell" => {
                self.host.cell_mode();
                return;
            }
            _ => {}
        }

        // triggers emitidos pela DSL e triggers móveis automáticos
        if matches!(e.tag, Tag::HamburgerButton | Tag::HamburgerLeft | Tag::HamburgerRight) {
            let explicit_side = match e.tag {
                Tag::HamburgerLeft => Some(false),
                Tag::HamburgerRight => Some(true),
                _ if e.layout_block == super::hamster_types::LayoutBlock::Left => Some(false),
                _ if e.layout_block == super::hamster_types::LayoutBlock::Right => Some(true),
                _ => None,
            };
            let target = if e.target_sidebar.is_empty() {
                self.elements.iter().position(|x| {
                    let side_match = explicit_side.map_or(false, |right| {
                        (x.layout_block == super::hamster_types::LayoutBlock::Right || x.tag == Tag::SidebarRight || (x.tag == Tag::Sidebar && (x.side == "right" || x.dock.region == "right"))) == right
                    });
                    side_match && (matches!(x.tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight)
                        || (x.dock.enabled && matches!(x.tag, Tag::DockArea | Tag::DockPanel | Tag::SpecialDock)))
                })
            } else {
                self.elements.iter().position(|x| x.id == e.target_sidebar)
            };
            if let Some(i) = target {
                self.toggle_sidebar(i as i32);
                return;
            }
        }
        if e.tag == Tag::DropdownButton && !e.trigger_id.is_empty() {
            if let Some(i) = self.elements.iter().position(|x| x.id == e.trigger_id) {
                self.toggle_dropdown(i as i32);
                self.elements[i].open = self.ui.dropdown_open_id == i as i32;
                return;
            }
        }
        if e.tag == Tag::DropdownButton {
            if let Some(i) = self
                .elements
                .iter()
                .position(|x| x.tag == Tag::Dropdown && x.trigger_id == e.id)
            {
                self.toggle_dropdown(i as i32);
                self.elements[i].open = self.ui.dropdown_open_id == i as i32;
                return;
            }
        }

        // Balloon/Hover/Dropdown: no celular, o toque abre e fecha o elemento adaptado.
        if e.has_adaptation(super::hamster_types::AdaptationProperty::BalloonAdaptation)
            || e.has_adaptation(super::hamster_types::AdaptationProperty::HoverAdaptation)
            || e.has_adaptation(super::hamster_types::AdaptationProperty::DropdownDownAdaptation)
            || e.has_adaptation(super::hamster_types::AdaptationProperty::DropdownUpAdaptation)
            || e.has_adaptation(super::hamster_types::AdaptationProperty::DropdownLeftAdaptation)
            || e.has_adaptation(super::hamster_types::AdaptationProperty::DropdownRightAdaptation)
        {
            self.elements[idx].open = !self.elements[idx].open;
            self.ui.focused_id = element_id;
            self.note_focused_keyboard();
            return;
        }

        // botões de navegação reservados
        match e.id.as_str() {
            "btn_home" => {
                self.host.go_to_home();
                self.log("[input] Home");
                return;
            }
            "btn_config" => {
                self.host.go_to_config();
                self.log("[input] Config");
                return;
            }
            "btn_close" => {
                self.host.stop();
                self.log("[input] Close");
                return;
            }
            _ => {}
        }

        // clique comum: dá o foco
        self.ui.focused_id = element_id;
        self.log(&format!("[input] click no elemento {} ({})", element_id, e.id));
        self.note_focused_keyboard();
    }

    // ------------------------------------------------------------------------
    // Teclado e ponteiro
    // ------------------------------------------------------------------------

    /// Tab / Shift+Tab / Esc (fecha a aplicação)
    pub fn dispatch_key(&mut self, keysym: u32) {
        match keysym {
            KEY_TAB => {
                self.focus_next();
            }
            KEY_ISO_LEFT_TAB => {
                self.focus_prev();
            }
            KEY_ESCAPE => {
                self.host.stop();
                self.log("[input] ESC → fechando app");
            }
            outra => {
                let focused = self.ui.focused_id;
                let target = if focused >= 0 {
                    self.elements
                        .get(focused as usize)
                        .filter(|element| element.requires_keyboard)
                        .map(|element| element.id.clone())
                } else {
                    None
                };
                match target {
                    Some(id) => self.log(&format!(
                        "[input] tecla 0x{:x} -> {} (requires_keyboard)",
                        outra, id
                    )),
                    None => self.log(&format!("[input] tecla 0x{:x}", outra)),
                }
            }
        }
    }

    /// Movimento do ponteiro. Como no C, ainda não faz nada (o hover precisa do hit-test).
    pub fn dispatch_pointer_move(&mut self, _x: f32, _y: f32) {}
}

#[cfg(test)]
mod testes {
    use super::*;

    #[derive(Default)]
    struct Anfitriao {
        telas: Vec<u32>,
        tela_ok: bool,
        chamadas: Vec<&'static str>,
        teclados: Vec<String>,
        logs: Vec<String>,
    }

    impl InputHost for Anfitriao {
        fn switch_screen(&mut self, numero: u32) -> bool {
            self.telas.push(numero);
            self.tela_ok
        }
        fn minimize_window(&mut self) {
            self.chamadas.push("minimizar");
        }
        fn toggle_maximize_window(&mut self) {
            self.chamadas.push("maximizar");
        }
        fn stop(&mut self) {
            self.chamadas.push("parar");
        }
        fn go_to_home(&mut self) {
            self.chamadas.push("home");
        }
        fn go_to_config(&mut self) {
            self.chamadas.push("config");
        }
        fn auto_mode(&mut self) {
            self.chamadas.push("auto");
        }
        fn pc_mode(&mut self) {
            self.chamadas.push("pc");
        }
        fn cell_mode(&mut self) {
            self.chamadas.push("cell");
        }
        fn layers_changed(&mut self) {
            self.chamadas.push("camadas");
        }
        fn request_keyboard(&mut self, element_id: &str) {
            self.teclados.push(element_id.to_string());
        }
        fn log(&mut self, m: &str) {
            self.logs.push(m.to_string());
        }
    }

    struct Cenario {
        elementos: Vec<Element>,
        ui: UiState,
        camadas: LayerState,
        input: InputState,
        host: Anfitriao,
    }

    impl Cenario {
        fn novo(elementos: Vec<Element>) -> Cenario {
            Cenario {
                elementos,
                ui: UiState::default(),
                camadas: LayerState::default(),
                input: InputState::default(),
                host: Anfitriao { tela_ok: true, ..Anfitriao::default() },
            }
        }
        fn ctx(&mut self) -> InputContext<'_> {
            InputContext {
                elements: &mut self.elementos,
                ui: &mut self.ui,
                layers: &mut self.camadas,
                input: &mut self.input,
                host: &mut self.host,
            }
        }
    }

    fn el(id: &str, tag: Tag) -> Element {
        Element { id: id.to_string(), tag, ..Element::default() }
    }

    #[test]
    fn foco_com_tab_da_a_volta_e_shift_tab_de_nenhum_vai_ao_ultimo() {
        let mut c = Cenario::novo(vec![el("a", Tag::Button), el("b", Tag::Button), el("c", Tag::Button)]);
        assert_eq!(c.ctx().focus(), -1);
        c.ctx().dispatch_key(KEY_ISO_LEFT_TAB);
        assert_eq!(c.ctx().focus(), 2); // de "nenhum" vai para o último
        c.ctx().dispatch_key(KEY_TAB);
        assert_eq!(c.ctx().focus(), 0); // dá a volta
        c.ctx().dispatch_key(KEY_TAB);
        c.ctx().dispatch_key(KEY_TAB);
        assert_eq!(c.ctx().focus(), 2);
        c.ctx().dispatch_key(KEY_ISO_LEFT_TAB);
        assert_eq!(c.ctx().focus(), 1);
        c.ctx().set_focus(0);
        c.ctx().dispatch_key(KEY_ISO_LEFT_TAB);
        assert_eq!(c.ctx().focus(), 2);

        let mut vazio = Cenario::novo(vec![]);
        assert!(!vazio.ctx().focus_next() && !vazio.ctx().focus_prev());
    }

    #[test]
    fn requires_keyboard_pede_teclado_ao_focar_e_recebe_a_tecla() {
        let mut campo = el("search", Tag::Button);
        campo.requires_keyboard = true;
        let mut c = Cenario::novo(vec![campo, el("plain", Tag::Button)]);

        c.ctx().dispatch_click(0);
        assert_eq!(c.host.teclados, vec!["search"]);
        c.ctx().dispatch_key(0x61);
        assert!(c.host.logs.last().unwrap().contains("search"), "{:?}", c.host.logs);

        // elemento sem a declaração não pede teclado
        c.ctx().dispatch_click(1);
        assert_eq!(c.host.teclados.len(), 1);

        // Tab de volta ao campo pede de novo
        c.ctx().dispatch_key(KEY_TAB);
        assert_eq!(c.ui.focused_id, 0);
        assert_eq!(c.host.teclados.len(), 2);
    }

    #[test]
    fn esc_fecha_e_outra_tecla_so_registra() {
        let mut c = Cenario::novo(vec![el("a", Tag::Button)]);
        c.ctx().dispatch_key(KEY_ESCAPE);
        assert_eq!(c.host.chamadas, vec!["parar"]);
        c.ctx().dispatch_key(0x61);
        assert!(c.host.logs.last().unwrap().contains("0x61"));
        assert_eq!(c.host.chamadas.len(), 1);
    }

    #[test]
    fn clique_comum_da_foco_e_indice_ruim_e_ignorado() {
        let mut c = Cenario::novo(vec![el("a", Tag::Button), el("b", Tag::Button)]);
        c.ctx().dispatch_click(1);
        assert_eq!(c.ui.focused_id, 1);
        c.ctx().dispatch_click(-1);
        c.ctx().dispatch_click(2);
        assert_eq!(c.ui.focused_id, 1);
    }

    #[test]
    fn comando_de_camada_valido_e_invalido() {
        let mut botao = el("alterna", Tag::Button);
        botao.engine_action = "layer:toggle:157".to_string();
        let mut ruim = el("ruim", Tag::Button);
        ruim.engine_action = "layer:bobagem".to_string();
        let mut c = Cenario::novo(vec![botao, ruim]);

        c.ctx().dispatch_click(0);
        assert!(!c.camadas.visible[157]);
        assert_eq!(c.host.chamadas, vec!["camadas"]);
        assert_eq!(c.ui.focused_id, -1); // não passa para o clique comum

        c.ctx().dispatch_click(1);
        assert_eq!(c.host.chamadas.len(), 1);
        assert!(c.host.logs.last().unwrap().contains("comando de camada inválido"));
    }

    #[test]
    fn navegacao_de_screen_no_onclick() {
        let mut ok = el("ir", Tag::Button);
        ok.on_pointer_button = "screen:3".to_string();
        let mut negativa = el("neg", Tag::Button);
        negativa.on_pointer_button = "screen:-1".to_string();
        let mut texto = el("txt", Tag::Button);
        texto.on_pointer_button = "screen:abc".to_string();
        let mut enorme = el("enorme", Tag::Button);
        enorme.on_pointer_button = "screen:99999999999".to_string();
        let mut vazia = el("vazia", Tag::Button);
        vazia.on_pointer_button = "screen:".to_string();
        let mut c = Cenario::novo(vec![ok, negativa, texto, enorme, vazia]);

        c.ctx().dispatch_click(0);
        assert_eq!(c.host.telas, vec![3]);
        for i in 1..5 {
            c.ctx().dispatch_click(i);
        }
        assert_eq!(c.host.telas, vec![3]); // os inválidos não trocam de screen
        assert_eq!(c.ui.focused_id, -1); // e também não viram clique comum

        c.host.tela_ok = false;
        c.ctx().dispatch_click(0);
        assert!(c.host.logs.last().unwrap().contains("não foi possível abrir a screen 3"));
    }

    #[test]
    fn controles_automaticos_da_janela() {
        let mut min = el("min", Tag::WindowControl);
        min.auto_generated = true;
        min.generated_role = GeneratedRole::WindowMinimize;
        let mut max = min.clone();
        max.generated_role = GeneratedRole::WindowMaximize;
        let mut fecha = min.clone();
        fecha.generated_role = GeneratedRole::WindowClose;
        let mut manual = el("manual", Tag::WindowControl); // não automático: clique comum
        manual.generated_role = GeneratedRole::WindowClose;
        let mut c = Cenario::novo(vec![min, max, fecha, manual]);
        for i in 0..3 {
            c.ctx().dispatch_click(i);
        }
        assert_eq!(c.host.chamadas, vec!["minimizar", "maximizar", "parar"]);
        c.ctx().dispatch_click(3);
        assert_eq!(c.host.chamadas.len(), 3);
        assert_eq!(c.ui.focused_id, 3);
    }

    #[test]
    fn acoes_de_timeline_e_de_modo() {
        let acao = |id: &str, a: &str| {
            let mut e = el(id, Tag::Button);
            e.engine_action = a.to_string();
            e
        };
        let mut c = Cenario::novo(vec![
            acao("v", "timeline:add_video"),
            acao("a", "timeline:add_audio"),
            acao("r", "timeline:record"),
            acao("auto", "ui_mode:auto"),
            acao("pc", "ui_mode:pc"),
            acao("cell", "ui_mode:cell"),
        ]);
        c.ctx().dispatch_click(0);
        assert!(c.ui.timeline_video_added && !c.ui.timeline_audio_added);
        c.ctx().dispatch_click(1);
        assert!(c.ui.timeline_audio_added);
        c.ctx().dispatch_click(2);
        assert!(c.host.logs.last().unwrap().contains("timeline:record"));
        for i in 3..6 {
            c.ctx().dispatch_click(i);
        }
        assert_eq!(c.host.chamadas, vec!["auto", "pc", "cell"]);
    }

    #[test]
    fn hamburger_abre_e_fecha_a_sidebar_alvo() {
        let mut hamb = el("hamb", Tag::HamburgerButton);
        hamb.target_sidebar = "menu".to_string();
        let lateral = el("menu", Tag::Sidebar);
        let outra = el("outra", Tag::Sidebar);
        let mut dock = el("painel", Tag::DockPanel);
        dock.dock.enabled = true;
        dock.dock.region = "left".to_string();
        dock.open = true;
        let mut c = Cenario::novo(vec![hamb, lateral, outra, dock]);

        c.ctx().dispatch_click(0);
        assert_eq!(c.ui.sidebar_open_id, 1);
        assert!(c.elementos[1].open && !c.elementos[2].open && !c.elementos[3].open);
        c.ctx().dispatch_click(0);
        assert_eq!(c.ui.sidebar_open_id, -1);
        assert!(!c.elementos[1].open);
    }

    #[test]
    fn botao_de_dropdown_pelos_dois_caminhos() {
        // 1) o botão aponta para o dropdown por trigger_id
        let mut botao = el("abre", Tag::DropdownButton);
        botao.trigger_id = "lista".to_string();
        let lista = el("lista", Tag::Dropdown);
        let mut c = Cenario::novo(vec![botao, lista]);
        c.ctx().dispatch_click(0);
        assert_eq!(c.ui.dropdown_open_id, 1);
        assert!(c.elementos[1].open);
        c.ctx().dispatch_click(0);
        assert_eq!(c.ui.dropdown_open_id, -1);
        assert!(!c.elementos[1].open);

        // 2) o dropdown aponta para o botão pelo trigger_id dele
        let botao = el("gatilho", Tag::DropdownButton);
        let mut lista = el("outra_lista", Tag::Dropdown);
        lista.trigger_id = "gatilho".to_string();
        let mut c = Cenario::novo(vec![botao, lista]);
        c.ctx().dispatch_click(0);
        assert_eq!(c.ui.dropdown_open_id, 1);
        assert!(c.elementos[1].open);
    }

    #[test]
    fn botoes_reservados() {
        let mut c = Cenario::novo(vec![
            el("btn_home", Tag::Button),
            el("btn_config", Tag::Button),
            el("btn_close", Tag::Button),
        ]);
        for i in 0..3 {
            c.ctx().dispatch_click(i);
        }
        assert_eq!(c.host.chamadas, vec!["home", "config", "parar"]);
    }

    #[test]
    fn listeners_e_animacoes_tem_limite() {
        let mut estado = InputState::default();
        for i in 0..MAX_EVENT_LISTENERS {
            let l = EventListener {
                kind: EventType::Custom,
                element_id: 0,
                capture: false,
                handler: Box::new(|_: &Event| {}),
            };
            assert_eq!(estado.register_listener(l), Some(i));
        }
        let extra = EventListener { kind: EventType::Custom, element_id: 0, capture: false, handler: Box::new(|_: &Event| {}) };
        assert_eq!(estado.register_listener(extra), None);
        estado.unregister_listener(5);
        assert_eq!(estado.listeners[5].element_id, -1);
        estado.unregister_listener(9999); // fora da faixa: ignorado

        let anim = Animation {
            element_id: 0,
            kind: AnimType::FadeIn,
            easing: Easing::Linear,
            duration_ms: 100.0,
            elapsed_ms: 0.0,
            start_value: [0.0; 4],
            end_value: [1.0; 4],
            active: true,
            looping: false,
        };
        for i in 0..MAX_ANIMATIONS {
            assert_eq!(estado.add_animation(anim), Some(i));
        }
        assert_eq!(estado.add_animation(anim), None);
        assert_eq!(estado.animation_count(), MAX_ANIMATIONS);
        estado.tick_animations(16.0); // espaço reservado
        assert_eq!(estado.animation_count(), MAX_ANIMATIONS);
    }
}
