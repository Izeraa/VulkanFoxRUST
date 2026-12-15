//! Hamster — geometria de renderização: ordem, visibilidade, hit-test e vértices.
//! Portado de Hamster_Render.c/h. Este módulo NÃO conhece Vulkan nem Wayland.
//!
//! No C o módulo mapeava a memória do Vulkan e escrevia os vértices direto lá. Aqui ele
//! só CALCULA os vértices e os devolve em `VertexBatch`; quem copia para o buffer da GPU é
//! o módulo Vulkan (a fazer).
//!
//! Formato do vértice 2D: 8 floats = x, y, u, v, r, g, b, a.
//!
//! Regras herdadas do C (e as correções que ele já tinha):
//! - O vetor de elementos NUNCA é reordenado: a ordem de desenho é um vetor LOCAL de
//!   índices (ordenação estável por camada; empate = ordem original). Assim `child_ids`,
//!   `focused_id` e `element_index` continuam válidos.
//! - O hit-test percorre de trás para frente: o TOPO é a maior camada.
//! - O hit-test ignora texto puro, mensagem e containers de camada (não são interativos).
//! - A visibilidade é calculada UMA vez por chamada.

use super::hamster_gltf::{append_camera_projected, Body3dArea};
use super::hamster_layers::{LayerState, LAYER_3D_MAX};
use super::hamster_types::{
    Element, GeneratedRole, Tag, TimelineTrackType, UiState, MAX_CHILDREN, MAX_ELEMENTS,
    MAX_MENU_ITEMS,
};

const GRAUS_PARA_RAD: f32 = 0.017_453_292;

/// Segmentos por canto, pontos do contorno e vértices de um retângulo arredondado
const ARC_SEGMENTS: usize = 8;
const ARC_POINTS: usize = 36;
const ROUND_VERTICES: usize = 108;

// ============================================================================
// < Entradas e saídas >
// ============================================================================

/// Tudo o que o render lê (o C buscava isso no HwContext por accessors)
#[derive(Clone, Copy)]
pub struct SceneView<'a> {
    pub elements: &'a [Element],
    /// None = faixa 1..=200 e nada de mobile/timeline
    pub ui: Option<&'a UiState>,
    /// Camadas em execução (esconder, travar, solo)
    pub layers: Option<&'a LayerState>,
    pub active_3d: bool,
}

/// Vértices prontos para copiar ao buffer da GPU
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VertexBatch {
    /// 8 floats por vértice
    pub data: Vec<f32>,
    pub count: u32,
}

/// Um glifo da fonte (o que o Hamster_Font.h entrega por caractere)
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Glyph {
    pub xoff: f32,
    pub yoff: f32,
    pub w: f32,
    pub h: f32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub advance: f32,
}

/// O que o render precisa da fonte (será implementado pelo módulo de fonte)
pub trait FontMetrics {
    fn glyph(&self, ch: char) -> Option<Glyph>;
    fn size_px(&self) -> f32;
    fn ascent(&self) -> f32;
    /// Largura do texto em px
    fn measure(&self, texto: &str) -> f32 {
        texto
            .chars()
            .filter_map(|c| self.glyph(c))
            .map(|g| g.advance)
            .sum()
    }
}

// ============================================================================
// < Ajudantes >
// ============================================================================

/// Dropdown e sidebar, e docks laterais, escondem os filhos quando fechados
fn is_container(e: &Element) -> bool {
    if e.tag == Tag::Dropdown || matches!(e.tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight) {
        return true;
    }
    e.has_adaptation(super::hamster_types::AdaptationProperty::BalloonAdaptation)
        || matches!(e.tag, Tag::DockArea | Tag::DockPanel | Tag::SpecialDock)
}

