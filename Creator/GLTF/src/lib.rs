//! Rust-to-C glTF 2.0 importer used by the Hamster Vulkan runtime.
//!
//! The first runtime slice imports static triangle meshes, node transforms,
//! UV0, normals, base-color factors and base-color textures. Skins and
//! animations are intentionally left for later versions of the bridge.

use gltf::{animation::{Interpolation, Property}, mesh::Mode, Node, Scene};
use std::{collections::HashMap, ffi::{CStr, c_char}, path::Path, ptr, slice};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VfoxGltfVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv0: [f32; 2],
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VfoxGltfPrimitiveView {
    pub vertices: *const VfoxGltfVertex,
    pub vertex_count: usize,
    pub indices: *const u32,
    pub index_count: usize,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    /// Índice em `VfoxGltfScene::texture`, ou `usize::MAX` quando não há textura.
    pub texture: usize,
}

/// Textura RGBA8 pronta para copiar à GPU (linhas de cima para baixo).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VfoxGltfTextureView {
    pub pixels: *const u8,
    pub byte_count: usize,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VfoxGltfBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub valid: u32,
}

struct OwnedPrimitive {
    vertices: Vec<VfoxGltfVertex>,
    indices: Vec<u32>,
    base_color: [f32; 4],
    metallic: f32,
    roughness: f32,
    /// Índice em `VfoxGltfScene::textures`; None = sem textura.
    texture: Option<usize>,
    /// Nó glTF que contém esta malha (para animação de transformação).
    node: usize,
    /// Transformação de mundo usada ao assar as posições no import.
    rest_world: [[f32; 4]; 4],
    /// Skin (esqueleto) aplicado à primitiva, se houver.
    skin: Option<usize>,
    /// JOINTS_0 por vértice (índices dentro do skin). Vazio = sem skin.
    joints: Vec<[u16; 4]>,
    /// WEIGHTS_0 por vértice. Vazio = sem skin.
    weights: Vec<[f32; 4]>,
    /// Pesos padrão dos morph targets (do nó ou da malha). Vazio = sem morph.
    morph_weights: Vec<f32>,
    /// Deslocamentos de POSITION por target: `[target][vértice]`, já no espaço do nó.
    morph_positions: Vec<Vec<[f32; 3]>>,
    /// Deslocamentos de NORMAL por target: `[target][vértice]`.
    morph_normals: Vec<Vec<[f32; 3]>>,
}

struct OwnedTexture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

#[derive(Clone)]
struct OwnedNode {
    parent: Option<usize>,
    translation: [f32; 3],
    rotation: [f32; 4],
    scale: [f32; 3],
}

struct OwnedSkin {
    /// Índices de nós (glTF) dos joints, na ordem usada por JOINTS_0.
    joints: Vec<usize>,
    inverse_bind: Vec<[[f32; 4]; 4]>,
}

struct OwnedChannel {
    node: usize,
    property: Property,
    times: Vec<f32>,
    /// Valores achatados: 3 componentes (T/S), 4 (R) ou N pesos (morph).
    values: Vec<f32>,
    interpolation: Interpolation,
}

struct OwnedAnimation {
    name: String,
    duration: f32,
    channels: Vec<OwnedChannel>,
}

/// Visão emprestada de uma primitiva, para consumo em Rust (sem cópia).
pub struct PrimitiveView<'a> {
    pub vertices: &'a [VfoxGltfVertex],
    pub indices: &'a [u32],
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub texture: Option<usize>,
}

/// Visão emprestada de uma textura RGBA8.
pub struct TextureView<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
}

pub struct VfoxGltfScene {
    primitives: Vec<OwnedPrimitive>,
    textures: Vec<OwnedTexture>,
    nodes: Vec<OwnedNode>,
    skins: Vec<OwnedSkin>,
    animations: Vec<OwnedAnimation>,
    bounds: VfoxGltfBounds,
}

impl VfoxGltfScene {
    pub fn primitive_count(&self) -> usize {
        self.primitives.len()
    }

