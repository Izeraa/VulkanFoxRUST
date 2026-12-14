//! Funções compartilhadas pelos presets Vulkan 2D (DogRock).
//!
//! No 2D as medidas são definidas principalmente em vw e vh:
//! - número sem unidade: largura, esquerda e raio são vw; altura, topo e fonte são vh;
//! - se quem programa escrever px, %, cm, vw ou vh, a unidade é mantida e vai para o .txt.

use std::fmt::Display;

use crate::elements::Core;
use crate::wolfstorm::{
    Length,
    LengthUnit,
    WidgetAttributes,
    SelectionAttributes,
    DockAttributes,
    ViewportAttributes,
    RecordAttributes,
    PointerAttributes,
    GestureAttributes,
    TimelineAttributes,
    TrackAttributes,
    KeyframeAttributes,
    LayerAttributes,
    EditAttributes,
    ThemeAttributes,
    MobileAttributes,
    SensorAttributes,
};

// ============================================================================
// < Padrões de cada elemento >
// ============================================================================

/// Valores usados quando o atributo está vazio ou inválido. None = não escreve a linha.
#[derive(Debug, Clone, Copy)]
pub struct Padroes {
    pub largura_vw: Option<f32>,
    pub altura_vh: Option<f32>,
    pub raio_vw: Option<f32>,
    pub fonte_vh: Option<f32>,
    pub fundo: Option<[f32; 4]>,
    pub texto: Option<[f32; 4]>,
    pub alinhamento: Option<&'static str>,
}

pub const SEM_PADROES: Padroes = Padroes {
    largura_vw: None,
    altura_vh: None,
    raio_vw: None,
    fonte_vh: None,
    fundo: None,
    texto: None,
    alinhamento: None,
};

/// #3b82f6
pub const AZUL: [f32; 4] = [0.2314, 0.5098, 0.9647, 1.0];
pub const BRANCO: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// #111827
pub const TEXTO_ESCURO: [f32; 4] = [0.0667, 0.0941, 0.1529, 1.0];

// ============================================================================
// < Leitura dos atributos >
// ============================================================================

/// Lê "12vw", "5vh", "10px", "50%" ou "2cm". Número sem unidade usa `padrao`.
pub fn ler_medida(texto: &str, padrao: LengthUnit) -> Option<Length> {
    let t = texto.trim();
    if t.is_empty() {
        return None;
    }
    let (numero, unidade) = match t.find(|c: char| c.is_ascii_alphabetic() || c == '%') {
        Some(i) => (&t[..i], &t[i..]),
        None => (t, ""),
    };
    let value: f32 = numero.trim().parse().ok()?;
    let unit = match unidade.trim().to_ascii_lowercase().as_str() {
        "" => padrao,
        "vw" => LengthUnit::Vw,
        "vh" => LengthUnit::Vh,
        "px" => LengthUnit::Px,
        "%" => LengthUnit::Percent,
        "cm" => LengthUnit::Cm,
        _ => return None,
    };
    Some(Length { value, unit })
}

/// Lê "#rrggbb" ou "#rrggbbaa". Qualquer outra coisa devolve None.
pub fn ler_cor(texto: &str) -> Option<[f32; 4]> {
    let t = texto.trim().trim_start_matches('#');
    if !t.is_ascii() || (t.len() != 6 && t.len() != 8) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).ok();
    let (r, g, b) = (byte(0)?, byte(2)?, byte(4)?);
    let a = if t.len() == 8 { byte(6)? } else { 255 };
    Some([
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    ])
}

// ============================================================================
// < Formatação do .txt >
// ============================================================================

pub fn medida_txt(m: Length) -> String {
    format!("{:.2}{}", m.value, m.unit_str())
}

pub fn cor_txt(c: [f32; 4]) -> String {
    format!("{:.4},{:.4},{:.4},{:.4}", c[0], c[1], c[2], c[3])
}

