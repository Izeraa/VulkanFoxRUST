//! Importador FBX para o VulkanFox, construído sobre o [ufbx].
//!
//! O runtime 3D do Hamster só conhece a trait `GltfScene` (malhas, texturas,
//! animação e deformação). Este crate entrega a mesma forma de dados para
//! arquivos `.fbx`, sem depender de Blender instalado:
//!
//! - geometria é triangulada e assada para o espaço de mundo no repouso;
//! - normais/UVs por canto (corner) são preservadas;
//! - materiais fornecem cor base, metálico, rugosidade e textura;
//! - skinning, blend shapes e animação de nós são avaliados **pelo próprio
//!   ufbx** a cada quadro (`Scene::evaluate` com `evaluate_skinning`), o que
//!   cobre as convenções estranhas de FBX (pivôs, inherit modes, etc.).
//!
//! O `Creator/UFBX` deste repositório também guarda o código-fonte de
//! referência do ufbx e centenas de fixtures usadas nos testes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ufbx::{
    get_vertex_vec2, get_vertex_vec3, transform_direction, transform_position, EvaluateOpts,
    LoadOpts, Material, Mesh, Ref, SceneRoot, Texture, Vec3,
};

// ============================================================================
// < Tipos públicos (mesmo formato do Creator/GLTF) >
// ============================================================================

/// Vértice 3D: pos3, normal3, uv2, cor4 (12 floats = 48 bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FbxVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv0: [f32; 2],
    pub color: [f32; 4],
}

/// Caixa envolvente da cena em repouso.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FbxBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub valid: bool,
}

/// Visão emprestada de uma primitiva (material + triângulos).
pub struct FbxPrimitiveView<'a> {
    pub vertices: &'a [FbxVertex],
    pub indices: &'a [u32],
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    /// Índice em `FbxScene::texture`, ou `None` quando não há textura.
    pub texture: Option<usize>,
}

/// Visão emprestada de uma textura RGBA8 (linhas de cima para baixo).
pub struct FbxTextureView<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
}

// ============================================================================
// < Estado interno >
// ============================================================================

struct OwnedTexture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

/// Uma primitiva já triangulada. `corners` guarda o índice de canto (corner)
/// no `Mesh` do ufbx, na mesma ordem dos vértices de repouso. É com ele que a
/// avaliação animada relê `skinned_position`/`skinned_normal`.
struct OwnedPrimitive {
    mesh: usize,
    node: usize,
    corners: Vec<u32>,
    rest: Vec<FbxVertex>,
    indices: Vec<u32>,
    base_color: [f32; 4],
    metallic: f32,
    roughness: f32,
    texture: Option<usize>,
}

struct AnimInfo {
    name: String,
    begin: f64,
    duration: f64,
}

/// Cache da última avaliação. `primitive_deformed` é chamado uma vez por
/// primitiva no mesmo quadro; sem o cache, a cena inteira seria reavaliada.
struct EvalCache {
    anim: usize,
    time_bits: u64,
    scene: SceneRoot,
}

/// Cena FBX pronta para o runtime.
pub struct FbxScene {
    root: SceneRoot,
    primitives: Vec<OwnedPrimitive>,
    textures: Vec<OwnedTexture>,
    animations: Vec<AnimInfo>,
    bounds: FbxBounds,
    cache: Mutex<Option<EvalCache>>,
}

impl FbxScene {
    pub fn primitive_count(&self) -> usize {
        self.primitives.len()
    }

