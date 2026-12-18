//! Hamster — leitor do FrontEnd_Vulkan.txt (o .txt que o WolfTranslate gera).
//!
//! A LINGUAGEM MANDA: este leitor entende o formato do WolfStorm (veja
//! FrontEnd_Vulkan_formato.txt), não o formato antigo do C. Resumo do formato:
//!
//! ```text
//!     # comentário
//!     [ELEMENT_0]
//!     tag=window
//!     id=janela
//!     [ELEMENT_1]
//!     parent_index=0          <- índice do pai (sempre um elemento ANTERIOR)
//!     tag=button
//!     width=8.00vw            <- medidas com unidade: vw, vh, %, px, cm
//!     height=5.00vh
//!     bg_rgba=0.2314,0.5098,0.9647,1.0000
//! ```
//!
//! Regras:
//! - "A UI nunca para": linha ou valor inválido é ignorado e vira um aviso em
//!   `ParseResult::warnings`; o resto do arquivo continua valendo.
//! - Chave repetida: vale a primeira. Chave desconhecida: ignorada (o formato pode crescer).
//! - A engine só LÊ as medidas aqui. Quem calcula posições e tamanhos em pixels é o
//!   HamsterLayout (vw/vh/% são recalculados a cada mudança de tamanho da janela).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

use super::hamster_layers::{
    sort_key, L2D_ELEMENT, L2D_MODAL, L2D_OVERLAY, L2D_STRUCT, L2D_STRUCT_TOP, L2D_TEXT,
    L2D_TRIGGER, LAYER_MAX, LAYER_MIN,
};
use super::hamster_types::{
    AdaptationProperty, Element, FlowDirection, LayoutBlock, Measure, MeasureUnit, Tag,
    MAX_CHILDREN, MAX_ELEMENTS,
};

/// Máximo de avisos guardados (o resto é descartado, para o log não crescer sem limite)
pub const MAX_WARNINGS: usize = 50;

#[derive(Debug, Clone, Default)]
pub struct ParseResult {
    pub elements: Vec<Element>,
    pub warnings: Vec<String>,
}

fn aviso(warnings: &mut Vec<String>, msg: String) {
    if warnings.len() < MAX_WARNINGS {
        warnings.push(msg);
    }
}

// ============================================================================
// < Medidas e cores >
// ============================================================================

/// Lê "8.00vw", "5vh", "50%", "10px" ou "2cm". Número sem unidade usa `padrao`.
pub fn parse_measure(texto: &str, padrao: MeasureUnit) -> Option<Measure> {
    let t = texto.trim();
    if t.is_empty() {
        return None;
    }
    let (numero, unidade) = match t.find(|c: char| c.is_ascii_alphabetic() || c == '%') {
        Some(i) => (&t[..i], &t[i..]),
        None => (t, ""),
    };
    let value: f32 = numero.trim().parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    let unit = match unidade.trim().to_ascii_lowercase().as_str() {
        "" => padrao,
        "vw" => MeasureUnit::Vw,
        "vh" => MeasureUnit::Vh,
        "px" => MeasureUnit::Px,
        "%" => MeasureUnit::Percent,
        "cm" => MeasureUnit::Cm,
        _ => return None,
    };
    Some(Measure { value, unit })
}

/// "r,g,b,a" (floats de 0 a 1)
fn parse_rgba(texto: &str) -> Option<[f32; 4]> {
    let mut cor = [0.0f32; 4];
    let mut partes = texto.split(',');
    for c in cor.iter_mut() {
        *c = partes.next()?.trim().parse().ok()?;
    }
    if partes.next().is_some() {
        return None;
    }
    Some(cor)
}

// ============================================================================
// < Tags e camadas >
// ============================================================================

