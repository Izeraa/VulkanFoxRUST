//! Hamster — sistema de camadas em tempo de execução. Portado de Hamster_Layers.h.
//!
//! Espelha a tabela de 210 camadas do WolfStorm (WolfStormLayers.rs) dentro da engine e deixa
//! o programa em execução MUDAR as camadas, sem recompilar nem reiniciar.
//!
//! Faixas (210 camadas): 1..=150 3D | 151..=200 2D (bandas semânticas) | 201 1D (MiniApp) |
//! 202..=210 9L (LightApps).
//!
//! Modos: 2D 151..=200 | 3D 1..=150 | 3DMAX 1..=200 (3D + 2D; = 200L / Edit3D) | 1D 201 |
//! 9L 202..=210 | Custom (faixa livre, `set_range`).
//!
//! Em execução dá para: trocar o modo/faixa, mostrar/esconder/alternar uma camada, travar
//! (não recebe input), solo (só uma camada aparece), renomear e mover um elemento de camada.
//!
//! Comandos de texto (cabem em `engine_action`, máx. 31 caracteres):
//!   layer:mode:2d|3d|3dmax|1d|9l    layer:range:MIN:MAX
//!   layer:show:N  layer:hide:N  layer:toggle:N
//!   layer:lock:N  layer:unlock:N
//!   layer:solo:N  layer:solo:off    layer:reset
//!
//! Ordem de desenho: número MAIOR desenha POR CIMA.
//! Não usa Vulkan nem Wayland.

use std::fs;
use std::io;
use std::path::Path;

// ============================================================================
// < Constantes >
// ============================================================================

pub const LAYER_MIN: i32 = 1;
pub const LAYER_MAX: i32 = 210;
pub const LAYER_3D_MIN: i32 = LAYER_MIN;
pub const LAYER_3D_MAX: i32 = 150;
pub const LAYER_2D_MIN: i32 = 151;
pub const LAYER_2D_MAX: i32 = 200;
pub const LAYER_1D: i32 = 201;
pub const LAYER_LIGHT_MIN: i32 = 202;

/// Tamanho máximo de um nome de camada, em bytes (o C usa 24 contando o '\0')
pub const NAME_MAX_BYTES: usize = 23;
/// Tamanho máximo de um comando de texto (HW_MAX_ACTION - 1)
pub const ACTION_MAX: usize = 31;

/// Camadas com nome fixo no 2D
pub const L2D_SHADOW: i32 = 151;
pub const L2D_CHROME: i32 = 152;
pub const L2D_STRUCT: i32 = 153;
pub const L2D_STRUCT_TOP: i32 = 154;
pub const L2D_SIDEBAR: i32 = 156;
pub const L2D_ELEMENT: i32 = 157;
pub const L2D_BOX: i32 = 158;
pub const L2D_CONTENT: i32 = 159;
pub const L2D_TRIGGER: i32 = 166;
pub const L2D_POPOVER: i32 = 167;
pub const L2D_OVERLAY: i32 = 173;
pub const L2D_BACKDROP: i32 = 174;
pub const L2D_MODAL: i32 = 175;
pub const L2D_TEXT: i32 = 183;
pub const L2D_TEXT_POPOVER: i32 = 184;
pub const L2D_TEXT_OVERLAY: i32 = 185;
pub const L2D_TEXT_MODAL: i32 = 186;
pub const L2D_TOOLTIP: i32 = 191;
pub const L2D_TOAST: i32 = 192;
pub const L2D_DEBUG: i32 = 200;

// ============================================================================
// < Tipos >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind {
    Invalid,
    ThreeD,
    TwoD,
    OneD,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerMode {
    TwoD,
    ThreeD,
    /// 3D + 2D juntos (200L / Edit3D)
    ThreeDMax,
    OneD,
    NineL,
    /// Faixa livre (`set_range`)
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionResult {
    /// Não começa com "layer:": outro módulo trata
    NotMine,
    Ok,
    /// Começa com "layer:", mas é inválido
    Invalid,
}

/// Estado das camadas. O índice dos vetores é o número da camada (0 não é usado).
#[derive(Debug, Clone, PartialEq)]
pub struct LayerState {
    pub mode: LayerMode,
    /// Faixa ativa
    pub min: u32,
    pub max: u32,
    pub visible: [bool; 211],
    pub locked: [bool; 211],
    /// 0 = sem solo
    pub solo: u32,
    /// "" = nome padrão
    pub name: Vec<String>,
    /// +1 a cada mudança
    pub revision: u32,
}

/// O que o ciclo de camadas precisa de um elemento da engine (subconjunto do HwElement)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ElementLayer {
    pub layer: i32,
    pub element_index: i32,
    pub sort_key: u64,
}

// ============================================================================
// < Consultas estáticas (não dependem do estado) >
// ============================================================================

pub fn is_valid(n: i32) -> bool {
    (LAYER_MIN..=LAYER_MAX).contains(&n)
}