/// O .txt é por linhas: quebras dentro de um valor são trocadas por espaço
pub fn linha_unica(texto: &str) -> String {
    texto.replace(|c: char| c == '\n' || c == '\r', " ")
}

/// Escreve `chave=valor`
pub fn kv<T: Display>(txt: &mut String, chave: &str, valor: T) {
    txt.push_str(&format!("{}={}\n", chave, valor));
}

/// Formato do asset a partir da extensão (o runtime valida de novo).
pub fn formato_asset(caminho: &str) -> &'static str {
    match caminho
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "glb" => "glb",
        "gltf" => "gltf2",
        "fbx" => "fbx",
        "blend" => "blend",
        _ => "",
    }
}

/// Escreve `chave=valor` só se o texto não estiver vazio
pub fn kv_texto(txt: &mut String, chave: &str, valor: &str) {
    let v = valor.trim();
    if !v.is_empty() {
        kv(txt, chave, linha_unica(v));
    }
}

// ============================================================================
// < Parte comum a todos os elementos >
// ============================================================================

/// Escreve as linhas que todo elemento tem: tag, id, texto, posição, tamanho, forma e cores
pub fn escrever_base(tag: &str, core: &Core, padroes: &Padroes) -> String {
    let estilo = &core.style;
    let mut txt = String::new();

    kv(&mut txt, "tag", tag);
    kv(&mut txt, "id", linha_unica(&core.id));
    kv_texto(&mut txt, "label", &core.html.text);

    // Asset externo (viewport 3D, imagem, vídeo...). O caminho fica em html.src;
    // o formato sai de html.type ou da extensão. Só é emitido quando há src.
    let src = core.html.src.trim();
    if !src.is_empty() {
        kv_texto(&mut txt, "asset_file", src);
        let declarado = core.html.r#type.trim();
        let formato = if declarado.is_empty() {
            formato_asset(src)
        } else {
            declarado
        };
        if !formato.is_empty() {
            kv(&mut txt, "asset_format", formato);
        }
    }

    if let Some(m) = ler_medida(&estilo.left, LengthUnit::Vw) {
        kv(&mut txt, "left", medida_txt(m));
    }
    if let Some(m) = ler_medida(&estilo.top, LengthUnit::Vh) {
        kv(&mut txt, "top", medida_txt(m));
    }

    let medidas = [
        ("width", &estilo.width, LengthUnit::Vw, padroes.largura_vw),
        ("height", &estilo.height, LengthUnit::Vh, padroes.altura_vh),
        ("border_radius", &estilo.border_radius, LengthUnit::Vw, padroes.raio_vw),
        ("font_size", &estilo.font_size, LengthUnit::Vh, padroes.fonte_vh),
    ];
    for (chave, valor, eixo, padrao) in medidas {
        let medida = ler_medida(valor, eixo).or_else(|| {
            padrao.map(|v| Length { value: v, unit: eixo })
        });
        if let Some(m) = medida {
            kv(&mut txt, chave, medida_txt(m));
        }
    }

    if let Some(c) = ler_cor(&estilo.color).or(padroes.texto) {
        kv(&mut txt, "fg_rgba", cor_txt(c));
    }
    if let Some(c) = ler_cor(&estilo.background_color).or(padroes.fundo) {
        kv(&mut txt, "bg_rgba", cor_txt(c));
    }

    let alinhamento = estilo.text_align.trim();
    if !alinhamento.is_empty() {
        kv(&mut txt, "text_align", linha_unica(alinhamento));
    } else if let Some(p) = padroes.alinhamento {
        kv(&mut txt, "text_align", p);
    }

    // O HamsterLayout usa estas propriedades para organizar os filhos dos containers.
    // Sem elas, linhas de botões emitidas pelo WolfStorm viram uma coluna vertical.
    kv_texto(&mut txt, "flex_direction", &estilo.flex_direction);
    kv_texto(&mut txt, "layout_block", &estilo.layout_block);
    for (chave, valor, eixo) in [
        ("gap", &estilo.gap, LengthUnit::Vw),
        ("padding", &estilo.padding, LengthUnit::Vw),
    ] {
        if let Some(m) = ler_medida(valor, eixo) {
            kv(&mut txt, chave, medida_txt(m));
        }
    }

    txt
}

