//! Hamster — layout 2D: a UI calcula sozinha vw, vh e o resto, a cada mudança de tamanho.
//! Este módulo NÃO conhece Vulkan nem Wayland.
//!
//! IDEIA: o .txt guarda MEDIDAS RELATIVAS (vw, vh, %), nunca pixels fixos. A cada mudança de
//! tamanho da janela `layout` parte sempre das medidas originais e recalcula tudo. Por isso nada
//! "acumula escala", e o que cabia antes continua cabendo depois.
//!
//! COMO NADA FICA EM CIMA DE NADA
//! - Filhos sem `left`/`top` entram no FLUXO do pai: um embaixo do outro (padrão) ou lado a lado
//!   (`flex_direction=row`), separados por `gap`. Os que têm `left`/`top` são posicionados de
//!   forma absoluta dentro do pai (aí a sobreposição é escolha de quem programa).
//! - Altura não declarada = altura do conteúdo (o pai cresce para caber os filhos).
//! - Largura não declarada = largura toda do pai (no fluxo em linha, sem largura = 0: dê uma).
//! - Medidas em % e px não passam do pai; vw e vh seguem a janela.
//! - px e cm são tratados como medidas da "vista de projeto" (tamanho da janela quando a UI
//!   abriu) e crescem e encolhem junto com a janela. Em vw/vh isso já é natural.
//!
//! REGIÕES (como no C): Head, Foot, sidebars e docks laterais, docks de baixo e Body dividem a
//! janela sem se sobrepor; o Body fica com o que sobrar. No modo mobile as sidebars viram painéis
//! (até 82% da largura) e o Body ocupa a janela toda.
//!
//! O que NÃO foi portado ainda: os elementos gerados automaticamente pela engine (botões de
//! janela, hamburger e controles da timeline), que o C criava dentro do layout.

use super::hamster_types::{
    AdaptationProperty, Element, FlowDirection, LayoutBlock, LayoutBox, LayoutMode, Measure,
    MeasureUnit, Tag, UiState,
    DEFAULT_RESPONSIVE_BREAKPOINT,
};

/// 1 cm em px (96 dpi), na vista de projeto
pub const PX_PER_CM: f32 = 96.0 / 2.54;
/// Largura máxima de uma sidebar/dock no modo mobile (fração da janela)
pub const MOBILE_MAX_FRACTION: f32 = 0.82;

// tamanhos usados quando o .txt não diz nada (em vw/vh)
pub const DEFAULT_HEAD_VH: f32 = 6.0;
pub const DEFAULT_FOOT_VH: f32 = 4.0;
pub const DEFAULT_SIDEBAR_VW: f32 = 14.0;
pub const DEFAULT_BOTTOM_DOCK_VH: f32 = 25.0;
/// Tamanho da fonte quando o .txt não diz nada (vh)
pub const DEFAULT_FONT_VH: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Janela atual e a vista de projeto (para px e cm)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub w: f32,
    pub h: f32,
    pub design_w: f32,
    pub design_h: f32,
}

impl Viewport {
    fn escala(&self, eixo: Axis) -> f32 {
        match eixo {
            Axis::X if self.design_w > 0.0 => self.w / self.design_w,
            Axis::Y if self.design_h > 0.0 => self.h / self.design_h,
            _ => 1.0,
        }
    }

    /// Medida → pixels. `pai` é o tamanho do pai no eixo (para %).
    pub fn resolve(&self, m: Measure, eixo: Axis, pai: f32) -> f32 {
        match m.unit {
            MeasureUnit::Vw => self.w * m.value / 100.0,
            MeasureUnit::Vh => self.h * m.value / 100.0,
            MeasureUnit::Percent => pai * m.value / 100.0,
            MeasureUnit::Px => m.value * self.escala(eixo),
            MeasureUnit::Cm => m.value * PX_PER_CM * self.escala(eixo),
        }
    }

    fn vw(&self, v: f32) -> f32 {
        self.w * v / 100.0
    }

    fn vh(&self, v: f32) -> f32 {
        self.h * v / 100.0
    }
}

// ============================================================================
// < Ajudantes >
// ============================================================================

fn regiao(e: &Element) -> &str {
    match e.layout_block {
        LayoutBlock::Top => return "top",
        LayoutBlock::Left => return "left",
        LayoutBlock::Right => return "right",
        LayoutBlock::Bottom => return "bottom",
        LayoutBlock::Center => return "center",
        LayoutBlock::Auto => {}
    }
    if e.dock.region == "none" {
        ""
    } else {
        e.dock.region.as_str()
    }
}

fn bottom_dock(e: &Element) -> bool {
    matches!(e.tag, Tag::Timeline | Tag::DockArea)
        || (e.tag == Tag::DockPanel && e.dock.target_area.is_empty())
}

fn sidebar_tag(tag: Tag) -> bool {
    matches!(tag, Tag::Sidebar | Tag::SidebarLeft | Tag::SidebarRight)
}

fn lado_direito(e: &Element) -> bool {
    e.layout_block == LayoutBlock::Right || e.tag == Tag::SidebarRight
        || (e.tag != Tag::SidebarLeft && (e.side == "right" || regiao(e) == "right"))
}

fn dock_lateral(e: &Element) -> bool {
    e.dock.enabled
        && (regiao(e) == "left" || regiao(e) == "right")
        && matches!(e.tag, Tag::DockArea | Tag::DockPanel | Tag::SpecialDock)
}

fn painel_mobile_aberto(ui: &UiState, indice: usize, direita: bool) -> bool {
    let por_lado = if direita { ui.sidebar_right_open_id } else { ui.sidebar_left_open_id };
    por_lado == indice as i32 || (por_lado < 0 && ui.sidebar_open_id == indice as i32)
}

/// Elemento pertence a um dos blocos que o usuário recolheu.
pub fn bloco_oculto(e: &Element, ui: &UiState) -> bool {
    if e.auto_generated || matches!(e.tag, Tag::HamburgerButton | Tag::HamburgerLeft | Tag::HamburgerRight) {
        return false;
    }
    match e.layout_block {
        LayoutBlock::Left => return ui.hide_block_left,
        LayoutBlock::Right => return ui.hide_block_right,
        LayoutBlock::Top => return ui.hide_block_top,
        LayoutBlock::Bottom | LayoutBlock::Center => return false,
        LayoutBlock::Auto => {}
    }
    let reg = regiao(e);
    if e.tag == Tag::Head || reg == "top" || reg == "head" { return ui.hide_block_top; }
    if sidebar_tag(e.tag) {
        return if lado_direito(e) { ui.hide_block_right } else { ui.hide_block_left };
    }
    if dock_lateral(e) || reg == "left" || reg == "right" {
        return if reg == "right" { ui.hide_block_right } else { ui.hide_block_left };
    }
    false
}