/// Nome do elemento no WolfStorm (minúsculas) → tag da engine.
/// Controles interativos desenham como Button; textos como Text; o resto é um bloco (Div).
pub fn tag_from_name(nome: &str) -> Tag {
    match nome.trim().to_ascii_lowercase().as_str() {
        "head" | "appbar" => Tag::Head,
        "foot" | "bottomnavigation" | "taskbar" | "statusbar" => Tag::Foot,
        "body" | "main" | "workspace" => Tag::Body,
        "sidebar" | "navigationdrawer" => Tag::Sidebar,
        "sidebarleft" | "sidebar_left" => Tag::SidebarLeft,
        "sidebarright" | "sidebar_right" => Tag::SidebarRight,
        "dropdown" | "dropdownleft" | "dropdownright" | "dropdownup" | "dropdowndown" | "select" => Tag::Dropdown,
        "hamburger" | "hamburgerup" | "hamburgerdown" => Tag::HamburgerButton,
        "hamburgerleft" | "hamburger_left" => Tag::HamburgerLeft,
        "hamburgerright" | "hamburger_right" => Tag::HamburgerRight,
        "dockarea" => Tag::DockArea,
        "dockpanel" => Tag::DockPanel,
        "specialdock" => Tag::SpecialDock,
        "timeline" => Tag::Timeline,
        "viewport" | "body3d" => Tag::Body3d,
        "layer" => Tag::Layer,
        "message" => Tag::Message,
        "text" | "label" | "heading" | "paragraph" | "tooltip" | "toast" => Tag::Text,
        "button" | "link" | "input" | "searchbox" | "textarea" | "editor" | "checkbox"
        | "radiobutton" | "toggle" | "slider" | "spinner" | "selectoption"
        | "progress" | "knob" | "colorpicker" | "datepicker" | "fileinput" | "scrollbar"
        | "menuitem" => Tag::Button,
        // window, divbox, groupbox, form, table..., e qualquer outro: bloco genérico
        _ => Tag::Div,
    }
}

fn layout_block_from_name(nome: &str) -> LayoutBlock {
    match nome.trim().to_ascii_lowercase().as_str() {
        "bloco_cima" | "top" | "head" => LayoutBlock::Top,
        "bloco_esquerdo" | "left" => LayoutBlock::Left,
        "bloco_direito" | "right" => LayoutBlock::Right,
        "bloco_baixo" | "bottom" => LayoutBlock::Bottom,
        "bloco_centro" | "center" => LayoutBlock::Center,
        _ => LayoutBlock::Auto,
    }
}

/// Camada padrão de cada tag (a linguagem ainda não declara camadas por elemento)
pub fn default_layer(tag: Tag, open: bool) -> i32 {
    match tag {
        Tag::Button => L2D_ELEMENT,
        Tag::Text | Tag::Message => L2D_TEXT,
        Tag::WindowControl => L2D_STRUCT_TOP,
        Tag::Dropdown | Tag::DropdownButton | Tag::HamburgerButton | Tag::HamburgerLeft | Tag::HamburgerRight => {
            if open {
                L2D_OVERLAY
            } else {
                L2D_TRIGGER
            }
        }
        Tag::ConnectedBox | Tag::FlyingBox => L2D_OVERLAY,
        Tag::FullBox => L2D_MODAL,
        _ => L2D_STRUCT,
    }
}

// ============================================================================
// < Um elemento >
// ============================================================================

type Secao<'a> = HashMap<&'a str, &'a str>;

fn texto(sec: &Secao, chave: &str) -> String {
    sec.get(chave).copied().unwrap_or("").to_string()
}

fn primeiro<'a>(sec: &Secao<'a>, chaves: &[&str]) -> Option<&'a str> {
    chaves.iter().find_map(|c| sec.get(c).copied())
}