    pub fn primitive(&self, index: usize) -> Option<FbxPrimitiveView<'_>> {
        let p = self.primitives.get(index)?;
        Some(FbxPrimitiveView {
            vertices: &p.rest,
            indices: &p.indices,
            base_color: p.base_color,
            metallic: p.metallic,
            roughness: p.roughness,
            texture: p.texture,
        })
    }

    pub fn texture_count(&self) -> usize {
        self.textures.len()
    }

    pub fn texture(&self, index: usize) -> Option<FbxTextureView<'_>> {
        let t = self.textures.get(index)?;
        Some(FbxTextureView {
            width: t.width,
            height: t.height,
            rgba: &t.rgba,
        })
    }

    pub fn animation_count(&self) -> usize {
        self.animations.len()
    }

    pub fn animation_name(&self, index: usize) -> Option<&str> {
        self.animations.get(index).map(|a| a.name.as_str())
    }

    pub fn animation_duration(&self, index: usize) -> Option<f32> {
        self.animations.get(index).map(|a| a.duration as f32)
    }

    pub fn bounds(&self) -> FbxBounds {
        self.bounds
    }

    /// Deforma a primitiva no instante `time` da animação `animation`.
    ///
    /// O tempo do runtime começa em 0; convertemos para a linha do tempo do
    /// FBX (`begin + time % duration`) antes de avaliar. Sem animação, devolve
    /// a pose de repouso.
    pub fn primitive_deformed(
        &self,
        index: usize,
        animation: Option<usize>,
        time: f32,
    ) -> Option<Vec<FbxVertex>> {
        let p = self.primitives.get(index)?;
        let Some(anim_index) = animation else {
            return Some(p.rest.clone());
        };
        let info = self.animations.get(anim_index)?;
        let t = if info.duration > 1.0e-9 {
            info.begin + (time as f64).rem_euclid(info.duration)
        } else {
            info.begin
        };
        let stack = self.root.anim_stacks.get(anim_index)?;

        let mut guard = self.cache.lock().ok()?;
        let stale = match guard.as_ref() {
            Some(c) => c.anim != anim_index || c.time_bits != t.to_bits(),
            None => true,
        };
        if stale {
            let mut opts = EvaluateOpts::default();
            opts.evaluate_skinning = true;
            opts.evaluate_caches = true;
            let ev = self.root.evaluate(&stack.anim, t, opts).ok()?;
            *guard = Some(EvalCache {
                anim: anim_index,
                time_bits: t.to_bits(),
                scene: ev,
            });
        }
        let ev = &guard.as_ref()?.scene;

        let mesh_ref = ev.meshes.get(p.mesh)?;
        let mesh: &Mesh = mesh_ref;
        let node_ref = ev.nodes.get(p.node)?;
        let node: &ufbx::Node = node_ref;

        // Sem posições deformadas (malha vazia/inválida), fica no repouso.
        if mesh.skinned_position.indices.count == 0 {
            return Some(p.rest.clone());
        }

        let world = node.geometry_to_world;
        let local = mesh.skinned_is_local;
        let mut out = Vec::with_capacity(p.rest.len());
        for (i, &corner) in p.corners.iter().enumerate() {
            let c = corner as usize;
            let mut pos = get_vertex_vec3(&mesh.skinned_position, c);
            if local {
                pos = transform_position(&world, pos);
            }
            let normal = if mesh.skinned_normal.indices.count > 0 {
                let mut n = get_vertex_vec3(&mesh.skinned_normal, c);
                if local {
                    n = transform_direction(&world, n);
                }
                normaliza([n.x as f32, n.y as f32, n.z as f32])
            } else {
                p.rest[i].normal
            };
            out.push(FbxVertex {
                position: [pos.x as f32, pos.y as f32, pos.z as f32],
                normal,
                uv0: p.rest[i].uv0,
                color: p.rest[i].color,
            });
        }
        Some(out)
    }
}

// ============================================================================
// < Importação >
// ============================================================================