/// As medidas efetivas: no modo mobile, as medidas mobile_* têm prioridade
fn caixa(e: &Element, mobile: bool) -> LayoutBox {
    let mut c = e.layout;
    if mobile {
        c.x = e.mobile.x.or(c.x);
        c.y = e.mobile.y.or(c.y);
        c.w = e.mobile.w.or(c.w);
        c.h = e.mobile.h.or(c.h);
    }
    c
}

fn dar_rect(e: &mut Element, r: Rect) {
    e.x = r.x;
    e.y = r.y;
    e.w = r.w;
    e.h = r.h;
}

fn rect_de(e: &Element) -> Rect {
    Rect { x: e.x, y: e.y, w: e.w, h: e.h }
}

/// Largura de uma sidebar/dock lateral: dock.width (vw) ou o padrão; medida do .txt tem prioridade
fn largura_lateral(e: &Element, cx: &LayoutBox, vp: &Viewport) -> f32 {
    let base = if e.dock.width > 0.0 { e.dock.width } else { DEFAULT_SIDEBAR_VW };
    let mut w = vp.vw(base);
    if let Some(m) = cx.w {
        w = vp.resolve(m, Axis::X, vp.w);
    }
    w
}

fn limitar_largura_dock(e: &Element, w: f32, vp: &Viewport) -> f32 {
    let mut w = w;
    if e.dock.min_width > 0.0 && w < vp.vw(e.dock.min_width) {
        w = vp.vw(e.dock.min_width);
    }
    if e.dock.max_width > 0.0 && w > vp.vw(e.dock.max_width) {
        w = vp.vw(e.dock.max_width);
    }
    w
}

fn altura_baixo(e: &Element, cx: &LayoutBox, vp: &Viewport) -> f32 {
    let base = if e.dock.height > 0.0 { e.dock.height } else { DEFAULT_BOTTOM_DOCK_VH };
    let mut h = vp.vh(base);
    if let Some(m) = cx.h {
        h = vp.resolve(m, Axis::Y, vp.h);
    }
    h
}

fn dock_area_aceita(els: &[Element], indice: usize, alvo: &str) -> Option<usize> {
    els.iter().enumerate().find_map(|(k, area)| {
        (k != indice && area.id == alvo && area.tag == Tag::DockArea && !area.dock.closed
            && area.dock.enabled && area.dock.accepts_panels).then_some(k)
    })
}

fn preparar_abas(els: &[Element], ui: &mut UiState) {
    let mut grupos: std::collections::BTreeMap<&str, Vec<&Element>> = std::collections::BTreeMap::new();
    for e in els.iter().filter(|e| e.tag == Tag::DockPanel && !e.dock.tab_group.is_empty() && !e.dock.closed) {
        grupos.entry(&e.dock.tab_group).or_default().push(e);
    }
    for (grupo, paineis) in grupos {
        let atual_valido = ui.active_dock_tabs.get(grupo).is_some_and(|id| paineis.iter().any(|e| &e.id == id));
        if !atual_valido {
            let ativo = paineis.iter().find(|e| e.dock.active_tab)
                .or_else(|| paineis.iter().min_by_key(|e| e.dock.tab_index));
            if let Some(e) = ativo { ui.active_dock_tabs.insert(grupo.to_string(), e.id.clone()); }
        }
    }
}

// ============================================================================
// < Fluxo dos filhos >
// ============================================================================

struct Ctx<'a> {
    els: &'a mut [Element],
    caixas: Vec<LayoutBox>,
    /// Elementos de região, que já têm o retângulo definido
    colocado: Vec<bool>,
    vp: Viewport,
    mobile: bool,
}

/// Posiciona os filhos de `pai` dentro de `area`. Devolve a altura que o conteúdo usou
/// (já somada ao padding), para o pai calcular a própria altura quando ela não foi declarada.
/// `altura_conhecida`: false = a altura de `area` ainda é provisória (% de altura vira 0).
fn colocar_filhos(c: &mut Ctx, pai: usize, area: Rect, altura_conhecida: bool) -> f32 {
    let n = c.els.len();
    let fluxo = c.els[pai].flow;
    let filhos = c.els[pai].child_ids.clone();
    let stack = c.mobile && c.els[pai].has_adaptation(AdaptationProperty::StackAdaptation);
    let linha = fluxo.direction == FlowDirection::Row && !stack;
    let overflow = c.els[pai].has_adaptation(AdaptationProperty::OverflowAdaptation);
    let vp = c.vp;

    let pad = fluxo
        .padding
        .map_or(0.0, |m| vp.resolve(m, Axis::X, area.w))
        .max(0.0);
    let interna = Rect {
        x: area.x + pad,
        y: area.y + pad,
        w: (area.w - 2.0 * pad).max(0.0),
        h: (area.h - 2.0 * pad).max(0.0),
    };
    let gap = fluxo
        .gap
        .map_or(0.0, |m| {
            if linha {
                vp.resolve(m, Axis::X, interna.w)
            } else {
                vp.resolve(m, Axis::Y, interna.h)
            }
        })
        .max(0.0);
    let altura_pai = if altura_conhecida { interna.h } else { 0.0 };

    let (mut cx, mut cy) = (interna.x, interna.y);
    let mut maior_h = 0.0f32;
    let mut no_fluxo = 0usize;

    for f in filhos {
        if f >= n || f == pai {
            continue;
        }
        // elementos de região já têm lugar; só arrumam os filhos deles
        if c.colocado[f] {
            let r = rect_de(&c.els[f]);
            colocar_filhos(c, f, r, true);
            continue;
        }

        let cxb = c.caixas[f];
        // largura: a declarada, ou a do pai (coluna) / 0 (linha)
        let mut w = match cxb.w {
            Some(m) => vp.resolve(m, Axis::X, interna.w),
            None if linha => 0.0,
            None => interna.w,
        };
        if let Some(m) = cxb.w {
            if matches!(m.unit, MeasureUnit::Percent | MeasureUnit::Px) {
                w = w.min(interna.w); // % e px ficam contidos no pai
            }
        }
        w = w.max(0.0);
        let h_explicita = cxb.h.map(|m| vp.resolve(m, Axis::Y, altura_pai).max(0.0));

        let absoluto = cxb.x.is_some() || cxb.y.is_some();
        let (mut x, y) = if absoluto {
            (
                interna.x + cxb.x.map_or(0.0, |m| vp.resolve(m, Axis::X, interna.w)),
                interna.y + cxb.y.map_or(0.0, |m| vp.resolve(m, Axis::Y, altura_pai)),
            )
        } else {
            (cx, cy)
        };
        if absoluto {
            let so_viewport = cxb
                .x
                .map_or(true, |m| matches!(m.unit, MeasureUnit::Vw | MeasureUnit::Vh));
            if !so_viewport && x + w > interna.x + interna.w {
                x = (interna.x + interna.w - w).max(interna.x);
            }
        }

        if overflow && !absoluto && ((linha && x + w > interna.x + interna.w + 0.5)
            || (!linha && altura_conhecida && y + h_explicita.unwrap_or(0.0) > interna.y + interna.h + 0.5))
        {
            // OverflowAdaptation: o excesso sai do fluxo em vez de espremer os outros.
            dar_rect(&mut c.els[f], Rect::default());
            c.els[f].open = false;
            continue;
        }
        c.els[f].x = x;
        c.els[f].y = y;
        c.els[f].w = w;
        let usado = colocar_filhos(
            c,
            f,
            Rect { x, y, w, h: h_explicita.unwrap_or(0.0) },
            h_explicita.is_some(),
        );
        let h = h_explicita.unwrap_or(usado);
        c.els[f].h = h;

        if !absoluto {
            no_fluxo += 1;
            if linha {
                cx += w + gap;
                maior_h = maior_h.max(h);
            } else {
                cy += h + gap;
            }
        }
    }

    let conteudo = if no_fluxo == 0 {
        0.0
    } else if linha {
        maior_h
    } else {
        (cy - interna.y - gap).max(0.0)
    };
    conteudo + 2.0 * pad
}