/// Gira um ponto em volta do centro do elemento pela rotação do dock (graus)
fn rotate_point(e: &Element, x: f32, y: f32) -> (f32, f32) {
    if e.dock.rotation == 0.0 {
        return (x, y);
    }
    let cx = e.x + e.w * 0.5;
    let cy = e.y + e.h * 0.5;
    let (dx, dy) = (x - cx, y - cy);
    let (s, c) = (e.dock.rotation * GRAUS_PARA_RAD).sin_cos();
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

fn raio_efetivo(e: &Element) -> f32 {
    e.border_radius.min(e.w.min(e.h) * 0.5).max(0.0)
}

// ============================================================================
// < Vértices simples (retângulo, linha, ícones) >
// ============================================================================

fn empurrar(data: &mut Vec<f32>, x: f32, y: f32, u: f32, v: f32, cor: [f32; 4]) {
    data.extend_from_slice(&[x, y, u, v, cor[0], cor[1], cor[2], cor[3]]);
}

/// Retângulo sólido (2 triângulos). false se não couber ou se w/h <= 0.
fn push_solid_rect(
    data: &mut Vec<f32>,
    count: &mut u32,
    max: u32,
    (x, y, w, h): (f32, f32, f32, f32),
    cor: [f32; 4],
) -> bool {
    if *count + 6 > max || w <= 0.0 || h <= 0.0 {
        return false;
    }
    empurrar(data, x, y, 0.0, 0.0, cor);
    empurrar(data, x + w, y, 1.0, 0.0, cor);
    empurrar(data, x + w, y + h, 1.0, 1.0, cor);
    empurrar(data, x, y, 0.0, 0.0, cor);
    empurrar(data, x + w, y + h, 1.0, 1.0, cor);
    empurrar(data, x, y + h, 0.0, 1.0, cor);
    *count += 6;
    true
}

/// Linha com espessura (um retângulo girado)
fn push_solid_line(
    data: &mut Vec<f32>,
    count: &mut u32,
    max: u32,
    (x0, y0): (f32, f32),
    (x1, y1): (f32, f32),
    espessura: f32,
    cor: [f32; 4],
) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let comprimento = (dx * dx + dy * dy).sqrt();
    if comprimento <= 0.001 || *count + 6 > max {
        return;
    }
    let nx = -dy / comprimento * espessura * 0.5;
    let ny = dx / comprimento * espessura * 0.5;
    let px = [x0 + nx, x1 + nx, x1 - nx, x0 - nx];
    let py = [y0 + ny, y1 + ny, y1 - ny, y0 - ny];
    for q in [0usize, 1, 2, 0, 2, 3] {
        let u = if q == 1 || q == 2 { 1.0 } else { 0.0 };
        let v = if q >= 2 { 1.0 } else { 0.0 };
        empurrar(data, px[q], py[q], u, v, cor);
    }
    *count += 6;
}

/// Ícone dos botões de janela (minimizar, maximizar/restaurar, fechar), em branco
fn draw_window_control_icon(data: &mut Vec<f32>, count: &mut u32, max: u32, e: &Element) {
    const BRANCO: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    let cx = e.x + e.w * 0.5;
    let cy = e.y + e.h * 0.5;
    match e.generated_role {
        GeneratedRole::WindowMinimize => {
            push_solid_rect(data, count, max, (cx - 6.0, cy + 4.0, 12.0, 2.0), BRANCO);
        }
        GeneratedRole::WindowMaximize => {
            push_solid_rect(data, count, max, (cx - 6.0, cy - 6.0, 12.0, 1.5), BRANCO);
            push_solid_rect(data, count, max, (cx - 6.0, cy + 4.5, 12.0, 1.5), BRANCO);
            push_solid_rect(data, count, max, (cx - 6.0, cy - 6.0, 1.5, 12.0), BRANCO);
            push_solid_rect(data, count, max, (cx + 4.5, cy - 6.0, 1.5, 12.0), BRANCO);
        }
        GeneratedRole::WindowClose => {
            push_solid_line(data, count, max, (cx - 5.0, cy - 5.0), (cx + 5.0, cy + 5.0), 1.8, BRANCO);
            push_solid_line(data, count, max, (cx + 5.0, cy - 5.0), (cx - 5.0, cy + 5.0), 1.8, BRANCO);
        }
        GeneratedRole::WindowSettings => {
            // Ícone simples de engrenagem: oito dentes em torno do centro e um miolo vazado.
            for angle in 0..8 {
                let a = angle as f32 * std::f32::consts::FRAC_PI_4;
                let (dx, dy) = (a.cos(), a.sin());
                push_solid_line(data, count, max, (cx + dx * 4.0, cy + dy * 4.0), (cx + dx * 7.0, cy + dy * 7.0), 2.0, BRANCO);
            }
            for angle in 0..12 {
                let a = angle as f32 * std::f32::consts::TAU / 12.0;
                let (x0, y0) = (cx + a.cos() * 4.0, cy + a.sin() * 4.0);
                let (x1, y1) = (cx + (a + 0.35).cos() * 4.0, cy + (a + 0.35).sin() * 4.0);
                push_solid_line(data, count, max, (x0, y0), (x1, y1), 1.6, BRANCO);
            }
        }
        GeneratedRole::WindowMobileMode => {
            push_solid_line(data, count, max, (cx - 4.5, cy - 8.0), (cx + 4.5, cy - 8.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx - 4.5, cy + 8.0), (cx + 4.5, cy + 8.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx - 4.5, cy - 8.0), (cx - 4.5, cy + 8.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx + 4.5, cy - 8.0), (cx + 4.5, cy + 8.0), 1.6, BRANCO);
            push_solid_rect(data, count, max, (cx - 1.0, cy + 5.5, 2.0, 1.0), BRANCO);
        }
        GeneratedRole::WindowDesktopMode => {
            push_solid_line(data, count, max, (cx - 8.0, cy - 6.0), (cx + 8.0, cy - 6.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx - 8.0, cy + 4.0), (cx + 8.0, cy + 4.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx - 8.0, cy - 6.0), (cx - 8.0, cy + 4.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx + 8.0, cy - 6.0), (cx + 8.0, cy + 4.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx, cy + 4.0), (cx, cy + 7.0), 1.6, BRANCO);
            push_solid_line(data, count, max, (cx - 4.0, cy + 7.0), (cx + 4.0, cy + 7.0), 1.6, BRANCO);
        }
        GeneratedRole::WindowLightTheme => {
            for angle in 0..8 {
                let a = angle as f32 * std::f32::consts::FRAC_PI_4;
                let (dx, dy) = (a.cos(), a.sin());
                push_solid_line(data, count, max, (cx + dx * 6.0, cy + dy * 6.0), (cx + dx * 9.0, cy + dy * 9.0), 1.6, BRANCO);
            }
            for angle in 0..16 {
                let a = angle as f32 * std::f32::consts::TAU / 16.0;
                push_solid_line(data, count, max, (cx + a.cos() * 4.0, cy + a.sin() * 4.0), (cx + (a + 0.4).cos() * 4.0, cy + (a + 0.4).sin() * 4.0), 1.6, BRANCO);
            }
        }
        GeneratedRole::WindowDarkTheme => {
            for angle in 0..20 {
                let a0 = angle as f32 * std::f32::consts::TAU / 20.0;
                let a1 = (angle + 1) as f32 * std::f32::consts::TAU / 20.0;
                push_solid_line(data, count, max, (cx + a0.cos() * 7.0, cy + a0.sin() * 7.0), (cx + a1.cos() * 7.0, cy + a1.sin() * 7.0), 1.6, BRANCO);
            }
            push_solid_line(data, count, max, (cx + 2.0, cy - 6.5), (cx + 5.5, cy - 3.0), 2.0, BRANCO);
            push_solid_line(data, count, max, (cx + 5.5, cy - 3.0), (cx + 6.0, cy + 1.5), 2.0, BRANCO);
            push_solid_line(data, count, max, (cx + 6.0, cy + 1.5), (cx + 3.5, cy + 5.5), 2.0, BRANCO);
            push_solid_line(data, count, max, (cx + 3.5, cy + 5.5), (cx - 1.0, cy + 6.0), 2.0, BRANCO);
        }
        GeneratedRole::MobileMenu | GeneratedRole::MobileSidebarLeft | GeneratedRole::MobileSidebarRight => {
            for dy in [-5.0, 0.0, 5.0] {
                push_solid_rect(data, count, max, (cx - 7.0, cy + dy - 1.0, 14.0, 2.0), BRANCO);
            }
        }
        _ => {}
    }
}

