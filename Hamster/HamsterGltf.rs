//! Hamster — carga de modelos 3D (glTF/GLB, FBX e .blend) para o body3d.
//! Portado de Hamster_Gltf.c/h.
//!
//! No C, a engine carregava a biblioteca Rust `libwolfstorm_gltf.so` em tempo de execução
//! (dlopen + dlsym) e chamava as funções `vfox_gltf_*`. Com tudo em Rust não há dlopen: o
//! importador (a crate do Creator/GLTF) só precisa implementar `GltfImporter`, e o resto
//! daqui não depende de qual importador é.
//!
//! - Ausência do importador ou erro no asset é recuperável e não bloqueia a UI 2D.
//! - Liberar a cena (hw_gltf_release_*) não existe: o Rust libera sozinho ao largar o valor.
//! - `append_projected` desenha o modelo dentro da área 2D do body3d com uma projeção
//!   oblíqua simples (x + z/2, y + z*0.35), sem câmera. É o desenho 2D provisório; a
//!   câmera de verdade está em HamsterCamera3D.rs.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::hamster_camera_3d::{Camera, Mat4, Vec3};

// ============================================================================
// < Tipos (mesmo layout da ABI do C) >
// ============================================================================

/// Vértice 3D: pos3, normal3, uv2, cor4 (12 floats = 48 bytes)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GltfVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv0: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GltfBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub valid: bool,
}

/// Uma primitiva (malha com um material)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GltfPrimitive {
    pub vertices: Vec<GltfVertex>,
    pub indices: Vec<u32>,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    /// Índice da textura de cor base em `GltfScene::base_color_texture`.
    pub texture: Option<usize>,
}

/// Imagem de textura já decodificada (RGBA8, 4 bytes por pixel, linhas de cima para baixo,
/// a mesma origem das UVs do glTF). Os pixels ficam num `Arc` para que o renderizador
/// reconheça a mesma textura entre quadros sem recopiar nem comparar bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct GltfTexture {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<[u8]>,
}

impl GltfTexture {
    /// Válida quando tem tamanho não nulo e exatamente `width * height * 4` bytes.
    pub fn valida(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.rgba.len() == self.width as usize * self.height as usize * 4
    }
}

/// Uma cena carregada
pub trait GltfScene {
    fn primitive_count(&self) -> usize;
    fn bounds(&self) -> GltfBounds;
    /// None se o índice não existir
    fn primitive(&self, index: usize) -> Option<GltfPrimitive>;
    /// Textura de cor base da primitiva `index`. None = sem textura (o renderizador usa só a
    /// cor do vértice). Implementação padrão: nenhuma textura, então importadores antigos
    /// continuam compilando e funcionando.
    fn base_color_texture(&self, _index: usize) -> Option<GltfTexture> {
        None
    }

    /// Quantas animações a cena traz. Importadores sem animação devolvem 0.
    fn animation_count(&self) -> usize {
        0
    }

    /// Duração (segundos) da animação, para o loop do runtime.
    fn animation_duration(&self, _index: usize) -> Option<f32> {
        None
    }

    /// Primitiva deformada no instante `time` da animação (`None` = repouso).
    /// A implementação padrão ignora a animação e devolve a pose de repouso.
    fn primitive_deformed(
        &self,
        index: usize,
        _animation: Option<usize>,
        _time: f32,
    ) -> Option<GltfPrimitive> {
        self.primitive(index)
    }
}

/// Quem sabe ler o arquivo (a crate do Creator/GLTF)
pub trait GltfImporter {
    fn load(&self, path: &Path) -> Result<Box<dyn GltfScene>, String>;
}