/// Importa um arquivo `.fbx` para uso em Rust (sem passar pela ABI C).
pub fn import_scene(path: &Path) -> Result<FbxScene, String> {
    let caminho = path
        .to_str()
        .ok_or_else(|| "caminho do FBX não é UTF-8".to_string())?;
    let mut opts = LoadOpts::default();
    opts.generate_missing_normals = true;
    opts.use_blender_pbr_material = true;
    let root = ufbx::load_file(caminho, opts)
        .map_err(|e| format!("falha ao importar FBX: {e:?}"))?;

    let base_dir: PathBuf = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut primitives = Vec::new();
    let mut textures = Vec::new();
    let mut bounds = FbxBounds::default();
    // Cache de texturas por elemento (typed_id), para não decodificar a mesma
    // imagem em cada primitiva que usa o mesmo material.
    let mut textura_cache: HashMap<u32, Option<usize>> = HashMap::new();

    for (node_index, node) in root.nodes.iter().enumerate() {
        let Some(mesh_ref) = &node.mesh else { continue };
        let mesh: &Mesh = mesh_ref;
        if mesh.num_indices == 0 || mesh.vertex_position.indices.count == 0 {
            continue;
        }
        let Some(mesh_index) = root
            .meshes
            .iter()
            .position(|m| m.element.typed_id == mesh.element.typed_id)
        else {
            continue;
        };

        for part in mesh.material_parts.iter() {
            let material = node
                .materials
                .get(part.index as usize)
                .map(|r| &**r)
                .or_else(|| mesh.materials.get(part.index as usize).map(|r| &**r));
            let (base_color, metallic, roughness) = parametros_material(material);
            let texture = material
                .and_then(textura_do_material)
                .and_then(|tex_ref| textura_indice(tex_ref, &base_dir, &mut textures, &mut textura_cache));

            let mut corners = Vec::new();
            let mut rest = Vec::new();
            for &face_index in part.face_indices.iter() {
                let face = mesh.faces[face_index as usize];
                let capacidade = (face.num_indices as usize).saturating_sub(2) * 3;
                if capacidade == 0 {
                    continue;
                }
                let mut tris = vec![0u32; capacidade];
                let n = mesh.triangulate_face(&mut tris, face) as usize;
                for &corner in &tris[..n * 3] {
                    let c = corner as usize;
                    let pos = transform_position(
                        &node.geometry_to_world,
                        get_vertex_vec3(&mesh.vertex_position, c),
                    );
                    let normal = if mesh.vertex_normal.indices.count > 0 {
                        normaliza_f64(transform_direction(
                            &node.geometry_to_world,
                            get_vertex_vec3(&mesh.vertex_normal, c),
                        ))
                    } else {
                        [0.0, 1.0, 0.0]
                    };
                    // FBX (e o Blender) usam UV com origem embaixo; o runtime
                    // (como o glTF) usa origem em cima. Inverte V.
                    let uv = if mesh.vertex_uv.indices.count > 0 {
                        let uv = get_vertex_vec2(&mesh.vertex_uv, c);
                        [uv.x as f32, 1.0 - uv.y as f32]
                    } else {
                        [0.0, 0.0]
                    };
                    let vertex = FbxVertex {
                        position: [pos.x as f32, pos.y as f32, pos.z as f32],
                        normal,
                        uv0: uv,
                        color: base_color,
                    };
                    atualiza_bounds(&mut bounds, vertex.position);
                    corners.push(corner);
                    rest.push(vertex);
                }
            }
            if rest.is_empty() {
                continue;
            }
            let indices: Vec<u32> = (0..rest.len() as u32).collect();
            primitives.push(OwnedPrimitive {
                mesh: mesh_index,
                node: node_index,
                corners,
                rest,
                indices,
                base_color,
                metallic,
                roughness,
                texture,
            });
        }
    }

    if primitives.is_empty() {
        return Err("cena FBX sem primitivas triangulares com posição".to_string());
    }

    let animations = root
        .anim_stacks
        .iter()
        .map(|st| AnimInfo {
            name: st.element.name.as_ref().to_string(),
            begin: st.time_begin,
            duration: (st.time_end - st.time_begin).max(0.0),
        })
        .collect();

    Ok(FbxScene {
        root,
        primitives,
        textures,
        animations,
        bounds,
        cache: Mutex::new(None),
    })
}