    pub fn primitive(&self, index: usize) -> Option<PrimitiveView<'_>> {
        let p = self.primitives.get(index)?;
        Some(PrimitiveView {
            vertices: &p.vertices,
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

    pub fn texture(&self, index: usize) -> Option<TextureView<'_>> {
        let t = self.textures.get(index)?;
        Some(TextureView {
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
        self.animations.get(index).map(|a| a.duration)
    }

    /// Deforma a primitiva no instante `time` da animação `animation` (None = repouso).
    ///
    /// A ordem é: 1) morph targets (deltas ponderados pelos pesos padrão e
    /// pelos canais `weights`); 2) skinning por matrizes de junta, se houver;
    /// 3) para malha sem skin, o delta entre a pose animada do nó e a pose de
    /// repouso assada nas posições. Sem nada disso, devolve os vértices de
    /// repouso.
    pub fn primitive_deformed(
        &self,
        index: usize,
        animation: Option<usize>,
        time: f32,
    ) -> Option<Vec<VfoxGltfVertex>> {
        let p = self.primitives.get(index)?;
        let tem_morph = !p.morph_positions.is_empty();
        if animation.is_none() && p.skin.is_none() && !tem_morph {
            return Some(p.vertices.clone());
        }

        let world = self.world_at(animation, time);
        let mut out = p.vertices.clone();

        // 1) Morph targets: soma dos deslocamentos ponderados. Acontece
        //    antes da skinning porque os deltas estão na pose de bind.
        if tem_morph {
            let pesos = self.morph_weights_at(p, animation, time);
            for (i, v) in out.iter_mut().enumerate() {
                for (t, &w) in pesos.iter().enumerate() {
                    if w == 0.0 {
                        continue;
                    }
                    if let Some(dp) = p.morph_positions.get(t).and_then(|m| m.get(i)) {
                        v.position[0] += dp[0] * w;
                        v.position[1] += dp[1] * w;
                        v.position[2] += dp[2] * w;
                    }
                    if let Some(dn) = p.morph_normals.get(t).and_then(|m| m.get(i)) {
                        v.normal[0] += dn[0] * w;
                        v.normal[1] += dn[1] * w;
                        v.normal[2] += dn[2] * w;
                    }
                }
                v.normal = normalize(v.normal);
            }
        }

        if let Some(skin_index) = p.skin {
            if let Some(skin) = self.skins.get(skin_index) {
                if p.joints.len() == out.len()
                    && p.weights.len() == out.len()
                    && !skin.joints.is_empty()
                {
                    let palette: Vec<[[f32; 4]; 4]> = skin
                        .joints
                        .iter()
                        .enumerate()
                        .map(|(j, &node)| {
                            let ibm = skin
                                .inverse_bind
                                .get(j)
                                .copied()
                                .unwrap_or(identity());
                            mat_mul(world[node], ibm)
                        })
                        .collect();
                    for (i, v) in out.iter_mut().enumerate() {
                        let mut acc = [0.0f32; 3];
                        let mut nacc = [0.0f32; 3];
                        let mut total = 0.0f32;
                        for k in 0..4 {
                            let w = p.weights[i][k];
                            if w <= 0.0 {
                                continue;
                            }
                            let j = p.joints[i][k] as usize;
                            let Some(m) = palette.get(j) else { continue };
                            total += w;
                            let pos = transform_position_affine(*m, v.position);
                            acc[0] += pos[0] * w;
                            acc[1] += pos[1] * w;
                            acc[2] += pos[2] * w;
                            let nrm = transform_direction_affine(*m, v.normal);
                            nacc[0] += nrm[0] * w;
                            nacc[1] += nrm[1] * w;
                            nacc[2] += nrm[2] * w;
                        }
                        if total > 1.0e-6 {
                            v.position = [acc[0] / total, acc[1] / total, acc[2] / total];
                            v.normal = normalize(nacc);
                        }
                    }
                    return Some(out);
                }
            }
        }

        // Sem skin: o vértice está no espaço de mundo do repouso. Aplica
        // `mundo_animado * inverso(mundo_repouso)`.
        if let Some(anim) = animation {
            let _ = anim;
            let delta = mat_mul(world[p.node], inverse_affine(p.rest_world));
            for v in out.iter_mut() {
                v.position = transform_position_affine(delta, v.position);
                v.normal = normalize(transform_direction_affine(delta, v.normal));
            }
        }
        Some(out)
    }

    /// Transformações de mundo dos nós na pose da animação `animation` no instante `time`.
    fn world_at(&self, animation: Option<usize>, time: f32) -> Vec<[[f32; 4]; 4]> {
        let mut pose = self.nodes.clone();
        if let Some(index) = animation {
            if let Some(anim) = self.animations.get(index) {
                for ch in &anim.channels {
                    let Some(node) = pose.get_mut(ch.node) else { continue };
                    let comps = match ch.property {
                        Property::Translation | Property::Scale => 3,
                        Property::Rotation => 4,
                        Property::MorphTargetWeights => continue,
                    };
                    let Some(value) = sample_channel(&ch.times, &ch.values, ch.interpolation, comps, time) else {
                        continue;
                    };
                    match ch.property {
                        Property::Translation => node.translation.copy_from_slice(&value[..3]),
                        Property::Rotation => node.rotation.copy_from_slice(&value[..4]),
                        Property::Scale => node.scale.copy_from_slice(&value[..3]),
                        Property::MorphTargetWeights => {}
                    }
                }
            }
        }

        let mut world = vec![identity(); pose.len()];
        // Os nós vêm em ordem topológica no glTF; ainda assim, resolve em
        // profundidade para não depender disso.
        fn resolver(
            i: usize,
            pose: &[OwnedNode],
            world: &mut [[[f32; 4]; 4]],
            visitando: &mut [u8],
        ) {
            if visitando[i] == 2 {
                return;
            }
            if visitando[i] == 1 {
                // Ciclo inválido: trata como raiz.
                world[i] = local_matrix(&pose[i]);
                visitando[i] = 2;
                return;
            }
            visitando[i] = 1;
            let local = local_matrix(&pose[i]);
            if let Some(parent) = pose[i].parent {
                resolver(parent, pose, world, visitando);
                world[i] = mat_mul(world[parent], local);
            } else {
                world[i] = local;
            }
            visitando[i] = 2;
        }
        let mut visitando = vec![0u8; pose.len()];
        for i in 0..pose.len() {
            resolver(i, &pose, &mut world, &mut visitando);
        }
        world
    }

    /// Pesos dos morph targets da primitiva no instante `time`: parte dos pesos
    /// padrão e aplica os canais `weights` da animação cujo nó é o da malha.
    fn morph_weights_at(
        &self,
        p: &OwnedPrimitive,
        animation: Option<usize>,
        time: f32,
    ) -> Vec<f32> {
        let mut pesos = p.morph_weights.clone();
        pesos.resize(p.morph_positions.len(), 0.0);
        let Some(index) = animation else {
            return pesos;
        };
        let Some(anim) = self.animations.get(index) else {
            return pesos;
        };
        for ch in &anim.channels {
            if ch.property != Property::MorphTargetWeights || ch.node != p.node {
                continue;
            }
            let keys = ch.times.len();
            if keys == 0 || ch.values.len() % keys != 0 {
                continue;
            }
            let mut comps = ch.values.len() / keys;
            if ch.interpolation == Interpolation::CubicSpline {
                comps /= 3;
            }
            if comps == 0 {
                continue;
            }
            let Some(value) = sample_channel(&ch.times, &ch.values, ch.interpolation, comps, time) else {
                continue;
            };
            // Um canal pode cobrir todos os alvos ou um subconjunto; escreve
            // a partir do começo (formato exportado pelo Blender).
            let n = comps.min(pesos.len());
            pesos[..n].copy_from_slice(&value[..n]);
        }
        pesos
    }

    pub fn bounds(&self) -> VfoxGltfBounds {
        self.bounds
    }
}

impl Default for VfoxGltfPrimitiveView {
    fn default() -> Self {
        Self {
            vertices: ptr::null(), vertex_count: 0,
            indices: ptr::null(), index_count: 0,
            base_color: [1.0; 4], metallic: 0.0, roughness: 1.0,
            texture: usize::MAX,
        }
    }
}

/// Converte o formato decodificado pelo `gltf` para RGBA8.
fn image_to_rgba(img: &gltf::image::Data) -> Option<Vec<u8>> {
    use gltf::image::Format;
    let n = img.width as usize * img.height as usize;
    let mut out = Vec::with_capacity(n * 4);
    match img.format {
        Format::R8 => {
            for &r in &img.pixels {
                out.extend_from_slice(&[r, r, r, 255]);
            }
        }
        Format::R8G8 => {
            for px in img.pixels.chunks_exact(2) {
                out.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
        }
        Format::R8G8B8 => {
            for px in img.pixels.chunks_exact(3) {
                out.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
        Format::R8G8B8A8 => {
            out.extend_from_slice(&img.pixels);
        }
        Format::R16 => {
            for px in img.pixels.chunks_exact(2) {
                let v = px[0];
                out.extend_from_slice(&[v, v, v, 255]);
            }
        }
        Format::R16G16 => {
            for px in img.pixels.chunks_exact(4) {
                out.extend_from_slice(&[px[0], px[0], px[0], px[2]]);
            }
        }
        Format::R16G16B16 => {
            for px in img.pixels.chunks_exact(6) {
                out.extend_from_slice(&[px[0], px[2], px[4], 255]);
            }
        }
        Format::R16G16B16A16 => {
            for px in img.pixels.chunks_exact(8) {
                out.extend_from_slice(&[px[0], px[2], px[4], px[6]]);
            }
        }
        Format::R32G32B32FLOAT => {
            for px in img.pixels.chunks_exact(12) {
                for c in 0..3 {
                    let v = f32::from_le_bytes([px[c * 4], px[c * 4 + 1], px[c * 4 + 2], px[c * 4 + 3]]);
                    out.push((v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                }
                out.push(255);
            }
        }
        Format::R32G32B32A32FLOAT => {
            for px in img.pixels.chunks_exact(16) {
                for c in 0..4 {
                    let v = f32::from_le_bytes([px[c * 4], px[c * 4 + 1], px[c * 4 + 2], px[c * 4 + 3]]);
                    out.push((v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                }
            }
        }
    }
    if out.len() == n * 4 { Some(out) } else { None }
}

fn mat_mul(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

fn transform_position(m: [[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

fn transform_normal(m: [[f32; 4]; 4], n: [f32; 3]) -> [f32; 3] {
    let v = [
        m[0][0] * n[0] + m[1][0] * n[1] + m[2][0] * n[2],
        m[0][1] * n[0] + m[1][1] * n[1] + m[2][1] * n[2],
        m[0][2] * n[0] + m[1][2] * n[1] + m[2][2] * n[2],
    ];
    normalize(v)
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1.0e-8 { [v[0] / len, v[1] / len, v[2] / len] } else { [0.0, 1.0, 0.0] }
}

fn identity() -> [[f32; 4]; 4] {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

fn transform_position_affine(m: [[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    transform_position(m, p)
}

fn transform_direction_affine(m: [[f32; 4]; 4], n: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * n[0] + m[1][0] * n[1] + m[2][0] * n[2],
        m[0][1] * n[0] + m[1][1] * n[1] + m[2][1] * n[2],
        m[0][2] * n[0] + m[1][2] * n[1] + m[2][2] * n[2],
    ]
}

/// Matriz local T * R * S em coluna-major (mesma convenção do glTF).
fn local_matrix(node: &OwnedNode) -> [[f32; 4]; 4] {
    let [x, y, z, w] = node.rotation;
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz) = (x * y, x * z, y * z);
    let (wx, wy, wz) = (w * x, w * y, w * z);
    let sx = node.scale[0];
    let sy = node.scale[1];
    let sz = node.scale[2];
    let mut m = identity();
    // colunas da rotação, já com escala
    m[0][0] = (1.0 - 2.0 * (yy + zz)) * sx;
    m[0][1] = (2.0 * (xy + wz)) * sx;
    m[0][2] = (2.0 * (xz - wy)) * sx;
    m[1][0] = (2.0 * (xy - wz)) * sy;
    m[1][1] = (1.0 - 2.0 * (xx + zz)) * sy;
    m[1][2] = (2.0 * (yz + wx)) * sy;
    m[2][0] = (2.0 * (xz + wy)) * sz;
    m[2][1] = (2.0 * (yz - wx)) * sz;
    m[2][2] = (1.0 - 2.0 * (xx + yy)) * sz;
    m[3][0] = node.translation[0];
    m[3][1] = node.translation[1];
    m[3][2] = node.translation[2];
    m
}

/// Inversa de uma matriz afim coluna-major.
fn inverse_affine(m: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let a00 = m[0][0]; let a01 = m[1][0]; let a02 = m[2][0];
    let a10 = m[0][1]; let a11 = m[1][1]; let a12 = m[2][1];
    let a20 = m[0][2]; let a21 = m[1][2]; let a22 = m[2][2];
    let det = a00 * (a11 * a22 - a12 * a21)
        - a01 * (a10 * a22 - a12 * a20)
        + a02 * (a10 * a21 - a11 * a20);
    if det.abs() < 1.0e-12 {
        return identity();
    }
    let id = 1.0 / det;
    let i00 = (a11 * a22 - a12 * a21) * id;
    let i01 = (a02 * a21 - a01 * a22) * id;
    let i02 = (a01 * a12 - a02 * a11) * id;
    let i10 = (a12 * a20 - a10 * a22) * id;
    let i11 = (a00 * a22 - a02 * a20) * id;
    let i12 = (a02 * a10 - a00 * a12) * id;
    let i20 = (a10 * a21 - a11 * a20) * id;
    let i21 = (a01 * a20 - a00 * a21) * id;
    let i22 = (a00 * a11 - a01 * a10) * id;
    let t = [m[3][0], m[3][1], m[3][2]];
    let mut r = identity();
    // r = A^-1 (coluna-major: r[col][row] = i[row][col])
    r[0][0] = i00; r[0][1] = i10; r[0][2] = i20;
    r[1][0] = i01; r[1][1] = i11; r[1][2] = i21;
    r[2][0] = i02; r[2][1] = i12; r[2][2] = i22;
    r[3][0] = -(i00 * t[0] + i01 * t[1] + i02 * t[2]);
    r[3][1] = -(i10 * t[0] + i11 * t[1] + i12 * t[2]);
    r[3][2] = -(i20 * t[0] + i21 * t[1] + i22 * t[2]);
    r
}

fn slerp_quat(a: [f32; 4], b: [f32; 4], u: f32) -> [f32; 4] {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut b = b;
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        dot = -dot;
    }
    if dot > 0.9995 {
        let mut r = [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u,
            a[2] + (b[2] - a[2]) * u,
            a[3] + (b[3] - a[3]) * u,
        ];
        let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3]).sqrt();
        if len > 1.0e-8 {
            for v in &mut r { *v /= len; }
        }
        return r;
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin = theta.sin();
    let wa = (theta * (1.0 - u)).sin() / sin;
    let wb = (theta * u).sin() / sin;
    [
        a[0] * wa + b[0] * wb,
        a[1] * wa + b[1] * wb,
        a[2] * wa + b[2] * wb,
        a[3] * wa + b[3] * wb,
    ]
}

/// Amostra um canal no instante `time`. `values` é achatado e tem
/// `components` por chave (ou 3× para CUBICSPLINE: entrada, valor, saída).
fn sample_channel(
    times: &[f32],
    values: &[f32],
    interpolation: Interpolation,
    components: usize,
    time: f32,
) -> Option<Vec<f32>> {
    if times.is_empty() || values.is_empty() || components == 0 {
        return None;
    }
    let stride = if interpolation == Interpolation::CubicSpline {
        components * 3
    } else {
        components
    };
    if values.len() < times.len() * stride {
        return None;
    }
    let lerp = |a: &[f32], b: &[f32], u: f32| -> Vec<f32> {
        if components == 4 {
            let qa = [a[0], a[1], a[2], a[3]];
            let qb = [b[0], b[1], b[2], b[3]];
            return slerp_quat(qa, qb, u).to_vec();
        }
        (0..components).map(|i| a[i] + (b[i] - a[i]) * u).collect()
    };
    let value_at = |key: usize| -> &[f32] {
        let base = key * stride + if stride != components { components } else { 0 };
        &values[base..base + components]
    };

    if time <= times[0] {
        return Some(value_at(0).to_vec());
    }
    let last = times.len() - 1;
    if time >= times[last] {
        return Some(value_at(last).to_vec());
    }
    // Índice da chave anterior
    let mut lo = 0usize;
    let mut hi = last;
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if times[mid] <= time { lo = mid } else { hi = mid; }
    }
    let i = lo;
    let dt = (times[i + 1] - times[i]).max(1.0e-8);
    let u = ((time - times[i]) / dt).clamp(0.0, 1.0);
    let a = value_at(i);
    let b = value_at(i + 1);
    match interpolation {
        Interpolation::Step => Some(a.to_vec()),
        Interpolation::Linear => Some(lerp(a, b, u)),
        Interpolation::CubicSpline => {
            let t0 = &values[i * stride + 2 * components..i * stride + 3 * components];
            let t1 = &values[(i + 1) * stride..(i + 1) * stride + components];
            let u2 = u * u;
            let u3 = u2 * u;
            let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
            let h10 = u3 - 2.0 * u2 + u;
            let h01 = -2.0 * u3 + 3.0 * u2;
            let h11 = u3 - u2;
            let mut out = vec![0.0f32; components];
            for k in 0..components {
                out[k] = h00 * a[k] + h10 * dt * t0[k] + h01 * b[k] + h11 * dt * t1[k];
            }
            if components == 4 {
                let len = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2] + out[3] * out[3]).sqrt();
                if len > 1.0e-8 {
                    for v in &mut out { *v /= len; }
                }
            }
            Some(out)
        }
    }
}

fn update_bounds(bounds: &mut VfoxGltfBounds, p: [f32; 3]) {
    if bounds.valid == 0 {
        bounds.min = p;
        bounds.max = p;
        bounds.valid = 1;
        return;
    }
    for axis in 0..3 {
        bounds.min[axis] = bounds.min[axis].min(p[axis]);
        bounds.max[axis] = bounds.max[axis].max(p[axis]);
    }
}

fn append_node(
    node: Node<'_>, node_index: usize, parent: [[f32; 4]; 4], buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data], texture_map: &mut HashMap<usize, usize>,
    skins: &[OwnedSkin], out: &mut VfoxGltfScene,
) -> Result<(), String> {
    let world = mat_mul(parent, node.transform().matrix());
    let skin = node.skin().map(|s| s.index());
    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            if primitive.mode() != Mode::Triangles {
                continue;
            }
            let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|b| b.0.as_slice()));
            let positions: Vec<[f32; 3]> = reader.read_positions()
                .ok_or_else(|| format!("mesh {} primitiva sem POSITION", mesh.index()))?
                .map(|p| transform_position(world, p)).collect();
            if positions.is_empty() { continue; }

            let raw_normals: Option<Vec<[f32; 3]>> = reader.read_normals()
                .map(|values| values.map(|n| transform_normal(world, n)).collect());
            let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0)
                .map(|values| values.into_f32().collect())
                .unwrap_or_else(|| vec![[0.0; 2]; positions.len()]);
            let indices: Vec<u32> = reader.read_indices()
                .map(|values| values.into_u32().collect())
                .unwrap_or_else(|| (0..positions.len() as u32).collect());

            let joints: Vec<[u16; 4]> = reader.read_joints(0)
                .map(|values| values.into_u16().collect())
                .unwrap_or_default();
            let weights: Vec<[f32; 4]> = reader.read_weights(0)
                .map(|values| values.into_f32().collect())
                .unwrap_or_default();

            // Morph targets: deltas por vértice no espaço local da malha. Aplica
            // a parte linear da transformação de mundo (as posições já foram
            // assadas no espaço de mundo).
            let mut morph_positions: Vec<Vec<[f32; 3]>> = Vec::new();
            let mut morph_normals: Vec<Vec<[f32; 3]>> = Vec::new();
            for (pos, nrm, _tan) in reader.read_morph_targets() {
                let mut dp: Vec<[f32; 3]> = pos
                    .map(|it| it.map(|d| transform_direction_affine(world, d)).collect())
                    .unwrap_or_default();
                let mut dn: Vec<[f32; 3]> = nrm
                    .map(|it| it.map(|d| transform_direction_affine(world, d)).collect())
                    .unwrap_or_default();
                if dp.len() != positions.len() {
                    dp.resize(positions.len(), [0.0; 3]);
                }
                if dn.len() != positions.len() {
                    dn.resize(positions.len(), [0.0; 3]);
                }
                morph_positions.push(dp);
                morph_normals.push(dn);
            }
            let mut morph_weights: Vec<f32> = node
                .weights()
                .or_else(|| mesh.weights())
                .map(|w| w.to_vec())
                .unwrap_or_default();
            morph_weights.resize(morph_positions.len(), 0.0);
            if morph_positions.is_empty() {
                morph_weights.clear();
            }

            let has_skin = skin
                .and_then(|s| skins.get(s))
                .map(|s| !s.joints.is_empty())
                .unwrap_or(false)
                && joints.len() == positions.len()
                && weights.len() == positions.len();

            if uvs.len() != positions.len() || indices.iter().any(|&i| i as usize >= positions.len()) {
                return Err(format!("mesh {} contém accessor incompatível", mesh.index()));
            }

            let pbr = primitive.material().pbr_metallic_roughness();
            let base_color = pbr.base_color_factor();
            let texture = pbr.base_color_texture().and_then(|info| {
                let image_index = info.texture().source().index();
                if let Some(&t) = texture_map.get(&image_index) {
                    return Some(t);
                }
                let data = images.get(image_index)?;
                let rgba = image_to_rgba(data)?;
                out.textures.push(OwnedTexture {
                    width: data.width,
                    height: data.height,
                    rgba,
                });
                let t = out.textures.len() - 1;
                texture_map.insert(image_index, t);
                Some(t)
            });
            let mut vertices = Vec::with_capacity(positions.len());
            for i in 0..positions.len() {
                update_bounds(&mut out.bounds, positions[i]);
                vertices.push(VfoxGltfVertex {
                    position: positions[i],
                    normal: raw_normals.as_ref().and_then(|n| n.get(i).copied()).unwrap_or([0.0; 3]),
                    uv0: uvs[i],
                    color: base_color,
                });
            }
            if raw_normals.is_none() {
                for tri in indices.chunks_exact(3) {
                    let a = vertices[tri[0] as usize].position;
                    let b = vertices[tri[1] as usize].position;
                    let c = vertices[tri[2] as usize].position;
                    let u = [b[0]-a[0], b[1]-a[1], b[2]-a[2]];
                    let v = [c[0]-a[0], c[1]-a[1], c[2]-a[2]];
                    let n = normalize([u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]]);
                    for &idx in tri { vertices[idx as usize].normal = n; }
                }
            }
            out.primitives.push(OwnedPrimitive {
                vertices, indices, base_color,
                metallic: pbr.metallic_factor(), roughness: pbr.roughness_factor(),
                texture,
                node: node_index,
                rest_world: world,
                skin: if has_skin { skin } else { None },
                joints: if has_skin { joints } else { Vec::new() },
                weights: if has_skin { weights } else { Vec::new() },
                morph_weights,
                morph_positions,
                morph_normals,
            });
        }
    }

    for child in node.children() {
        let idx = child.index();
        append_node(
            child, idx, world, buffers, images, texture_map, skins, out,
        )?;
    }
    Ok(())
}

/// Importa uma cena glTF/GLB para uso em Rust (sem passar pela ABI C).
pub fn import_scene(path: &Path) -> Result<VfoxGltfScene, String> {
    import(path)
}

fn import(path: &Path) -> Result<VfoxGltfScene, String> {
    let (document, buffers, images) = gltf::import(path)
        .map_err(|e| format!("falha ao importar glTF: {e}"))?;
    let scene: Scene<'_> = document.default_scene()
        .or_else(|| document.scenes().next())
        .ok_or_else(|| "asset glTF sem cena".to_string())?;

    // Nós: transformação de repouso e hierarquia. Necessários para animar
    // tanto malhas normais quanto ossos de skin.
    let mut nodes: Vec<OwnedNode> = document
        .nodes()
        .map(|n| {
            let (translation, rotation, scale) = n.transform().decomposed();
            OwnedNode { parent: None, translation, rotation, scale }
        })
        .collect();
    for n in document.nodes() {
        for child in n.children() {
            if let Some(slot) = nodes.get_mut(child.index()) {
                slot.parent = Some(n.index());
            }
        }
    }

    // Skins: lista de nós-junta + matrizes inversas de bind.
    let mut skins: Vec<OwnedSkin> = Vec::new();
    for skin in document.skins() {
        let joints: Vec<usize> = skin.joints().map(|n| n.index()).collect();
        let mut inverse_bind: Vec<[[f32; 4]; 4]> = skin
            .reader(|b| buffers.get(b.index()).map(|d| d.0.as_slice()))
            .read_inverse_bind_matrices()
            .map(|it| it.collect())
            .unwrap_or_default();
        if inverse_bind.len() != joints.len() {
            inverse_bind.resize(joints.len(), identity());
        }
        skins.push(OwnedSkin { joints, inverse_bind });
    }

    let animations = carregar_animacoes(&document, &buffers);

    let identity_m = identity();
    let mut out = VfoxGltfScene {
        primitives: Vec::new(),
        textures: Vec::new(),
        nodes,
        skins: Vec::new(),
        animations,
        bounds: VfoxGltfBounds::default(),
    };
    let mut texture_map = HashMap::new();
    for node in scene.nodes() {
        let idx = node.index();
        append_node(
            node, idx, identity_m, &buffers, &images, &mut texture_map,
            &skins, &mut out,
        )?;
    }
    out.skins = skins;
    if out.primitives.is_empty() { return Err("cena glTF sem primitivas triangulares com POSITION".into()); }
    Ok(out)
}

fn carregar_animacoes(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
) -> Vec<OwnedAnimation> {
    let mut animations = Vec::new();
    for anim in document.animations() {
        let mut channels = Vec::new();
        let mut duration = 0.0f32;
        for ch in anim.channels() {
            let target = ch.target();
            let node = target.node();
            let property = target.property();
            let reader = ch.reader(|b| buffers.get(b.index()).map(|d| d.0.as_slice()));
            let Some(inputs) = reader.read_inputs() else { continue };
            let times: Vec<f32> = inputs.collect();
            if times.is_empty() { continue; }
            if let Some(&last) = times.last() {
                duration = duration.max(last);
            }
            let Some(outputs) = reader.read_outputs() else { continue };
            let values: Vec<f32> = match outputs {
                gltf::animation::util::ReadOutputs::Translations(it) => {
                    it.flat_map(|v| v.into_iter()).collect()
                }
                gltf::animation::util::ReadOutputs::Rotations(it) => {
                    it.into_f32().flatten().collect()
                }
                gltf::animation::util::ReadOutputs::Scales(it) => {
                    it.flat_map(|v| v.into_iter()).collect()
                }
                gltf::animation::util::ReadOutputs::MorphTargetWeights(it) => {
                    it.into_f32().collect()
                }
            };
            // Canais de morph ainda não são aplicados, mas ficam guardados
            // para a próxima etapa.
            channels.push(OwnedChannel {
                node: node.index(),
                property,
                times,
                values,
                interpolation: ch.sampler().interpolation(),
            });
        }
        animations.push(OwnedAnimation {
            name: anim.name().unwrap_or("").to_string(),
            duration,
            channels,
        });
    }
    animations
}

unsafe fn write_error(dst: *mut c_char, cap: usize, message: &str) {
    if dst.is_null() || cap == 0 { return; }
    let bytes = message.as_bytes();
    let n = bytes.len().min(cap - 1);
    ptr::copy_nonoverlapping(bytes.as_ptr(), dst.cast::<u8>(), n);
    *dst.add(n) = 0;
}

/// Loads a `.gltf` or `.glb` scene. Returned memory remains valid until free.
#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_load(path: *const c_char,
                                        error_out: *mut c_char,
                                        error_capacity: usize) -> *mut VfoxGltfScene {
    if path.is_null() {
        write_error(error_out, error_capacity, "caminho nulo");
        return ptr::null_mut();
    }
    let path = match CStr::from_ptr(path).to_str() {
        Ok(p) => p,
        Err(_) => { write_error(error_out, error_capacity, "caminho não UTF-8"); return ptr::null_mut(); }
    };
    match std::panic::catch_unwind(|| import(Path::new(path))) {
        Ok(Ok(scene)) => Box::into_raw(Box::new(scene)),
        Ok(Err(e)) => { write_error(error_out, error_capacity, &e); ptr::null_mut() }
        Err(_) => { write_error(error_out, error_capacity, "panic interno no importador glTF"); ptr::null_mut() }
    }
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_primitive_count(scene: *const VfoxGltfScene) -> usize {
    scene.as_ref().map_or(0, |s| s.primitives.len())
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_get_primitive(scene: *const VfoxGltfScene,
                                                   index: usize,
                                                   out: *mut VfoxGltfPrimitiveView) -> bool {
    if scene.is_null() || out.is_null() { return false; }
    let scene = &*scene;
    let Some(p) = scene.primitives.get(index) else { return false; };
    *out = VfoxGltfPrimitiveView {
        vertices: p.vertices.as_ptr(), vertex_count: p.vertices.len(),
        indices: p.indices.as_ptr(), index_count: p.indices.len(),
        base_color: p.base_color, metallic: p.metallic, roughness: p.roughness,
        texture: p.texture.unwrap_or(usize::MAX),
    };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_texture_count(scene: *const VfoxGltfScene) -> usize {
    scene.as_ref().map_or(0, |s| s.textures.len())
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_get_texture(scene: *const VfoxGltfScene,
                                                 index: usize,
                                                 out: *mut VfoxGltfTextureView) -> bool {
    if scene.is_null() || out.is_null() { return false; }
    let Some(t) = (&(*scene).textures).get(index) else { return false; };
    *out = VfoxGltfTextureView {
        pixels: t.rgba.as_ptr(), byte_count: t.rgba.len(),
        width: t.width, height: t.height,
    };
    true
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_copy_primitive_vertices(scene: *const VfoxGltfScene,
                                                               index: usize,
                                                               dst: *mut VfoxGltfVertex,
                                                               capacity: usize) -> usize {
    if scene.is_null() || dst.is_null() { return 0; }
    let Some(p) = (&(*scene).primitives).get(index) else { return 0; };
    if capacity < p.vertices.len() { return 0; }
    ptr::copy_nonoverlapping(p.vertices.as_ptr(), dst, p.vertices.len());
    p.vertices.len()
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_copy_primitive_indices(scene: *const VfoxGltfScene,
                                                              index: usize,
                                                              dst: *mut u32,
                                                              capacity: usize) -> usize {
    if scene.is_null() || dst.is_null() { return 0; }
    let Some(p) = (&(*scene).primitives).get(index) else { return 0; };
    if capacity < p.indices.len() { return 0; }
    ptr::copy_nonoverlapping(p.indices.as_ptr(), dst, p.indices.len());
    p.indices.len()
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_get_bounds(scene: *const VfoxGltfScene,
                                                out: *mut VfoxGltfBounds) -> bool {
    if scene.is_null() || out.is_null() { return false; }
    *out = (*scene).bounds;
    true
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_free(scene: *mut VfoxGltfScene) {
    if !scene.is_null() { drop(Box::from_raw(scene)); }
}

/// Helper to make C-side copies from borrowed slices while the scene is alive.
#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_copy_vertices(view: *const VfoxGltfPrimitiveView,
                                                   dst: *mut VfoxGltfVertex,
                                                   capacity: usize) -> usize {
    if view.is_null() || dst.is_null() { return 0; }
    let view = &*view;
    if capacity < view.vertex_count { return 0; }
    ptr::copy_nonoverlapping(view.vertices, dst, view.vertex_count);
    view.vertex_count
}

#[no_mangle]
pub unsafe extern "C" fn vfox_gltf_copy_indices(view: *const VfoxGltfPrimitiveView,
                                                  dst: *mut u32,
                                                  capacity: usize) -> usize {
    if view.is_null() || dst.is_null() { return 0; }
    let view = &*view;
    if capacity < view.index_count { return 0; }
    let src = slice::from_raw_parts(view.indices, view.index_count);
    ptr::copy_nonoverlapping(src.as_ptr(), dst, src.len());
    src.len()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn importa_o_cubo_de_exemplo_do_projeto() {
        let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Libraries/data/models/cubo.gltf");
        let cena = import_scene(&caminho).expect("cubo.gltf deve importar");
        assert!(cena.primitive_count() >= 1);
        let p = cena.primitive(0).expect("primeira primitiva");
        assert!(p.vertices.len() >= 3);
        assert_eq!(p.indices.len() % 3, 0);
        let b = cena.bounds();
        assert_eq!(b.valid, 1);
        assert!(b.min[0] <= -1.0 && b.max[0] >= 1.0);
    }

    #[test]
    fn importa_textura_de_cor_base() {
        let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Libraries/data/models/cubo_texturizado.gltf");
        let cena = import_scene(&caminho).expect("cubo_texturizado.gltf deve importar");
        assert_eq!(cena.texture_count(), 1);
        let t = cena.texture(0).expect("textura de cor base");
        assert_eq!((t.width, t.height), (64, 64));
        assert_eq!(t.rgba.len(), 64 * 64 * 4);
        assert!(t.rgba.chunks_exact(4).any(|p| p[..3] != [255, 255, 255]));
        let p = cena.primitive(0).expect("primeira primitiva");
        assert_eq!(p.texture, Some(0));
        assert!(p.vertices.iter().any(|v| v.uv0 != [0.0, 0.0]));
    }

    #[test]
    fn importa_skin_e_animacao_e_deforma_a_coluna() {
        let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Libraries/data/models/coluna_animada.gltf");
        let cena = import_scene(&caminho).expect("coluna_animada.gltf deve importar");
        assert_eq!(cena.animation_count(), 1);
        let duracao = cena.animation_duration(0).expect("duração");
        assert!((duracao - 1.0).abs() < 1.0e-3, "duração={duracao}");

        let repouso = cena.primitive_deformed(0, Some(0), 0.0).expect("pose de repouso");
        let dobrada = cena.primitive_deformed(0, Some(0), 1.0).expect("pose animada");
        assert_eq!(repouso.len(), dobrada.len());

        let topo_repouso = repouso
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MIN, f32::max);
        let topo_dobrado = dobrada
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MIN, f32::max);
        assert!(
            topo_dobrado > topo_repouso + 0.1,
            "o topo deve subir ao dobrar: {topo_repouso} -> {topo_dobrado}"
        );

        // A base está no osso 0 e não deve se mover.
        let base_repouso = repouso
            .iter()
            .filter(|v| v.position[1] < -0.5)
            .map(|v| v.position)
            .collect::<Vec<_>>();
        let base_dobrada = dobrada
            .iter()
            .filter(|v| v.position[1] < -0.5)
            .map(|v| v.position)
            .collect::<Vec<_>>();
        assert_eq!(base_repouso.len(), base_dobrada.len());
        for (a, b) in base_repouso.iter().zip(&base_dobrada) {
            assert!((a[0] - b[0]).abs() < 1.0e-4, "{a:?} != {b:?}");
            assert!((a[1] - b[1]).abs() < 1.0e-4, "{a:?} != {b:?}");
            assert!((a[2] - b[2]).abs() < 1.0e-4, "{a:?} != {b:?}");
        }
    }

    #[test]
    fn importa_morph_targets_e_anima_os_pesos() {
        let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Libraries/data/models/morph.gltf");
        let cena = import_scene(&caminho).expect("morph.gltf deve importar");
        assert_eq!(cena.animation_count(), 1);

        let z_max = |vs: &[VfoxGltfVertex]| vs.iter().map(|v| v.position[2]).fold(f32::MIN, f32::max);

        let repouso = cena.primitive_deformed(0, None, 0.0).expect("repouso");
        assert!(z_max(&repouso).abs() < 1.0e-5, "sem morph em repouso");

        let meio = cena.primitive_deformed(0, Some(0), 0.5).expect("meio");
        let cheio = cena.primitive_deformed(0, Some(0), 1.0).expect("cheio");
        assert!((z_max(&meio) - 0.75).abs() < 1.0e-3, "meio={}", z_max(&meio));
        assert!((z_max(&cheio) - 1.5).abs() < 1.0e-3, "cheio={}", z_max(&cheio));

        // Os vértices de baixo não se movem.
        for v in &cheio {
            if v.position[1] < 0.0 {
                assert!(v.position[2].abs() < 1.0e-5);
            }
        }
    }
}
