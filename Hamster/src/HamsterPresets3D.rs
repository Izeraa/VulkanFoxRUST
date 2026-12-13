//! Hamster — árvore de presets do pipeline 3D (Vulkan). Portado de Hamster_Presets3D.h.
//!
//! Descreve COMO renderizar 3D, sem depender de Vulkan: o módulo Vulkan lê estes dados para
//! montar pipelines e passes (a fazer).
//!
//!   Hamster3D
//!   ├─ pipeline  shaders + estado fixo (cull, profundidade, blend)
//!   ├─ output    resolução e fps (16:9, 9:16, foto, vídeo)
//!   ├─ camera    ângulos, lente, enquadramento automático do modelo
//!   ├─ sun       luz: direção, tamanho (0 = distante), cor, ambiente
//!   ├─ look      aparência: unlit/flat/toon, faixas, contorno, saturação
//!   └─ scene     COMBINA um de cada acima, por NOME (as "arestas" da árvore)
//!
//! Convenções:
//! - Vértice 3D = 12 floats (48 bytes): pos3, normal3, uv2, cor4.
//! - Os shaders nomeados aqui são .spv na pasta de presets. Os fontes GLSL ainda NÃO existem
//!   (precisam ser escritos e compilados pelo GLSL do projeto).
//! - Direção do sol = vetor do objeto PARA o sol. `size` 0 = luz direcional;
//!   `size` > 0 = "sol pequeno" (a direção varia por ponto).
//! - `look.outline_px > 0` pede um 2º passe com o pipeline "outline".
//!
//! Uso:
//!     let r = scene_resolve(find_scene("anime_16x9").unwrap()).unwrap();
//!     let cam = r.build_camera(bounds_min, bounds_max);

use super::hamster_camera_3d::{Camera, Vec3};

/// sizeof do vértice 3D: 12 floats
pub const VERTEX_STRIDE: usize = 48;

// ============================================================================
// < Enums >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shading {
    /// Cor/textura sem luz
    Unlit,
    /// Luz difusa suave
    Flat,
    /// Luz em faixas (cel shading)
    Toon,
    /// Só profundidade (depuração)
    Depth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cull {
    None,
    Back,
    /// Usado no passe de contorno
    Front,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexLayout {
    Pos3Nrm3Uv2Col4,
}

// ============================================================================
// < Folhas da árvore >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pipeline {
    pub name: &'static str,
    /// Arquivo na pasta de presets
    pub vert_spv: &'static str,
    pub frag_spv: &'static str,
    pub shading: Shading,
    pub cull: Cull,
    pub depth_test: bool,
    pub depth_write: bool,
    pub blend: bool,
    pub layout: VertexLayout,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    /// Foto: 1
    pub fps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPreset {
    pub name: &'static str,
    /// Ângulos e lente
    pub cam: Camera,
    /// true: distância/alvo vêm do modelo
    pub frame_to_model: bool,
    /// Folga ao enquadrar (>= 1)
    pub margin: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    pub name: &'static str,
    /// Do objeto PARA o sol
    pub direction: Vec3,
    /// 0 = direcional; > 0 = sol pequeno
    pub size: f32,
    pub color: [f32; 3],
    pub ambient: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub name: &'static str,
    pub shading: Shading,
    /// Faixas de luz (toon)
    pub bands: u32,
    /// 0 = sem contorno
    pub outline_px: f32,
    pub outline_color: [f32; 3],
    /// 1 = normal
    pub saturation: f32,
    /// 1 = normal
    pub brightness: f32,
}

/// Cena: combina folhas pelo NOME
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub name: &'static str,
    pub output: &'static str,
    pub camera: &'static str,
    pub sun: &'static str,
    pub look: &'static str,
    pub pipeline: &'static str,
}

/// Cena com todas as referências resolvidas
#[derive(Debug, Clone, Copy)]
pub struct Resolved<'a> {
    pub scene: &'a Scene,
    pub output: &'static Output,
    pub camera: &'static CameraPreset,
    pub sun: &'static Sun,
    pub look: &'static Look,
    pub pipeline: &'static Pipeline,
}

/// Quais referências da cena não existem
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Missing {
    pub output: bool,
    pub camera: bool,
    pub sun: bool,
    pub look: bool,
    pub pipeline: bool,
}

// ============================================================================
// < Tabelas de presets (edite aqui para criar/ajustar presets) >
// ============================================================================