/// Retângulo arredondado: leque de 108 vértices em volta do centro
fn push_rounded_rect(data: &mut Vec<f32>, count: &mut u32, e: &Element, radius: f32) {
    let cx = [e.x + e.w - radius, e.x + e.w - radius, e.x + radius, e.x + radius];
    let cy = [e.y + radius, e.y + e.h - radius, e.y + e.h - radius, e.y + radius];
    let inicio = [-90.0f32, 0.0, 90.0, 180.0];

    let mut px = [0.0f32; ARC_POINTS];
    let mut py = [0.0f32; ARC_POINTS];
    let mut n = 0;
    for corner in 0..4 {
        for step in 0..=ARC_SEGMENTS {
            let a = (inicio[corner] + 90.0 * step as f32 / ARC_SEGMENTS as f32) * GRAUS_PARA_RAD;
            px[n] = cx[corner] + a.cos() * radius;
            py[n] = cy[corner] + a.sin() * radius;
            n += 1;
        }
    }

    let centro = (e.x + e.w * 0.5, e.y + e.h * 0.5);
    for tri in 0..ARC_POINTS {
        let prox = (tri + 1) % ARC_POINTS;
        let pontos = [centro, (px[tri], py[tri]), (px[prox], py[prox])];
        let uvs = [
            (0.5, 0.5),
            ((px[tri] - e.x) / e.w, (py[tri] - e.y) / e.h),
            ((px[prox] - e.x) / e.w, (py[prox] - e.y) / e.h),
        ];
        for q in 0..3 {
            let (x, y) = rotate_point(e, pontos[q].0, pontos[q].1);
            empurrar(data, x, y, uvs[q].0, uvs[q].1, e.bg);
        }
    }
    *count += ROUND_VERTICES as u32;
}

// ============================================================================
// < Ordem, visibilidade e hit-test >
// ============================================================================

impl<'a> SceneView<'a> {
    fn n(&self) -> usize {
        self.elements.len().min(MAX_ELEMENTS)
    }