/// Cena carregada, com o que o body3d guarda dela
pub struct LoadedScene {
    pub scene: Box<dyn GltfScene>,
    pub primitive_count: usize,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

/// Retângulo 2D do body3d
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Body3dArea {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

// ============================================================================
// < Carga >
// ============================================================================

/// Carrega o asset declarado por um body3d.
/// - `asset_file`: caminho absoluto, ou relativo à raiz do programa
/// - `asset_format`: "gltf2"/"gltf"/"glb" (ou vazio, para deduzir pela extensão)
pub fn load_scene(
    importer: &dyn GltfImporter,
    root: &Path,
    asset_file: &str,
    asset_format: &str,
) -> Result<LoadedScene, String> {
    if asset_file.is_empty() {
        return Err("body3d sem asset_file".to_string());
    }
    validar_formato(asset_file, asset_format)?;
    let caminho: PathBuf = if asset_file.starts_with('/') {
        PathBuf::from(asset_file)
    } else {
        root.join(asset_file)
    };
    let scene = importer
        .load(&caminho)
        .map_err(|e| format!("{}: {}", caminho.display(), if e.is_empty() { "erro de importação" } else { e.as_str() }))?;
    let primitive_count = scene.primitive_count();
    let b = scene.bounds();
    Ok(LoadedScene {
        scene,
        primitive_count,
        bounds_min: b.min,
        bounds_max: b.max,
    })
}

/// Extensão do arquivo em minúsculas, sem o ponto ("" se não houver).
fn extensao(asset_file: &str) -> &str {
    Path::new(asset_file)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
}

/// Aceita os formatos que o runtime sabe carregar hoje.
/// Vazio deduz pela extensão. O backend é escolhido em `HamsterAssets`.
fn validar_formato(asset_file: &str, asset_format: &str) -> Result<(), String> {
    let declarado = asset_format.trim().to_ascii_lowercase();
    let formato = if declarado.is_empty() {
        extensao(asset_file).to_ascii_lowercase()
    } else {
        declarado
    };
    match formato.as_str() {
        "" => Err("asset sem formato e sem extensão reconhecível".to_string()),
        "gltf2" | "gltf" | "gltf2.0" | "glb" | "fbx" | "blend" => Ok(()),
        outro => Err(format!(
            "formato '{}' ainda não suportado; use glTF/GLB, FBX ou .blend",
            outro
        )),
    }
}

// ============================================================================
// < Câmera automática >
// ============================================================================

/// Controles de câmera em tempo real (órbita + zoom).
/// O padrão reproduz o enquadramento automático 3/4.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraControles {
    pub yaw: f32,
    pub pitch: f32,
    /// 1.0 = distância automática; menor aproxima, maior afasta.
    pub zoom: f32,
}

impl Default for CameraControles {
    fn default() -> Self {
        CameraControles { yaw: 0.65, pitch: 0.38, zoom: 1.0 }
    }
}

/// Câmera que enquadra a cena inteira dentro da área do body3d.
/// O alvo é o centro da caixa; a distância cobre a esfera envolvente no eixo
/// vertical e no horizontal. O ângulo padrão é uma vista 3/4 (yaw 0,65 rad,
/// pitch 0,38 rad) para o modelo não aparecer de frente/achatado.
pub fn camera_para(cena: &LoadedScene, aspect: f32) -> Camera {
    camera_para_com(cena, aspect, &CameraControles::default())
}

/// Igual a `camera_para`, mas aceita órbita/zoom do usuário.
pub fn camera_para_com(
    cena: &LoadedScene,
    aspect: f32,
    controles: &CameraControles,
) -> Camera {
    let centro = Vec3::new(
        (cena.bounds_min[0] + cena.bounds_max[0]) * 0.5,
        (cena.bounds_min[1] + cena.bounds_max[1]) * 0.5,
        (cena.bounds_min[2] + cena.bounds_max[2]) * 0.5,
    );
    let dx = (cena.bounds_max[0] - cena.bounds_min[0]).abs();
    let dy = (cena.bounds_max[1] - cena.bounds_min[1]).abs();
    let dz = (cena.bounds_max[2] - cena.bounds_min[2]).abs();
    let raio = (0.5 * (dx * dx + dy * dy + dz * dz).sqrt()).max(0.05);
    let fovy: f32 = 0.872_664_6; // 50°
    let aspecto = aspect.max(0.05);
    let hfov = 2.0 * ((fovy * 0.5).tan() * aspecto).atan();
    let distancia_v = raio / (fovy * 0.5).sin();
    let distancia_h = raio / (hfov * 0.5).sin();
    let zoom = controles.zoom.clamp(0.2, 5.0);
    Camera {
        target: centro,
        distance: distancia_v.max(distancia_h) * 1.12 * zoom,
        yaw: controles.yaw,
        pitch: controles.pitch.clamp(-1.45, 1.45),
        fovy,
        znear: (raio * 0.01).max(0.001),
        zfar: raio * 20.0 + 10.0,
        ortho: false,
        ortho_height: (raio * 2.0).max(0.1),
    }
}

/// Cor de um triângulo com luz direcional simples (Lambert + ambiente).
fn cor_sombreada(normal: Vec3, base: [f32; 4]) -> [f32; 4] {
    const LUZ: Vec3 = Vec3::new(-0.4, 0.8, 0.6);
    let n = normal.normalize();
    let difusa = if n.dot(n) > 1e-12 {
        n.dot(LUZ.normalize()).max(0.0)
    } else {
        1.0
    };
    let luz = 0.42 + 0.58 * difusa;
    [base[0] * luz, base[1] * luz, base[2] * luz, base[3]]
}

// ============================================================================
// < Desenho 2D provisório >
// ============================================================================

/// Acrescenta os triângulos da cena a `data`, projetados dentro de `area`.
/// Cada vértice vira 8 floats: x, y, 0, 0, r, g, b, a. `count` é o total de vértices já
/// existentes em `data` (o buffer cresce se preciso); para ao chegar em `max_vertices`.
pub fn append_projected(
    area: &Body3dArea,
    cena: &LoadedScene,
    data: &mut Vec<f32>,
    count: &mut u32,
    max_vertices: u32,
) {
    let (minx, miny, minz) = (cena.bounds_min[0], cena.bounds_min[1], cena.bounds_min[2]);
    let (maxx, maxy, maxz) = (cena.bounds_max[0], cena.bounds_max[1], cena.bounds_max[2]);

    // caixa projetada: acha os limites na tela
    let (mut px0, mut py0, mut px1, mut py1) = (1e30f32, 1e30f32, -1e30f32, -1e30f32);
    for mask in 0..8 {
        let x = if mask & 1 != 0 { maxx } else { minx };
        let y = if mask & 2 != 0 { maxy } else { miny };
        let z = if mask & 4 != 0 { maxz } else { minz };
        let px = x + z * 0.5;
        let py = y + z * 0.35;
        px0 = px0.min(px);
        px1 = px1.max(px);
        py0 = py0.min(py);
        py1 = py1.max(py);
    }
    let mut sw = px1 - px0;
    let mut sh = py1 - py0;
    if sw < 1e-5 {
        sw = 1.0;
    }
    if sh < 1e-5 {
        sh = 1.0;
    }

    // cabe em 86% da área, centralizado
    let avail_w = area.w * 0.86;
    let avail_h = area.h * 0.86;
    let mut scale = avail_w / sw;
    if avail_h / sh < scale {
        scale = avail_h / sh;
    }
    let draw_w = sw * scale;
    let draw_h = sh * scale;
    let ox = area.x + (area.w - draw_w) * 0.5;
    let oy = area.y + (area.h - draw_h) * 0.5;

    for p in 0..cena.primitive_count {
        let Some(prim) = cena.scene.primitive(p) else {
            continue;
        };
        let mut i = 0;
        while i + 2 < prim.indices.len() {
            if *count + 3 > max_vertices {
                break;
            }
            for j in 0..3 {
                let vi = prim.indices[i + j] as usize;
                if vi >= prim.vertices.len() {
                    continue;
                }
                let v = &prim.vertices[vi];
                let sx = ox + ((v.position[0] + v.position[2] * 0.5) - px0) * scale;
                let sy = oy + draw_h - ((v.position[1] + v.position[2] * 0.35) - py0) * scale;
                let o = (*count as usize) * 8;
                if data.len() < o + 8 {
                    data.resize(o + 8, 0.0);
                }
                data[o..o + 8].copy_from_slice(&[
                    sx, sy, 0.0, 0.0, v.color[0], v.color[1], v.color[2], v.color[3],
                ]);
                *count += 1;
            }
            i += 3;
        }
    }
}

// ============================================================================
// < Desenho com câmera (primeira fatia 3D real) >
// ============================================================================

// ----------------------------------------------------------------------------
// Recorte no plano próximo (caminho de CPU)
// ----------------------------------------------------------------------------

/// Vértice já no espaço de recorte (clip space), com o que o desenho 2D precisa carregar.
#[derive(Debug, Clone, Copy, PartialEq)]
struct VerticeClip {
    /// x, y, z, w depois de multiplicar por view * proj.
    clip: [f32; 4],
    normal: [f32; 3],
    cor: [f32; 4],
}

fn para_clip(vp: &Mat4, v: &GltfVertex) -> VerticeClip {
    let m = &vp.m;
    let p = v.position;
    VerticeClip {
        clip: [
            m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
            m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
            m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
            m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15],
        ],
        normal: v.normal,
        cor: v.color,
    }
}