const fn pipeline(
    name: &'static str,
    vert_spv: &'static str,
    frag_spv: &'static str,
    shading: Shading,
    cull: Cull,
) -> Pipeline {
    Pipeline {
        name,
        vert_spv,
        frag_spv,
        shading,
        cull,
        depth_test: true,
        depth_write: true,
        blend: false,
        layout: VertexLayout::Pos3Nrm3Uv2Col4,
    }
}

pub static PIPELINES: [Pipeline; 5] = [
    pipeline("unlit", "mesh3d.vert.spv", "unlit.frag.spv", Shading::Unlit, Cull::Back),
    pipeline("flat", "mesh3d.vert.spv", "flat.frag.spv", Shading::Flat, Cull::Back),
    pipeline("toon", "mesh3d.vert.spv", "toon.frag.spv", Shading::Toon, Cull::Back),
    pipeline("depth", "mesh3d.vert.spv", "depth.frag.spv", Shading::Depth, Cull::Back),
    // 2º passe do contorno: casco invertido (faces da frente descartadas)
    pipeline("outline", "outline.vert.spv", "outline.frag.spv", Shading::Unlit, Cull::Front),
];

const fn output(name: &'static str, width: u32, height: u32, fps: u32) -> Output {
    Output { name, width, height, fps }
}

pub static OUTPUTS: [Output; 5] = [
    output("preview_720", 1280, 720, 30),
    output("tela_16x9_1080", 1920, 1080, 30),
    output("tela_9x16_1080", 1080, 1920, 30),
    output("video_16x9_24", 1920, 1080, 24),
    output("foto_16x9_4k", 3840, 2160, 1),
];

const fn camera(name: &'static str, yaw: f32, pitch: f32, ortho: bool, margin: f32) -> CameraPreset {
    CameraPreset {
        name,
        cam: Camera {
            target: Vec3::new(0.0, 0.0, 0.0),
            distance: 5.0,
            yaw,
            pitch,
            fovy: 0.6109,
            znear: 0.05,
            zfar: 200.0,
            ortho,
            ortho_height: 4.0,
        },
        frame_to_model: true,
        margin,
    }
}

pub static CAMERAS: [CameraPreset; 5] = [
    camera("frente", 0.0, 0.05, false, 1.15),
    camera("tres_quartos", 0.6, 0.25, false, 1.15),
    camera("perfil", 1.5708, 0.0, false, 1.15),
    camera("topo", 0.0, 1.2, false, 1.15),
    camera("ortho_frente", 0.0, 0.0, true, 1.10),
];

pub static SUNS: [Sun; 4] = [
    Sun {
        name: "meio_dia",
        direction: Vec3::new(0.2, 1.0, 0.3),
        size: 0.0,
        color: [1.00, 0.98, 0.92],
        ambient: [0.25, 0.27, 0.32],
    },
    Sun {
        name: "tarde",
        direction: Vec3::new(0.8, 0.45, 0.5),
        size: 0.0,
        color: [1.00, 0.80, 0.60],
        ambient: [0.22, 0.22, 0.30],
    },
    Sun {
        name: "contraluz",
        direction: Vec3::new(-0.3, 0.4, -1.0),
        size: 0.0,
        color: [1.00, 0.95, 0.85],
        ambient: [0.18, 0.18, 0.24],
    },
    Sun {
        name: "estudio",
        direction: Vec3::new(0.5, 0.7, 0.6),
        size: 0.15,
        color: [1.00, 1.00, 1.00],
        ambient: [0.30, 0.30, 0.30],
    },
];

const fn look(
    name: &'static str,
    shading: Shading,
    bands: u32,
    outline_px: f32,
    outline_color: [f32; 3],
) -> Look {
    Look {
        name,
        shading,
        bands,
        outline_px,
        outline_color,
        saturation: 1.0,
        brightness: 1.0,
    }
}

const SEM_COR: [f32; 3] = [0.0, 0.0, 0.0];
const COR_ANIME: [f32; 3] = [0.05, 0.04, 0.06];

pub static LOOKS: [Look; 5] = [
    look("unlit", Shading::Unlit, 1, 0.0, SEM_COR),
    look("flat_suave", Shading::Flat, 1, 0.0, SEM_COR),
    Look {
        saturation: 1.1,
        ..look("anime3", Shading::Toon, 3, 1.5, COR_ANIME)
    },
    Look {
        saturation: 1.1,
        ..look("anime2", Shading::Toon, 2, 2.0, COR_ANIME)
    },
    look("profundidade", Shading::Depth, 1, 0.0, SEM_COR),
];