// ============================================================================
// < Layout da janela >
// ============================================================================

/// Calcula x, y, w, h (px), border_radius e font_size (px) de todos os elementos para uma
/// janela de `width` x `height`. Pode ser chamado a cada mudança de tamanho.
pub fn layout(els: &mut [Element], ui: &mut UiState, width: u32, height: u32) {
    if width == 0 || height == 0 || els.is_empty() {
        return;
    }
    let n = els.len();
    let (w, h) = (width as f32, height as f32);

    // a vista de projeto é o tamanho da janela quando a UI abriu
    if ui.design_view_width == 0 || ui.design_view_height == 0 {
        ui.design_view_width = width;
        ui.design_view_height = height;
    }
    let vp = Viewport {
        w,
        h,
        design_w: ui.design_view_width as f32,
        design_h: ui.design_view_height as f32,
    };
    let breakpoint = if ui.responsive_breakpoint != 0 {
        ui.responsive_breakpoint
    } else {
        DEFAULT_RESPONSIVE_BREAKPOINT
    };
    // Phone mode: a portrait place (height greater than width) adapts as a phone,
    // even before the width breakpoint. Adaptation properties decide how each
    // element behaves inside that mode.
    let portrait_phone = h > w;
    let mobile = ui.layout_mode == LayoutMode::Mobile
        || (ui.layout_mode == LayoutMode::Auto
            && ui.responsive_enabled
            && (portrait_phone || w < breakpoint as f32));
    ui.mobile_mode = mobile;
    ui.layout_width = width;
    ui.layout_height = height;
    preparar_abas(els, ui);

    let caixas: Vec<LayoutBox> = els.iter().map(|e| caixa(e, mobile)).collect();

    // 1) quanto de cada borda as regiões ocupam
    let (mut head, mut foot, mut baixo, mut esquerda, mut direita) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for (i, e) in els.iter().enumerate() {
        if e.auto_generated {
            continue;
        }
        if e.dock.closed { continue; }
        if bloco_oculto(e, ui) { continue; }
        let cx = &caixas[i];
        match e.tag {
            Tag::Head => head += cx.h.map_or(vp.vh(DEFAULT_HEAD_VH), |m| vp.resolve(m, Axis::Y, h)),
            Tag::Foot => foot += cx.h.map_or(vp.vh(DEFAULT_FOOT_VH), |m| vp.resolve(m, Axis::Y, h)),
            _ => {}
        }
        let reg = regiao(e);
        if reg == "top" && e.tag != Tag::Head {
            head += cx.h.map_or(vp.vh(DEFAULT_HEAD_VH), |m| vp.resolve(m, Axis::Y, h));
        }
        if sidebar_tag(e.tag) && (reg == "left" || reg == "right" || e.layout_block == LayoutBlock::Auto) {
            let sw = largura_lateral(e, cx, &vp);
            if !mobile {
                if lado_direito(e) {
                    direita += sw;
                } else {
                    esquerda += sw;
                }
            }
        } else if !mobile && (reg == "left" || reg == "right") {
            let dw = if e.dock.enabled { largura_lateral(e, cx, &vp) } else {
                cx.w.map_or(vp.vw(DEFAULT_SIDEBAR_VW), |m| vp.resolve(m, Axis::X, w))
            };
            if reg == "right" {
                direita += dw;
            } else {
                esquerda += dw;
            }
        }
        if bottom_dock(e) && reg == "baixo_nunca_casa" {
            // (placeholder para manter a simetria com a região "bottom", abaixo)
        }
        if bottom_dock(e) && reg == "bottom" {
            baixo += altura_baixo(e, cx, &vp);
        }
    }

    // 2) o que sobra é o Body
    let body_y = head;
    let body_h = (h - head - foot - baixo).max(0.0);
    let body_x = if mobile { 0.0 } else { esquerda };
    let body_w = (w - if mobile { 0.0 } else { esquerda + direita }).max(0.0);
    let body = Rect { x: body_x, y: body_y, w: body_w, h: body_h };

    // 3) posiciona as regiões
    let mut colocado = vec![false; n];
    let mut cursor_baixo = h - foot;
    let mut cursor_cima = 0.0f32;
    let (mut cursor_lateral_esquerda, mut cursor_lateral_direita) = (0.0f32, 0.0f32);
    for i in 0..n {
        if els[i].auto_generated {
            continue;
        }
        if bloco_oculto(&els[i], ui) {
            dar_rect(&mut els[i], Rect::default());
            colocado[i] = true;
            continue;
        }
        if els[i].dock.closed {
            dar_rect(&mut els[i], Rect::default());
            colocado[i] = true;
            continue;
        }
        if els[i].tag == Tag::DockPanel && dock_area_aceita(els, i, &els[i].dock.target_area).is_some() {
            continue; // copia a área alvo, no passo 4
        }
        let reg = regiao(&els[i]).to_string();
        let tag = els[i].tag;
        let cx = caixas[i];
        let aberto_docks = if mobile && ui.mobile_docks_hamburger && dock_lateral(&els[i]) {
            painel_mobile_aberto(ui, i, reg == "right")
        } else {
            true
        };

        if els[i].dock.floating {
            let mut fw = if els[i].dock.width > 0.0 { vp.vw(els[i].dock.width) } else { vp.vw(DEFAULT_SIDEBAR_VW * 2.0) };
            let mut fh = if els[i].dock.height > 0.0 { vp.vh(els[i].dock.height) } else { vp.vh(DEFAULT_BOTTOM_DOCK_VH) };
            if let Some(m) = cx.w { fw = vp.resolve(m, Axis::X, w); }
            if let Some(m) = cx.h { fh = vp.resolve(m, Axis::Y, h); }
            fw = limitar_largura_dock(&els[i], fw, &vp).min(w);
            if els[i].dock.min_height > 0.0 { fh = fh.max(vp.vh(els[i].dock.min_height)); }
            if els[i].dock.max_height > 0.0 { fh = fh.min(vp.vh(els[i].dock.max_height)); }
            fh = fh.min(h);
            let x = vp.vw(els[i].dock.float_x).clamp(0.0, (w - fw).max(0.0));
            let y = vp.vh(els[i].dock.float_y).clamp(0.0, (h - fh).max(0.0));
            let header = vp.vh(3.0).min(fh);
            let fh = if els[i].dock.collapsed { header } else { fh };
            dar_rect(&mut els[i], Rect { x, y, w: fw, h: fh });
            els[i].open = !els[i].dock.collapsed;
        } else if tag == Tag::Head || reg == "top" || reg == "head" {
            let altura = cx.h.map_or(vp.vh(DEFAULT_HEAD_VH), |m| vp.resolve(m, Axis::Y, h));
            dar_rect(&mut els[i], Rect { x: 0.0, y: cursor_cima, w, h: altura });
            cursor_cima += altura;
        } else if tag == Tag::Foot || reg == "foot" {
            dar_rect(&mut els[i], Rect { x: 0.0, y: h - foot, w, h: foot });
        } else if bottom_dock(&els[i]) && reg == "bottom" {
            let mut dh = altura_baixo(&els[i], &cx, &vp);
            if els[i].dock.min_height > 0.0 && dh < vp.vh(els[i].dock.min_height) {
                dh = vp.vh(els[i].dock.min_height);
            }
            if els[i].dock.max_height > 0.0 && dh > vp.vh(els[i].dock.max_height) {
                dh = vp.vh(els[i].dock.max_height);
            }
            let dh = if els[i].dock.collapsed { vp.vh(3.0).min(dh) } else { dh };
            dar_rect(&mut els[i], Rect { x: 0.0, y: cursor_baixo - dh, w, h: dh });
            els[i].open = !els[i].dock.collapsed;
            cursor_baixo -= dh;
        } else if tag == Tag::Body || reg == "center" {
            if matches!(tag, Tag::DockArea | Tag::DockPanel | Tag::SpecialDock) {
                els[i].open = !els[i].dock.collapsed;
                let bh = if els[i].dock.collapsed { vp.vh(3.0).min(body.h) } else { body.h };
                dar_rect(&mut els[i], Rect { h: bh, ..body });
            } else {
                dar_rect(&mut els[i], body);
            }
        } else if dock_lateral(&els[i]) {
            let mut dw = limitar_largura_dock(&els[i], largura_lateral(&els[i], &cx, &vp), &vp);
            if mobile && dw > w * MOBILE_MAX_FRACTION {
                dw = w * MOBILE_MAX_FRACTION;
            }
            let x = if reg == "right" {
                let x = w - cursor_lateral_direita - dw;
                cursor_lateral_direita += dw;
                x
            } else {
                let x = cursor_lateral_esquerda;
                cursor_lateral_esquerda += dw;
                x
            };
            let dh = if els[i].dock.collapsed { vp.vh(3.0).min(body_h) } else { body_h };
            dar_rect(&mut els[i], Rect { x, y: body_y, w: dw, h: dh });
            els[i].open = aberto_docks;
        } else if sidebar_tag(tag) {
            let mut sw = limitar_largura_dock(&els[i], largura_lateral(&els[i], &cx, &vp), &vp);
            if mobile && sw > w * MOBILE_MAX_FRACTION {
                sw = w * MOBILE_MAX_FRACTION;
            }
            let mini = mobile
                && (els[i].has_adaptation(AdaptationProperty::LeftSideAdaptation)
                    || els[i].has_adaptation(AdaptationProperty::RightSideAdaptation));
            if mini {
                // LeftSide/RightSide: mini sidebar, bem mini mesmo.
                sw = (w * 0.12).clamp(48.0, 72.0).min(w);
            }
            let direita_ = lado_direito(&els[i]);
            let x = if direita_ {
                let x = w - cursor_lateral_direita - sw;
                cursor_lateral_direita += sw;
                x
            } else {
                let x = cursor_lateral_esquerda;
                cursor_lateral_esquerda += sw;
                x
            };
            dar_rect(&mut els[i], Rect { x, y: body_y, w: sw, h: body_h });
            els[i].open = if mini {
                true
            } else if mobile
                && (ui.mobile_sidebars_hamburger
                    || els[i].has_adaptation(AdaptationProperty::LeftAdaptation)
                    || els[i].has_adaptation(AdaptationProperty::RightAdaptation))
            {
                painel_mobile_aberto(ui, i, direita_)
            } else {
                true
            };
        } else if reg == "left" || reg == "right" {
            let mut dw = if mobile {
                largura_lateral(&els[i], &cx, &vp)
            } else if reg == "left" {
                esquerda
            } else {
                direita
            };
            if mobile && dw > w * MOBILE_MAX_FRACTION {
                dw = w * MOBILE_MAX_FRACTION;
            }
            let x = if reg == "right" { w - dw } else { 0.0 };
            dar_rect(&mut els[i], Rect { x, y: body_y, w: dw, h: body_h });
            els[i].open = aberto_docks;
        } else {
            continue; // não é região: entra no fluxo
        }
        colocado[i] = true;
    }

    // 4) docks que copiam a área de outro elemento
    for i in 0..n {
        if els[i].auto_generated || els[i].dock.closed || els[i].tag != Tag::DockPanel || els[i].dock.target_area.is_empty() {
            continue;
        }
        let alvo = els[i].dock.target_area.clone();
        if let Some(k) = dock_area_aceita(els, i, &alvo) {
            let r = rect_de(&els[k]);
            let group: Vec<usize> = (0..n).filter(|&j| j != i
                && els[j].tag == Tag::DockPanel && !els[j].dock.closed
                && els[j].dock.target_area == alvo
                && els[j].dock.tab_group.is_empty()
                && els[i].dock.tab_group.is_empty()).collect();
            let (x, y, w, mut h) = if els[i].dock.tab_group.is_empty() {
                let mut panels = group;
                panels.push(i);
                panels.sort_by_key(|&j| (els[j].dock.tab_index, j));
                let pos = panels.iter().position(|&j| j == i).unwrap_or(0);
                let pesos: Vec<f32> = panels.iter().map(|&j| if els[j].dock.split_ratio > 0.0 { els[j].dock.split_ratio } else { 1.0 }).collect();
                let total: f32 = pesos.iter().sum();
                let inicio: f32 = pesos.iter().take(pos).sum::<f32>() / total.max(f32::EPSILON);
                let fracao = pesos[pos] / total.max(f32::EPSILON);
                if els[k].dock.orientation == "horizontal" {
                    (r.x + r.w * inicio, r.y, r.w * fracao, r.h)
                } else {
                    (r.x, r.y + r.h * inicio, r.w, r.h * fracao)
                }
            } else {
                (r.x, r.y, r.w, r.h)
            };
            if !els[i].dock.tab_group.is_empty() {
                let bar = vp.vh(3.0).max(20.0).min(h);
                h = (h - bar).max(0.0);
            }
            let header = vp.vh(3.0).max(20.0).min(r.h);
            let collapsed = els[i].dock.collapsed;
            let y = if els[i].dock.tab_group.is_empty() { y } else { y + header };
            dar_rect(&mut els[i], Rect { x, y, w, h: if collapsed { header.min(h) } else { h } });
            els[i].open = !collapsed;
            colocado[i] = true;
        }
    }

    // 5) a árvore: cada raiz recebe a janela; os filhos que não são região fluem dentro do Body
    let raizes: Vec<usize> = (0..n).filter(|&i| els[i].parent.is_none()).collect();
    let mut ctx = Ctx { els, caixas, colocado, vp, mobile };
    for r in raizes {
        let area = if ctx.colocado[r] {
            rect_de(&ctx.els[r])
        } else {
            dar_rect(&mut ctx.els[r], Rect { x: 0.0, y: 0.0, w, h });
            ctx.colocado[r] = true;
            body
        };
        colocar_filhos(&mut ctx, r, area, true);
    }

    // 6) adaptação: balão, área segura, teclado virtual e recolhimento
    for (i, e) in ctx.els.iter_mut().enumerate() {
        if e.has_adaptation(AdaptationProperty::CollapseAdaptation) && e.dock.collapsed {
            e.h = e.h.min(vp.vh(3.0).max(20.0));
        }
        if mobile && e.has_adaptation(AdaptationProperty::BalloonAdaptation) && e.w > 0.0 {
            // BalloonAdaptation: flutua por cima e no celular pode virar painel maior.
            e.w = e.w.max((w * 0.92).min(520.0)).min(w);
            e.x = e.x.clamp(0.0, (w - e.w).max(0.0));
            e.y = e.y.clamp(0.0, (h - e.h).max(0.0));
        }
        if mobile && e.has_adaptation(AdaptationProperty::SafeAreaAdaptation) && e.w > 0.0 {
            let inset = 8.0;
            e.x = e.x.clamp(inset, (w - e.w - inset).max(inset));
            e.y = e.y.clamp(inset, (h - e.h - inset).max(inset));
        }
        if mobile
            && e.has_adaptation(AdaptationProperty::KeyboardAdaptation)
            && ui.focused_id == i as i32
        {
            // Sobe para não ficar atrás do teclado virtual.
            e.y = e.y.min((h * 0.45 - e.h).max(0.0));
        }
    }

    // 7) portrait phone adaptation for elements carrying an adaptation
    // property, and for their children. The property says the element adapts;
    // height greater than width says this is the phone place where it happens.
    let mut adapted_chain = vec![false; n];
    for i in 0..n {
        adapted_chain[i] = !ctx.els[i].adaptation.is_empty()
            || ctx.els[i].parent.is_some_and(|parent| adapted_chain[parent]);
    }
    if mobile {
        let mini_sidebars: Vec<Rect> = ctx
            .els
            .iter()
            .filter(|e| {
                sidebar_tag(e.tag)
                    && (e.has_adaptation(AdaptationProperty::LeftSideAdaptation)
                        || e.has_adaptation(AdaptationProperty::RightSideAdaptation))
            })
            .map(rect_de)
            .collect();
        let left_reserved = mini_sidebars
            .iter()
            .filter(|r| r.x <= w / 2.0)
            .map(|r| r.x + r.w)
            .fold(0.0f32, f32::max);
        let right_reserved = mini_sidebars
            .iter()
            .filter(|r| r.x > w / 2.0)
            .map(|r| w - r.x)
            .fold(0.0f32, f32::max);

        for i in 0..n {
            if !adapted_chain[i] || ctx.els[i].w <= 0.0 {
                continue;
            }
            let parent = ctx.els[i].parent;
            let parent_is_mini_sidebar = parent.is_some_and(|parent| {
                sidebar_tag(ctx.els[parent].tag)
                    && (ctx.els[parent].has_adaptation(AdaptationProperty::LeftSideAdaptation)
                        || ctx.els[parent].has_adaptation(AdaptationProperty::RightSideAdaptation))
            });
            if parent_is_mini_sidebar {
                let area = rect_de(&ctx.els[parent.unwrap()]);
                ctx.els[i].x = area.x + 4.0;
                ctx.els[i].w = (area.w - 8.0).max(0.0);
            } else if parent.is_some() {
                // Content beside a mini sidebar starts after it instead of
                // sliding underneath it, and text can use the remaining width.
                let min_x = if left_reserved > 0.0 { left_reserved + 8.0 } else { 8.0 };
                let max_right = w - if right_reserved > 0.0 { right_reserved + 8.0 } else { 8.0 };
                if ctx.els[i].x < min_x {
                    ctx.els[i].x = min_x;
                }
                if ctx.els[i].tag == Tag::Text && !ctx.els[i].label.is_empty() {
                    ctx.els[i].w = ctx.els[i].w.max(max_right - ctx.els[i].x);
                }
                ctx.els[i].w = ctx.els[i].w.min((max_right - ctx.els[i].x).max(0.0));
            }
            ctx.els[i].x = ctx.els[i].x.clamp(0.0, (w - ctx.els[i].w).max(0.0));
        }
    }

    // 8) raio e fonte em pixels
    for (i, e) in ctx.els.iter_mut().enumerate() {
        e.border_radius = e
            .layout
            .radius
            .map_or(0.0, |m| vp.resolve(m, Axis::X, e.w.min(e.h)))
            .max(0.0);
        e.font_size = e.layout.font.map_or(vp.vh(DEFAULT_FONT_VH), |m| vp.resolve(m, Axis::Y, e.h));
        if mobile && adapted_chain[i] && !e.label.is_empty() && e.w > 0.0 {
            // In portrait, vh font sizes grow with the tall screen while the
            // width shrinks. Fit adapted text to the width it really has.
            let chars = e.label.chars().count().max(1) as f32;
            let scale = (((e.w - 8.0).max(0.0)) / (chars * 6.0)).floor();
            if scale >= 1.0 {
                e.font_size = e.font_size.min((scale + 0.49) * 7.0);
            } else {
                e.font_size = e.font_size.min(7.0);
            }
        }
    }
}