fn parametros_material(material: Option<&Material>) -> ([f32; 4], f32, f32) {
    let Some(mat) = material else {
        return ([0.8, 0.8, 0.8, 1.0], 0.0, 0.5);
    };
    let base = if mat.pbr.base_color.has_value {
        mat.pbr.base_color.value_vec4
    } else {
        mat.fbx.diffuse_color.value_vec4
    };
    let metallic = if mat.pbr.metalness.has_value {
        mat.pbr.metalness.value_vec4.x as f32
    } else {
        0.0
    };
    let roughness = if mat.pbr.roughness.has_value {
        mat.pbr.roughness.value_vec4.x as f32
    } else {
        0.5
    };
    (
        [
            base.x as f32,
            base.y as f32,
            base.z as f32,
            if base.w > 0.0 { base.w as f32 } else { 1.0 },
        ],
        metallic,
        roughness,
    )
}

fn textura_do_material(mat: &Material) -> Option<&Ref<Texture>> {
    if let Some(tex) = &mat.pbr.base_color.texture {
        return Some(tex);
    }
    if let Some(tex) = &mat.fbx.diffuse_color.texture {
        return Some(tex);
    }
    None
}

fn textura_indice(
    tex_ref: &Ref<Texture>,
    base_dir: &Path,
    textures: &mut Vec<OwnedTexture>,
    cache: &mut HashMap<u32, Option<usize>>,
) -> Option<usize> {
    let tex: &Texture = tex_ref;
    let chave = tex.element.typed_id;
    if let Some(&existente) = cache.get(&chave) {
        return existente;
    }
    let indice = carregar_textura(tex, base_dir).map(|(width, height, rgba)| {
        textures.push(OwnedTexture {
            width,
            height,
            rgba,
        });
        textures.len() - 1
    });
    cache.insert(chave, indice);
    indice
}

fn carregar_textura(tex: &Texture, base_dir: &Path) -> Option<(u32, u32, Vec<u8>)> {
    // 1) Textura embutida no FBX (o Blob contém o PNG/JPEG original).
    if tex.content.size > 0 {
        if let Some(img) = decodificar(&tex.content) {
            return Some(img);
        }
    }
    // 2) Arquivo externo: tenta o caminho relativo, o nome do arquivo e o
    //    caminho absoluto gravado pelo DCC (que pode não existir nesta máquina).
    let mut candidatos: Vec<PathBuf> = Vec::new();
    for nome in [&tex.relative_filename, &tex.filename] {
        let texto = nome.as_ref();
        if texto.is_empty() {
            continue;
        }
        let normalizado = texto.replace('\\', "/");
        candidatos.push(base_dir.join(&normalizado));
        if let Some(base) = Path::new(&normalizado).file_name() {
            candidatos.push(base_dir.join(base));
        }
    }
    let absoluto = tex.absolute_filename.as_ref();
    if !absoluto.is_empty() {
        candidatos.push(PathBuf::from(absoluto));
    }
    for caminho in candidatos {
        if let Ok(bytes) = std::fs::read(&caminho) {
            if let Some(img) = decodificar(&bytes) {
                return Some(img);
            }
        }
    }
    None
}