fn numero(sec: &Secao, chave: &str) -> f32 {
    sec.get(chave)
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

fn verdadeiro(sec: &Secao, chave: &str) -> bool {
    sec.get(chave).map_or(false, |v| v.starts_with("true"))
}

/// Lê uma medida. Chave ausente = None (sem aviso); valor inválido = None + aviso.
fn medida(
    sec: &Secao,
    chaves: &[&str],
    padrao: MeasureUnit,
    idx: usize,
    warnings: &mut Vec<String>,
) -> Option<Measure> {
    let valor = primeiro(sec, chaves)?;
    let m = parse_measure(valor, padrao);
    if m.is_none() {
        aviso(
            warnings,
            format!("[parse] elemento {}: valor inválido em {}='{}'", idx, chaves[0], valor),
        );
    }
    m
}

fn parse_element(idx: usize, sec: &Secao, warnings: &mut Vec<String>) -> Element {
    let mut e = Element::default();
    e.element_index = idx as i32;
    e.tag = tag_from_name(sec.get("tag").copied().unwrap_or(""));
    e.mobile_only = matches!(e.tag, Tag::HamburgerLeft | Tag::HamburgerRight);
    e.layout_block = sec.get("layout_block")
        .or_else(|| sec.get("layout_region"))
        .or_else(|| sec.get("block"))
        .or_else(|| sec.get("bloco"))
        .map_or(LayoutBlock::Auto, |v| layout_block_from_name(v));
    e.mobile_only = e.mobile_only
        || verdadeiro(sec, "mobile_only")
        || (e.tag == Tag::HamburgerButton && matches!(e.layout_block, LayoutBlock::Left | LayoutBlock::Right));
    e.adaptation = sec
        .get("adaptation")
        .map(|v| v.split(',').filter_map(AdaptationProperty::from_name).collect())
        .unwrap_or_default();
    e.adaptation_priority = sec
        .get("adaptation_priority")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    e.requires_keyboard = verdadeiro(sec, "requires_keyboard");
    if e.layout_block == LayoutBlock::Auto {
        e.layout_block = if e.has_adaptation(AdaptationProperty::UpAdaptation) {
            LayoutBlock::Top
        } else if e.has_adaptation(AdaptationProperty::FootAdaptation)
            || e.has_adaptation(AdaptationProperty::DownAdaptation)
        {
            LayoutBlock::Bottom
        } else if e.has_adaptation(AdaptationProperty::LeftAdaptation)
            || e.has_adaptation(AdaptationProperty::LeftSideAdaptation)
        {
            LayoutBlock::Left
        } else if e.has_adaptation(AdaptationProperty::RightAdaptation)
            || e.has_adaptation(AdaptationProperty::RightSideAdaptation)
        {
            LayoutBlock::Right
        } else if e.has_adaptation(AdaptationProperty::MainAdaptation) {
            LayoutBlock::Center
        } else {
            LayoutBlock::Auto
        };
    }
    e.id = texto(sec, "id");
    e.label = texto(sec, "label");
    e.asset_file = texto(sec, "asset_file");
    e.asset_format = texto(sec, "asset_format");
    e.open = verdadeiro(sec, "open");

    // camada: a declarada (limitada a 1..=210) ou a padrão da tag
    e.layer = if e.has_adaptation(AdaptationProperty::BalloonAdaptation)
        || e.has_adaptation(AdaptationProperty::PanelAdaptation)
    {
        L2D_OVERLAY
    } else {
        match sec.get("layer").and_then(|v| v.trim().parse::<i32>().ok()) {
        Some(l) => l.clamp(LAYER_MIN, LAYER_MAX),
            None => default_layer(e.tag, e.open),
        }
    };
    e.sort_key = sort_key(e.layer, idx as i32);

    // medidas (sem unidade: largura/esquerda/raio em vw; altura/topo/fonte em vh)
    use MeasureUnit::{Vh, Vw};
    e.layout.x = medida(sec, &["left"], Vw, idx, warnings);
    e.layout.y = medida(sec, &["top"], Vh, idx, warnings);
    e.layout.w = medida(sec, &["width"], Vw, idx, warnings);
    e.layout.h = medida(sec, &["height"], Vh, idx, warnings);
    e.layout.radius = medida(sec, &["border_radius"], Vw, idx, warnings);
    e.layout.font = medida(sec, &["font_size"], Vh, idx, warnings);
    e.mobile.x = medida(sec, &["mobile_left", "mobile_x"], Vw, idx, warnings);
    e.mobile.y = medida(sec, &["mobile_top", "mobile_y"], Vh, idx, warnings);
    e.mobile.w = medida(sec, &["mobile_width"], Vw, idx, warnings);
    e.mobile.h = medida(sec, &["mobile_height"], Vh, idx, warnings);

    // fluxo: como os filhos são arrumados
    e.flow.direction = match sec.get("flex_direction").map(|v| v.trim()) {
        Some("row") | Some("row-reverse") => FlowDirection::Row,
        _ => FlowDirection::Column,
    };
    e.flow.gap = medida(sec, &["gap"], Vw, idx, warnings);
    e.flow.padding = medida(sec, &["padding"], Vw, idx, warnings);

    // cores: sem fg = preto; sem bg = transparente (contêineres não aparecem)
    e.fg = sec
        .get("fg_rgba")
        .and_then(|v| parse_rgba(v))
        .unwrap_or([0.0, 0.0, 0.0, 1.0]);
    e.bg = sec
        .get("bg_rgba")
        .and_then(|v| parse_rgba(v))
        .unwrap_or([0.0, 0.0, 0.0, 0.0]);
    e.text_align = texto(sec, "text_align");

    // relações com outros elementos e ações
    e.layout_parent_id = texto(sec, "parent_id");
    e.direction = texto(sec, "direction");
    if e.direction.is_empty() {
        e.direction = if e.has_adaptation(AdaptationProperty::DropdownUpAdaptation) {
            "up".into()
        } else if e.has_adaptation(AdaptationProperty::DropdownLeftAdaptation) {
            "left".into()
        } else if e.has_adaptation(AdaptationProperty::DropdownRightAdaptation) {
            "right".into()
        } else if e.has_adaptation(AdaptationProperty::DropdownDownAdaptation) {
            "down".into()
        } else {
            String::new()
        };
    }
    e.side = texto(sec, "side");
    e.trigger_id = texto(sec, "trigger_id");
    e.target_sidebar = texto(sec, "target_sidebar");
    e.engine_action = texto(sec, "engine_action");

    // eventos (aceita os nomes do WolfStorm e os da engine)
    let evento = |chaves: &[&str]| primeiro(sec, chaves).unwrap_or("").to_string();
    e.on_pointer_button = evento(&["on_pointer_button", "onclick"]);
    e.on_pointer_motion = evento(&["on_pointer_motion", "onmousemove"]);
    e.on_pointer_enter = evento(&["on_pointer_enter", "onmouseenter"]);
    e.on_pointer_leave = evento(&["on_pointer_leave", "onmouseleave"]);
    e.on_keyboard_key = evento(&["on_keyboard_key", "onkeydown"]);
    e.on_change = evento(&["on_change", "onchange"]);
    e.on_focus = evento(&["on_focus", "onfocus"]);
    e.on_blur = evento(&["on_blur", "onblur"]);

    // dock (as larguras e alturas do dock são vw e vh; a rotação é em graus)
    e.dock.region = texto(sec, "dock_region");
    e.dock.orientation = texto(sec, "dock_orientation");
    e.dock.target_area = texto(sec, "dock_target_area");
    e.dock.tab_group = texto(sec, "dock_tab_group");
    e.dock.tab_index = primeiro(sec, &["dock_tab_index"]).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    e.dock.active_tab = verdadeiro(sec, "dock_active_tab");
    e.dock.floating = verdadeiro(sec, "dock_floating");
    e.dock.float_x = numero(sec, "dock_float_x");
    e.dock.float_y = numero(sec, "dock_float_y");
    e.dock.closable = verdadeiro(sec, "dock_closable");
    e.dock.collapsible = verdadeiro(sec, "dock_collapsible");
    e.dock.collapsed = verdadeiro(sec, "dock_collapsed");
    e.dock.auto_hide = verdadeiro(sec, "dock_auto_hide");
    e.dock.split_ratio = numero(sec, "dock_split_ratio");
    e.dock.snap_enabled = verdadeiro(sec, "dock_snap_enabled");
    e.dock.snap_distance = numero(sec, "dock_snap_distance");
    e.dock.panel_title = texto(sec, "dock_panel_title");
    e.dock.panel_icon = texto(sec, "dock_panel_icon");
    e.dock.workspace = texto(sec, "dock_workspace");
    e.dock.enabled = verdadeiro(sec, "dock_enabled");
    e.dock.movable = verdadeiro(sec, "dock_movable");
    e.dock.resizable = verdadeiro(sec, "dock_resizable");
    e.dock.accepts_panels = verdadeiro(sec, "dock_accepts_panels");
    e.dock.width = numero(sec, "dock_width");
    e.dock.height = numero(sec, "dock_height");
    e.dock.min_width = numero(sec, "dock_min_width");
    e.dock.max_width = numero(sec, "dock_max_width");
    e.dock.min_height = numero(sec, "dock_min_height");
    e.dock.max_height = numero(sec, "dock_max_height");
    e.dock.rotation = primeiro(sec, &["dock_rotation_degrees", "dock_rotation"])
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0);
    e
}

