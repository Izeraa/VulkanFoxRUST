//! Carrega as cenas 3D declaradas pela interface (`body3d`/`viewport`).
//!
//! O parser guarda apenas o caminho (`asset_file`) e o formato (`asset_format`).
//! Este módulo transforma esses campos em uma cena pronta para desenhar:
//!
//!   FrontEnd_Vulkan.txt
//!     asset_file=Libraries/data/models/cena.glb
//!     asset_format=glb
//!          │
//!          ▼
//!   Creator/GLTF (crate wolfstorm_gltf, Rust API)
//!          │
//!          ▼
//!   LoadedScene (HamsterGltf) → Element.gltf → HamsterRender
//!
//! Falha em um asset é recuperável: vira warning e o resto da UI continua.

use std::path::Path;

use super::hamster_gltf::{
    load_scene, GltfBounds, GltfImporter, GltfPrimitive, GltfScene, GltfTexture, GltfVertex,
};
use super::hamster_types::{Element, Tag};
use std::sync::Arc;

/// Adapta a cena do Creator/GLTF (dono dos dados) para a trait do Hamster.
struct CenaWolfstorm {
    cena: wolfstorm_gltf::VfoxGltfScene,
    texturas: Vec<GltfTexture>,
}

impl GltfScene for CenaWolfstorm {
    fn primitive_count(&self) -> usize {
        self.cena.primitive_count()
    }

    fn bounds(&self) -> GltfBounds {
        let b = self.cena.bounds();
        GltfBounds {
            min: b.min,
            max: b.max,
            valid: b.valid != 0,
        }
    }

    fn primitive(&self, index: usize) -> Option<GltfPrimitive> {
        let p = self.cena.primitive(index)?;
        Some(GltfPrimitive {
            vertices: p
                .vertices
                .iter()
                .map(|v| GltfVertex {
                    position: v.position,
                    normal: v.normal,
                    uv0: v.uv0,
                    color: v.color,
                })
                .collect(),
            indices: p.indices.to_vec(),
            base_color: p.base_color,
            metallic: p.metallic,
            roughness: p.roughness,
            texture: p.texture,
        })
    }

    fn base_color_texture(&self, index: usize) -> Option<GltfTexture> {
        // Clone do Arc: o renderizador reconhece a mesma textura entre quadros.
        self.texturas.get(index).cloned()
    }

    fn animation_count(&self) -> usize {
        self.cena.animation_count()
    }

    fn animation_duration(&self, index: usize) -> Option<f32> {
        self.cena.animation_duration(index)
    }

    fn primitive_deformed(
        &self,
        index: usize,
        animation: Option<usize>,
        time: f32,
    ) -> Option<GltfPrimitive> {
        let mut prim = self.primitive(index)?;
        let verts = self.cena.primitive_deformed(index, animation, time)?;
        prim.vertices = verts
            .iter()
            .map(|v| GltfVertex {
                position: v.position,
                normal: v.normal,
                uv0: v.uv0,
                color: v.color,
            })
            .collect();
        Some(prim)
    }
}

/// Adapta a cena do Creator/UFBX (importador FBX) para a trait do Hamster.
struct CenaFbx {
    cena: wolfstorm_fbx::FbxScene,
    texturas: Vec<GltfTexture>,
}

impl CenaFbx {
    fn new(cena: wolfstorm_fbx::FbxScene) -> Self {
        let mut texturas = Vec::with_capacity(cena.texture_count());
        for i in 0..cena.texture_count() {
            if let Some(t) = cena.texture(i) {
                texturas.push(GltfTexture {
                    width: t.width,
                    height: t.height,
                    rgba: Arc::from(t.rgba),
                });
            }
        }
        CenaFbx { cena, texturas }
    }
}

fn converter_vertice_fbx(v: wolfstorm_fbx::FbxVertex) -> GltfVertex {
    GltfVertex {
        position: v.position,
        normal: v.normal,
        uv0: v.uv0,
        color: v.color,
    }
}

fn converter_primitiva_fbx(p: wolfstorm_fbx::FbxPrimitiveView<'_>) -> GltfPrimitive {
    GltfPrimitive {
        vertices: p.vertices.iter().copied().map(converter_vertice_fbx).collect(),
        indices: p.indices.to_vec(),
        base_color: p.base_color,
        metallic: p.metallic,
        roughness: p.roughness,
        texture: p.texture,
    }
}

impl GltfScene for CenaFbx {
    fn primitive_count(&self) -> usize {
        self.cena.primitive_count()
    }

    fn bounds(&self) -> GltfBounds {
        let b = self.cena.bounds();
        GltfBounds { min: b.min, max: b.max, valid: b.valid }
    }

    fn primitive(&self, index: usize) -> Option<GltfPrimitive> {
        self.cena.primitive(index).map(converter_primitiva_fbx)
    }