    /// Índices em ordem de desenho: por camada, e na ordem original em caso de empate
    pub fn build_order(&self) -> Vec<usize> {
        let mut ordem: Vec<usize> = (0..self.n()).collect();
        ordem.sort_by_key(|&i| self.elements[i].layer); // estável
        ordem
    }

    /// `vis[i]` = o elemento i deve ser desenhado e receber input
    pub fn visibility(&self) -> Vec<bool> {
        let n = self.n();
        let (lmin, lmax) = self
            .ui
            .map_or((1, 200), |u| (u.active_layer_min, u.active_layer_max));
        let mobile = self.ui.map_or(false, |u| u.mobile_mode);
        let video = self.ui.map_or(false, |u| u.timeline_video_added);
        let audio = self.ui.map_or(false, |u| u.timeline_audio_added);

        let mut vis = vec![true; n];
        for (i, e) in self.elements.iter().take(n).enumerate() {
            if self.ui.is_some_and(|ui| super::hamster_layout::bloco_oculto(e, ui)) {
                vis[i] = false;
            }
            if e.w <= 0.0 || e.h <= 0.0 {
                vis[i] = false;
            }
            if e.layer < 0 || (e.layer as u32) < lmin || (e.layer as u32) > lmax {
                vis[i] = false;
            }
            // camadas em execução: escondida, fora da faixa ou fora do solo não aparece
            if let Some(camadas) = self.layers {
                if !camadas.is_drawn(e.layer) {
                    vis[i] = false;
                }
            }
            // camadas 1..=150 exigem o modo 3D
            if e.layer <= LAYER_3D_MAX && !self.active_3d {
                vis[i] = false;
            }
            if e.mobile_only && !mobile {
                vis[i] = false;
            }
            if e.timeline_track_type == TimelineTrackType::Video && !video {
                vis[i] = false;
            }
            if e.timeline_track_type == TimelineTrackType::Audio && !audio {
                vis[i] = false;
            }
            if e.dock.closed || (is_container(e) && !e.open && !e.dock.collapsed) {
                vis[i] = false;
            }
            if !e.dock.tab_group.is_empty() && self.ui.is_some_and(|ui|
                ui.active_dock_tabs.get(&e.dock.tab_group).is_some_and(|id| id != &e.id)) {
                vis[i] = false;
            }
        }
        // Recolher um bloco também recolhe todos os descendentes, mesmo quando os filhos usam
        // layout_block=auto e herdam a região do painel pai.
        if let Some(ui) = self.ui {
            for (i, e) in self.elements.iter().take(n).enumerate() {
                let mut pai = e.parent;
                while let Some(p) = pai {
                    if p >= n { break; }
                    let parent = &self.elements[p];
                    let tab_oculta = !parent.dock.tab_group.is_empty()
                        && ui.active_dock_tabs.get(&parent.dock.tab_group).is_some_and(|id| id != &parent.id);
                    if super::hamster_layout::bloco_oculto(parent, ui) || tab_oculta || parent.dock.closed {
                        vis[i] = false;
                        break;
                    }
                    pai = self.elements[p].parent;
                }
            }
        }
        // filhos de dropdown/sidebar fechado também ficam ocultos
        for pai in self.elements.iter().take(n) {
            if !is_container(pai) || (pai.open && !pai.dock.collapsed && !pai.dock.closed) {
                continue;
            }
            for &id in pai.child_ids.iter().take(MAX_CHILDREN) {
                if id < n {
                    vis[id] = false;
                }
            }
            for &id in pai.menu_item_ids.iter().take(MAX_MENU_ITEMS) {
                if id < n {
                    vis[id] = false;
                }
            }
        }
        vis
    }

    /// O elemento `idx` está visível? (false se o índice não existe)
    pub fn element_visible(&self, idx: usize) -> bool {
        self.visibility().get(idx).copied().unwrap_or(false)
    }