/// Interpola linearmente posição em clip space, normal e cor (t = 0 → `a`, t = 1 → `b`).
fn interpolar_clip(a: &VerticeClip, b: &VerticeClip, t: f32) -> VerticeClip {
    let mut r = *a;
    for k in 0..4 {
        r.clip[k] = a.clip[k] + (b.clip[k] - a.clip[k]) * t;
        r.cor[k] = a.cor[k] + (b.cor[k] - a.cor[k]) * t;
    }
    for k in 0..3 {
        r.normal[k] = a.normal[k] + (b.normal[k] - a.normal[k]) * t;
    }
    r
}

/// Recorta um triângulo contra o plano próximo (Sutherland–Hodgman com um único plano).
///
/// No clip space do Vulkan um ponto está na frente do plano próximo quando `z >= 0`
/// (a profundidade vai de 0 a w). Devolve 0 triângulos (todo atrás), 1 (todo na frente ou só
/// um vértice na frente) ou 2 (um vértice atrás: o quadrilátero que sobra é dividido em dois).
fn recortar_plano_proximo(tri: [VerticeClip; 3]) -> Vec<[VerticeClip; 3]> {
    let dentro = |v: &VerticeClip| v.clip[2] >= 0.0;

    let mut poligono: Vec<VerticeClip> = Vec::with_capacity(4);
    for i in 0..3 {
        let atual = &tri[i];
        let proximo = &tri[(i + 1) % 3];
        let (a_dentro, b_dentro) = (dentro(atual), dentro(proximo));
        if a_dentro {
            poligono.push(*atual);
        }
        if a_dentro != b_dentro {
            // A aresta cruza z = 0 em t = za / (za - zb).
            let (za, zb) = (atual.clip[2], proximo.clip[2]);
            let t = za / (za - zb);
            let mut cruzamento = interpolar_clip(atual, proximo, t);
            cruzamento.clip[2] = 0.0; // exatamente no plano, sem sobra de arredondamento
            poligono.push(cruzamento);
        }
    }

    match poligono.len() {
        3 => vec![[poligono[0], poligono[1], poligono[2]]],
        4 => vec![
            [poligono[0], poligono[1], poligono[2]],
            [poligono[0], poligono[2], poligono[3]],
        ],
        _ => Vec::new(),
    }
}