// ============================================================================
// < Arquivo inteiro >
// ============================================================================

/// Preenche `child_ids` a partir de `parent`. O pai tem de ser um elemento ANTERIOR
/// (o WolfTranslate escreve em ordem de percurso); qualquer outra coisa vira raiz, com aviso.
/// Isso também impede ciclos.
pub fn link_children(elements: &mut [Element], warnings: &mut Vec<String>) {
    for e in elements.iter_mut() {
        e.child_ids.clear();
    }
    for i in 0..elements.len() {
        let Some(p) = elements[i].parent else {
            continue;
        };
        if p >= i {
            aviso(
                warnings,
                format!("[parse] elemento {}: parent_index={} não é um elemento anterior; virou raiz", i, p),
            );
            elements[i].parent = None;
        } else if elements[p].child_ids.len() >= MAX_CHILDREN {
            aviso(
                warnings,
                format!("[parse] elemento {}: o pai {} já tem {} filhos; virou raiz", i, p, MAX_CHILDREN),
            );
            elements[i].parent = None;
        } else {
            elements[p].child_ids.push(i);
        }
    }
}

/// Lê o texto do FrontEnd_Vulkan.txt
pub fn parse_frontend(conteudo: &str) -> ParseResult {
    let mut resultado = ParseResult::default();

    // 1) separa as seções [ELEMENT_n]
    let mut secoes: Vec<Secao> = Vec::new();
    for linha in conteudo.lines() {
        let l = linha.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with("[ELEMENT_") && l.ends_with(']') {
            if secoes.len() >= MAX_ELEMENTS {
                aviso(
                    &mut resultado.warnings,
                    format!("[parse] mais de {} elementos: o resto foi ignorado", MAX_ELEMENTS),
                );
                break;
            }
            secoes.push(HashMap::new());
            continue;
        }
        if let Some((chave, valor)) = l.split_once('=') {
            if let Some(sec) = secoes.last_mut() {
                sec.entry(chave.trim()).or_insert_with(|| valor.trim());
            }
        }
    }

    // 2) cada seção vira um elemento
    for (idx, sec) in secoes.iter().enumerate() {
        let mut e = parse_element(idx, sec, &mut resultado.warnings);
        if let Some(valor) = sec.get("parent_index") {
            match valor.trim().parse::<usize>() {
                Ok(p) => e.parent = Some(p),
                Err(_) => aviso(
                    &mut resultado.warnings,
                    format!("[parse] elemento {}: parent_index inválido '{}'", idx, valor),
                ),
            }
        }
        resultado.elements.push(e);
    }

    // 3) filhos
    link_children(&mut resultado.elements, &mut resultado.warnings);
    resultado
}