const fn scene(
    name: &'static str,
    output: &'static str,
    camera: &'static str,
    sun: &'static str,
    look: &'static str,
    pipeline: &'static str,
) -> Scene {
    Scene { name, output, camera, sun, look, pipeline }
}

pub static SCENES: [Scene; 5] = [
    scene("preview", "preview_720", "tres_quartos", "meio_dia", "flat_suave", "flat"),
    scene("anime_16x9", "tela_16x9_1080", "tres_quartos", "tarde", "anime3", "toon"),
    scene("anime_9x16", "tela_9x16_1080", "frente", "tarde", "anime3", "toon"),
    scene("foto_16x9", "foto_16x9_4k", "frente", "estudio", "flat_suave", "flat"),
    scene("depth_debug", "preview_720", "frente", "meio_dia", "profundidade", "depth"),
];

// ============================================================================
// < Acesso às tabelas e busca por nome >
// ============================================================================

pub fn pipelines() -> &'static [Pipeline] {
    &PIPELINES
}
pub fn outputs() -> &'static [Output] {
    &OUTPUTS
}
pub fn cameras() -> &'static [CameraPreset] {
    &CAMERAS
}
pub fn suns() -> &'static [Sun] {
    &SUNS
}
pub fn looks() -> &'static [Look] {
    &LOOKS
}
pub fn scenes() -> &'static [Scene] {
    &SCENES
}

pub fn find_pipeline(nome: &str) -> Option<&'static Pipeline> {
    PIPELINES.iter().find(|x| x.name == nome)
}
pub fn find_output(nome: &str) -> Option<&'static Output> {
    OUTPUTS.iter().find(|x| x.name == nome)
}
pub fn find_camera(nome: &str) -> Option<&'static CameraPreset> {
    CAMERAS.iter().find(|x| x.name == nome)
}
pub fn find_sun(nome: &str) -> Option<&'static Sun> {
    SUNS.iter().find(|x| x.name == nome)
}
pub fn find_look(nome: &str) -> Option<&'static Look> {
    LOOKS.iter().find(|x| x.name == nome)
}
pub fn find_scene(nome: &str) -> Option<&'static Scene> {
    SCENES.iter().find(|x| x.name == nome)
}

// ============================================================================
// < Resolução e uso >
// ============================================================================

/// Resolve todas as referências da cena. Err diz quais não existem.
pub fn scene_resolve(scene: &Scene) -> Result<Resolved<'_>, Missing> {
    let output = find_output(scene.output);
    let camera = find_camera(scene.camera);
    let sun = find_sun(scene.sun);
    let look = find_look(scene.look);
    let pipeline = find_pipeline(scene.pipeline);
    match (output, camera, sun, look, pipeline) {
        (Some(output), Some(camera), Some(sun), Some(look), Some(pipeline)) => Ok(Resolved {
            scene,
            output,
            camera,
            sun,
            look,
            pipeline,
        }),
        _ => Err(Missing {
            output: output.is_none(),
            camera: camera.is_none(),
            sun: sun.is_none(),
            look: look.is_none(),
            pipeline: pipeline.is_none(),
        }),
    }
}

/// largura / altura da saída
pub fn output_aspect(o: &Output) -> f32 {
    if o.height == 0 {
        1.0
    } else {
        o.width as f32 / o.height as f32
    }
}

/// Enquadra o modelo: aponta para o centro da caixa e afasta a câmera até a esfera que
/// contém a caixa caber na tela (qualquer rotação do modelo cabe). `margin` >= 1 dá folga.
/// Ajusta znear/zfar.
pub fn frame_bounds(cam: &mut Camera, bmin: Vec3, bmax: Vec3, aspect: f32, margin: f32) {
    let margin = margin.max(1.0);
    let aspect = if aspect <= 0.0 { 1.0 } else { aspect };
    let center = Vec3::new(
        (bmin.x + bmax.x) * 0.5,
        (bmin.y + bmax.y) * 0.5,
        (bmin.z + bmax.z) * 0.5,
    );
    let half = Vec3::new(
        (bmax.x - bmin.x) * 0.5,
        (bmax.y - bmin.y) * 0.5,
        (bmax.z - bmin.z) * 0.5,
    );
    let radius = half.dot(half).sqrt().max(1e-4);
    let r = radius * margin;
    cam.target = center;
    if cam.ortho {
        let diam = 2.0 * r;
        cam.ortho_height = diam.max(diam / aspect);
        cam.distance = r * 3.0;
    } else {
        let vhalf = cam.fovy * 0.5;
        let hhalf = (vhalf.tan() * aspect).atan();
        let h = vhalf.min(hhalf);
        cam.distance = r / h.sin();
    }
    let perto = cam.distance - r;
    cam.znear = if perto > 0.01 { perto * 0.5 } else { 0.01 };
    cam.zfar = cam.distance + r * 2.0;
}