pub fn kind(n: i32) -> LayerKind {
    if !is_valid(n) {
        LayerKind::Invalid
    } else if n <= LAYER_3D_MAX {
        LayerKind::ThreeD
    } else if n <= LAYER_2D_MAX {
        LayerKind::TwoD
    } else if n == LAYER_1D {
        LayerKind::OneD
    } else {
        LayerKind::Light
    }
}

pub fn kind_name(k: LayerKind) -> &'static str {
    match k {
        LayerKind::ThreeD => "3D",
        LayerKind::TwoD => "2D",
        LayerKind::OneD => "1D",
        LayerKind::Light => "9L",
        LayerKind::Invalid => "inválida",
    }
}

/// Banda semântica (ex.: 157 → "ELEMENT"); None se não houver. Igual ao WolfStormLayers.rs.
pub fn band(n: i32) -> Option<&'static str> {
    Some(match n {
        L2D_SHADOW => "SHADOW",
        L2D_CHROME => "CHROME",
        L2D_STRUCT => "STRUCT",
        L2D_STRUCT_TOP => "STRUCT_TOP",
        L2D_SIDEBAR => "SIDEBAR",
        L2D_ELEMENT => "ELEMENT",
        L2D_BOX => "BOX",
        L2D_CONTENT => "CONTENT",
        L2D_TRIGGER => "TRIGGER",
        L2D_POPOVER => "POPOVER",
        L2D_OVERLAY => "OVERLAY",
        L2D_BACKDROP => "BACKDROP",
        L2D_MODAL => "MODAL",
        L2D_TEXT => "TEXT",
        L2D_TEXT_POPOVER => "TEXT_POPOVER",
        L2D_TEXT_OVERLAY => "TEXT_OVERLAY",
        L2D_TEXT_MODAL => "TEXT_MODAL",
        L2D_TOOLTIP => "TOOLTIP",
        L2D_TOAST => "TOAST",
        L2D_DEBUG => "DEBUG",
        LAYER_1D => "MINIAPP",
        LAYER_LIGHT_MIN => "LIGHTAPP_BASE",
        _ => return None,
    })
}

/// Chave de ordenação: a camada manda, depois o índice do elemento (estável)
pub fn sort_key(layer: i32, element_index: i32) -> u64 {
    (((layer & 0xFF) as u64) << 40) | ((element_index as u64) << 8)
}

pub fn mode_name(m: LayerMode) -> &'static str {
    match m {
        LayerMode::TwoD => "2d",
        LayerMode::ThreeD => "3d",
        LayerMode::ThreeDMax => "3dmax",
        LayerMode::OneD => "1d",
        LayerMode::NineL => "9l",
        LayerMode::Custom => "custom",
    }
}

pub fn mode_from_name(s: &str) -> Option<LayerMode> {
    const TODOS: [LayerMode; 6] = [
        LayerMode::TwoD,
        LayerMode::ThreeD,
        LayerMode::ThreeDMax,
        LayerMode::OneD,
        LayerMode::NineL,
        LayerMode::Custom,
    ];
    TODOS.iter().copied().find(|m| mode_name(*m) == s)
}

/// Linha de ativação gravada pelo build no mode.conf (`activation_call=`) → modo.
/// Aceita "2D_Activate()", "3D_Activate", "200L_Activate()", "3Dmax()", "1D_Activate()",
/// "9L_Activate()"; ignora maiúsculas, espaços e o "()" final.
pub fn mode_from_activation(chamada: &str) -> Option<LayerMode> {
    let chamada = chamada.trim_start_matches(|c| c == ' ' || c == '\t');
    let mut nome = String::new();
    for c in chamada.chars() {
        if matches!(c, '(' | ' ' | '\t' | '\r' | '\n') {
            break;
        }
        if nome.len() + 1 >= 40 {
            return None; // longa demais: não é nossa
        }
        nome.push(c.to_ascii_lowercase());
    }
    match nome.as_str() {
        "2d_activate" => Some(LayerMode::TwoD),
        "3d_activate" => Some(LayerMode::ThreeD),
        "200l_activate" | "3dmax" => Some(LayerMode::ThreeDMax),
        "1d_activate" => Some(LayerMode::OneD),
        "9l_activate" => Some(LayerMode::NineL),
        _ => None,
    }
}

/// Faixa de cada modo. Custom devolve None (a faixa é livre).
pub fn mode_range(m: LayerMode) -> Option<(u32, u32)> {
    let (a, b) = match m {
        LayerMode::TwoD => (LAYER_2D_MIN, LAYER_2D_MAX),
        LayerMode::ThreeD => (LAYER_3D_MIN, LAYER_3D_MAX),
        LayerMode::ThreeDMax => (LAYER_MIN, LAYER_2D_MAX),
        LayerMode::OneD => (LAYER_1D, LAYER_1D),
        LayerMode::NineL => (LAYER_LIGHT_MIN, LAYER_MAX),
        LayerMode::Custom => return None,
    };
    Some((a as u32, b as u32))
}