/// Lê o arquivo do disco
pub fn load_frontend(caminho: &Path) -> io::Result<ParseResult> {
    let conteudo = fs::read_to_string(caminho)?;
    Ok(parse_frontend(&conteudo))
}

#[cfg(test)]
mod testes {
    use super::*;

    const AMOSTRA: &str = "\
# FrontEnd_Vulkan.txt — Gerado pelo WolfTranslate
# Elementos: 3

[ELEMENT_0]
depth=0
child_count=2
tag=window
id=janela

[ELEMENT_1]
parent_index=0
parent_id=janela
depth=1
child_count=0
tag=head
id=topo
width=100.00vw
height=6.00vh

[ELEMENT_2]
parent_index=0
parent_id=janela
depth=1
child_count=0
tag=button
id=salvar
label=Salvar
width=8.00vw
height=5.00vh
border_radius=0.50vw
font_size=2.00vh
fg_rgba=1.0000,1.0000,1.0000,1.0000
bg_rgba=0.2314,0.5098,0.9647,1.0000
text_align=center
";

    #[test]
    fn le_o_arquivo_do_wolftranslate() {
        let r = parse_frontend(AMOSTRA);
        assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        assert_eq!(r.elements.len(), 3);

        let raiz = &r.elements[0];
        assert_eq!((raiz.tag, raiz.id.as_str(), raiz.parent), (Tag::Div, "janela", None));
        assert_eq!(raiz.child_ids, vec![1, 2]);

        let botao = &r.elements[2];
        assert_eq!((botao.tag, botao.id.as_str(), botao.label.as_str()), (Tag::Button, "salvar", "Salvar"));
        assert_eq!(botao.parent, Some(0));
        assert_eq!(botao.layout.w, Some(Measure { value: 8.0, unit: MeasureUnit::Vw }));
        assert_eq!(botao.layout.h, Some(Measure { value: 5.0, unit: MeasureUnit::Vh }));
        assert_eq!(botao.layout.radius, Some(Measure { value: 0.5, unit: MeasureUnit::Vw }));
        assert_eq!(botao.layout.font, Some(Measure { value: 2.0, unit: MeasureUnit::Vh }));
        assert_eq!(botao.bg, [0.2314, 0.5098, 0.9647, 1.0]);
        assert_eq!(botao.fg, [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(botao.text_align, "center");
        assert_eq!(botao.layer, L2D_ELEMENT);
        assert_eq!(botao.sort_key, sort_key(L2D_ELEMENT, 2));
        assert_eq!(botao.element_index, 2);
    }

    #[test]
    fn cores_padrao_fundo_transparente_e_texto_preto() {
        let r = parse_frontend("[ELEMENT_0]\ntag=divbox\n");
        assert_eq!(r.elements[0].bg, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(r.elements[0].fg, [0.0, 0.0, 0.0, 1.0]);
        let r = parse_frontend("[ELEMENT_0]\ntag=divbox\nbg_rgba=1,2,3\nfg_rgba=a,b,c,d\n");
        assert_eq!(r.elements[0].bg, [0.0, 0.0, 0.0, 0.0]); // faltou um número: padrão
        assert_eq!(r.elements[0].fg, [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn medidas_com_e_sem_unidade() {
        let m = |t: &str| parse_measure(t, MeasureUnit::Vw);
        assert_eq!(m("12"), Some(Measure { value: 12.0, unit: MeasureUnit::Vw }));
        assert_eq!(m(" 5 vh "), Some(Measure { value: 5.0, unit: MeasureUnit::Vh }));
        assert_eq!(m("50%"), Some(Measure { value: 50.0, unit: MeasureUnit::Percent }));
        assert_eq!(m("10PX"), Some(Measure { value: 10.0, unit: MeasureUnit::Px }));
        assert_eq!(m("2cm"), Some(Measure { value: 2.0, unit: MeasureUnit::Cm }));
        assert_eq!(m("-3vw").map(|x| x.value), Some(-3.0));
        for ruim in ["", "abc", "10em", "vw", "nan", "inf"] {
            assert_eq!(m(ruim), None, "{}", ruim);
        }
    }

    #[test]
    fn unidade_padrao_depende_do_eixo() {
        let r = parse_frontend("[ELEMENT_0]\ntag=button\nwidth=8\nheight=5\nleft=1\ntop=2\nborder_radius=1\nfont_size=2\n");
        let l = r.elements[0].layout;
        assert_eq!(l.w.unwrap().unit, MeasureUnit::Vw);
        assert_eq!(l.h.unwrap().unit, MeasureUnit::Vh);
        assert_eq!(l.x.unwrap().unit, MeasureUnit::Vw);
        assert_eq!(l.y.unwrap().unit, MeasureUnit::Vh);
        assert_eq!(l.radius.unwrap().unit, MeasureUnit::Vw);
        assert_eq!(l.font.unwrap().unit, MeasureUnit::Vh);
    }

    #[test]
    fn tags_do_wolfstorm_para_a_engine() {
        assert_eq!(tag_from_name("head"), Tag::Head);
        assert_eq!(tag_from_name("viewport"), Tag::Body3d);
        assert_eq!(tag_from_name("hamburger"), Tag::HamburgerButton);
        assert_eq!(tag_from_name("slider"), Tag::Button);
        assert_eq!(tag_from_name("label"), Tag::Text);
        assert_eq!(tag_from_name("message"), Tag::Message);
        assert_eq!(tag_from_name("window"), Tag::Div);
        assert_eq!(tag_from_name("tablecell"), Tag::Div);
        assert_eq!(tag_from_name("qualquer_coisa"), Tag::Div);
    }

    #[test]
    fn camadas_padrao_e_declaradas() {
        assert_eq!(default_layer(Tag::Head, false), L2D_STRUCT);
        assert_eq!(default_layer(Tag::Text, false), L2D_TEXT);
        assert_eq!(default_layer(Tag::Dropdown, false), L2D_TRIGGER);
        assert_eq!(default_layer(Tag::Dropdown, true), L2D_OVERLAY);
        assert_eq!(default_layer(Tag::FullBox, false), L2D_MODAL);
        let r = parse_frontend("[ELEMENT_0]\ntag=text\nlayer=9999\n[ELEMENT_1]\ntag=text\nlayer=-4\n[ELEMENT_2]\ntag=text\nlayer=160\n");
        let camadas: Vec<i32> = r.elements.iter().map(|e| e.layer).collect();
        assert_eq!(camadas, vec![210, 1, 160]);
    }

    #[test]
    fn requires_keyboard_vem_do_frontend() {
        let r = parse_frontend(
            "[ELEMENT_0]\ntag=input\nid=search\nrequires_keyboard=true\n\
             [ELEMENT_1]\ntag=input\nid=optional\nrequires_keyboard=false\n\
             [ELEMENT_2]\ntag=button\nid=plain\n",
        );
        assert!(r.elements[0].requires_keyboard);
        assert!(!r.elements[1].requires_keyboard);
        assert!(!r.elements[2].requires_keyboard);
    }

    #[test]
    fn fluxo_gap_e_padding() {
        let r = parse_frontend("[ELEMENT_0]\ntag=divbox\nflex_direction=row\ngap=1vw\npadding=2vh\n[ELEMENT_1]\ntag=divbox\nflex_direction=column\n");
        let a = &r.elements[0];
        assert_eq!(a.flow.direction, FlowDirection::Row);
        assert_eq!(a.flow.gap, Some(Measure { value: 1.0, unit: MeasureUnit::Vw }));
        assert_eq!(a.flow.padding, Some(Measure { value: 2.0, unit: MeasureUnit::Vh }));
        assert_eq!(r.elements[1].flow.direction, FlowDirection::Column);
        assert_eq!(r.elements[1].flow.gap, None);
    }

    #[test]
    fn dock_acoes_e_eventos() {
        let r = parse_frontend(
            "[ELEMENT_0]\ntag=dockpanel\ndock_region=right\ndock_enabled=true\ndock_resizable=true\ndock_movable=false\n\
             dock_width=18\ndock_min_width=10\ndock_rotation_degrees=90\ndock_target_area=area\n\
             onclick=screen:2\nengine_action=layer:toggle:157\ntarget_sidebar=menu\n",
        );
        let e = &r.elements[0];
        assert_eq!(e.tag, Tag::DockPanel);
        assert_eq!((e.dock.region.as_str(), e.dock.target_area.as_str()), ("right", "area"));
        assert!(e.dock.enabled && e.dock.resizable && !e.dock.movable);
        assert_eq!((e.dock.width, e.dock.min_width, e.dock.rotation), (18.0, 10.0, 90.0));
        assert_eq!(e.on_pointer_button, "screen:2");
        assert_eq!(e.engine_action, "layer:toggle:157");
        assert_eq!(e.target_sidebar, "menu");
    }

    #[test]
    fn mobile_aceita_os_nomes_novos_e_os_antigos() {
        let r = parse_frontend("[ELEMENT_0]\ntag=button\nmobile_left=2vw\nmobile_y=3vh\nmobile_width=90vw\n");
        let m = r.elements[0].mobile;
        assert_eq!(m.x.map(|x| x.value), Some(2.0));
        assert_eq!(m.y.map(|x| (x.value, x.unit)), Some((3.0, MeasureUnit::Vh)));
        assert_eq!(m.w.map(|x| x.value), Some(90.0));
        assert!(m.h.is_none());
    }

    #[test]
    fn valores_invalidos_viram_avisos_e_nao_param_a_leitura() {
        let r = parse_frontend(
            "[ELEMENT_0]\ntag=button\nwidth=abc\nheight=5vh\n[ELEMENT_1]\ntag=button\nparent_index=zzz\n[ELEMENT_2]\ntag=button\nparent_index=7\n[ELEMENT_3]\ntag=button\nparent_index=3\n",
        );
        assert_eq!(r.elements.len(), 4);
        assert!(r.elements[0].layout.w.is_none() && r.elements[0].layout.h.is_some());
        assert!(r.warnings.iter().any(|w| w.contains("width='abc'")));
        assert!(r.warnings.iter().any(|w| w.contains("parent_index inválido 'zzz'")));
        // pai que não é anterior (7) ou é o próprio elemento (3): vira raiz
        assert!(r.elements[2].parent.is_none() && r.elements[3].parent.is_none());
        assert_eq!(r.warnings.iter().filter(|w| w.contains("não é um elemento anterior")).count(), 2);
    }

    #[test]
    fn primeira_chave_vale_comentarios_e_lixo_sao_ignorados() {
        let r = parse_frontend("lixo antes da primeira seção=1\n[ELEMENT_0]\n# comentário\ntag=text\nid=a\nid=b\nlinha sem igual\nchave_nova_qualquer=1\n");
        assert_eq!(r.elements.len(), 1);
        assert_eq!(r.elements[0].id, "a");
        assert!(r.warnings.is_empty());
        assert!(parse_frontend("").elements.is_empty());
    }

    #[test]
    fn limite_de_elementos_e_de_filhos() {
        let mut t = String::new();
        for i in 0..300 {
            t.push_str(&format!("[ELEMENT_{}]\ntag=divbox\n", i));
        }
        let r = parse_frontend(&t);
        assert_eq!(r.elements.len(), MAX_ELEMENTS);
        assert!(r.warnings.iter().any(|w| w.contains("o resto foi ignorado")));

        let mut t = String::from("[ELEMENT_0]\ntag=divbox\n");
        for i in 1..=(MAX_CHILDREN + 2) {
            t.push_str(&format!("[ELEMENT_{}]\ntag=button\nparent_index=0\n", i));
        }
        let r = parse_frontend(&t);
        assert_eq!(r.elements[0].child_ids.len(), MAX_CHILDREN);
        assert_eq!(r.warnings.iter().filter(|w| w.contains("virou raiz")).count(), 2);
    }

    #[test]
    fn avisos_tem_limite() {
        let mut t = String::new();
        for i in 0..200 {
            t.push_str(&format!("[ELEMENT_{}]\ntag=button\nwidth=xx\n", i));
        }
        assert_eq!(parse_frontend(&t).warnings.len(), MAX_WARNINGS);
    }

    #[test]
    fn le_do_disco() {
        let caminho = std::env::temp_dir().join(format!("hamster_parse_{}.txt", std::process::id()));
        fs::write(&caminho, AMOSTRA).unwrap();
        assert_eq!(load_frontend(&caminho).unwrap().elements.len(), 3);
        let _ = fs::remove_file(&caminho);
        assert!(load_frontend(Path::new("/nao/existe.txt")).is_err());
    }
}