/// Muda o modo (automático, desktop ou mobile)
pub fn set_layout_mode(ui: &mut UiState, mode: LayoutMode) {
    ui.layout_mode = mode;
}

#[cfg(test)]
mod testes {
    use super::*;
    use super::super::hamster_parse::parse_frontend;

    const REGIOES: &str = "\
[ELEMENT_0]
tag=window
id=janela
[ELEMENT_1]
parent_index=0
tag=head
id=topo
height=6vh
[ELEMENT_2]
parent_index=0
tag=foot
id=rodape
height=4vh
[ELEMENT_3]
parent_index=0
tag=sidebar
id=lateral
width=14vw
[ELEMENT_4]
parent_index=0
tag=body
id=corpo
";

    fn calcular(texto: &str, w: u32, h: u32) -> Vec<Element> {
        let mut r = parse_frontend(texto);
        assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        let mut ui = UiState::default();
        layout(&mut r.elements, &mut ui, w, h);
        r.elements
    }

    fn quase(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-2
    }

    fn rects(e: &Element) -> (f32, f32, f32, f32) {
        (e.x, e.y, e.w, e.h)
    }

    fn sobrepoe(a: &Element, b: &Element) -> bool {
        a.x < b.x + b.w - 0.001 && b.x < a.x + a.w - 0.001 && a.y < b.y + b.h - 0.001 && b.y < a.y + a.h - 0.001
    }