// ============================================================================
// < Grupos de atributos (um emissor por grupo) >
// ============================================================================

/// WidgetAttributes -> linhas `widget_*`
pub fn extra_widget(a: &WidgetAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "widget_value", a.value);
    kv(&mut t, "widget_min", a.min);
    kv(&mut t, "widget_max", a.max);
    kv(&mut t, "widget_step", a.step);
    kv(&mut t, "widget_precision", a.precision);
    kv(&mut t, "widget_drag_to_change", a.drag_to_change);
    t
}

/// SelectionAttributes -> linhas `selection_*`
pub fn extra_selection(a: &SelectionAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "selection_selectable", a.selectable);
    kv(&mut t, "selection_selected", a.selected);
    kv(&mut t, "selection_multi_select", a.multi_select);
    t
}

/// DockAttributes -> linhas `dock_*`
pub fn extra_dock(a: &DockAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "dock_region", format!("{:?}", a.region).to_lowercase());
    kv(&mut t, "dock_orientation", format!("{:?}", a.orientation).to_lowercase());
    kv(&mut t, "dock_width", a.width);
    kv(&mut t, "dock_height", a.height);
    kv(&mut t, "dock_min_width", a.min_width);
    kv(&mut t, "dock_max_width", a.max_width);
    kv(&mut t, "dock_min_height", a.min_height);
    kv(&mut t, "dock_max_height", a.max_height);
    kv(&mut t, "dock_rotation_degrees", a.rotation_degrees);
    kv(&mut t, "dock_enabled", a.enabled);
    kv(&mut t, "dock_movable", a.movable);
    kv(&mut t, "dock_resizable", a.resizable);
    kv(&mut t, "dock_accepts_panels", a.accepts_panels);
    kv_texto(&mut t, "dock_target_area", &a.target_area);
    kv_texto(&mut t, "dock_tab_group", &a.tab_group);
    kv(&mut t, "dock_tab_index", a.tab_index);
    kv(&mut t, "dock_active_tab", a.active_tab);
    kv(&mut t, "dock_floating", a.floating);
    kv(&mut t, "dock_float_x", a.float_x);
    kv(&mut t, "dock_float_y", a.float_y);
    kv(&mut t, "dock_closable", a.closable);
    kv(&mut t, "dock_collapsible", a.collapsible);
    kv(&mut t, "dock_collapsed", a.collapsed);
    kv(&mut t, "dock_auto_hide", a.auto_hide);
    kv(&mut t, "dock_split_ratio", a.split_ratio);
    kv(&mut t, "dock_snap_enabled", a.snap_enabled);
    kv(&mut t, "dock_snap_distance", a.snap_distance);
    kv_texto(&mut t, "dock_panel_title", &a.panel_title);
    kv_texto(&mut t, "dock_panel_icon", &a.panel_icon);
    kv_texto(&mut t, "dock_workspace", &a.workspace);
    t
}

/// ViewportAttributes -> linhas `viewport_*`
pub fn extra_viewport(a: &ViewportAttributes) -> String {
    let mut t = String::new();
    kv_texto(&mut t, "viewport_scene", &a.scene);
    kv_texto(&mut t, "viewport_camera", &a.camera);
    kv_texto(&mut t, "viewport_render_target", &a.render_target);
    kv(&mut t, "viewport_render_mode", format!("{:?}", a.render_mode).to_lowercase());
    kv(&mut t, "viewport_show_grid", a.show_grid);
    kv(&mut t, "viewport_show_gizmo", a.show_gizmo);
    kv_texto(&mut t, "viewport_background", &a.background);
    t
}