    /// Índice do elemento em (x, y), ou None. O topo é a maior camada.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<usize> {
        if self.n() == 0 {
            return None;
        }
        let ordem = self.build_order();
        let vis = self.visibility();
        for &i in ordem.iter().rev() {
            if !vis[i] {
                continue;
            }
            let e = &self.elements[i];
            // camada travada
            if let Some(camadas) = self.layers {
                if !camadas.accepts_input(e.layer) {
                    continue;
                }
            }
            // texto puro e containers de camada não são interativos: não bloqueiam o que está embaixo
            if matches!(e.tag, Tag::Text | Tag::Message | Tag::Layer) {
                continue;
            }
            let (mut px, mut py) = (x, y);
            if e.dock.rotation != 0.0 {
                let cx = e.x + e.w * 0.5;
                let cy = e.y + e.h * 0.5;
                let (dx, dy) = (x - cx, y - cy);
                let (s, c) = (-e.dock.rotation * GRAUS_PARA_RAD).sin_cos();
                px = cx + dx * c - dy * s;
                py = cy + dx * s + dy * c;
            }
            if px >= e.x && px <= e.x + e.w && py >= e.y && py <= e.y + e.h {
                let radius = e.border_radius.min(e.w.min(e.h) * 0.5);
                if radius > 0.0 {
                    let qx = (e.x + radius).max(px.min(e.x + e.w - radius));
                    let qy = (e.y + radius).max(py.min(e.y + e.h - radius));
                    let (dx, dy) = (px - qx, py - qy);
                    if dx * dx + dy * dy > radius * radius {
                        continue;
                    }
                }
                return Some(i);
            }
        }
        None
    }

    // ------------------------------------------------------------------------
    // Vértices
    // ------------------------------------------------------------------------

    /// Vértices dos fundos (retângulos), ícones de controle de janela e modelos glTF.
    /// `max_vertices` = capacidade do buffer de retângulos da GPU.
    pub fn rect_vertices(&self, max_vertices: u32) -> VertexBatch {
        self.rect_vertices_exceto(max_vertices, &[])
    }

    /// Como `rect_vertices`, mas pula os elementos marcados em `pular`
    /// (normalmente viewports 3D já renderizados pela GPU).
    pub fn rect_vertices_exceto(&self, max_vertices: u32, pular: &[bool]) -> VertexBatch {
        let mut lote = VertexBatch::default();
        if max_vertices == 0 || self.n() == 0 {
            return lote;
        }
        let ordem = self.build_order();
        let vis = self.visibility();
        let mut v: u32 = 0;
        for &i in &ordem {
            if !vis[i] || pular.get(i).copied().unwrap_or(false) {
                continue;
            }
            let e = &self.elements[i];
            // o texto é emitido à parte
            if e.tag == Tag::Text || e.tag == Tag::Message {
                continue;
            }
            let radius = raio_efetivo(e);
            if radius > 0.01 {
                if v + ROUND_VERTICES as u32 > max_vertices {
                    break;
                }
                push_rounded_rect(&mut lote.data, &mut v, e, radius);
            } else {
                if v + 6 > max_vertices {
                    break;
                }
                let mut p = [
                    (e.x, e.y),
                    (e.x + e.w, e.y),
                    (e.x + e.w, e.y + e.h),
                    (e.x, e.y + e.h),
                ];
                for ponto in p.iter_mut() {
                    *ponto = rotate_point(e, ponto.0, ponto.1);
                }
                empurrar(&mut lote.data, p[0].0, p[0].1, 0.0, 0.0, e.bg);
                empurrar(&mut lote.data, p[1].0, p[1].1, 1.0, 0.0, e.bg);
                empurrar(&mut lote.data, p[2].0, p[2].1, 1.0, 1.0, e.bg);
                empurrar(&mut lote.data, p[0].0, p[0].1, 0.0, 0.0, e.bg);
                empurrar(&mut lote.data, p[2].0, p[2].1, 1.0, 1.0, e.bg);
                empurrar(&mut lote.data, p[3].0, p[3].1, 0.0, 1.0, e.bg);
                v += 6;
            }
            if e.tag == Tag::WindowControl {
                draw_window_control_icon(&mut lote.data, &mut v, max_vertices, e);
            } else if matches!(e.tag, Tag::HamburgerButton | Tag::HamburgerLeft | Tag::HamburgerRight) {
                let cx = e.x + e.w * 0.5;
                let cy = e.y + e.h * 0.5;
                for dy in [-5.0, 0.0, 5.0] {
                    push_solid_rect(&mut lote.data, &mut v, max_vertices, (cx - 7.0, cy + dy - 1.0, 14.0, 2.0), [1.0; 4]);
                }
            }
            if e.tag == Tag::Body3d {
                if let Some(cena) = &e.gltf.0 {
                    let area = Body3dArea { x: e.x, y: e.y, w: e.w, h: e.h };
                    append_camera_projected(&area, cena, &mut lote.data, &mut v, max_vertices);
                }
            }
        }
        lote.count = v;
        lote
    }

    /// Vértices do texto (um quadrado por caractere, com o atlas da fonte).
    /// `max_vertices` = capacidade do buffer de texto da GPU.
    pub fn text_vertices(&self, font: &dyn FontMetrics, max_vertices: u32) -> VertexBatch {
        let mut lote = VertexBatch::default();
        if max_vertices == 0 || self.n() == 0 {
            return lote;
        }
        let ordem = self.build_order();
        let vis = self.visibility();
        for &i in &ordem {
            if !vis[i] {
                continue;
            }
            let e = &self.elements[i];
            if e.label.is_empty() {
                continue;
            }
            let [mut r, mut g, mut b, mut a] = e.fg;
            // contraste: se fg e bg forem parecidos, usa preto ou branco
            let lum_bg = 0.299 * e.bg[0] + 0.587 * e.bg[1] + 0.114 * e.bg[2];
            let lum_fg = 0.299 * r + 0.587 * g + 0.114 * b;
            if (lum_fg - lum_bg).abs() < 0.3 {
                let valor = if lum_bg > 0.5 { 0.0 } else { 1.0 };
                r = valor;
                g = valor;
                b = valor;
                a = 1.0;
            }
            // centralizado na vertical e na horizontal
            let ty = e.y + (e.h - font.size_px()) * 0.5 + font.ascent() * 0.6;
            let tw = font.measure(&e.label);
            let mut pen = e.x + (e.w - tw) * 0.5;
            for ch in e.label.chars() {
                let Some(gl) = font.glyph(ch) else {
                    continue;
                };
                if lote.count + 6 > max_vertices {
                    continue; // buffer cheio: não desenha nem avança
                }
                let (x0, y0) = (pen + gl.xoff, ty + gl.yoff);
                let (x1, y1) = (x0 + gl.w, y0 + gl.h);
                let cor = [r, g, b, a];
                empurrar(&mut lote.data, x0, y0, gl.u0, gl.v0, cor);
                empurrar(&mut lote.data, x1, y0, gl.u1, gl.v0, cor);
                empurrar(&mut lote.data, x1, y1, gl.u1, gl.v1, cor);
                empurrar(&mut lote.data, x0, y0, gl.u0, gl.v0, cor);
                empurrar(&mut lote.data, x1, y1, gl.u1, gl.v1, cor);
                empurrar(&mut lote.data, x0, y1, gl.u0, gl.v1, cor);
                lote.count += 6;
                pen += gl.advance;
            }
        }
        lote
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use super::super::hamster_gltf::{
        GltfBounds, GltfPrimitive, GltfScene, GltfVertex, LoadedScene,
    };

    fn ui_2d() -> UiState {
        UiState {
            active_layer_min: 151,
            active_layer_max: 200,
            ..UiState::default()
        }
    }

    fn botao(layer: i32, x: f32, y: f32, w: f32, h: f32) -> Element {
        Element {
            tag: Tag::Button,
            layer,
            x,
            y,
            w,
            h,
            bg: [0.2, 0.4, 0.8, 1.0],
            fg: [1.0, 1.0, 1.0, 1.0],
            ..Element::default()
        }
    }

    fn cena<'a>(els: &'a [Element], ui: &'a UiState) -> SceneView<'a> {
        SceneView { elements: els, ui: Some(ui), layers: None, active_3d: false }
    }

    #[test]
    fn ordem_estavel_por_camada() {
        let els = vec![botao(160, 0.0, 0.0, 1.0, 1.0), botao(157, 0.0, 0.0, 1.0, 1.0), botao(160, 0.0, 0.0, 1.0, 1.0), botao(157, 0.0, 0.0, 1.0, 1.0)];
        let ui = ui_2d();
        assert_eq!(cena(&els, &ui).build_order(), vec![1, 3, 0, 2]);
    }

    #[test]
    fn visibilidade_por_faixa_modo_3d_e_container_fechado() {
        let mut els = vec![
            botao(157, 0.0, 0.0, 10.0, 10.0), // 0: normal
            botao(20, 0.0, 0.0, 10.0, 10.0),  // 1: camada 3D
            botao(210, 0.0, 0.0, 10.0, 10.0), // 2: fora da faixa 151..200
            Element { tag: Tag::Sidebar, layer: 156, open: false, w: 10.0, h: 10.0, child_ids: vec![4], ..Element::default() }, // 3
            botao(157, 0.0, 0.0, 10.0, 10.0), // 4: filho da sidebar fechada
        ];
        let ui = ui_2d();
        let vis = cena(&els, &ui).visibility();
        assert_eq!(vis, vec![true, false, false, false, false]);

        els[3].open = true;
        let vis = cena(&els, &ui).visibility();
        assert_eq!(vis, vec![true, false, false, true, true]);

        // com o 3D ligado e a faixa 1..=200, a camada 20 aparece
        let ui3d = UiState { active_layer_min: 1, active_layer_max: 200, ..UiState::default() };
        let c = SceneView { elements: &els, ui: Some(&ui3d), layers: None, active_3d: true };
        assert!(c.element_visible(1));
        assert!(!c.element_visible(99));
    }

    #[test]
    fn mobile_e_timeline_dependem_do_estado_da_ui() {
        let els = vec![
            Element { mobile_only: true, layer: 157, w: 10.0, h: 10.0, ..Element::default() },
            Element { timeline_track_type: TimelineTrackType::Video, layer: 157, w: 10.0, h: 10.0, ..Element::default() },
        ];
        let mut ui = ui_2d();
        assert_eq!(cena(&els, &ui).visibility(), vec![false, false]);
        ui.mobile_mode = true;
        ui.timeline_video_added = true;
        assert_eq!(cena(&els, &ui).visibility(), vec![true, true]);
    }

    #[test]
    fn hit_test_o_topo_e_a_maior_camada_e_texto_nao_bloqueia() {
        let els = vec![
            botao(157, 0.0, 0.0, 100.0, 100.0),
            botao(160, 50.0, 50.0, 100.0, 100.0),
            Element { tag: Tag::Text, layer: 183, x: 0.0, y: 0.0, w: 300.0, h: 300.0, ..Element::default() },
        ];
        let ui = ui_2d();
        let c = cena(&els, &ui);
        assert_eq!(c.hit_test(60.0, 60.0), Some(1));
        assert_eq!(c.hit_test(10.0, 10.0), Some(0));
        assert_eq!(c.hit_test(500.0, 500.0), None);
    }

    #[test]
    fn hit_test_respeita_o_raio_da_borda_e_a_rotacao() {
        let mut redondo = botao(157, 0.0, 0.0, 100.0, 100.0);
        redondo.border_radius = 50.0; // círculo
        let ui = ui_2d();
        let els = vec![redondo];
        let c = cena(&els, &ui);
        assert_eq!(c.hit_test(1.0, 1.0), None);
        assert_eq!(c.hit_test(50.0, 50.0), Some(0));

        let mut girado = botao(157, 0.0, 0.0, 100.0, 20.0);
        girado.dock.rotation = 90.0;
        let els = vec![girado];
        let c = cena(&els, &ui);
        assert_eq!(c.hit_test(50.0, 50.0), Some(0)); // dentro do retângulo girado
        assert_eq!(c.hit_test(90.0, 10.0), None); // dentro do retângulo sem girar, fora do girado
    }

    #[test]
    fn camada_escondida_ou_travada_nao_recebe_clique() {
        let els = vec![botao(157, 0.0, 0.0, 100.0, 100.0)];
        let ui = ui_2d();
        let mut camadas = LayerState::default();
        camadas.set_mode(super::super::hamster_layers::LayerMode::TwoD);
        let c = SceneView { elements: &els, ui: Some(&ui), layers: Some(&camadas), active_3d: false };
        assert_eq!(c.hit_test(10.0, 10.0), Some(0));
        camadas.set_locked(157, true);
        let c = SceneView { elements: &els, ui: Some(&ui), layers: Some(&camadas), active_3d: false };
        assert_eq!(c.hit_test(10.0, 10.0), None);
        camadas.set_locked(157, false);
        camadas.set_visible(157, false);
        let c = SceneView { elements: &els, ui: Some(&ui), layers: Some(&camadas), active_3d: false };
        assert_eq!(c.hit_test(10.0, 10.0), None);
        assert!(c.rect_vertices(100).data.is_empty());
    }

    #[test]
    fn retangulo_simples_tem_6_vertices_e_o_arredondado_108() {
        let ui = ui_2d();
        let els = vec![botao(157, 10.0, 20.0, 100.0, 40.0)];
        let lote = cena(&els, &ui).rect_vertices(1000);
        assert_eq!(lote.count, 6);
        assert_eq!(lote.data.len(), 48);
        assert_eq!(&lote.data[..8], &[10.0, 20.0, 0.0, 0.0, 0.2, 0.4, 0.8, 1.0]);
        assert_eq!(&lote.data[8..10], &[110.0, 20.0]);

        let mut r = botao(157, 0.0, 0.0, 100.0, 40.0);
        r.border_radius = 8.0;
        let els = vec![r];
        let lote = cena(&els, &ui).rect_vertices(1000);
        assert_eq!(lote.count, 108);
        assert_eq!(lote.data.len(), 108 * 8);
        // o primeiro vértice de cada triângulo é o centro, com uv (0.5, 0.5)
        assert_eq!(&lote.data[..4], &[50.0, 20.0, 0.5, 0.5]);
    }

    #[test]
    fn limite_de_vertices_para_a_emissao() {
        let ui = ui_2d();
        let els = vec![botao(157, 0.0, 0.0, 10.0, 10.0), botao(157, 0.0, 0.0, 10.0, 10.0), botao(157, 0.0, 0.0, 10.0, 10.0)];
        let lote = cena(&els, &ui).rect_vertices(12);
        assert_eq!(lote.count, 12);
        assert_eq!(cena(&els, &ui).rect_vertices(0).count, 0);
    }

    #[test]
    fn icones_dos_controles_de_janela() {
        let ui = ui_2d();
        let mut e = botao(157, 0.0, 0.0, 30.0, 30.0);
        e.tag = Tag::WindowControl;

        e.generated_role = GeneratedRole::WindowMinimize;
        let els = vec![e.clone()];
        assert_eq!(cena(&els, &ui).rect_vertices(1000).count, 6 + 6);
        e.generated_role = GeneratedRole::WindowMaximize;
        let els = vec![e.clone()];
        assert_eq!(cena(&els, &ui).rect_vertices(1000).count, 6 + 24);
        e.generated_role = GeneratedRole::WindowClose;
        let els = vec![e.clone()];
        assert_eq!(cena(&els, &ui).rect_vertices(1000).count, 6 + 12);
    }

    struct TrianguloGltf;
    impl GltfScene for TrianguloGltf {
        fn primitive_count(&self) -> usize {
            1
        }
        fn bounds(&self) -> GltfBounds {
            GltfBounds { min: [0.0; 3], max: [1.0, 1.0, 0.0], valid: true }
        }
        fn primitive(&self, i: usize) -> Option<GltfPrimitive> {
            if i != 0 {
                return None;
            }
            let v = |x: f32, y: f32| GltfVertex { position: [x, y, 0.0], color: [1.0; 4], ..GltfVertex::default() };
            Some(GltfPrimitive { vertices: vec![v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0)], indices: vec![0, 1, 2], ..GltfPrimitive::default() })
        }
    }

    #[test]
    fn body3d_acrescenta_o_modelo_depois_do_fundo() {
        let ui = ui_2d();
        let mut e = botao(157, 0.0, 0.0, 100.0, 100.0);
        e.tag = Tag::Body3d;
        e.gltf.0 = Some(LoadedScene {
            scene: Box::new(TrianguloGltf),
            primitive_count: 1,
            bounds_min: [0.0; 3],
            bounds_max: [1.0, 1.0, 0.0],
        });
        let els = vec![e];
        let lote = cena(&els, &ui).rect_vertices(1000);
        assert_eq!(lote.count, 6 + 3);
        assert_eq!(lote.data.len(), 9 * 8);
    }

    struct FonteFalsa;
    impl FontMetrics for FonteFalsa {
        fn glyph(&self, ch: char) -> Option<Glyph> {
            if !ch.is_ascii() {
                return None;
            }
            Some(Glyph { w: 6.0, h: 8.0, u1: 1.0, v1: 1.0, advance: 7.0, ..Glyph::default() })
        }
        fn size_px(&self) -> f32 {
            10.0
        }
        fn ascent(&self) -> f32 {
            8.0
        }
    }

    #[test]
    fn texto_centralizado_um_quadrado_por_caractere() {
        let ui = ui_2d();
        let mut e = botao(183, 0.0, 0.0, 100.0, 20.0);
        e.tag = Tag::Text;
        e.label = "ab".to_string();
        e.bg = [0.0, 0.0, 0.0, 0.0];
        e.fg = [1.0, 0.5, 0.0, 1.0];
        let els = vec![e];
        let lote = cena(&els, &ui).text_vertices(&FonteFalsa, 100);
        assert_eq!(lote.count, 12);
        // largura 14 -> começa em x = 43; y = (20-10)/2 + 8*0.6 = 9.8
        let quase = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert!(quase(lote.data[0], 43.0) && quase(lote.data[1], 9.8));
        assert!(quase(lote.data[6 * 8], 50.0)); // segunda letra: avança 7
        assert_eq!(&lote.data[4..8], &[1.0, 0.5, 0.0, 1.0]);
    }

    #[test]
    fn contraste_parecido_vira_preto_ou_branco() {
        let ui = ui_2d();
        let mut claro = botao(157, 0.0, 0.0, 100.0, 20.0);
        claro.label = "a".to_string();
        claro.bg = [0.9, 0.9, 0.9, 1.0];
        claro.fg = [0.8, 0.8, 0.8, 0.3];
        let mut escuro = claro.clone();
        escuro.bg = [0.1, 0.1, 0.1, 1.0];
        escuro.fg = [0.2, 0.2, 0.2, 0.3];
        let els = vec![claro, escuro];
        let lote = cena(&els, &ui).text_vertices(&FonteFalsa, 100);
        assert_eq!(&lote.data[4..8], &[0.0, 0.0, 0.0, 1.0]); // fundo claro: texto preto
        assert_eq!(&lote.data[6 * 8 + 4..6 * 8 + 8], &[1.0, 1.0, 1.0, 1.0]); // fundo escuro: texto branco
    }

    #[test]
    fn texto_respeita_o_limite_e_caractere_sem_glifo_e_pulado() {
        let ui = ui_2d();
        let mut e = botao(157, 0.0, 0.0, 100.0, 20.0);
        e.label = "aéb".to_string(); // 'é' não tem glifo na fonte falsa
        let els = vec![e];
        assert_eq!(cena(&els, &ui).text_vertices(&FonteFalsa, 100).count, 12);
        assert_eq!(cena(&els, &ui).text_vertices(&FonteFalsa, 6).count, 6);
        assert_eq!(cena(&els, &ui).text_vertices(&FonteFalsa, 0).count, 0);
    }
}