    #[test]
    fn regioes_dividem_a_janela_sem_se_sobrepor() {
        let e = calcular(REGIOES, 1000, 500);
        assert_eq!(rects(&e[0]), (0.0, 0.0, 1000.0, 500.0)); // a janela
        assert_eq!(rects(&e[1]), (0.0, 0.0, 1000.0, 30.0)); // head 6vh
        assert_eq!(rects(&e[2]), (0.0, 480.0, 1000.0, 20.0)); // foot 4vh
        assert_eq!(rects(&e[3]), (0.0, 30.0, 140.0, 450.0)); // sidebar 14vw
        assert_eq!(rects(&e[4]), (140.0, 30.0, 860.0, 450.0)); // body: o que sobrou
        assert!(e[3].open);
        for a in 1..5 {
            for b in (a + 1)..5 {
                assert!(!sobrepoe(&e[a], &e[b]), "{} x {}", a, b);
            }
        }
    }

    fn com_botoes(extra_body: &str) -> String {
        format!(
            "{}{}\
[ELEMENT_5]\nparent_index=4\ntag=button\nid=b1\nwidth=8vw\nheight=5vh\n\
[ELEMENT_6]\nparent_index=4\ntag=button\nid=b2\nwidth=8vw\nheight=5vh\n\
[ELEMENT_7]\nparent_index=4\ntag=button\nid=b3\nwidth=8vw\nheight=5vh\n",
            REGIOES.replace("id=corpo\n", &format!("id=corpo\n{}", extra_body)),
            ""
        )
    }