/// RecordAttributes -> linhas `record_*`
pub fn extra_record(a: &RecordAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "record_fps", a.record_fps);
    kv(&mut t, "record_width", a.record_width);
    kv(&mut t, "record_height", a.record_height);
    kv_texto(&mut t, "record_format", &a.record_format);
    t
}

/// PointerAttributes -> linhas `pointer_*`
pub fn extra_pointer(a: &PointerAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "pointer_touch_enabled", a.touch_enabled);
    kv(&mut t, "pointer_touch_pressure", a.touch_pressure);
    kv(&mut t, "pointer_touch_radius", a.touch_radius);
    kv(&mut t, "pointer_palm_rejection", a.palm_rejection);
    t
}

/// GestureAttributes -> linhas `gesture_*`
pub fn extra_gesture(a: &GestureAttributes) -> String {
    let mut t = String::new();
    kv_texto(&mut t, "gesture_touch_action", &a.touch_action);
    kv(&mut t, "gesture_enabled", a.gesture_enabled);
    kv(&mut t, "gesture_threshold", a.gesture_threshold);
    kv(&mut t, "gesture_velocity", a.gesture_velocity);
    kv(&mut t, "gesture_direction", format!("{:?}", a.gesture_direction).to_lowercase());
    kv(&mut t, "gesture_timeout", a.gesture_timeout);
    kv(&mut t, "gesture_touch_slop", a.touch_slop);
    kv(&mut t, "gesture_touch_count", a.touch_count);
    kv_texto(&mut t, "gesture_haptic_feedback", &a.haptic_feedback);
    t
}

/// TimelineAttributes -> linhas `timeline_*`
pub fn extra_timeline(a: &TimelineAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "timeline_duration", a.duration);
    kv(&mut t, "timeline_fps", a.fps);
    kv(&mut t, "timeline_playhead", a.playhead);
    kv(&mut t, "timeline_time_start", a.time_start);
    kv(&mut t, "timeline_time_end", a.time_end);
    kv(&mut t, "timeline_loop", a.r#loop);
    kv(&mut t, "timeline_zoom", a.zoom);
    t
}

/// TrackAttributes -> linhas `track_*`
pub fn extra_track(a: &TrackAttributes) -> String {
    let mut t = String::new();
    kv_texto(&mut t, "track", &a.track);
    kv(&mut t, "track_mute", a.track_mute);
    kv(&mut t, "track_solo", a.track_solo);
    kv(&mut t, "track_lock", a.track_lock);
    kv(&mut t, "track_keyframes_count", a.keyframes.len());
    for (i, k) in a.keyframes.iter().enumerate() {
        kv(&mut t, &format!("keyframe_{}", i), format!("{},{},{}", k.time, k.value, linha_unica(&k.easing)));
    }
    t
}

/// KeyframeAttributes -> linhas `keyframe_*`
pub fn extra_keyframe(a: &KeyframeAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "keyframe_time", a.time);
    kv(&mut t, "keyframe_value", a.value);
    kv_texto(&mut t, "keyframe_easing", &a.easing);
    t
}

/// LayerAttributes -> linhas `layer_*`
pub fn extra_layer(a: &LayerAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "layer_visible", a.layer_visible);
    kv(&mut t, "layer_locked", a.layer_locked);
    kv_texto(&mut t, "layer_blend", &a.layer_blend);
    t
}

/// EditAttributes -> linhas `edit_*`
pub fn extra_edit(a: &EditAttributes) -> String {
    let mut t = String::new();
    kv_texto(&mut t, "edit_shortcut", &a.shortcut);
    kv_texto(&mut t, "edit_drag_type", &a.drag_type);
    kv_texto(&mut t, "edit_drop_accept", &a.drop_accept);
    t
}

/// ThemeAttributes -> linhas `theme_*`
pub fn extra_theme(a: &ThemeAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "theme_ui_scale", a.ui_scale);
    kv_texto(&mut t, "theme", &a.theme);
    kv(&mut t, "theme_density", format!("{:?}", a.density).to_lowercase());
    t
}