/// Monta a câmera final para um modelo com a caixa [bmin, bmax]
pub fn build_camera(camera: &CameraPreset, output: &Output, bmin: Vec3, bmax: Vec3) -> Camera {
    let mut cam = camera.cam;
    if camera.frame_to_model {
        frame_bounds(&mut cam, bmin, bmax, output_aspect(output), camera.margin);
    }
    cam
}

impl Resolved<'_> {
    /// Câmera final da cena para um modelo com a caixa [bmin, bmax]
    pub fn build_camera(&self, bmin: Vec3, bmax: Vec3) -> Camera {
        build_camera(self.camera, self.output, bmin, bmax)
    }
}

/// "<pasta>/<arquivo>". None se algum dos dois estiver vazio.
/// (O C devolvia false quando o texto não cabia no buffer; em Rust não há buffer fixo.)
pub fn spv_path(presets_dir: &str, file: &str) -> Option<String> {
    if presets_dir.is_empty() || file.is_empty() {
        return None;
    }
    Some(format!("{}/{}", presets_dir, file))
}

// ============================================================================
// < Validação das folhas >
// ============================================================================

pub fn pipeline_check(p: &Pipeline) -> Result<(), String> {
    if p.name.is_empty() {
        return Err("pipeline sem nome".to_string());
    }
    if p.vert_spv.is_empty() || p.frag_spv.is_empty() {
        return Err(format!("pipeline '{}': vert_spv/frag_spv vazio", p.name));
    }
    if p.depth_write && !p.depth_test {
        return Err(format!("pipeline '{}': depth_write exige depth_test", p.name));
    }
    Ok(())
}

pub fn output_check(o: &Output) -> Result<(), String> {
    if o.name.is_empty() {
        return Err("output sem nome".to_string());
    }
    if o.width < 16 || o.height < 16 || o.width > 16384 || o.height > 16384 {
        return Err(format!("output '{}': largura/altura fora de 16..16384", o.name));
    }
    if o.fps < 1 || o.fps > 240 {
        return Err(format!("output '{}': fps fora de 1..240", o.name));
    }
    Ok(())
}

pub fn camera_check(c: &CameraPreset) -> Result<(), String> {
    if c.name.is_empty() {
        return Err("camera sem nome".to_string());
    }
    if c.cam.znear <= 0.0 || c.cam.zfar <= c.cam.znear {
        return Err(format!("camera '{}': exige 0 < znear < zfar", c.name));
    }
    if !c.cam.ortho && (c.cam.fovy < 0.05 || c.cam.fovy > 3.0) {
        return Err(format!("camera '{}': fovy fora de 0.05..3.0 rad", c.name));
    }
    if c.cam.ortho && c.cam.ortho_height <= 0.0 {
        return Err(format!("camera '{}': ortho_height deve ser > 0", c.name));
    }
    if c.cam.distance <= 0.0 {
        return Err(format!("camera '{}': distance deve ser > 0", c.name));
    }
    if c.frame_to_model && c.margin < 1.0 {
        return Err(format!("camera '{}': margin deve ser >= 1", c.name));
    }
    Ok(())
}

pub fn sun_check(s: &Sun) -> Result<(), String> {
    if s.name.is_empty() {
        return Err("sun sem nome".to_string());
    }
    if s.direction.dot(s.direction) < 1e-8 {
        return Err(format!("sun '{}': direção nula", s.name));
    }
    if s.size < 0.0 {
        return Err(format!("sun '{}': size negativo", s.name));
    }
    for i in 0..3 {
        if s.color[i] < 0.0 || s.ambient[i] < 0.0 {
            return Err(format!("sun '{}': cor/ambiente negativos", s.name));
        }
    }
    Ok(())
}