fn ler_numero(s: &str) -> Option<u32> {
    if s.is_empty() || s.len() > 4 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

// ============================================================================
// < Estado >
// ============================================================================

impl Default for LayerState {
    fn default() -> Self {
        LayerState::new(LayerMode::TwoD)
    }
}

impl LayerState {
    /// Tudo visível, nada travado, sem solo, nomes padrão; aplica o modo.
    /// Custom não tem faixa própria: usa 3DMAX.
    pub fn new(mode: LayerMode) -> LayerState {
        let (modo, (a, b)) = match mode_range(mode) {
            Some(faixa) => (mode, faixa),
            None => (
                LayerMode::ThreeDMax,
                mode_range(LayerMode::ThreeDMax).unwrap_or((1, 200)),
            ),
        };
        let mut visible = [true; 211];
        visible[0] = true;
        LayerState {
            mode: modo,
            min: a,
            max: b,
            visible,
            locked: [false; 211],
            solo: 0,
            name: vec![String::new(); 211],
            revision: 1,
        }
    }

    /// Volta visibilidade, travas, solo e nomes ao padrão; mantém o modo/faixa atuais
    pub fn reset(&mut self) {
        let (m, a, b, rev) = (self.mode, self.min, self.max, self.revision);
        *self = LayerState::new(if m == LayerMode::Custom {
            LayerMode::ThreeDMax
        } else {
            m
        });
        if m == LayerMode::Custom {
            self.mode = LayerMode::Custom;
            self.min = a;
            self.max = b;
        }
        self.revision = rev.wrapping_add(1);
    }

    fn mudou(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    // ------------------------------------------------------------------------
    // Mudanças em execução (devolvem false se o argumento for inválido)
    // ------------------------------------------------------------------------

    pub fn set_mode(&mut self, mode: LayerMode) -> bool {
        let Some((a, b)) = mode_range(mode) else {
            return false;
        };
        self.mode = mode;
        self.min = a;
        self.max = b;
        self.solo = 0;
        self.mudou();
        true
    }

    pub fn set_range(&mut self, mn: u32, mx: u32) -> bool {
        if mn < LAYER_MIN as u32 || mx > LAYER_MAX as u32 || mn > mx {
            return false;
        }
        self.mode = LayerMode::Custom;
        self.min = mn;
        self.max = mx;
        self.mudou();
        true
    }

    /// Importa uma faixa vinda de fora (ex.: layer_min/layer_max de um mode.conf antigo) e
    /// descobre o modo: se a faixa for igual à de 2D, 3D, 3DMAX, 1D ou 9L usa esse modo;
    /// senão Custom.
    pub fn import_range(&mut self, mn: u32, mx: u32) -> bool {
        if mn < LAYER_MIN as u32 || mx > LAYER_MAX as u32 || mn > mx {
            return false;
        }
        const MODOS: [LayerMode; 5] = [
            LayerMode::TwoD,
            LayerMode::ThreeD,
            LayerMode::ThreeDMax,
            LayerMode::OneD,
            LayerMode::NineL,
        ];
        self.mode = MODOS
            .iter()
            .copied()
            .find(|m| mode_range(*m) == Some((mn, mx)))
            .unwrap_or(LayerMode::Custom);
        self.min = mn;
        self.max = mx;
        self.mudou();
        true
    }

    pub fn set_visible(&mut self, n: i32, v: bool) -> bool {
        if !is_valid(n) {
            return false;
        }
        self.visible[n as usize] = v;
        self.mudou();
        true
    }

    pub fn toggle(&mut self, n: i32) -> bool {
        if !is_valid(n) {
            return false;
        }
        let atual = self.visible[n as usize];
        self.set_visible(n, !atual)
    }

    pub fn set_locked(&mut self, n: i32, v: bool) -> bool {
        if !is_valid(n) {
            return false;
        }
        self.locked[n as usize] = v;
        self.mudou();
        true
    }

    /// n = 0 desliga o solo
    pub fn set_solo(&mut self, n: i32) -> bool {
        if n != 0 && !is_valid(n) {
            return false;
        }
        self.solo = n as u32;
        self.mudou();
        true
    }

    /// Renomeia. None ou "" volta ao padrão. Rejeita caracteres de controle.
    /// Nomes longos são cortados sem quebrar um caractere UTF-8 no meio.
    pub fn set_name(&mut self, n: i32, nome: Option<&str>) -> bool {
        if !is_valid(n) {
            return false;
        }
        let nome = nome.unwrap_or("");
        if nome.bytes().any(|b| b < 0x20 || b == 0x7F) {
            return false;
        }
        let mut len = nome.len().min(NAME_MAX_BYTES);
        while !nome.is_char_boundary(len) {
            len -= 1;
        }
        self.name[n as usize] = nome[..len].to_string();
        self.mudou();
        true
    }

    // ------------------------------------------------------------------------
    // Perguntas que o renderizador e o input fazem
    // ------------------------------------------------------------------------

    pub fn in_range(&self, n: i32) -> bool {
        is_valid(n) && (n as u32) >= self.min && (n as u32) <= self.max
    }

    /// A camada n é DESENHADA agora? (faixa + visível + solo)
    pub fn is_drawn(&self, n: i32) -> bool {
        if !self.in_range(n) || !self.visible[n as usize] {
            return false;
        }
        self.solo == 0 || self.solo == n as u32
    }

    /// A camada n recebe input? (desenhada e não travada)
    pub fn accepts_input(&self, n: i32) -> bool {
        self.is_drawn(n) && !self.locked[n as usize]
    }

    /// Precisa do modo 3D da engine ligado? (a faixa inclui camadas 1..=150)
    pub fn needs_3d(&self) -> bool {
        self.min <= LAYER_3D_MAX as u32
    }

    /// Nome atual ("layer_157" se não houver nome próprio)
    pub fn name_of(&self, n: i32) -> String {
        if !is_valid(n) {
            return "layer_invalida".to_string();
        }
        let nome = &self.name[n as usize];
        if nome.is_empty() {
            format!("layer_{}", n)
        } else {
            nome.clone()
        }
    }

    /// Faixa ativa e se o 3D deve ficar ligado: (min, max, ativa_3d).
    /// Quem chama copia min/max para o estado da UI (active_layer_min/active_layer_max).
    pub fn apply_ui(&self) -> (u32, u32, bool) {
        (self.min, self.max, self.needs_3d())
    }

    // ------------------------------------------------------------------------
    // Comandos de texto (engine_action, console, FoxHat)
    // ------------------------------------------------------------------------

    pub fn action(&mut self, texto: &str) -> ActionResult {
        let Some(p) = texto.strip_prefix("layer:") else {
            return ActionResult::NotMine;
        };
        if texto.len() > ACTION_MAX {
            return ActionResult::Invalid;
        }

        let ok = if p == "reset" {
            self.reset();
            true
        } else if let Some(m) = p.strip_prefix("mode:") {
            match mode_from_name(m) {
                Some(modo) if modo != LayerMode::Custom => self.set_mode(modo),
                _ => false,
            }
        } else if let Some(r) = p.strip_prefix("range:") {
            match r.split_once(':') {
                Some((a, b)) if a.len() < 16 => match (ler_numero(a), ler_numero(b)) {
                    (Some(a), Some(b)) => self.set_range(a, b),
                    _ => false,
                },
                _ => false,
            }
        } else if let Some(v) = p.strip_prefix("show:") {
            ler_numero(v).map_or(false, |a| self.set_visible(a as i32, true))
        } else if let Some(v) = p.strip_prefix("hide:") {
            ler_numero(v).map_or(false, |a| self.set_visible(a as i32, false))
        } else if let Some(v) = p.strip_prefix("toggle:") {
            ler_numero(v).map_or(false, |a| self.toggle(a as i32))
        } else if let Some(v) = p.strip_prefix("lock:") {
            ler_numero(v).map_or(false, |a| self.set_locked(a as i32, true))
        } else if let Some(v) = p.strip_prefix("unlock:") {
            ler_numero(v).map_or(false, |a| self.set_locked(a as i32, false))
        } else if p == "solo:off" {
            self.set_solo(0)
        } else if let Some(v) = p.strip_prefix("solo:") {
            ler_numero(v).map_or(false, |a| a != 0 && self.set_solo(a as i32))
        } else {
            false
        };

        if ok {
            ActionResult::Ok
        } else {
            ActionResult::Invalid
        }
    }

    // ------------------------------------------------------------------------
    // Salvar / ler (compatível com o mode.conf atual: layer_min= e layer_max=)
    // O leitor antigo só lê layer_min/layer_max e ignora o resto.
    // ------------------------------------------------------------------------

    pub fn save(&self, caminho: &Path) -> io::Result<()> {
        let mut s = format!(
            "mode={}\nlayer_min={}\nlayer_max={}\nsolo={}\n",
            mode_name(self.mode),
            self.min,
            self.max,
            self.solo
        );
        let escondidas: Vec<String> = (LAYER_MIN..=LAYER_MAX)
            .filter(|n| !self.visible[*n as usize])
            .map(|n| n.to_string())
            .collect();
        if !escondidas.is_empty() {
            s.push_str(&format!("hidden={}\n", escondidas.join(",")));
        }
        let travadas: Vec<String> = (LAYER_MIN..=LAYER_MAX)
            .filter(|n| self.locked[*n as usize])
            .map(|n| n.to_string())
            .collect();
        if !travadas.is_empty() {
            s.push_str(&format!("locked={}\n", travadas.join(",")));
        }
        for n in LAYER_MIN..=LAYER_MAX {
            let nome = &self.name[n as usize];
            if !nome.is_empty() {
                s.push_str(&format!("name.{}={}\n", n, nome));
            }
        }
        fs::write(caminho, s)
    }

    /// Lê o arquivo por cima do estado atual. Linhas desconhecidas ou inválidas são
    /// ignoradas. Só dá erro se o arquivo não abrir. A faixa só é aplicada se for válida.
    pub fn load(&mut self, caminho: &Path) -> io::Result<()> {
        let texto = fs::read_to_string(caminho)?;
        let mut mn = self.min;
        let mut mx = self.max;
        let mut modo = self.mode;
        let mut tem_escondidas = false;
        let mut tem_travadas = false;
        let mut escondidas = [false; 211];
        let mut travadas = [false; 211];

        for linha in texto.lines() {
            let linha = linha.trim_end_matches(|c| c == '\r' || c == '\n');
            if let Some(v) = linha.strip_prefix("mode=") {
                if let Some(m) = mode_from_name(v) {
                    modo = m;
                }
            } else if let Some(v) = linha.strip_prefix("layer_min=") {
                mn = v.trim().parse().unwrap_or(0);
            } else if let Some(v) = linha.strip_prefix("layer_max=") {
                mx = v.trim().parse().unwrap_or(0);
            } else if let Some(v) = linha.strip_prefix("solo=") {
                let v: u32 = v.trim().parse().unwrap_or(0);
                if v == 0 || is_valid(v as i32) {
                    self.solo = v;
                }
            } else if let Some(v) = linha.strip_prefix("hidden=") {
                tem_escondidas = true;
                marcar_lista(v, &mut escondidas);
            } else if let Some(v) = linha.strip_prefix("locked=") {
                tem_travadas = true;
                marcar_lista(v, &mut travadas);
            } else if let Some(resto) = linha.strip_prefix("name.") {
                if let Some((n, nome)) = resto.split_once('=') {
                    let n: i32 = n.trim().parse().unwrap_or(0);
                    self.set_name(n, Some(nome));
                }
            }
        }

        if mn >= LAYER_MIN as u32 && mx <= LAYER_MAX as u32 && mn <= mx {
            self.min = mn;
            self.max = mx;
            self.mode = modo;
        }
        if tem_escondidas {
            for n in LAYER_MIN..=LAYER_MAX {
                self.visible[n as usize] = !escondidas[n as usize];
            }
        }
        if tem_travadas {
            for n in LAYER_MIN..=LAYER_MAX {
                self.locked[n as usize] = travadas[n as usize];
            }
        }
        self.mudou();
        Ok(())
    }

    // ------------------------------------------------------------------------
    // Texto para a caixa de instruções da UI e para o log
    // ------------------------------------------------------------------------

    /// Descrição do estado atual
    pub fn help(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!(
            "Modo: {} (camadas {}..{})\n",
            mode_name(self.mode),
            self.min,
            self.max
        ));
        s.push_str("Número maior desenha POR CIMA.\n");
        s.push_str("3D: 1..150 | 2D: 151..200 | 1D: 201 | 9L: 202..210\n");

        if self.min <= LAYER_3D_MAX as u32 {
            let nomes: Vec<String> = (LAYER_3D_MIN..=LAYER_3D_MAX)
                .filter(|n| !self.name[*n as usize].is_empty())
                .map(|n| format!("{}={}", n, self.name[n as usize]))
                .collect();
            if nomes.is_empty() {
                s.push_str("Camadas 3D sem nome (use name.N= no mode.conf).\n");
            } else {
                s.push_str(&format!("Nomes 3D: {}\n", nomes.join(", ")));
            }
        }

        if self.max >= LAYER_2D_MIN as u32 {
            let bandas: Vec<String> = (LAYER_2D_MIN..=LAYER_2D_MAX)
                .filter_map(|n| band(n).map(|b| format!("{} {}", n, b)))
                .collect();
            if !bandas.is_empty() {
                s.push_str(&format!("Bandas 2D: {}\n", bandas.join(", ")));
            }
        }

        let escondidas: Vec<String> = (LAYER_MIN..=LAYER_MAX)
            .filter(|n| !self.visible[*n as usize])
            .map(|n| n.to_string())
            .collect();
        if !escondidas.is_empty() {
            s.push_str(&format!("Escondidas: {}\n", escondidas.join(", ")));
        }
        let travadas: Vec<String> = (LAYER_MIN..=LAYER_MAX)
            .filter(|n| self.locked[*n as usize])
            .map(|n| n.to_string())
            .collect();
        if !travadas.is_empty() {
            s.push_str(&format!("Travadas: {}\n", travadas.join(", ")));
        }
        if self.solo != 0 {
            s.push_str(&format!("Solo: {}\n", self.solo));
        }
        s.push_str(
            "Comandos: layer:mode:3d|2d|3dmax  layer:toggle:N  layer:solo:N  layer:range:A:B  layer:reset\n",
        );
        s
    }

    /// Resumo de uma linha para o log
    pub fn dump(&self) -> String {
        let (mut c3, mut c2, mut c1, mut cl, mut escondidas, mut travadas) = (0, 0, 0, 0, 0, 0);
        for n in LAYER_MIN..=LAYER_MAX {
            match kind(n) {
                LayerKind::ThreeD => c3 += 1,
                LayerKind::TwoD => c2 += 1,
                LayerKind::OneD => c1 += 1,
                LayerKind::Light => cl += 1,
                LayerKind::Invalid => {}
            }
            if !self.visible[n as usize] {
                escondidas += 1;
            }
            if self.locked[n as usize] {
                travadas += 1;
            }
        }
        format!(
            "[layers] modo={} faixa={}..{} | 3D:{} 2D:{} 1D:{} 9L:{} | escondidas:{} travadas:{} solo:{} | rev {}",
            mode_name(self.mode),
            self.min,
            self.max,
            c3,
            c2,
            c1,
            cl,
            escondidas,
            travadas,
            self.solo,
            self.revision
        )
    }
}

/// "157,160,3" → marca arr[n]. Itens inválidos (vazios, "12x", "999") são pulados.
fn marcar_lista(s: &str, arr: &mut [bool; 211]) {
    for item in s.split(',') {
        if item.is_empty() || item.len() >= 8 {
            continue;
        }
        if let Some(v) = ler_numero(item) {
            if is_valid(v as i32) {
                arr[v as usize] = true;
            }
        }
    }
}

// ============================================================================
// < Elementos >
// ============================================================================

impl ElementLayer {
    /// Move o elemento para outra camada (refaz a sort_key). Por padrão só dentro do mesmo
    /// tipo (3D→3D, 2D→2D); `permitir_outro_tipo` libera 2D↔3D.
    pub fn assign(&mut self, nova: i32, permitir_outro_tipo: bool) -> bool {
        if !is_valid(nova) {
            return false;
        }
        if !permitir_outro_tipo && kind(self.layer) != kind(nova) {
            return false;
        }
        self.layer = nova;
        self.sort_key = sort_key(nova, self.element_index);
        true
    }
}

/// Quantos elementos há em cada camada. Devolve (contagem por camada, total contado);
/// camadas inválidas são ignoradas.
pub fn count(camadas: &[i32]) -> ([u16; 211], usize) {
    let mut contagem = [0u16; 211];
    let mut total = 0;
    for &c in camadas {
        if is_valid(c) {
            if contagem[c as usize] < u16::MAX {
                contagem[c as usize] += 1;
            }
            total += 1;
        }
    }
    (contagem, total)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn arquivo_temp(nome: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("hamster_layers_{}_{}", std::process::id(), nome))
    }

    #[test]
    fn tipos_e_faixas() {
        let (mut k3, mut k2, mut k1, mut kl) = (0, 0, 0, 0);
        for n in 1..=210 {
            match kind(n) {
                LayerKind::ThreeD => k3 += 1,
                LayerKind::TwoD => k2 += 1,
                LayerKind::OneD => k1 += 1,
                LayerKind::Light => kl += 1,
                LayerKind::Invalid => {}
            }
        }
        assert_eq!((k3, k2, k1, kl), (150, 50, 1, 9));
        assert_eq!(kind(0), LayerKind::Invalid);
        assert_eq!(kind(211), LayerKind::Invalid);
        assert_eq!(kind(-5), LayerKind::Invalid);
        assert_eq!(kind(150), LayerKind::ThreeD);
        assert_eq!(kind(151), LayerKind::TwoD);
        assert_eq!(kind(200), LayerKind::TwoD);
        assert_eq!(kind(201), LayerKind::OneD);
        assert_eq!(kind(202), LayerKind::Light);
    }

    #[test]
    fn modos() {
        let mut l = LayerState::new(LayerMode::TwoD);
        assert_eq!((l.min, l.max), (151, 200));
        assert!(!l.is_drawn(150) && l.is_drawn(157) && l.is_drawn(200) && !l.is_drawn(201));
        assert!(!l.needs_3d());

        assert!(l.set_mode(LayerMode::ThreeD));
        assert_eq!((l.min, l.max), (1, 150));
        assert!(l.is_drawn(1) && l.is_drawn(150) && !l.is_drawn(151));
        assert!(l.needs_3d());

        assert!(l.set_mode(LayerMode::ThreeDMax));
        assert_eq!((l.min, l.max), (1, 200));
        assert!(l.is_drawn(1) && l.is_drawn(157) && l.is_drawn(200) && !l.is_drawn(201));

        assert!(l.set_mode(LayerMode::OneD));
        assert!(l.is_drawn(201) && !l.is_drawn(200));
        assert!(l.set_mode(LayerMode::NineL));
        assert_eq!((l.min, l.max), (202, 210));
        assert!(!l.set_mode(LayerMode::Custom));
    }

    #[test]
    fn faixa_livre_e_importacao() {
        let mut l = LayerState::new(LayerMode::ThreeDMax);
        assert!(l.set_range(10, 20));
        assert_eq!((l.mode, l.min, l.max), (LayerMode::Custom, 10, 20));
        assert!(!l.set_range(0, 20) && !l.set_range(30, 20) && !l.set_range(1, 211));
        assert_eq!((l.min, l.max), (10, 20));

        assert!(l.import_range(151, 200));
        assert_eq!(l.mode, LayerMode::TwoD);
        assert!(l.import_range(1, 150));
        assert_eq!(l.mode, LayerMode::ThreeD);
        assert!(l.import_range(1, 200));
        assert_eq!(l.mode, LayerMode::ThreeDMax);
        assert!(l.import_range(202, 210));
        assert_eq!(l.mode, LayerMode::NineL);
        assert!(l.import_range(5, 60));
        assert_eq!(l.mode, LayerMode::Custom);
        assert!(!l.import_range(0, 5));
        assert_eq!(l.min, 5);
    }

    #[test]
    fn visibilidade_trava_e_solo() {
        let mut l = LayerState::new(LayerMode::ThreeDMax);
        let r0 = l.revision;
        assert!(l.set_visible(157, false));
        assert!(!l.is_drawn(157) && l.is_drawn(158));
        assert!(l.revision > r0);
        assert!(l.toggle(157) && l.is_drawn(157));
        assert!(!l.set_visible(0, false) && !l.toggle(999));

        l.set_locked(160, true);
        assert!(l.is_drawn(160) && !l.accepts_input(160) && l.accepts_input(161));
        l.set_visible(170, false);
        assert!(!l.accepts_input(170));

        assert!(l.set_solo(157));
        assert!(l.is_drawn(157) && !l.is_drawn(158) && !l.is_drawn(1));
        assert!(l.set_mode(LayerMode::TwoD));
        assert_eq!(l.solo, 0);

        l.set_solo(157);
        l.set_visible(157, false);
        assert!(!l.is_drawn(157));
        assert!(l.set_solo(0) && !l.set_solo(300));
    }

    #[test]
    fn nomes() {
        let mut l = LayerState::new(LayerMode::ThreeDMax);
        assert_eq!(l.name_of(5), "layer_5");
        assert!(l.set_name(5, Some("cenário")));
        assert_eq!(l.name_of(5), "cenário");
        assert!(l.set_name(5, None));
        assert_eq!(l.name_of(5), "layer_5");
        assert!(!l.set_name(5, Some("linha\nquebrada")));
        assert!(!l.set_name(999, Some("x")));

        l.set_name(6, Some("personagens-principais-do-jogo-2D-3D"));
        assert!(l.name[6].len() <= NAME_MAX_BYTES);

        // 22 'a' + 'á' (2 bytes) = 24 bytes: o 'á' não cabe inteiro, então é cortado fora
        l.set_name(7, Some("aaaaaaaaaaaaaaaaaaaaaaá"));
        assert_eq!(l.name[7], "a".repeat(22));
    }

    #[test]
    fn comandos_de_texto() {
        let mut l = LayerState::new(LayerMode::ThreeDMax);
        for outro in ["ui_mode:pc", "timeline:cut", ""] {
            assert_eq!(l.action(outro), ActionResult::NotMine);
        }
        assert_eq!(l.action("layer:mode:3d"), ActionResult::Ok);
        assert_eq!(l.mode, LayerMode::ThreeD);
        assert_eq!(l.action("layer:mode:2d"), ActionResult::Ok);
        assert_eq!(l.mode, LayerMode::TwoD);
        assert_eq!(l.action("layer:mode:3dmax"), ActionResult::Ok);
        assert_eq!(l.action("layer:mode:custom"), ActionResult::Invalid);
        assert_eq!(l.action("layer:mode:xyz"), ActionResult::Invalid);

        assert_eq!(l.action("layer:range:1:150"), ActionResult::Ok);
        assert_eq!((l.min, l.max, l.mode), (1, 150, LayerMode::Custom));
        for ruim in ["layer:range:5", "layer:range:9:3", "layer:range:a:b"] {
            assert_eq!(l.action(ruim), ActionResult::Invalid);
        }

        l.set_mode(LayerMode::ThreeDMax);
        assert_eq!(l.action("layer:hide:157"), ActionResult::Ok);
        assert!(!l.visible[157]);
        assert_eq!(l.action("layer:show:157"), ActionResult::Ok);
        assert!(l.visible[157]);
        assert_eq!(l.action("layer:toggle:157"), ActionResult::Ok);
        assert!(!l.visible[157]);
        assert_eq!(l.action("layer:lock:12"), ActionResult::Ok);
        assert!(l.locked[12]);
        assert_eq!(l.action("layer:unlock:12"), ActionResult::Ok);
        assert!(!l.locked[12]);
        assert_eq!(l.action("layer:solo:157"), ActionResult::Ok);
        assert_eq!(l.solo, 157);
        assert_eq!(l.action("layer:solo:off"), ActionResult::Ok);
        assert_eq!(l.solo, 0);
        assert_eq!(l.action("layer:solo:0"), ActionResult::Invalid);

        for ruim in [
            "layer:hide:",
            "layer:hide:abc",
            "layer:hide:12345",
            "layer:hide:-3",
            "layer:hide:999",
            "layer:bobagem",
            "layer:hide:157000000000000000000000000",
        ] {
            assert_eq!(l.action(ruim), ActionResult::Invalid, "{}", ruim);
        }

        l.action("layer:hide:20");
        l.set_name(3, Some("x"));
        assert_eq!(l.action("layer:reset"), ActionResult::Ok);
        assert!(l.visible[20] && l.name[3].is_empty());
        assert_eq!(l.mode, LayerMode::ThreeDMax);

        for doc in [
            "layer:mode:3dmax",
            "layer:range:200:200",
            "layer:range:1000:1000",
            "layer:toggle:210",
            "layer:unlock:210",
            "layer:solo:off",
            "layer:reset",
        ] {
            assert!(doc.len() <= ACTION_MAX, "{}", doc);
        }
    }

    #[test]
    fn ativacao_do_build() {
        assert_eq!(mode_from_activation("2D_Activate()"), Some(LayerMode::TwoD));
        assert_eq!(mode_from_activation("  3d_activate"), Some(LayerMode::ThreeD));
        assert_eq!(mode_from_activation("200L_Activate()"), Some(LayerMode::ThreeDMax));
        assert_eq!(mode_from_activation("3Dmax()"), Some(LayerMode::ThreeDMax));
        assert_eq!(mode_from_activation("1D_Activate()"), Some(LayerMode::OneD));
        assert_eq!(mode_from_activation("9L_Activate()"), Some(LayerMode::NineL));
        assert_eq!(mode_from_activation("qualquer_coisa()"), None);
    }

    #[test]
    fn elementos() {
        let mut e = ElementLayer {
            layer: 157,
            element_index: 7,
            sort_key: sort_key(157, 7),
        };
        let antiga = e.sort_key;
        assert!(e.assign(183, false));
        assert_eq!(e.layer, 183);
        assert_eq!(e.sort_key, (183u64 << 40) | (7u64 << 8));
        assert!(e.sort_key > antiga);
        assert!(!e.assign(20, false));
        assert_eq!(e.layer, 183);
        assert!(e.assign(20, true));
        assert!(!e.assign(0, true) && !e.assign(211, true));

        let (c, total) = count(&[157, 157, 183, 5, 999]);
        assert_eq!(total, 4);
        assert_eq!((c[157], c[183], c[5]), (2, 1, 1));
    }

    #[test]
    fn apply_ui_copia_a_faixa_e_liga_o_3d() {
        assert_eq!(LayerState::new(LayerMode::ThreeD).apply_ui(), (1, 150, true));
        assert_eq!(LayerState::new(LayerMode::TwoD).apply_ui(), (151, 200, false));
    }

    #[test]
    fn salvar_e_ler() {
        let mut l = LayerState::new(LayerMode::ThreeDMax);
        l.set_visible(157, false);
        l.set_visible(3, false);
        l.set_locked(160, true);
        l.set_name(1, Some("cenário"));
        l.set_name(2, Some("personagens"));
        l.set_range(1, 150);

        let caminho = arquivo_temp("mode.conf");
        assert!(l.save(&caminho).is_ok());
        let mut m = LayerState::new(LayerMode::TwoD);
        assert!(m.load(&caminho).is_ok());
        assert_eq!((m.mode, m.min, m.max), (LayerMode::Custom, 1, 150));
        assert!(!m.visible[157] && !m.visible[3] && m.visible[4]);
        assert!(m.locked[160] && !m.locked[161]);
        assert_eq!(m.name[1], "cenário");
        assert_eq!(m.name[2], "personagens");

        // o arquivo novo ainda contém layer_min/layer_max para o leitor antigo
        let texto = fs::read_to_string(&caminho).unwrap();
        assert!(texto.contains("layer_min=1\n") && texto.contains("layer_max=150\n"));
        let _ = fs::remove_file(&caminho);
    }

    #[test]
    fn ler_formato_antigo_e_arquivo_ruim() {
        let antigo = arquivo_temp("antigo.conf");
        fs::write(&antigo, "layer_min=151\nlayer_max=200\n").unwrap();
        let mut m = LayerState::new(LayerMode::ThreeDMax);
        assert!(m.load(&antigo).is_ok());
        assert_eq!((m.min, m.max), (151, 200));
        assert!(m.visible[157]);
        let _ = fs::remove_file(&antigo);

        let ruim = arquivo_temp("ruim.conf");
        fs::write(
            &ruim,
            "layer_min=300\nlayer_max=5\nhidden=abc,,12x,999,7\nname.9999=zzz\nname.4=ok\nlixo sem igual\nsolo=999\n",
        )
        .unwrap();
        let mut m = LayerState::new(LayerMode::ThreeD);
        assert!(m.load(&ruim).is_ok());
        assert_eq!((m.min, m.max), (1, 150));
        assert!(!m.visible[7]);
        assert_eq!(m.name[4], "ok");
        assert_eq!(m.solo, 0);
        let _ = fs::remove_file(&ruim);

        assert!(m.load(Path::new("/nao/existe.conf")).is_err());
        assert!(m.save(Path::new("/nao/existe/x.conf")).is_err());
    }

    #[test]
    fn texto_de_ajuda() {
        let mut l = LayerState::new(LayerMode::ThreeDMax);
        l.set_name(1, Some("cenário"));
        l.set_visible(157, false);
        let h = l.help();
        assert!(h.contains("Modo: 3dmax (camadas 1..200)"));
        assert!(h.contains("Nomes 3D: 1=cenário"));
        assert!(h.contains("Bandas 2D: 151 SHADOW"));
        assert!(h.contains("Escondidas: 157"));
        assert!(h.contains("Comandos: layer:mode:3d|2d|3dmax"));
        assert!(l.dump().contains("modo=3dmax faixa=1..200 | 3D:150 2D:50 1D:1 9L:9"));
    }
}