    #[test]
    fn filhos_sem_posicao_ficam_um_embaixo_do_outro() {
        let e = calcular(&com_botoes("gap=1vh\n"), 1000, 500);
        // 5vh = 25 px, gap 1vh = 5 px, começando no topo do body (x=140, y=30)
        assert_eq!(rects(&e[5]), (140.0, 30.0, 80.0, 25.0));
        assert_eq!(rects(&e[6]), (140.0, 60.0, 80.0, 25.0));
        assert_eq!(rects(&e[7]), (140.0, 90.0, 80.0, 25.0));
        assert!(!sobrepoe(&e[5], &e[6]) && !sobrepoe(&e[6], &e[7]));
    }

    #[test]
    fn mudar_o_tamanho_da_janela_escala_tudo_sem_sobrepor() {
        let texto = com_botoes("gap=1vh\n");
        let mut r = parse_frontend(&texto);
        let mut ui = UiState::default();
        layout(&mut r.elements, &mut ui, 1000, 500);
        let antes: Vec<(f32, f32, f32, f32)> = r.elements.iter().map(rects).collect();

        layout(&mut r.elements, &mut ui, 2000, 1000);
        for (i, e) in r.elements.iter().enumerate() {
            let (x, y, w, h) = antes[i];
            assert!(quase(e.x, x * 2.0) && quase(e.y, y * 2.0), "pos {}", i);
            assert!(quase(e.w, w * 2.0) && quase(e.h, h * 2.0), "tam {}", i);
        }
        // e agora menor, em outra proporção
        layout(&mut r.elements, &mut ui, 600, 900);
        assert!(!sobrepoe(&r.elements[5], &r.elements[6]));
        assert!(!sobrepoe(&r.elements[6], &r.elements[7]));
        assert!(quase(r.elements[5].w, 600.0 * 0.08));
    }