fn decodificar(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

fn normaliza(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1.0e-8 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn normaliza_f64(v: Vec3) -> [f32; 3] {
    normaliza([v.x as f32, v.y as f32, v.z as f32])
}

fn atualiza_bounds(bounds: &mut FbxBounds, p: [f32; 3]) {
    if !bounds.valid {
        bounds.min = p;
        bounds.max = p;
        bounds.valid = true;
        return;
    }
    for axis in 0..3 {
        bounds.min[axis] = bounds.min[axis].min(p[axis]);
        bounds.max[axis] = bounds.max[axis].max(p[axis]);
    }
}

// ============================================================================
// < Testes (usam as fixtures do próprio ufbx) >
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    fn fixture(nome: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join(nome)
    }

    #[test]
    fn importa_malha_estatica() {
        let cena = import_scene(&fixture("blender_282_suzanne_7400_binary.fbx"))
            .expect("importar suzanne");
        assert!(cena.primitive_count() >= 1);
        let p = cena.primitive(0).expect("primitiva");
        assert!(!p.vertices.is_empty());
        assert_eq!(p.indices.len(), p.vertices.len());
        assert!(p.vertices.iter().all(|v| v.normal.iter().all(|n| n.is_finite())));
        let b = cena.bounds();
        assert!(b.valid && b.min[1] < b.max[1]);
    }

    #[test]
    fn importa_modelo_completo_skin_morph_textura_e_animacao() {
        let cena = import_scene(&fixture("blender_293_barbarian_7400_binary.fbx"))
            .expect("importar bárbaro");
        assert!(cena.primitive_count() >= 1);
        assert!(cena.texture_count() >= 1, "texturas do FBX não foram lidas");
        assert!(cena.animation_count() >= 1, "animações do FBX não foram lidas");
        let dur = cena.animation_duration(0).expect("duração");
        let a = cena.primitive_deformed(0, Some(0), 0.0).expect("repouso");
        let b = cena
            .primitive_deformed(0, Some(0), dur * 0.5)
            .expect("animado");
        let delta = a
            .iter()
            .zip(&b)
            .map(|(x, y)| {
                let d = [
                    x.position[0] - y.position[0],
                    x.position[1] - y.position[1],
                    x.position[2] - y.position[2],
                ];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(0.0f32, f32::max);
        assert!(delta > 1.0e-3, "FBX completo não deformou (delta={delta})");
    }

    #[test]
    fn importa_textura_embutida() {
        let cena = import_scene(&fixture("blender_293_embedded_textures_7400_binary.fbx"))
            .expect("importar textura");
        assert!(cena.texture_count() >= 1);
        let p = cena.primitive(0).expect("primitiva");
        let indice = p.texture.expect("primitiva texturizada");
        let t = cena.texture(indice).expect("textura");
        assert!(t.width > 0 && t.height > 0);
        assert_eq!(t.rgba.len(), t.width as usize * t.height as usize * 4);
    }

    #[test]
    fn skinning_e_animacao_deformam_vertices() {
        let cena = import_scene(&fixture("maya_kenney_character_7700_binary.fbx"))
            .expect("importar personagem");
        assert!(cena.animation_count() >= 1);
        let dur = cena.animation_duration(0).expect("duração");
        let a = cena.primitive_deformed(0, Some(0), 0.0).expect("repouso");
        let b = cena
            .primitive_deformed(0, Some(0), dur * 0.5)
            .expect("animado");
        assert_eq!(a.len(), b.len());
        let delta = a
            .iter()
            .zip(&b)
            .map(|(x, y)| {
                let d = [x.position[0] - y.position[0], x.position[1] - y.position[1], x.position[2] - y.position[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(0.0f32, f32::max);
        assert!(delta > 1.0e-3, "skinning não deformou (delta={delta})");
    }

    #[test]
    fn morph_targets_deformam_vertices() {
        let cena = import_scene(&fixture("blender440_shape_weight_anim_7400_binary.fbx"))
            .expect("importar morph");
        assert!(cena.animation_count() >= 1);
        let dur = cena.animation_duration(0).expect("duração");
        let a = cena.primitive_deformed(0, Some(0), 0.0).expect("repouso");
        let b = cena
            .primitive_deformed(0, Some(0), dur * 0.5)
            .expect("animado");
        let delta = a
            .iter()
            .zip(&b)
            .map(|(x, y)| {
                let d = [x.position[0] - y.position[0], x.position[1] - y.position[1], x.position[2] - y.position[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(0.0f32, f32::max);
        assert!(delta > 1.0e-3, "morph não deformou (delta={delta})");
    }

    #[test]
    fn animacao_de_transformacao_move_a_malha() {
        let cena = import_scene(&fixture("maya_transform_animation_7500_binary.fbx"))
            .expect("importar transform");
        assert!(cena.animation_count() >= 1);
        let dur = cena.animation_duration(0).expect("duração");
        let a = cena.primitive_deformed(0, Some(0), 0.0).expect("repouso");
        let b = cena
            .primitive_deformed(0, Some(0), dur * 0.5)
            .expect("animado");
        let delta = a
            .iter()
            .zip(&b)
            .map(|(x, y)| {
                let d = [x.position[0] - y.position[0], x.position[1] - y.position[1], x.position[2] - y.position[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(0.0f32, f32::max);
        assert!(delta > 1.0e-4, "transform não animou (delta={delta})");
    }
}