    fn base_color_texture(&self, index: usize) -> Option<GltfTexture> {
        self.texturas.get(index).cloned()
    }

    fn animation_count(&self) -> usize {
        self.cena.animation_count()
    }

    fn animation_duration(&self, index: usize) -> Option<f32> {
        self.cena.animation_duration(index)
    }

    fn primitive_deformed(
        &self,
        index: usize,
        animation: Option<usize>,
        time: f32,
    ) -> Option<GltfPrimitive> {
        let mut prim = self.primitive(index)?;
        let verts = self.cena.primitive_deformed(index, animation, time)?;
        prim.vertices = verts.iter().copied().map(converter_vertice_fbx).collect();
        Some(prim)
    }
}

/// Constrói a cena glTF (texturas já copiadas para `Arc`).
fn cena_wolfstorm(cena: wolfstorm_gltf::VfoxGltfScene) -> CenaWolfstorm {
    let mut texturas = Vec::with_capacity(cena.texture_count());
    for i in 0..cena.texture_count() {
        if let Some(t) = cena.texture(i) {
            texturas.push(GltfTexture {
                width: t.width,
                height: t.height,
                rgba: Arc::from(t.rgba),
            });
        }
    }
    CenaWolfstorm { cena, texturas }
}

/// Importador real usado pelo runtime. Escolhe o backend pela extensão:
/// `.gltf`/`.glb` → Creator/GLTF, `.fbx` → Creator/UFBX, `.blend` → Creator/Blender.
struct ImportadorWolfstorm;

impl GltfImporter for ImportadorWolfstorm {
    fn load(&self, path: &Path) -> Result<Box<dyn GltfScene>, String> {
        let formato = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match formato.as_str() {
            "fbx" => {
                let cena = wolfstorm_fbx::import_scene(path)?;
                Ok(Box::new(CenaFbx::new(cena)))
            }
            "blend" => {
                let cena = wolfstorm_blender::import_scene(path)?;
                Ok(Box::new(cena_wolfstorm(cena)))
            }
            _ => {
                let cena = wolfstorm_gltf::import_scene(path)?;
                Ok(Box::new(cena_wolfstorm(cena)))
            }
        }
    }
}

/// Carrega todas as cenas declaradas por elementos `body3d`.
/// Devolve os warnings (assets ausentes, formato não suportado, erro de importação).
pub fn carregar_cenas(elements: &mut [Element], root: &Path) -> Vec<String> {
    let importador = ImportadorWolfstorm;
    let mut avisos = Vec::new();

    for e in elements.iter_mut() {
        if e.tag != Tag::Body3d || e.asset_file.trim().is_empty() || e.gltf.0.is_some() {
            continue;
        }
        match load_scene(&importador, root, &e.asset_file, &e.asset_format) {
            Ok(cena) => {
                e.gltf.0 = Some(cena);
            }
            Err(erro) => avisos.push(format!(
                "body3d '{}': {} ({})",
                e.id, e.asset_file, erro
            )),
        }
    }

    avisos
}

#[cfg(test)]
mod testes {
    use super::*;