    #[test]
    fn fluxo_em_linha_com_gap() {
        let e = calcular(&com_botoes("flex_direction=row\ngap=1vw\n"), 1000, 500);
        // 8vw = 80 px, gap 1vw = 10 px
        assert!(quase(e[5].x, 140.0) && quase(e[6].x, 230.0) && quase(e[7].x, 320.0));
        assert!(quase(e[5].y, 30.0) && quase(e[6].y, 30.0));
        assert!(!sobrepoe(&e[5], &e[6]) && !sobrepoe(&e[6], &e[7]));
    }

    #[test]
    fn bloco_sem_altura_cresce_para_caber_os_filhos() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=body\n\
[ELEMENT_2]\nparent_index=1\ntag=divbox\nid=caixa\n\
[ELEMENT_3]\nparent_index=2\ntag=button\nwidth=8vw\nheight=5vh\n\
[ELEMENT_4]\nparent_index=2\ntag=button\nwidth=8vw\nheight=5vh\n\
[ELEMENT_5]\nparent_index=1\ntag=button\nwidth=8vw\nheight=5vh\n";
        let e = calcular(texto, 1000, 500);
        // a caixa tem 2 botões de 25 px: 50 px; o botão seguinte começa logo depois dela
        assert!(quase(e[2].h, 50.0), "{}", e[2].h);
        assert!(quase(e[5].y, e[2].y + 50.0));
        assert!(!sobrepoe(&e[2], &e[5]));
        assert!(quase(e[2].w, 1000.0)); // sem largura: a do pai
    }

    #[test]
    fn posicao_absoluta_e_relativa_ao_pai() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=body\n\
[ELEMENT_2]\nparent_index=1\ntag=button\nleft=10vw\ntop=20vh\nwidth=8vw\nheight=5vh\n\
[ELEMENT_3]\nparent_index=1\ntag=button\nwidth=8vw\nheight=5vh\n";
        let e = calcular(texto, 1000, 500);
        assert_eq!(rects(&e[2]), (100.0, 100.0, 80.0, 25.0));
        // o botão absoluto não ocupa lugar no fluxo: o outro começa no topo
        assert_eq!(rects(&e[3]), (0.0, 0.0, 80.0, 25.0));
    }

    #[test]
    fn padding_e_porcentagem() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=body\npadding=2vw\n\
[ELEMENT_2]\nparent_index=1\ntag=button\nwidth=50%\nheight=10%\n";
        let e = calcular(texto, 1000, 500);
        // padding 2vw = 20 px: o filho começa em (20, 20); a área interna é 960 x 460
        assert!(quase(e[2].x, 20.0) && quase(e[2].y, 20.0));
        assert!(quase(e[2].w, 480.0) && quase(e[2].h, 46.0));
    }

    #[test]
    fn porcentagem_e_px_nao_passam_do_pai_mas_vw_passa() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=body\n\
[ELEMENT_2]\nparent_index=1\ntag=button\nwidth=150%\nheight=5vh\n\
[ELEMENT_3]\nparent_index=1\ntag=button\nwidth=130vw\nheight=5vh\n";
        let e = calcular(texto, 1000, 500);
        assert!(quase(e[2].w, 1000.0)); // limitado ao pai
        assert!(quase(e[3].w, 1300.0)); // vw segue a janela
    }

    #[test]
    fn px_acompanha_a_vista_de_projeto() {
        let texto = "[ELEMENT_0]\ntag=window\n[ELEMENT_1]\nparent_index=0\ntag=body\n[ELEMENT_2]\nparent_index=1\ntag=button\nwidth=100px\nheight=50px\n";
        let mut r = parse_frontend(texto);
        let mut ui = UiState::default();
        layout(&mut r.elements, &mut ui, 1000, 500);
        assert!(quase(r.elements[2].w, 100.0) && quase(r.elements[2].h, 50.0));
        layout(&mut r.elements, &mut ui, 2000, 1000);
        assert!(quase(r.elements[2].w, 200.0) && quase(r.elements[2].h, 100.0));
    }

    #[test]
    fn raio_e_fonte_viram_pixels() {
        let texto = "[ELEMENT_0]\ntag=window\n[ELEMENT_1]\nparent_index=0\ntag=body\n[ELEMENT_2]\nparent_index=1\ntag=button\nwidth=8vw\nheight=5vh\nborder_radius=0.5vw\nfont_size=2vh\n[ELEMENT_3]\nparent_index=1\ntag=button\nwidth=8vw\nheight=5vh\n";
        let e = calcular(texto, 1000, 500);
        assert!(quase(e[2].border_radius, 5.0) && quase(e[2].font_size, 10.0));
        assert!(quase(e[3].border_radius, 0.0) && quase(e[3].font_size, 10.0)); // fonte padrão: 2vh
    }

    #[test]
    fn dock_de_baixo_e_a_area_do_body() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=head\nheight=6vh\n\
[ELEMENT_2]\nparent_index=0\ntag=foot\nheight=4vh\n\
[ELEMENT_3]\nparent_index=0\ntag=timeline\ndock_region=bottom\nheight=25vh\n\
[ELEMENT_4]\nparent_index=0\ntag=body\n";
        let e = calcular(texto, 1000, 500);
        assert_eq!(rects(&e[3]), (0.0, 355.0, 1000.0, 125.0)); // logo acima do foot
        assert_eq!(rects(&e[4]), (0.0, 30.0, 1000.0, 325.0)); // 500 - 30 - 20 - 125
        assert!(!sobrepoe(&e[3], &e[4]) && !sobrepoe(&e[3], &e[2]));
    }

    #[test]
    fn modo_mobile_limita_a_sidebar_e_o_body_ocupa_tudo() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=sidebar\nwidth=90vw\n\