pub fn look_check(l: &Look) -> Result<(), String> {
    if l.name.is_empty() {
        return Err("look sem nome".to_string());
    }
    if l.shading == Shading::Toon && (l.bands < 1 || l.bands > 8) {
        return Err(format!("look '{}': faixas fora de 1..8", l.name));
    }
    if l.outline_px < 0.0 || l.outline_px > 16.0 {
        return Err(format!("look '{}': outline_px fora de 0..16", l.name));
    }
    if l.saturation < 0.0 || l.saturation > 3.0 || l.brightness < 0.0 || l.brightness > 3.0 {
        return Err(format!("look '{}': saturation/brightness fora de 0..3", l.name));
    }
    Ok(())
}

// ============================================================================
// < Validação da árvore >
// ============================================================================

fn validar_grupo<T>(
    rotulo: &str,
    itens: &[T],
    nome: fn(&T) -> &str,
    check: fn(&T) -> Result<(), String>,
    problemas: &mut Vec<String>,
) {
    for (i, item) in itens.iter().enumerate() {
        if let Err(erro) = check(item) {
            problemas.push(format!("[presets3d] {}: {}", rotulo, erro));
        }
        for anterior in &itens[..i] {
            if nome(anterior) == nome(item) {
                problemas.push(format!(
                    "[presets3d] {}: nome duplicado '{}'",
                    rotulo,
                    nome(item)
                ));
            }
        }
    }
}

/// Valida a árvore inteira: faixas de valores, nomes únicos, referências das cenas,
/// look.shading == pipeline.shading e pipeline "outline" quando há contorno.
/// Devolve um texto por problema (vazio = tudo certo).
pub fn tree_validate() -> Vec<String> {
    let mut p = Vec::new();
    validar_grupo("pipeline", &PIPELINES, |x| x.name, pipeline_check, &mut p);
    validar_grupo("output", &OUTPUTS, |x| x.name, output_check, &mut p);
    validar_grupo("camera", &CAMERAS, |x| x.name, camera_check, &mut p);
    validar_grupo("sun", &SUNS, |x| x.name, sun_check, &mut p);
    validar_grupo("look", &LOOKS, |x| x.name, look_check, &mut p);

    for (i, s) in SCENES.iter().enumerate() {
        if s.name.is_empty() {
            p.push("[presets3d] scene: sem nome".to_string());
            continue;
        }
        for anterior in &SCENES[..i] {
            if anterior.name == s.name {
                p.push(format!("[presets3d] scene: nome duplicado '{}'", s.name));
            }
        }
        match scene_resolve(s) {
            Err(m) => {
                let mut linha = format!("[presets3d] scene '{}': referência inexistente:", s.name);
                if m.output {
                    linha.push_str(&format!(" output='{}'", s.output));
                }
                if m.camera {
                    linha.push_str(&format!(" camera='{}'", s.camera));
                }
                if m.sun {
                    linha.push_str(&format!(" sun='{}'", s.sun));
                }
                if m.look {
                    linha.push_str(&format!(" look='{}'", s.look));
                }
                if m.pipeline {
                    linha.push_str(&format!(" pipeline='{}'", s.pipeline));
                }
                p.push(linha);
            }
            Ok(r) => {
                if r.look.shading != r.pipeline.shading {
                    p.push(format!(
                        "[presets3d] scene '{}': look '{}' e pipeline '{}' têm shading diferente",
                        s.name, r.look.name, r.pipeline.name
                    ));
                }
                if r.look.outline_px > 0.0 && find_pipeline("outline").is_none() {
                    p.push(format!(
                        "[presets3d] scene '{}': contorno pedido, mas não há pipeline 'outline'",
                        s.name
                    ));
                }
            }
        }
    }
    p
}

// ============================================================================
// < Impressão da árvore >
// ============================================================================

fn shading_nome(s: Shading) -> &'static str {
    match s {
        Shading::Unlit => "unlit",
        Shading::Flat => "flat",
        Shading::Toon => "toon",
        Shading::Depth => "depth",
    }
}

fn cull_nome(c: Cull) -> &'static str {
    match c {
        Cull::None => "sem cull",
        Cull::Back => "cull trás",
        Cull::Front => "cull frente",
    }
}

fn ramo(i: usize, n: usize) -> &'static str {
    if i + 1 == n {
        "└─"
    } else {
        "├─"
    }
}