    fn raiz() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("Hamster deve estar dentro da raiz do projeto")
    }

    fn body3d(asset: &str, formato: &str) -> Element {
        let mut e = Element::default();
        e.tag = Tag::Body3d;
        e.id = "cena".to_string();
        e.asset_file = asset.to_string();
        e.asset_format = formato.to_string();
        e
    }

    #[test]
    fn carrega_o_cubo_de_teste() {
        let mut elementos = vec![body3d("Libraries/data/models/cubo.gltf", "gltf2")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        assert!(cena.primitive_count >= 1);
        assert!(cena.bounds_min[0] < cena.bounds_max[0]);
    }

    #[test]
    fn formato_vazio_deduz_pela_extensao() {
        let mut elementos = vec![body3d("Libraries/data/models/cubo.gltf", "")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        assert!(elementos[0].gltf.0.is_some());
    }

    #[test]
    fn asset_ausente_vira_warning_e_nao_quebra_o_resto() {
        let mut elementos = vec![body3d("Libraries/data/models/nao_existe.glb", "glb")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("nao_existe.glb"));
        assert!(elementos[0].gltf.0.is_none());
    }

    #[test]
    fn elemento_sem_asset_e_ignorado() {
        let mut elementos = vec![body3d("", "")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty());
    }

    #[test]
    fn cena_texturizada_expoe_a_textura_de_cor_base() {
        let mut elementos = vec![body3d("Libraries/data/models/cubo_texturizado.gltf", "gltf")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        let prim = cena.scene.primitive(0).expect("primitiva");
        let indice = prim.texture.expect("primitiva com textura");
        let tex = cena.scene.base_color_texture(indice).expect("textura");
        assert_eq!((tex.width, tex.height), (64, 64));
        assert!(tex.valida());
        assert!(tex.rgba.chunks_exact(4).any(|p| p[..3] != [255, 255, 255]));
    }

    #[test]
    fn cena_animada_deforma_vertices_na_pose() {
        let mut elementos = vec![body3d("Libraries/data/models/coluna_animada.gltf", "gltf")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        assert_eq!(cena.scene.animation_count(), 1);
        let repouso = cena.scene.primitive_deformed(0, Some(0), 0.0).expect("repouso");
        let dobrada = cena.scene.primitive_deformed(0, Some(0), 1.0).expect("animada");
        let topo = |p: &[super::super::hamster_gltf::GltfVertex]| {
            p.iter().map(|v| v.position[1]).fold(f32::MIN, f32::max)
        };
        assert!(topo(&dobrada.vertices) > topo(&repouso.vertices) + 0.1);
    }

    #[test]
    fn cena_com_morph_targets_infla_com_o_peso() {
        let mut elementos = vec![body3d("Libraries/data/models/morph.gltf", "gltf")];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        assert_eq!(cena.scene.animation_count(), 1);
        let z_max = |p: &super::super::hamster_gltf::GltfPrimitive| {
            p.vertices.iter().map(|v| v.position[2]).fold(f32::MIN, f32::max)
        };
        let repouso = cena.scene.primitive_deformed(0, None, 0.0).expect("repouso");
        let cheio = cena.scene.primitive_deformed(0, Some(0), 1.0).expect("animado");
        assert!(z_max(&repouso).abs() < 1.0e-5);
        assert!((z_max(&cheio) - 1.5).abs() < 1.0e-3);
    }

    #[test]
    fn carrega_o_fbx_de_teste() {
        let mut elementos = vec![body3d(
            "Creator/UFBX/data/blender_282_suzanne_7400_binary.fbx",
            "fbx",
        )];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        assert!(cena.primitive_count >= 1);
        assert!(cena.bounds_min[1] < cena.bounds_max[1]);
    }

    #[test]
    fn fbx_texturizado_expoe_textura() {
        let mut elementos = vec![body3d(
            "Creator/UFBX/data/blender_293_embedded_textures_7400_binary.fbx",
            "fbx",
        )];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        let prim = cena.scene.primitive(0).expect("primitiva");
        let indice = prim.texture.expect("primitiva com textura");
        let tex = cena.scene.base_color_texture(indice).expect("textura");
        assert!(tex.valida());
    }

    #[test]
    fn fbx_animado_deforma_vertices() {
        let mut elementos = vec![body3d(
            "Creator/UFBX/data/maya_kenney_character_7700_binary.fbx",
            "fbx",
        )];
        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        let cena = elementos[0].gltf.0.as_ref().expect("cena carregada");
        assert_eq!(cena.scene.animation_count(), 1);
        let dur = cena.scene.animation_duration(0).expect("duração");
        let repouso = cena.scene.primitive_deformed(0, Some(0), 0.0).expect("repouso");
        let animado = cena
            .scene
            .primitive_deformed(0, Some(0), dur * 0.5)
            .expect("animado");
        let delta = repouso
            .vertices
            .iter()
            .zip(&animado.vertices)
            .map(|(a, b)| {
                let d = [
                    a.position[0] - b.position[0],
                    a.position[1] - b.position[1],
                    a.position[2] - b.position[2],
                ];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(0.0f32, f32::max);
        assert!(delta > 1.0e-3, "FBX não deformou (delta={delta})");
    }

    #[test]
    fn cena_carregada_pinta_pixels_na_area_do_body3d() {
        use super::super::hamster_layers::{LayerMode, LayerState};
        use super::super::hamster_types::UiState;

        let mut e = body3d("Libraries/data/models/cubo.gltf", "");
        e.layer = 153; // L2D_STRUCT
        e.x = 0.0;
        e.y = 0.0;
        e.w = 160.0;
        e.h = 120.0;
        e.open = true;
        e.bg = [0.0, 0.0, 0.0, 1.0];
        let mut elementos = vec![e];

        let avisos = carregar_cenas(&mut elementos, raiz());
        assert!(avisos.is_empty(), "{avisos:?}");
        assert!(elementos[0].gltf.0.is_some());

        let ui = UiState {
            active_layer_min: 151,
            active_layer_max: 200,
            layout_width: 160,
            layout_height: 120,
            ..UiState::default()
        };
        let layers = LayerState::new(LayerMode::TwoD);
        let pixels = super::super::hamster_raster::render_rgba(
            &elementos,
            &ui,
            &layers,
            160,
            120,
            [0.0, 0.0, 0.0, 1.0],
        );
        let coloridos = pixels
            .chunks_exact(4)
            .filter(|p| p[0] > 8 || p[1] > 8 || p[2] > 8)
            .count();
        assert!(coloridos > 500, "o cubo deve ocupar uma área visível (pixels={coloridos})");
    }
}