/// Divisão por w e conversão para pixels (0,0 = canto superior esquerdo), com a profundidade
/// em [0,1]. None só se w não for positivo, o que o recorte já evita.
fn clip_para_tela(v: &VerticeClip, largura: f32, altura: f32) -> Option<(f32, f32, f32)> {
    let [x, y, z, w] = v.clip;
    if w <= 1e-9 {
        return None;
    }
    let (nx, ny, nz) = (x / w, y / w, z / w);
    Some(((nx * 0.5 + 0.5) * largura, (ny * 0.5 + 0.5) * altura, nz))
}

/// Projeta a cena com a câmera automática e acrescenta triângulos sombreados a `data`.
///
/// Cada vértice vira 8 floats: x, y, profundidade, 0, r, g, b, a. A profundidade
/// (`z` em [0,1], 0 = perto) é guardada para depuração e para um futuro z-buffer.
/// Os triângulos são ordenados do mais distante para o mais próximo (pintor), então
/// o desenho 2D por cima respeita a oclusão do modelo sem precisar de depth buffer.
/// Triângulos que cruzam o plano próximo são recortados (não descartados); triângulos
/// inteiramente atrás da câmera somem.
pub fn append_camera_projected(
    area: &Body3dArea,
    cena: &LoadedScene,
    data: &mut Vec<f32>,
    count: &mut u32,
    max_vertices: u32,
) {
    if area.w <= 0.0 || area.h <= 0.0 || max_vertices < 3 {
        return;
    }
    let aspect = area.w / area.h;
    let camera = camera_para(cena, aspect);
    let vp = camera.view_proj(aspect);

    // (profundidade média, [x0,y0,x1,y1,x2,y2], cor)
    let mut triangulos: Vec<(f32, [f32; 6], [f32; 4])> = Vec::new();

    for p in 0..cena.primitive_count {
        let Some(prim) = cena.scene.primitive(p) else {
            continue;
        };
        let mut i = 0;
        while i + 2 < prim.indices.len() {
            let vs = [
                prim.indices[i] as usize,
                prim.indices[i + 1] as usize,
                prim.indices[i + 2] as usize,
            ];
            i += 3;
            let (Some(a), Some(b), Some(c)) =
                (prim.vertices.get(vs[0]), prim.vertices.get(vs[1]), prim.vertices.get(vs[2]))
            else {
                continue;
            };
            let tri = [para_clip(&vp, a), para_clip(&vp, b), para_clip(&vp, c)];

            // Triângulo que cruza o plano próximo é recortado: sobram 0, 1 ou 2 triângulos.
            for parte in recortar_plano_proximo(tri) {
                let mut pontos = [(0.0f32, 0.0f32, 0.0f32); 3];
                let mut normais = Vec3::default();
                let mut cor = [0.0f32; 4];
                let mut valido = true;
                for j in 0..3 {
                    let Some((sx, sy, z)) = clip_para_tela(&parte[j], area.w, area.h) else {
                        valido = false;
                        break;
                    };
                    pontos[j] = (area.x + sx, area.y + sy, z);
                    normais = normais.add(Vec3::new(
                        parte[j].normal[0],
                        parte[j].normal[1],
                        parte[j].normal[2],
                    ));
                    for k in 0..4 {
                        cor[k] += parte[j].cor[k] / 3.0;
                    }
                }
                if valido {
                    let profundidade = (pontos[0].2 + pontos[1].2 + pontos[2].2) / 3.0;
                    triangulos.push((
                        profundidade,
                        [
                            pontos[0].0, pontos[0].1,
                            pontos[1].0, pontos[1].1,
                            pontos[2].0, pontos[2].1,
                        ],
                        cor_sombreada(normais, cor),
                    ));
                }
            }
        }
    }

    // Mais distante primeiro: o que está atrás é pintado antes e fica coberto.
    triangulos.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));

    for (z, xy, cor) in triangulos {
        if *count + 3 > max_vertices {
            break;
        }
        for j in 0..3 {
            let o = (*count as usize) * 8;
            if data.len() < o + 8 {
                data.resize(o + 8, 0.0);
            }
            data[o..o + 8].copy_from_slice(&[
                xy[j * 2],
                xy[j * 2 + 1],
                z,
                0.0,
                cor[0],
                cor[1],
                cor[2],
                cor[3],
            ]);
            *count += 1;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use super::super::hamster_camera_3d::project_point;

    struct CenaFalsa {
        prims: Vec<GltfPrimitive>,
        bounds: GltfBounds,
    }

    impl GltfScene for CenaFalsa {
        fn primitive_count(&self) -> usize {
            self.prims.len()
        }
        fn bounds(&self) -> GltfBounds {
            self.bounds
        }
        fn primitive(&self, index: usize) -> Option<GltfPrimitive> {
            self.prims.get(index).cloned()
        }
    }

    struct ImportadorFalso {
        falha: Option<String>,
    }

    impl GltfImporter for ImportadorFalso {
        fn load(&self, path: &Path) -> Result<Box<dyn GltfScene>, String> {
            if let Some(msg) = &self.falha {
                return Err(msg.clone());
            }
            assert!(path.is_absolute() || path.starts_with("modelos"));
            Ok(Box::new(triangulo()))
        }
    }

    fn vertice(x: f32, y: f32, cor: [f32; 4]) -> GltfVertex {
        GltfVertex {
            position: [x, y, 0.0],
            color: cor,
            ..GltfVertex::default()
        }
    }

    fn triangulo() -> CenaFalsa {
        CenaFalsa {
            prims: vec![GltfPrimitive {
                vertices: vec![
                    vertice(0.0, 0.0, [1.0, 0.0, 0.0, 1.0]),
                    vertice(1.0, 0.0, [0.0, 1.0, 0.0, 1.0]),
                    vertice(0.0, 1.0, [0.0, 0.0, 1.0, 1.0]),
                ],
                indices: vec![0, 1, 2],
                ..GltfPrimitive::default()
            }],
            bounds: GltfBounds {
                min: [0.0, 0.0, 0.0],
                max: [1.0, 1.0, 0.0],
                valid: true,
            },
        }
    }

    fn carregada() -> LoadedScene {
        let importador = ImportadorFalso { falha: None };
        load_scene(&importador, Path::new("/app"), "/abs/modelo.gltf", "gltf2").unwrap()
    }

    #[test]
    fn vertice_tem_48_bytes() {
        assert_eq!(std::mem::size_of::<GltfVertex>(), 48);
    }

    #[test]
    fn carga_guarda_contagem_e_limites() {
        let c = carregada();
        assert_eq!(c.primitive_count, 1);
        assert_eq!(c.bounds_min, [0.0, 0.0, 0.0]);
        assert_eq!(c.bounds_max, [1.0, 1.0, 0.0]);
    }

    #[test]
    fn caminho_relativo_usa_a_raiz_e_absoluto_fica_como_esta() {
        let ok = ImportadorFalso { falha: None };
        assert!(load_scene(&ok, Path::new("/app"), "modelos/x.gltf", "gltf2").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "/outro/x.gltf", "gltf2").is_ok());
    }

    #[test]
    fn formato_e_arquivo_invalidos_sao_recusados() {
        let ok = ImportadorFalso { falha: None };
        // glTF/GLB, FBX e .blend são aceitos; o resto continua recusado.
        assert!(load_scene(&ok, Path::new("/app"), "x.glb", "glb").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "x.gltf", "").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "x.fbx", "fbx").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "x.blend", "blend").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "x.obj", "obj").is_err());
        assert!(load_scene(&ok, Path::new("/app"), "", "gltf2").is_err());
    }

    #[test]
    fn formato_vazio_deduz_pela_extensao() {
        let ok = ImportadorFalso { falha: None };
        assert!(load_scene(&ok, Path::new("/app"), "modelos/x.gltf", "").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "modelos/x.glb", "").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "modelos/x.fbx", "").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "modelos/x.blend", "").is_ok());
        assert!(load_scene(&ok, Path::new("/app"), "modelos/x.obj", "").is_err());
    }

    #[test]
    fn camera_enquadra_o_centro_no_centro_da_area() {
        let c = carregada();
        let camera = camera_para(&c, 1.0);
        let vp = camera.view_proj(1.0);
        let centro = Vec3::new(0.5, 0.5, 0.0);
        let (sx, sy, _) = project_point(&vp, centro, 100.0, 100.0).unwrap();
        assert!((sx - 50.0).abs() < 0.01 && (sy - 50.0).abs() < 0.01);
    }

    #[test]
    fn projeta_com_camera_e_sorteia_do_mais_distante_para_o_mais_perto() {
        // dois triângulos: um em z = 0 (perto) e outro em z = -2 (longe)
        let mut cena = triangulo();
        let longe = GltfPrimitive {
            vertices: vec![
                vertice(0.0, 0.0, [1.0, 1.0, 1.0, 1.0]),
                vertice(1.0, 0.0, [1.0, 1.0, 1.0, 1.0]),
                vertice(0.0, 1.0, [1.0, 1.0, 1.0, 1.0]),
            ]
            .into_iter()
            .map(|mut v| { v.position[2] = -2.0; v })
            .collect(),
            indices: vec![0, 1, 2],
            base_color: [1.0; 4],
            ..GltfPrimitive::default()
        };
        cena.prims.push(longe);
        let carregada = LoadedScene {
            primitive_count: 2,
            bounds_min: [0.0, 0.0, -2.0],
            bounds_max: [1.0, 1.0, 0.0],
            scene: Box::new(cena),
        };
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_camera_projected(&area, &carregada, &mut dados, &mut n, 100);
        assert_eq!(n, 6);
        // primeiro triângulo no buffer é o mais distante (maior profundidade)
        assert!(dados[2] >= dados[26]);
        // todos os pontos caem dentro da área
        for v in dados.chunks_exact(8) {
            assert!(v[0] >= 0.0 && v[0] <= 100.0);
            assert!(v[1] >= 0.0 && v[1] <= 100.0);
        }
    }

    #[test]
    fn camera_respeita_o_limite_de_vertices() {
        let c = carregada();
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_camera_projected(&area, &c, &mut dados, &mut n, 2);
        assert_eq!(n, 0);
        assert!(dados.is_empty());
    }

    #[test]
    fn controles_de_camera_mudam_orbita_e_zoom() {
        let c = carregada();
        let padrao = camera_para(&c, 1.0);
        let mut orbitada = CameraControles::default();
        orbitada.yaw += 0.5;
        orbitada.pitch += 0.2;
        orbitada.zoom = 0.5;
        let c2 = camera_para_com(&c, 1.0, &orbitada);
        assert!((c2.yaw - (padrao.yaw + 0.5)).abs() < 1e-6);
        assert!((c2.pitch - (padrao.pitch + 0.2)).abs() < 1e-6);
        assert!(c2.distance < padrao.distance);
        // alvo não muda: a órbita gira em volta do centro da cena
        assert_eq!(c2.target, padrao.target);
    }

    #[test]
    fn pitch_e_zoom_sao_limitados() {
        let c = carregada();
        let c2 = camera_para_com(
            &c,
            1.0,
            &CameraControles { yaw: 9.0, pitch: 9.0, zoom: 0.0 },
        );
        assert!(c2.pitch <= 1.45 && c2.pitch >= -1.45);
        assert!(c2.distance > 0.0);
        let c3 = camera_para_com(
            &c,
            1.0,
            &CameraControles { yaw: 0.0, pitch: 0.0, zoom: 100.0 },
        );
        assert!(c3.distance < 1e6);
    }

    #[test]
    fn erro_do_importador_vira_mensagem_com_o_caminho() {
        let ruim = ImportadorFalso {
            falha: Some("arquivo corrompido".to_string()),
        };
        let erro = load_scene(&ruim, Path::new("/app"), "x.gltf", "gltf2")
            .err()
            .unwrap();
        assert!(erro.contains("/app/x.gltf") && erro.contains("arquivo corrompido"));
    }

    #[test]
    fn projeta_o_triangulo_centralizado_em_86_por_cento() {
        let c = carregada();
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_projected(&area, &c, &mut dados, &mut n, 100);
        assert_eq!(n, 3);
        assert_eq!(dados.len(), 24);
        // escala 86, margem 7: (0,0)->(7,93)  (1,0)->(93,93)  (0,1)->(7,7)
        let quase = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert!(quase(dados[0], 7.0) && quase(dados[1], 93.0));
        assert!(quase(dados[8], 93.0) && quase(dados[9], 93.0));
        assert!(quase(dados[16], 7.0) && quase(dados[17], 7.0));
        // cor do vértice vai junto
        assert_eq!(&dados[4..8], &[1.0, 0.0, 0.0, 1.0]);
        assert_eq!(&dados[12..16], &[0.0, 1.0, 0.0, 1.0]);
    }

    #[test]
    fn respeita_o_limite_de_vertices() {
        let c = carregada();
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_projected(&area, &c, &mut dados, &mut n, 2);
        assert_eq!(n, 0);
        assert!(dados.is_empty());
    }

    #[test]
    fn indice_fora_da_faixa_e_pulado() {
        let mut cena = triangulo();
        cena.prims[0].indices = vec![0, 1, 9];
        let carregada = LoadedScene {
            primitive_count: 1,
            bounds_min: [0.0; 3],
            bounds_max: [1.0, 1.0, 0.0],
            scene: Box::new(cena),
        };
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_projected(&area, &carregada, &mut dados, &mut n, 100);
        assert_eq!(n, 2);
    }

    #[test]
    fn continua_de_onde_o_buffer_parou() {
        let c = carregada();
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = vec![0.0; 16]; // 2 vértices 2D já no buffer
        let mut n = 2;
        append_projected(&area, &c, &mut dados, &mut n, 100);
        assert_eq!(n, 5);
        assert_eq!(dados.len(), 40);
    }

    // ------------------------------------------------------------------
    // Recorte no plano próximo
    // ------------------------------------------------------------------

    fn vclip(z: f32) -> VerticeClip {
        VerticeClip { clip: [0.0, 0.0, z, 1.0], normal: [0.0, 0.0, 1.0], cor: [1.0; 4] }
    }

    #[test]
    fn recorte_todo_na_frente_fica_igual() {
        let tri = [vclip(0.2), vclip(0.5), vclip(0.9)];
        let r = recortar_plano_proximo(tri);
        assert_eq!(r, vec![tri]);
    }

    #[test]
    fn recorte_todo_atras_some() {
        assert!(recortar_plano_proximo([vclip(-0.1), vclip(-0.5), vclip(-2.0)]).is_empty());
    }

    #[test]
    fn recorte_um_vertice_atras_vira_dois_triangulos_na_frente() {
        let r = recortar_plano_proximo([vclip(-1.0), vclip(1.0), vclip(1.0)]);
        assert_eq!(r.len(), 2);
        for t in &r {
            for v in t {
                assert!(v.clip[2] >= 0.0);
            }
        }
    }

    #[test]
    fn recorte_dois_vertices_atras_vira_um_triangulo_menor() {
        let r = recortar_plano_proximo([vclip(-1.0), vclip(-1.0), vclip(1.0)]);
        assert_eq!(r.len(), 1);
        for v in &r[0] {
            assert!(v.clip[2] >= 0.0);
        }
        // o vértice que estava na frente continua lá
        assert!(r[0].iter().any(|v| v.clip[2] == 1.0));
    }

    #[test]
    fn recorte_interpola_cor_no_ponto_de_corte() {
        let mut a = vclip(-1.0);
        a.cor = [0.0, 0.0, 0.0, 1.0];
        let mut b = vclip(1.0);
        b.cor = [1.0, 1.0, 1.0, 1.0];
        let r = recortar_plano_proximo([a, b, b]);
        // o corte de a→b fica no meio (z vai de -1 a 1), então a cor ali é 0,5
        let corte = r
            .iter()
            .flatten()
            .find(|v| v.clip[2] == 0.0)
            .expect("deve existir um vértice no plano");
        assert!((corte.cor[0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn triangulo_que_cruza_o_plano_proximo_nao_e_mais_descartado() {
        let base = carregada();
        let camera = camera_para(&base, 1.0);
        let olhar = base_dir(&camera);
        let alvo = camera.target;
        // um vértice bem atrás da câmera, dois no alvo
        let atras = camera.eye().sub(olhar.scale(5.0));
        let pos = |v: Vec3| GltfVertex {
            position: [v.x, v.y, v.z],
            color: [1.0; 4],
            ..GltfVertex::default()
        };
        let cena = CenaFalsa {
            prims: vec![GltfPrimitive {
                vertices: vec![
                    pos(atras),
                    pos(alvo),
                    pos(alvo.add(Vec3::new(0.2, 0.0, 0.0))),
                ],
                indices: vec![0, 1, 2],
                ..GltfPrimitive::default()
            }],
            bounds: GltfBounds { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 0.0], valid: true },
        };
        let carregada = LoadedScene {
            primitive_count: 1,
            bounds_min: [0.0, 0.0, 0.0],
            bounds_max: [1.0, 1.0, 0.0],
            scene: Box::new(cena),
        };
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_camera_projected(&area, &carregada, &mut dados, &mut n, 100);
        assert!(n >= 3 && n % 3 == 0, "esperava triângulos recortados, veio {n} vértices");
        assert!(dados.iter().all(|f| f.is_finite()));
    }

    #[test]
    fn triangulo_inteiro_atras_da_camera_some() {
        let base = carregada();
        let camera = camera_para(&base, 1.0);
        let olhar = base_dir(&camera);
        let pos = |v: Vec3| GltfVertex {
            position: [v.x, v.y, v.z],
            color: [1.0; 4],
            ..GltfVertex::default()
        };
        let atras = camera.eye().sub(olhar.scale(5.0));
        let cena = CenaFalsa {
            prims: vec![GltfPrimitive {
                vertices: vec![
                    pos(atras),
                    pos(atras.add(Vec3::new(0.1, 0.0, 0.0))),
                    pos(atras.add(Vec3::new(0.0, 0.1, 0.0))),
                ],
                indices: vec![0, 1, 2],
                ..GltfPrimitive::default()
            }],
            bounds: GltfBounds { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 0.0], valid: true },
        };
        let carregada = LoadedScene {
            primitive_count: 1,
            bounds_min: [0.0, 0.0, 0.0],
            bounds_max: [1.0, 1.0, 0.0],
            scene: Box::new(cena),
        };
        let area = Body3dArea { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        let mut dados = Vec::new();
        let mut n = 0;
        append_camera_projected(&area, &carregada, &mut dados, &mut n, 100);
        assert_eq!(n, 0);
    }

    /// Direção unitária da câmera para o alvo.
    fn base_dir(camera: &Camera) -> Vec3 {
        camera.target.sub(camera.eye()).normalize()
    }

    #[test]
    fn textura_valida_confere_o_tamanho() {
        let ok = GltfTexture { width: 2, height: 1, rgba: Arc::from(vec![0u8; 8]) };
        assert!(ok.valida());
        let curta = GltfTexture { width: 2, height: 2, rgba: Arc::from(vec![0u8; 8]) };
        assert!(!curta.valida());
        let vazia = GltfTexture { width: 0, height: 0, rgba: Arc::from(Vec::<u8>::new()) };
        assert!(!vazia.valida());
    }

    #[test]
    fn importador_sem_textura_devolve_none_por_padrao() {
        let c = carregada();
        assert!(c.scene.base_color_texture(0).is_none());
    }
}