/// Imprime a árvore
pub fn tree_print() -> String {
    let mut s = String::from("Hamster3D\n");

    let n = PIPELINES.len();
    s.push_str(&format!("├─ pipeline ({})\n", n));
    for (i, p) in PIPELINES.iter().enumerate() {
        s.push_str(&format!(
            "│   {} {:<8} {} + {} | {} | {} | z:{}{}\n",
            ramo(i, n),
            p.name,
            p.vert_spv,
            p.frag_spv,
            shading_nome(p.shading),
            cull_nome(p.cull),
            if p.depth_test { "teste" } else { "-" },
            if p.depth_write { "+escrita" } else { "" }
        ));
    }

    let n = OUTPUTS.len();
    s.push_str(&format!("├─ output ({})\n", n));
    for (i, o) in OUTPUTS.iter().enumerate() {
        s.push_str(&format!(
            "│   {} {:<16} {}x{} @ {} fps\n",
            ramo(i, n),
            o.name,
            o.width,
            o.height,
            o.fps
        ));
    }

    let n = CAMERAS.len();
    s.push_str(&format!("├─ camera ({})\n", n));
    for (i, c) in CAMERAS.iter().enumerate() {
        s.push_str(&format!(
            "│   {} {:<14} yaw {:.2} pitch {:.2} | {}{}\n",
            ramo(i, n),
            c.name,
            c.cam.yaw,
            c.cam.pitch,
            if c.cam.ortho { "ortográfica" } else { "perspectiva" },
            if c.frame_to_model { " | enquadra o modelo" } else { "" }
        ));
    }

    let n = SUNS.len();
    s.push_str(&format!("├─ sun ({})\n", n));
    for (i, sol) in SUNS.iter().enumerate() {
        s.push_str(&format!(
            "│   {} {:<10} {}\n",
            ramo(i, n),
            sol.name,
            if sol.size > 0.0 { "sol pequeno" } else { "direcional" }
        ));
    }

    let n = LOOKS.len();
    s.push_str(&format!("├─ look ({})\n", n));
    for (i, l) in LOOKS.iter().enumerate() {
        s.push_str(&format!(
            "│   {} {:<13} {} | faixas {} | contorno {:.1} px\n",
            ramo(i, n),
            l.name,
            shading_nome(l.shading),
            l.bands,
            l.outline_px
        ));
    }

    let n = SCENES.len();
    s.push_str(&format!("└─ scene ({})\n", n));
    for (i, c) in SCENES.iter().enumerate() {
        s.push_str(&format!(
            "    {} {:<12} → output={} camera={} sun={} look={} pipeline={}\n",
            ramo(i, n),
            c.name,
            c.output,
            c.camera,
            c.sun,
            c.look,
            c.pipeline
        ));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use super::super::hamster_camera_3d::{project_point, Mat4};

    #[test]
    fn arvore_de_presets_valida() {
        assert_eq!(tree_validate(), Vec::<String>::new());
        assert!(tree_print().starts_with("Hamster3D\n"));
    }

    #[test]
    fn busca_por_nome() {
        assert!(find_scene("anime_16x9").is_some());
        assert!(find_scene("nao_existe").is_none());
        assert_eq!(find_look("anime3").map(|l| l.bands), Some(3));
        assert!(find_sun("estudio").unwrap().size > 0.0);
        assert_eq!(find_sun("meio_dia").unwrap().size, 0.0);
    }

    #[test]
    fn todas_as_cenas_resolvem() {
        assert!(scenes().len() >= 5);
        for s in scenes() {
            assert!(scene_resolve(s).is_ok(), "{}", s.name);
        }
    }

    #[test]
    fn referencia_quebrada_e_rejeitada() {
        let ruim = Scene {
            name: "ruim",
            output: "preview_720",
            camera: "camera_fantasma",
            sun: "meio_dia",
            look: "anime3",
            pipeline: "toon",
        };
        let faltando = scene_resolve(&ruim).unwrap_err();
        assert!(faltando.camera && !faltando.output);
    }

    #[test]
    fn checks_das_folhas_rejeitam_valores_ruins() {
        let mut o = Output { name: "o", width: 1920, height: 1080, fps: 0 };
        assert!(output_check(&o).is_err());
        o = Output { name: "o", width: 8, height: 1080, fps: 30 };
        assert!(output_check(&o).is_err());
        o = Output { name: "", width: 1920, height: 1080, fps: 30 };
        assert!(output_check(&o).is_err());

        let mut c = *find_camera("frente").unwrap();
        c.cam.zfar = c.cam.znear;
        assert!(camera_check(&c).is_err());
        c = *find_camera("frente").unwrap();
        c.cam.fovy = 3.5;
        assert!(camera_check(&c).is_err());
        c = *find_camera("frente").unwrap();
        c.margin = 0.5;
        assert!(camera_check(&c).is_err());

        let mut s = *find_sun("meio_dia").unwrap();
        s.direction = Vec3::new(0.0, 0.0, 0.0);
        assert!(sun_check(&s).is_err());

        let mut l = *find_look("anime3").unwrap();
        l.bands = 0;
        assert!(look_check(&l).is_err());
        l = *find_look("anime3").unwrap();
        l.outline_px = 99.0;
        assert!(look_check(&l).is_err());

        let mut p = *find_pipeline("toon").unwrap();
        p.depth_test = false;
        assert!(pipeline_check(&p).is_err());
        let outline = find_pipeline("outline").unwrap();
        assert!(pipeline_check(outline).is_ok());
        assert_eq!(outline.cull, Cull::Front);
    }

    #[test]
    fn caminho_do_spv() {
        assert_eq!(
            spv_path("/app/Libraries/FrontEnd/shaders/presets", "toon.frag.spv").as_deref(),
            Some("/app/Libraries/FrontEnd/shaders/presets/toon.frag.spv")
        );
        assert!(spv_path("", "toon.frag.spv").is_none());
    }

    #[test]
    fn enquadramento_nenhum_canto_sai_da_tela() {
        let caixas = [
            (Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0)),
            (Vec3::new(2.0, 0.0, -3.0), Vec3::new(4.0, 6.0, 1.0)), // fora da origem, alto e fino
            (Vec3::new(-0.2, 0.0, -0.2), Vec3::new(0.2, 1.8, 0.2)), // "boneco" em pé
        ];
        let (mut fora, mut total, mut prof_ruim) = (0, 0, 0);
        for (bmin, bmax) in caixas {
            for cp in cameras() {
                for out in outputs() {
                    let cam = build_camera(cp, out, bmin, bmax);
                    let (w, h) = (out.width as f32, out.height as f32);
                    let vp = cam.view_proj(output_aspect(out));
                    let c0 = Vec3::new(
                        (bmin.x + bmax.x) / 2.0,
                        (bmin.y + bmax.y) / 2.0,
                        (bmin.z + bmax.z) / 2.0,
                    );
                    // 6 giros diferentes do modelo em volta do seu centro
                    for k in 0..6 {
                        let r = Mat4::mul(
                            Mat4::rotate_y(0.9 * k as f32),
                            Mat4::rotate_x(0.5 * k as f32),
                        );
                        let m = Mat4::mul(
                            Mat4::translate(c0),
                            Mat4::mul(r, Mat4::translate(c0.scale(-1.0))),
                        );
                        let mvp = Mat4::mul(vp, m);
                        for i in 0..8 {
                            let q = Vec3::new(
                                if i & 1 != 0 { bmax.x } else { bmin.x },
                                if i & 2 != 0 { bmax.y } else { bmin.y },
                                if i & 4 != 0 { bmax.z } else { bmin.z },
                            );
                            total += 1;
                            match project_point(&mvp, q, w, h) {
                                Some((sx, sy, d)) => {
                                    if sx < 0.0 || sx > w || sy < 0.0 || sy > h {
                                        fora += 1;
                                    } else if !(d > 0.0 && d < 1.0) {
                                        prof_ruim += 1;
                                    }
                                }
                                None => fora += 1,
                            }
                        }
                    }
                }
            }
        }
        assert!(total > 0);
        assert_eq!(fora, 0, "cantos fora da tela");
        assert_eq!(prof_ruim, 0, "profundidade fora de (0,1)");
    }

    #[test]
    fn modelo_centralizado_e_distancia_razoavel() {
        let r = scene_resolve(find_scene("anime_16x9").unwrap()).unwrap();
        let cam = r.build_camera(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        let vp = cam.view_proj(output_aspect(r.output));
        let (x0, y0, _) = project_point(&vp, Vec3::new(0.0, 0.0, 0.0), 1920.0, 1080.0).unwrap();
        assert!((x0 - 960.0).abs() < 0.5 && (y0 - 540.0).abs() < 0.5);
        assert!(cam.distance > 2.0 && cam.distance < 20.0);
    }
}