/// MobileAttributes -> linhas `mobile_*`
pub fn extra_mobile(a: &MobileAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "mobile_x", a.x);
    kv(&mut t, "mobile_y", a.y);
    kv(&mut t, "mobile_width", a.width);
    kv(&mut t, "mobile_height", a.height);
    kv(&mut t, "mobile_enabled", a.enabled);
    kv(&mut t, "mobile_orientation", format!("{:?}", a.orientation).to_lowercase());
    kv(&mut t, "mobile_screen_rotation", a.screen_rotation);
    kv(&mut t, "mobile_safe_area_top", a.safe_area_top);
    kv(&mut t, "mobile_safe_area_bottom", a.safe_area_bottom);
    kv(&mut t, "mobile_safe_area_left", a.safe_area_left);
    kv(&mut t, "mobile_safe_area_right", a.safe_area_right);
    kv(&mut t, "mobile_screen_width", a.screen_width);
    kv(&mut t, "mobile_screen_height", a.screen_height);
    kv(&mut t, "mobile_device_pixel_ratio", a.device_pixel_ratio);
    kv(&mut t, "mobile_keyboard_visible", a.keyboard_visible);
    kv(&mut t, "mobile_keyboard_height", a.keyboard_height);
    t
}

/// SensorAttributes -> linhas `sensor_*`
pub fn extra_sensor(a: &SensorAttributes) -> String {
    let mut t = String::new();
    kv(&mut t, "sensor_enabled", a.enabled);
    kv(&mut t, "sensor_accelerometer", a.accelerometer);
    kv(&mut t, "sensor_gyroscope", a.gyroscope);
    kv(&mut t, "sensor_compass", a.compass);
    kv(&mut t, "sensor_proximity", a.proximity);
    kv(&mut t, "sensor_light", a.light);
    kv(&mut t, "sensor_update_rate", a.update_rate);
    t
}

// ============================================================================
// < Testes >
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn medida_sem_unidade_usa_o_padrao_do_eixo() {
        let m = ler_medida("12", LengthUnit::Vw).unwrap();
        assert_eq!(medida_txt(m), "12.00vw");
        let m = ler_medida("5", LengthUnit::Vh).unwrap();
        assert_eq!(medida_txt(m), "5.00vh");
    }

    #[test]
    fn medida_com_unidade_mantem_a_unidade() {
        let m = ler_medida("40px", LengthUnit::Vw).unwrap();
        assert_eq!(medida_txt(m), "40.00px");
        assert!(ler_medida("abc", LengthUnit::Vw).is_none());
        assert!(ler_medida("", LengthUnit::Vw).is_none());
    }

    #[test]
    fn cor_hex_e_invalida() {
        assert_eq!(ler_cor("#ffffff"), Some([1.0, 1.0, 1.0, 1.0]));
        assert_eq!(ler_cor("vermelho"), None);
        assert_eq!(ler_cor(""), None);
    }

    #[test]
    fn asset_e_emitido_a_partir_do_src() {
        let mut core = Core::default();
        core.id = "cena".to_string();
        core.html.src = "Libraries/data/models/cubo.gltf".to_string();
        let txt = escrever_base("viewport", &core, &SEM_PADROES);
        assert!(txt.contains("asset_file=Libraries/data/models/cubo.gltf"));
        assert!(txt.contains("asset_format=gltf2"));
    }

    #[test]
    fn asset_format_declarado_vence_a_extensao() {
        let mut core = Core::default();
        core.id = "cena".to_string();
        core.html.src = "modelo.bin".to_string();
        core.html.r#type = "gltf2".to_string();
        let txt = escrever_base("viewport", &core, &SEM_PADROES);
        assert!(txt.contains("asset_format=gltf2"));
    }

    #[test]
    fn sem_src_nao_emite_asset() {
        let mut core = Core::default();
        core.id = "botao".to_string();
        let txt = escrever_base("button", &core, &SEM_PADROES);
        assert!(!txt.contains("asset_file"));
        assert!(!txt.contains("asset_format"));
    }
}