[ELEMENT_2]\nparent_index=0\ntag=body\n";
        let mut r = parse_frontend(texto);
        let mut ui = UiState { responsive_enabled: true, ..UiState::default() };
        layout(&mut r.elements, &mut ui, 600, 400);
        assert!(ui.mobile_mode);
        assert!(quase(r.elements[1].w, 600.0 * 0.82)); // 90vw = 540 > 82%
        assert_eq!(rects(&r.elements[2]), (0.0, 0.0, 600.0, 400.0));
        assert!(r.elements[1].open);

        ui.mobile_sidebars_hamburger = true;
        layout(&mut r.elements, &mut ui, 600, 400);
        assert!(!r.elements[1].open); // só abre pelo hamburger

        // janela grande: volta ao desktop
        layout(&mut r.elements, &mut ui, 1000, 400);
        assert!(!ui.mobile_mode);
        assert!(quase(r.elements[1].w, 900.0));
    }

    #[test]
    fn medidas_mobile_tem_prioridade_no_modo_mobile() {
        let texto = "\
[ELEMENT_0]\ntag=window\n\
[ELEMENT_1]\nparent_index=0\ntag=body\n\
[ELEMENT_2]\nparent_index=1\ntag=button\nwidth=8vw\nheight=5vh\nmobile_width=90vw\n";
        let mut r = parse_frontend(texto);
        let mut ui = UiState { responsive_enabled: true, ..UiState::default() };
        layout(&mut r.elements, &mut ui, 1000, 500);
        assert!(quase(r.elements[2].w, 80.0));
        layout(&mut r.elements, &mut ui, 500, 500);
        assert!(quase(r.elements[2].w, 450.0));
    }

    #[test]
    fn modo_forcado_e_janela_vazia() {
        let mut r = parse_frontend("[ELEMENT_0]\ntag=window\n");
        let mut ui = UiState::default();
        set_layout_mode(&mut ui, LayoutMode::Mobile);
        layout(&mut r.elements, &mut ui, 1000, 500);
        assert!(ui.mobile_mode);
        let antes = ui.clone();
        layout(&mut r.elements, &mut ui, 0, 500); // tamanho zero: ignora
        assert_eq!(ui, antes);
    }

    #[test]
    fn elemento_orfao_nao_trava_nem_some() {
        // sem window: o primeiro é a raiz; o filho solto também vira raiz
        let e = calcular("[ELEMENT_0]\ntag=body\n[ELEMENT_1]\ntag=button\nwidth=8vw\nheight=5vh\n", 1000, 500);
        assert_eq!(rects(&e[0]), (0.0, 0.0, 1000.0, 500.0));
        assert!(quase(e[1].w, 1000.0 * 0.08) || e[1].w == 1000.0);
    }

    #[test]
    fn portrait_phone_adapts_text_and_mini_sidebar_children() {
        let texto = "[ELEMENT_0]\ntag=head\nid=title\nlabel=VULKANFOX SIMPLE 2D\nheight=12vh\nfont_size=4vh\nadaptation=UpAdaptation\n[ELEMENT_1]\ntag=sidebarleft\nid=menu\nwidth=18vw\nadaptation=LeftSideAdaptation\n[ELEMENT_2]\nparent_index=1\ntag=button\nid=close\nlabel=CLOSE\nleft=2vw\ntop=20vh\nwidth=14vw\nheight=8vh\n[ELEMENT_3]\ntag=main\nid=content\nadaptation=MainAdaptation\n[ELEMENT_4]\nparent_index=3\ntag=heading\nid=hello\nlabel=HELLO WOLFSTORM\nleft=4vw\ntop=6vh\nwidth=50vw\nheight=10vh\nfont_size=5vh\n[ELEMENT_5]\ntag=foot\nid=footer\nlabel=VULKANFOX 2D\nheight=8vh\nadaptation=FootAdaptation\n";
        let mut e = parse_frontend(texto).elements;
        let mut ui = UiState::default();
        ui.responsive_enabled = true;
        layout(&mut e, &mut ui, 390, 844);
        assert!(ui.mobile_mode);
        assert!(e[2].x >= e[1].x && e[2].x + e[2].w <= e[1].x + e[1].w);
        assert!(e[4].x >= e[1].x + e[1].w);
        assert!(e[4].x + e[4].w <= 390.0);
        for element in &e {
            if !element.label.is_empty() {
                let scale = ((element.font_size / 7.0).round()).clamp(1.0, 6.0);
                let text_w = element.label.chars().count() as f32 * 6.0 * scale;
                assert!(text_w <= element.w, "{} text {} > box {}", element.id, text_w, element.w);
            }
        }
    }

    #[test]
    fn phone_and_computer_buttons_force_layout_mode() {
        let texto = "[ELEMENT_0]\ntag=head\nid=title\nlabel=VULKANFOX SIMPLE 2D\nheight=12vh\nfont_size=4vh\nadaptation=UpAdaptation\n[ELEMENT_1]\ntag=main\nid=content\nadaptation=MainAdaptation\n";
        let mut e = parse_frontend(texto).elements;
        let mut ui = UiState::default();
        ui.responsive_enabled = true;
        set_layout_mode(&mut ui, LayoutMode::Mobile);
        layout(&mut e, &mut ui, 1280, 800);
        assert!(ui.mobile_mode);
        let scale = ((e[0].font_size / 7.0).round()).clamp(1.0, 6.0);
        assert!(e[0].label.chars().count() as f32 * 6.0 * scale <= e[0].w);

        set_layout_mode(&mut ui, LayoutMode::Desktop);
        layout(&mut e, &mut ui, 390, 844);
        assert!(!ui.mobile_mode);
    }

    #[test]
    fn adaptacao_do_dogrock_muda_o_layout_mobile() {
        let texto = "[ELEMENT_0]\ntag=window\n[ELEMENT_1]\nparent_index=0\ntag=sidebarleft\nid=mini\nwidth=30vw\nadaptation=LeftSideAdaptation\n[ELEMENT_2]\nparent_index=0\ntag=main\nid=corpo\nadaptation=MainAdaptation\n[ELEMENT_3]\nparent_index=2\ntag=row\nid=linha\nflex_direction=row\nadaptation=StackAdaptation\n[ELEMENT_4]\nparent_index=3\ntag=button\nwidth=40vw\nheight=5vh\n[ELEMENT_5]\nparent_index=3\ntag=button\nwidth=40vw\nheight=5vh\n";
        let mut r = parse_frontend(texto);
        let mut ui = UiState { responsive_enabled: true, ..UiState::default() };
        layout(&mut r.elements, &mut ui, 400, 800);
        assert!(ui.mobile_mode);
        assert!(r.elements[1].w <= 72.0 && r.elements[1].open);
        assert!(r.elements[5].y > r.elements[4].y);
    }
}
