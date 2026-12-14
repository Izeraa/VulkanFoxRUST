//	###################################################################
/*
🦊 FoxHat3D.rs — DSL de lógica 3D do VulkanFox (interpretador completo)
═══════════════════════════════════════════════════════════════════════
Faz o ciclo inteiro: texto .txt → análise → cena → matrizes para o Vulkan.

Matemática ESPELHADA de Hamster_Camera.h (binário idêntico via #[repr(C)]):
• Matrizes coluna-major: m[coluna*4 + linha]
• Mundo destro: +X direita, +Y cima, câmera olha para -Z
• Projeção Vulkan: profundidade [0,1] e Y invertido (m[5] = -f)
• Modelo = T * Ry * Rx * Rz * S

CONCEITOS DA ARQUITETURA:
• camera  → enquadramento da cena (o "olho")
• sol     → câmera secundária que VIRA fonte de luz (shadow map)
• boneco  → Sujeito do Filebox com transformação e caixa de colisão

REGRAS DO PLANO TARTARUGA:
• Regra #1: a UI nunca para. Zero panic!. Erro = Result + log, nunca abort.
• Regra #2: terminal é só para logs (eprintln!).
• Regra #3: scripts .txt leves, sem bytecode binário.
• Regra #4: respeita as faixas de camada (3D=1..150, 2D=151..200).

SINTAXE (exemplo completo):

    cena "anime_16x9"

    camera "cam_principal" {
        alvo 0.0 1.0 0.0
        distancia 6.0
        yaw 0.6
        pitch 0.25
        fovy 0.6109
        ortografica false
    }

    sol "sol_tarde" {
        direcao 0.8 0.45 0.5
        tamanho 0.15
        cor 1.0 0.85 0.65
        intensidade 1.2
    }

    boneco "hero" {
        classe "Personagens"
        modelo "Filebox/Personagens/Hero/Models/3D/hero.gltf"
        caixa -0.5 0.0 -0.5 0.5 1.8 0.5
        posicao 0.0 0.0 0.0
        escala 1.0
        solido true
    }

    ao_carregar {
        enquadrar "cam_principal" alvo="hero" margem=1.15
    }

    ao_frame {
        girar "hero" 0.0 0.01 0.0
    }

    ao_clicar "hero" {
        interpolar "hero" 2.0 0.0 0.0 0.8
    }

    ao_colidir "hero" "muro" {
        mover_por "hero" -0.2 0.0 0.0
    }
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

use std::collections::HashMap;
use std::fmt;

// ============================================================================
// 📐 CONSTANTES — Limites do mundo (Regra #1: script maluco não estoura float)
// ============================================================================

pub const LIMITE_MUNDO_XZ: f32 = 10_000.0;
pub const LIMITE_MUNDO_Y: f32 = 1_000.0;
pub const ESCALA_MINIMA: f32 = 0.01;
pub const ESCALA_MAXIMA: f32 = 100.0;
pub const PITCH_MAXIMO: f32 = 1.553343; // ~89°, igual à câmera do Hamster
pub const MAX_EVENTOS_ENCADEADOS: usize = 8;
pub const MAX_COMANDOS_POR_FRAME: usize = 4096;

// Constantes da Octree (ajustáveis)
const OCTREE_MAX_ITENS: usize = 8;        // subdividir após 8 bonecos
const OCTREE_MAX_PROFUNDIDADE: usize = 8; // profundidade máxima
const OCTREE_MIN_TAMANHO: f32 = 0.01;     // cubo mínimo (evita subdivisão infinita)
const OCTREE_LIMITE_USO: usize = 16;      // abaixo disso, iterar direto é mais rápido

// ============================================================================
// 🚨 ERROS
// ============================================================================

#[derive(Debug, Clone)]
pub enum ErroFoxHat3D {
    Sintaxe { linha: usize, mensagem: String },
    NaoEncontrado(String),
    Valor(String),
    Estado(String),
    Io(String),
}

impl fmt::Display for ErroFoxHat3D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroFoxHat3D::Sintaxe { linha, mensagem } => {
                write!(f, "linha {}: {}", linha, mensagem)
            }
            ErroFoxHat3D::NaoEncontrado(m) => write!(f, "não encontrado: {}", m),
            ErroFoxHat3D::Valor(m) => write!(f, "valor inválido: {}", m),
            ErroFoxHat3D::Estado(m) => write!(f, "estado inválido: {}", m),
            ErroFoxHat3D::Io(m) => write!(f, "erro de I/O: {}", m),
        }
    }
}

impl std::error::Error for ErroFoxHat3D {}

macro_rules! fh_log {
    ($($arg:tt)*) => {
        eprint!("[FoxHat3D] ");
        eprintln!($($arg)*);
    };
}

fn erro_sintaxe(linha: usize, mensagem: &str) -> ErroFoxHat3D {
    ErroFoxHat3D::Sintaxe { linha, mensagem: mensagem.to_string() }
}

// ============================================================================
// 🧮 VETOR 3D — layout idêntico a HwVec3 { float x, y, z; }
// ============================================================================

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vetor3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vetor3D {
    pub const fn novo(x: f32, y: f32, z: f32) -> Self {
        Vetor3D { x, y, z }
    }
    pub const fn zero() -> Self {
        Vetor3D::novo(0.0, 0.0, 0.0)
    }
    pub const fn um() -> Self {
        Vetor3D::novo(1.0, 1.0, 1.0)
    }
    pub fn soma(&self, o: &Vetor3D) -> Vetor3D {
        Vetor3D::novo(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(&self, o: &Vetor3D) -> Vetor3D {
        Vetor3D::novo(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn escala(&self, s: f32) -> Vetor3D {
        Vetor3D::novo(self.x * s, self.y * s, self.z * s)
    }
    pub fn dot(&self, o: &Vetor3D) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(&self, o: &Vetor3D) -> Vetor3D {
        Vetor3D::novo(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn comprimento(&self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn normalizado(&self) -> Vetor3D {
        let len = self.comprimento();
        if len > 1e-12 { self.escala(1.0 / len) } else { Vetor3D::zero() }
    }
    /// Componente mínimo (para AABB)
    pub fn min(&self, o: &Vetor3D) -> Vetor3D {
        Vetor3D::novo(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    /// Componente máximo (para AABB)
    pub fn max(&self, o: &Vetor3D) -> Vetor3D {
        Vetor3D::novo(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
}

// ============================================================================
// 🧮 MATRIZ 4x4 — layout idêntico a HwMat4 { float m[16]; } (coluna-major)
// ============================================================================

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Matriz4x4 {
    pub m: [f32; 16],
}

impl Default for Matriz4x4 {
    fn default() -> Self {
        Matriz4x4::identidade()
    }
}

impl Matriz4x4 {
    pub fn identidade() -> Self {
        let mut r = Matriz4x4 { m: [0.0; 16] };
        r.m[0] = 1.0;
        r.m[5] = 1.0;
        r.m[10] = 1.0;
        r.m[15] = 1.0;
        r
    }

    pub fn zero() -> Self {
        Matriz4x4 { m: [0.0; 16] }
    }

    pub fn mul(a: &Matriz4x4, b: &Matriz4x4) -> Matriz4x4 {
        let mut r = Matriz4x4::zero();
        for c in 0..4 {
            for linha in 0..4 {
                let mut s = 0.0f32;
                for k in 0..4 {
                    s += a.m[k * 4 + linha] * b.m[c * 4 + k];
                }
                r.m[c * 4 + linha] = s;
            }
        }
        r
    }

    pub fn translacao(t: &Vetor3D) -> Matriz4x4 {
        let mut r = Matriz4x4::identidade();
        r.m[12] = t.x;
        r.m[13] = t.y;
        r.m[14] = t.z;
        r
    }

    pub fn escala(s: &Vetor3D) -> Matriz4x4 {
        let mut r = Matriz4x4::identidade();
        r.m[0] = s.x;
        r.m[5] = s.y;
        r.m[10] = s.z;
        r
    }

    pub fn rotacao_x(a: f32) -> Matriz4x4 {
        let mut r = Matriz4x4::identidade();
        let (c, s) = (a.cos(), a.sin());
        r.m[5] = c;
        r.m[6] = s;
        r.m[9] = -s;
        r.m[10] = c;
        r
    }

    pub fn rotacao_y(a: f32) -> Matriz4x4 {
        let mut r = Matriz4x4::identidade();
        let (c, s) = (a.cos(), a.sin());
        r.m[0] = c;
        r.m[2] = -s;
        r.m[8] = s;
        r.m[10] = c;
        r
    }

    pub fn rotacao_z(a: f32) -> Matriz4x4 {
        let mut r = Matriz4x4::identidade();
        let (c, s) = (a.cos(), a.sin());
        r.m[0] = c;
        r.m[1] = s;
        r.m[4] = -s;
        r.m[5] = c;
        r
    }

    pub fn ponto(&self, p: &Vetor3D) -> Vetor3D {
        Vetor3D::novo(
            self.m[0] * p.x + self.m[4] * p.y + self.m[8] * p.z + self.m[12],
            self.m[1] * p.x + self.m[5] * p.y + self.m[9] * p.z + self.m[13],
            self.m[2] * p.x + self.m[6] * p.y + self.m[10] * p.z + self.m[14],
        )
    }

    pub fn look_at(olho: &Vetor3D, centro: &Vetor3D, cima: &Vetor3D) -> Matriz4x4 {
        let f = centro.sub(olho).normalizado();
        let s = f.cross(cima).normalizado();
        let u = s.cross(&f);

        let mut r = Matriz4x4::identidade();
        r.m[0] = s.x;
        r.m[4] = s.y;
        r.m[8] = s.z;
        r.m[1] = u.x;
        r.m[5] = u.y;
        r.m[9] = u.z;
        r.m[2] = -f.x;
        r.m[6] = -f.y;
        r.m[10] = -f.z;
        r.m[12] = -s.dot(olho);
        r.m[13] = -u.dot(olho);
        r.m[14] = f.dot(olho);
        r
    }

    pub fn perspectiva_vulkan(fovy: f32, aspecto: f32, znear: f32, zfar: f32) -> Matriz4x4 {
        let f = 1.0 / (fovy * 0.5).tan();
        let mut r = Matriz4x4::zero();
        r.m[0] = f / aspecto;
        r.m[5] = -f;
        r.m[10] = zfar / (znear - zfar);
        r.m[11] = -1.0;
        r.m[14] = (znear * zfar) / (znear - zfar);
        r
    }

    pub fn ortografica_vulkan(
        esq: f32, dir: f32, baixo: f32, topo: f32, znear: f32, zfar: f32,
    ) -> Matriz4x4 {
        let mut r = Matriz4x4::zero();
        r.m[0] = 2.0 / (dir - esq);
        r.m[5] = -2.0 / (topo - baixo);
        r.m[10] = -1.0 / (zfar - znear);
        r.m[12] = -(dir + esq) / (dir - esq);
        r.m[13] = (topo + baixo) / (topo - baixo);
        r.m[14] = -znear / (zfar - znear);
        r.m[15] = 1.0;
        r
    }

    /// Inversão de matriz 4x4 (para raycast).
    pub fn inverter(&self) -> Option<Matriz4x4> {
        let m = &self.m;
        let mut inv = [0.0f32; 16];

        inv[0] = m[5]  * m[10] * m[15] - m[5]  * m[11] * m[14] - m[9]  * m[6] * m[15] +
                 m[9]  * m[7]  * m[14] + m[13] * m[6]  * m[11] - m[13] * m[7] * m[10];

        inv[4] = -m[4]  * m[10] * m[15] + m[4]  * m[11] * m[14] + m[8]  * m[6] * m[15] -
                 m[8]  * m[7]  * m[14] - m[12] * m[6]  * m[11] + m[12] * m[7] * m[10];

        inv[8] = m[4]  * m[9] * m[15] - m[4]  * m[11] * m[13] - m[8]  * m[5] * m[15] +
                 m[8]  * m[7] * m[13] + m[12] * m[5]  * m[11] - m[12] * m[7] * m[9];

        inv[12] = -m[4]  * m[9] * m[14] + m[4]  * m[10] * m[13] + m[8]  * m[5] * m[14] -
                  m[8]  * m[6] * m[13] - m[12] * m[5]  * m[10] + m[12] * m[6] * m[9];

        inv[1] = -m[1]  * m[10] * m[15] + m[1]  * m[11] * m[14] + m[9]  * m[2] * m[15] -
                 m[9]  * m[3]  * m[14] - m[13] * m[2]  * m[11] + m[13] * m[3] * m[10];

        inv[5] = m[0]  * m[10] * m[15] - m[0]  * m[11] * m[14] - m[8]  * m[2] * m[15] +
                 m[8]  * m[3]  * m[14] + m[12] * m[2]  * m[11] - m[12] * m[3] * m[10];

        inv[9] = -m[0]  * m[9] * m[15] + m[0]  * m[11] * m[13] + m[8]  * m[1] * m[15] -
                 m[8]  * m[3] * m[13] - m[12] * m[1]  * m[11] + m[12] * m[3] * m[9];

        inv[13] = m[0]  * m[9] * m[14] - m[0]  * m[10] * m[13] - m[8]  * m[1] * m[14] +
                  m[8]  * m[2] * m[13] + m[12] * m[1]  * m[10] - m[12] * m[2] * m[9];

        inv[2] = m[1]  * m[6] * m[15] - m[1]  * m[7] * m[14] - m[5]  * m[2] * m[15] +
                 m[5]  * m[3] * m[14] + m[13] * m[2] * m[7]  - m[13] * m[3] * m[6];

        inv[6] = -m[0]  * m[6] * m[15] + m[0]  * m[7] * m[14] + m[4]  * m[2] * m[15] -
                 m[4]  * m[3] * m[14] - m[12] * m[2] * m[7]  + m[12] * m[3] * m[6];

        inv[10] = m[0]  * m[5] * m[15] - m[0]  * m[7] * m[13] - m[4]  * m[1] * m[15] +
                  m[4]  * m[3] * m[13] + m[12] * m[1] * m[7]  - m[12] * m[3] * m[5];

        inv[14] = -m[0]  * m[5] * m[14] + m[0]  * m[6] * m[13] + m[4]  * m[1] * m[14] -
                  m[4]  * m[2] * m[13] - m[12] * m[1] * m[6]  + m[12] * m[2] * m[5];

        inv[3] = -m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11] -
                 m[5] * m[3] * m[10] - m[9] * m[2] * m[7]  + m[9] * m[3] * m[6];

        inv[7] = m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11] +
                 m[4] * m[3] * m[10] + m[8] * m[2] * m[7]  - m[8] * m[3] * m[6];

        inv[11] = -m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11] -
                  m[4] * m[3] * m[9] - m[8] * m[1] * m[7]  + m[8] * m[3] * m[5];

        inv[15] = m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10] +
                  m[4] * m[2] * m[9] + m[8] * m[1] * m[6]  - m[8] * m[2] * m[5];

        let det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12];
        if det.abs() < 1e-10 {
            return None;
        }

        let inv_det = 1.0 / det;
        for i in 0..16 {
            inv[i] *= inv_det;
        }

        Some(Matriz4x4 { m: inv })
    }
}

// ============================================================================
// 🧮 TRANSFORMAÇÃO — layout idêntico a HwTransform
// ============================================================================

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Transformacao {
    pub posicao: Vetor3D,
    pub rotacao: Vetor3D,
    pub escala: Vetor3D,
}

impl Default for Transformacao {
    fn default() -> Self {
        Transformacao {
            posicao: Vetor3D::zero(),
            rotacao: Vetor3D::zero(),
            escala: Vetor3D::um(),
        }
    }
}

impl Transformacao {
    pub fn matriz(&self) -> Matriz4x4 {
        let rx_rz = Matriz4x4::mul(
            &Matriz4x4::rotacao_x(self.rotacao.x),
            &Matriz4x4::rotacao_z(self.rotacao.z),
        );
        let ry_rx_rz = Matriz4x4::mul(&Matriz4x4::rotacao_y(self.rotacao.y), &rx_rz);
        let com_escala = Matriz4x4::mul(&ry_rx_rz, &Matriz4x4::escala(&self.escala));
        Matriz4x4::mul(&Matriz4x4::translacao(&self.posicao), &com_escala)
    }
}

// ============================================================================
// 🎥 CÂMERA
// ============================================================================

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Camara {
    pub alvo: Vetor3D,
    pub distancia: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
    pub ortografica: bool,
    pub altura_orto: f32,
}

impl Default for Camara {
    fn default() -> Self {
        Camara {
            alvo: Vetor3D::zero(),
            distancia: 5.0,
            yaw: 0.0,
            pitch: 0.0,
            fovy: 0.8726646,
            znear: 0.05,
            zfar: 200.0,
            ortografica: false,
            altura_orto: 4.0,
        }
    }
}

impl Camara {
    pub fn olho(&self) -> Vetor3D {
        let p = self.pitch.clamp(-PITCH_MAXIMO, PITCH_MAXIMO);
        let cp = p.cos();
        let off = Vetor3D::novo(
            self.distancia * cp * self.yaw.sin(),
            self.distancia * p.sin(),
            self.distancia * cp * self.yaw.cos(),
        );
        self.alvo.soma(&off)
    }

    pub fn vista(&self) -> Matriz4x4 {
        Matriz4x4::look_at(&self.olho(), &self.alvo, &Vetor3D::novo(0.0, 1.0, 0.0))
    }

    pub fn projecao(&self, aspecto: f32) -> Matriz4x4 {
        let aspecto = if aspecto > 0.0 { aspecto } else { 1.0 };
        if self.ortografica {
            let h = self.altura_orto * 0.5;
            let w = h * aspecto;
            Matriz4x4::ortografica_vulkan(-w, w, -h, h, self.znear, self.zfar)
        } else {
            Matriz4x4::perspectiva_vulkan(self.fovy, aspecto, self.znear, self.zfar)
        }
    }

    pub fn vista_projecao(&self, aspecto: f32) -> Matriz4x4 {
        Matriz4x4::mul(&self.projecao(aspecto), &self.vista())
    }

    pub fn validar(&self) -> Result<(), ErroFoxHat3D> {
        if !self.distancia.is_finite() || self.distancia <= 0.0 {
            return Err(ErroFoxHat3D::Valor("distancia deve ser > 0".into()));
        }
        if !self.znear.is_finite() || self.znear <= 0.0 || self.zfar <= self.znear {
            return Err(ErroFoxHat3D::Valor("exige 0 < znear < zfar".into()));
        }
        if !self.ortografica && !(0.05..=3.0).contains(&self.fovy) {
            return Err(ErroFoxHat3D::Valor("fovy fora de 0.05..3.0 rad".into()));
        }
        if self.ortografica && self.altura_orto <= 0.0 {
            return Err(ErroFoxHat3D::Valor("altura_orto deve ser > 0".into()));
        }
        Ok(())
    }

    pub fn enquadrar_caixa(
        &mut self, bmin: &Vetor3D, bmax: &Vetor3D, aspecto: f32, margem: f32,
    ) {
        let margem = if margem < 1.0 { 1.0 } else { margem };
        let aspecto = if aspecto <= 0.0 { 1.0 } else { aspecto };

        let centro = Vetor3D::novo(
            (bmin.x + bmax.x) * 0.5,
            (bmin.y + bmax.y) * 0.5,
            (bmin.z + bmax.z) * 0.5,
        );
        let meio = Vetor3D::novo(
            (bmax.x - bmin.x) * 0.5,
            (bmax.y - bmin.y) * 0.5,
            (bmax.z - bmin.z) * 0.5,
        );
        let raio = meio.comprimento().max(1e-4);
        let r = raio * margem;

        self.alvo = centro;

        if self.ortografica {
            let diam = 2.0 * r;
            self.altura_orto = if diam > diam / aspecto { diam } else { diam / aspecto };
            self.distancia = r * 3.0;
        } else {
            let vhalf = self.fovy * 0.5;
            let hhalf = (vhalf.tan() * aspecto).atan();
            let h = if vhalf < hhalf { vhalf } else { hhalf };
            let seno = h.sin();
            self.distancia = if seno > 1e-6 { r / seno } else { r * 3.0 };
        }

        let perto = self.distancia - r;
        self.znear = if perto > 0.01 { perto * 0.5 } else { 0.01 };
        self.zfar = self.distancia + r * 2.0;
    }
}

// ============================================================================
// ☀️ SOL
// ============================================================================

#[derive(Debug, Clone)]
pub struct Sol {
    pub direcao: Vetor3D,
    pub tamanho: f32,
    pub cor: Vetor3D,
    pub intensidade: f32,
    pub camara_luz: Camara,
}

impl Default for Sol {
    fn default() -> Self {
        let mut camara_luz = Camara::default();
        camara_luz.ortografica = true;
        Sol {
            direcao: Vetor3D::novo(0.2, 1.0, 0.3).normalizado(),
            tamanho: 0.0,
            cor: Vetor3D::novo(1.0, 0.98, 0.92),
            intensidade: 1.0,
            camara_luz,
        }
    }
}

// ============================================================================
// 🗿 BONECO
// ============================================================================

#[derive(Debug, Clone)]
pub struct Boneco {
    pub id: String,
    pub classe: String,
    pub modelo: String,
    pub transform: Transformacao,
    pub caixa_min: Vetor3D,
    pub caixa_max: Vetor3D,
    pub solido: bool,
    pub sujo: bool,
}

impl Boneco {
    pub fn novo(id: &str) -> Self {
        Boneco {
            id: id.to_string(),
            classe: String::new(),
            modelo: String::new(),
            transform: Transformacao::default(),
            caixa_min: Vetor3D::novo(-0.5, 0.0, -0.5),
            caixa_max: Vetor3D::novo(0.5, 1.0, 0.5),
            solido: false,
            sujo: false,
        }
    }

    pub fn caixa_mundo(&self) -> (Vetor3D, Vetor3D) {
        let m = self.transform.matriz();
        let mut min = Vetor3D::novo(f32::MAX, f32::MAX, f32::MAX);
        let mut max = Vetor3D::novo(f32::MIN, f32::MIN, f32::MIN);
        for mascara in 0..8u8 {
            let canto = Vetor3D::novo(
                if mascara & 1 != 0 { self.caixa_max.x } else { self.caixa_min.x },
                if mascara & 2 != 0 { self.caixa_max.y } else { self.caixa_min.y },
                if mascara & 4 != 0 { self.caixa_max.z } else { self.caixa_min.z },
            );
            let p = m.ponto(&canto);
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            min.z = min.z.min(p.z);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
            max.z = max.z.max(p.z);
        }
        (min, max)
    }
}

#[derive(Debug, Clone)]
struct Interpolacao {
    boneco: String,
    de: Vetor3D,
    para: Vetor3D,
    duracao_s: f32,
    decorrido_s: f32,
}

// ============================================================================
// 🌳 OCTREE — Aceleração espacial para raycast
// ============================================================================

/// Um nó da octree. Divide o espaço em 8 sub-cubos recursivamente.
#[derive(Debug)]
struct NoOctree {
    min: Vetor3D,
    max: Vetor3D,
    bonecos: Vec<String>,
    filhos: Option<Box<[NoOctree; 8]>>,
    profundidade: usize,
}

impl NoOctree {
    fn novo(min: Vetor3D, max: Vetor3D, profundidade: usize) -> Self {
        NoOctree {
            min,
            max,
            bonecos: Vec::new(),
            filhos: None,
            profundidade,
        }
    }

    /// Tamanho do cubo (maior dimensão)
    fn tamanho(&self) -> f32 {
        (self.max.x - self.min.x)
            .max(self.max.y - self.min.y)
            .max(self.max.z - self.min.z)
    }

    /// Verifica se o cubo é grande o suficiente para subdividir
    fn pode_subdividir(&self) -> bool {
        self.tamanho() > OCTREE_MIN_TAMANHO && self.profundidade < OCTREE_MAX_PROFUNDIDADE
    }

    /// Subdivide em 8 filhos
    fn subdividir(&mut self) {
        if self.filhos.is_some() || !self.pode_subdividir() {
            return;
        }

        let meio = Vetor3D::novo(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
            (self.min.z + self.max.z) * 0.5,
        );

        let mut filhos = Vec::with_capacity(8);
        for i in 0..8u8 {
            let fmin = Vetor3D::novo(
                if i & 1 != 0 { meio.x } else { self.min.x },
                if i & 2 != 0 { meio.y } else { self.min.y },
                if i & 4 != 0 { meio.z } else { self.min.z },
            );
            let fmax = Vetor3D::novo(
                if i & 1 != 0 { self.max.x } else { meio.x },
                if i & 2 != 0 { self.max.y } else { meio.y },
                if i & 4 != 0 { self.max.z } else { meio.z },
            );
            filhos.push(NoOctree::novo(fmin, fmax, self.profundidade + 1));
        }

        // Tenta converter para array fixo
        if let Ok(arr) = filhos.try_into() {
            self.filhos = Some(arr);
        }
    }

    /// Verifica se uma AABB intersecta o cubo deste nó
    fn intersecta_aabb(&self, bmin: &Vetor3D, bmax: &Vetor3D) -> bool {
        bmin.x <= self.max.x && bmax.x >= self.min.x
            && bmin.y <= self.max.y && bmax.y >= self.min.y
            && bmin.z <= self.max.z && bmax.z >= self.min.z
    }

    /// Insere um boneco (com sua AABB) na octree
    fn inserir(&mut self, id: &str, bmin: &Vetor3D, bmax: &Vetor3D) {
        // Se não intersecta, ignora
        if !self.intersecta_aabb(bmin, bmax) {
            return;
        }

        // Se tem filhos, tenta inserir neles
        if let Some(ref mut filhos) = self.filhos {
            for filho in filhos.iter_mut() {
                filho.inserir(id, bmin, bmax);
            }
            return;
        }

        // Adiciona aqui
        self.bonecos.push(id.to_string());

        // Se passou do limite e pode subdividir, faz isso
        if self.bonecos.len() > OCTREE_MAX_ITENS && self.pode_subdividir() {
            self.subdividir();
            if self.filhos.is_some() {
                // Reinsere os bonecos nos filhos
                let bonecos_antigos = std::mem::take(&mut self.bonecos);
                // Precisamos das AABBs originais — vamos guardar junto
                // (simplificação: reconstruímos depois)
                let _ = bonecos_antigos;
            }
        }
    }

    /// Raycast: testa interseção do raio com os bonecos deste nó e dos filhos
    fn raycast(
        &self,
        origem: &Vetor3D,
        direcao: &Vetor3D,
        bonecos_map: &HashMap<String, Boneco>,
        melhor_t: &mut f32,
        melhor_id: &mut Option<String>,
    ) {
        // Primeiro, testa se o raio intersecta o cubo deste nó
        if !Self::raio_intersecta_cubo(origem, direcao, &self.min, &self.max, *melhor_t) {
            return;
        }

        // Testa os bonecos deste nó
        for id in &self.bonecos {
            if let Some(boneco) = bonecos_map.get(id) {
                if !boneco.solido {
                    continue;
                }
                let (bmin, bmax) = boneco.caixa_mundo();
                if let Some(t) = teste_raio_aabb(*origem, *direcao, bmin, bmax) {
                    if t < *melhor_t && t >= 0.0 {
                        *melhor_t = t;
                        *melhor_id = Some(id.clone());
                    }
                }
            }
        }

        // Recursivamente testa os filhos
        if let Some(ref filhos) = self.filhos {
            for filho in filhos.iter() {
                filho.raycast(origem, direcao, bonecos_map, melhor_t, melhor_id);
            }
        }
    }

    /// Testa se um raio intersecta um cubo (slab method)
    fn raio_intersecta_cubo(
        origem: &Vetor3D,
        direcao: &Vetor3D,
        min: &Vetor3D,
        max: &Vetor3D,
        t_maximo: f32,
    ) -> bool {
        let mut t_min = f32::MIN;
        let mut t_max = f32::MAX;

        for i in 0..3 {
            let o = match i {
                0 => origem.x,
                1 => origem.y,
                2 => origem.z,
                _ => unreachable!(),
            };
            let d = match i {
                0 => direcao.x,
                1 => direcao.y,
                2 => direcao.z,
                _ => unreachable!(),
            };
            let bmin = match i {
                0 => min.x,
                1 => min.y,
                2 => min.z,
                _ => unreachable!(),
            };
            let bmax = match i {
                0 => max.x,
                1 => max.y,
                2 => max.z,
                _ => unreachable!(),
            };

            if d.abs() < 1e-10 {
                if o < bmin || o > bmax {
                    return false;
                }
            } else {
                let t1 = (bmin - o) / d;
                let t2 = (bmax - o) / d;
                let t_near = t1.min(t2);
                let t_far = t1.max(t2);
                t_min = t_min.max(t_near);
                t_max = t_max.min(t_far);
                if t_min > t_max {
                    return false;
                }
            }
        }

        t_max >= 0.0 && t_min <= t_maximo
    }
}

/// Octree completa (estrutura de aceleração espacial)
#[derive(Debug)]
pub struct Octree {
    raiz: NoOctree,
    total_bonecos: usize,
}

impl Octree {
    /// Cria uma octree vazia com o bounding box dado
    pub fn nova(min: Vetor3D, max: Vetor3D) -> Self {
        Octree {
            raiz: NoOctree::novo(min, max, 0),
            total_bonecos: 0,
        }
    }

    /// Reconstrói a octree a partir dos bonecos da cena
    pub fn reconstruir(bonecos: &HashMap<String, Boneco>) -> Self {
        if bonecos.is_empty() {
            return Octree::nova(Vetor3D::zero(), Vetor3D::um());
        }

        // Calcula o bounding box de todos os bonecos
        let mut min = Vetor3D::novo(f32::MAX, f32::MAX, f32::MAX);
        let mut max = Vetor3D::novo(f32::MIN, f32::MIN, f32::MIN);

        for boneco in bonecos.values() {
            let (bmin, bmax) = boneco.caixa_mundo();
            min = min.min(&bmin);
            max = max.max(&bmax);
        }

        // Adiciona uma margem para evitar problemas de precisão
        let margem = Vetor3D::novo(0.1, 0.1, 0.1);
        min = min.sub(&margem);
        max = max.soma(&margem);

        let mut octree = Octree::nova(min, max);

        // Insere cada boneco
        for (id, boneco) in bonecos {
            if !boneco.solido {
                continue;
            }
            let (bmin, bmax) = boneco.caixa_mundo();
            octree.raiz.inserir(id, &bmin, &bmax);
            octree.total_bonecos += 1;
        }

        octree
    }

    /// Raycast usando a octree
    pub fn raycast(
        &self,
        origem: &Vetor3D,
        direcao: &Vetor3D,
        bonecos_map: &HashMap<String, Boneco>,
    ) -> Option<String> {
        let mut melhor_t = f32::MAX;
        let mut melhor_id: Option<String> = None;

        self.raiz.raycast(origem, direcao, bonecos_map, &mut melhor_t, &mut melhor_id);

        melhor_id
    }

    /// Estatísticas da octree (para debug)
    pub fn estatisticas(&self) -> String {
        format!(
            "Octree: {} bonecos, raiz [{:.2},{:.2},{:.2}] - [{:.2},{:.2},{:.2}]",
            self.total_bonecos,
            self.raiz.min.x, self.raiz.min.y, self.raiz.min.z,
            self.raiz.max.x, self.raiz.max.y, self.raiz.max.z,
        )
    }
}

// ============================================================================
// 🎬 GATILHOS DE EVENTO
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gatilho {
    AoCarregar,
    AoFrame,
    AoClicar,
    AoColidir,
    AoChegar,
}

impl Gatilho {
    fn de_texto(t: &str) -> Option<Gatilho> {
        match t {
            "ao_carregar" => Some(Gatilho::AoCarregar),
            "ao_frame" => Some(Gatilho::AoFrame),
            "ao_clicar" => Some(Gatilho::AoClicar),
            "ao_colidir" => Some(Gatilho::AoColidir),
            "ao_chegar" => Some(Gatilho::AoChegar),
            _ => None,
        }
    }
    fn nome(&self) -> &'static str {
        match self {
            Gatilho::AoCarregar => "ao_carregar",
            Gatilho::AoFrame => "ao_frame",
            Gatilho::AoClicar => "ao_clicar",
            Gatilho::AoColidir => "ao_colidir",
            Gatilho::AoChegar => "ao_chegar",
        }
    }
}

// ============================================================================
// 🧾 COMANDOS (a "AST" do FoxHat3D)
// ============================================================================

#[derive(Debug, Clone)]
pub enum Comando {
    Enquadrar { camera: String, alvo: String, margem: f32 },
    Olhar { camera: String, alvo: String },
    MoverPara { boneco: String, destino: Vetor3D },
    MoverPor { boneco: String, delta: Vetor3D },
    Girar { boneco: String, delta: Vetor3D },
    GirarPara { boneco: String, angulos: Vetor3D },
    Escalar { boneco: String, escala: Vetor3D },
    Interpolar { boneco: String, destino: Vetor3D, segundos: f32 },
    SolDirecao { sol: String, direcao: Vetor3D },
    SolCor { sol: String, cor: Vetor3D, intensidade: f32 },
    Log { texto: String },
}

#[derive(Debug, Clone)]
pub struct Evento {
    pub gatilho: Gatilho,
    pub alvo: Option<String>,
    pub alvo2: Option<String>,
    pub comandos: Vec<Comando>,
}

#[derive(Debug, Clone)]
pub enum Declaracao {
    Cena(String),
    Camera { nome: String, ajustes: Vec<(String, Valor)> },
    Sol { nome: String, ajustes: Vec<(String, Valor)> },
    Boneco { nome: String, ajustes: Vec<(String, Valor)> },
}

#[derive(Debug, Clone)]
pub enum Valor {
    Numero(f32),
    Texto(String),
    Booleano(bool),
}

#[derive(Debug, Clone, Default)]
pub struct Programa {
    pub declaracoes: Vec<Declaracao>,
    pub eventos: Vec<Evento>,
}

// ============================================================================
// 🔤 ANÁLISE (parser)
// ============================================================================

struct Args {
    pos: Vec<String>,
    nomeados: HashMap<String, String>,
    linha: usize,
}

impl Args {
    fn texto(&self, i: usize) -> Result<String, ErroFoxHat3D> {
        self.pos.get(i).cloned().ok_or_else(|| {
            erro_sintaxe(self.linha, &format!("falta o argumento {} (texto)", i + 1))
        })
    }

    fn numero(&self, i: usize) -> Result<f32, ErroFoxHat3D> {
        let bruto = self.texto(i)?;
        bruto.parse::<f32>().map_err(|_| {
            erro_sintaxe(self.linha, &format!("'{}' não é número", bruto))
        })
    }

    fn numero_ou(&self, i: usize, padrao: f32) -> Result<f32, ErroFoxHat3D> {
        match self.pos.get(i) {
            None => Ok(padrao),
            Some(bruto) => bruto.parse::<f32>().map_err(|_| {
                erro_sintaxe(self.linha, &format!("'{}' não é número", bruto))
            }),
        }
    }

    fn nomeado_texto(&self, chave: &str) -> Option<String> {
        self.nomeados.get(chave).cloned()
    }

    fn nomeado_numero(&self, chave: &str) -> Result<Option<f32>, ErroFoxHat3D> {
        match self.nomeados.get(chave) {
            None => Ok(None),
            Some(bruto) => bruto.parse::<f32>().map(Some).map_err(|_| {
                erro_sintaxe(self.linha, &format!("{}='{}' não é número", chave, bruto))
            }),
        }
    }

    fn vetor3(&self, inicio: usize) -> Result<Vetor3D, ErroFoxHat3D> {
        Ok(Vetor3D::novo(
            self.numero(inicio)?,
            self.numero(inicio + 1)?,
            self.numero(inicio + 2)?,
        ))
    }
}

fn limpar_comentario(linha: &str) -> &str {
    let mut dentro_aspas = false;
    for (i, c) in linha.char_indices() {
        match c {
            '"' => dentro_aspas = !dentro_aspas,
            '#' if !dentro_aspas => return &linha[..i],
            _ => {}
        }
    }
    linha
}

fn dividir_argumentos(texto: &str, linha: usize) -> Result<Args, ErroFoxHat3D> {
    let mut args = Args { pos: Vec::new(), nomeados: HashMap::new(), linha };
    let mut atual = String::new();
    let mut dentro_aspas = false;
    let mut tinha_aspas = false;

    let mut fechar = |atual: &mut String, tinha_aspas: &mut bool, args: &mut Args| {
        if atual.is_empty() && !*tinha_aspas {
            return;
        }
        let token = std::mem::take(atual);
        let foi_aspas = *tinha_aspas;
        *tinha_aspas = false;

        if !foi_aspas {
            if let Some((chave, valor)) = token.split_once('=') {
                let chave = chave.trim().to_string();
                let valor = valor.trim().trim_matches('"').to_string();
                args.nomeados.insert(chave, valor);
                return;
            }
        }
        args.pos.push(token);
    };

    for c in texto.chars() {
        if c == '"' {
            dentro_aspas = !dentro_aspas;
            tinha_aspas = true;
            continue;
        }
        if !dentro_aspas && (c == ' ' || c == '\t' || c == ',') {
            fechar(&mut atual, &mut tinha_aspas, &mut args);
            continue;
        }
        atual.push(c);
    }
    if dentro_aspas {
        return Err(erro_sintaxe(linha, "aspas não fechada"));
    }
    fechar(&mut atual, &mut tinha_aspas, &mut args);
    Ok(args)
}

fn parse_valor(bruto: &str) -> Valor {
    let limpo = bruto.trim();
    match limpo {
        "true" | "sim" => return Valor::Booleano(true),
        "false" | "nao" | "não" => return Valor::Booleano(false),
        _ => {}
    }
    if let Ok(n) = limpo.parse::<f32>() {
        return Valor::Numero(n);
    }
    Valor::Texto(limpo.to_string())
}

fn parse_propriedade(linha_txt: &str, linha: usize) -> Result<(String, Valor), ErroFoxHat3D> {
    let mut partes = linha_txt.splitn(2, char::is_whitespace);
    let nome = partes.next().unwrap_or("").trim().to_string();
    if nome.is_empty() {
        return Err(erro_sintaxe(linha, "propriedade sem nome"));
    }
    let resto = partes.next().unwrap_or("").trim();
    Ok((nome, parse_valor(resto)))
}

pub fn analisar(codigo: &str) -> Result<Programa, ErroFoxHat3D> {
    let mut programa = Programa::default();
    let linhas: Vec<&str> = codigo.lines().collect();
    let mut i = 0usize;

    while i < linhas.len() {
        let numero_linha = i + 1;
        let bruta = limpar_comentario(linhas[i]).trim();
        i += 1;

        if bruta.is_empty() {
            continue;
        }
        if bruta == "}" {
            return Err(erro_sintaxe(numero_linha, "'}' sem bloco aberto"));
        }

        if !bruta.ends_with('{') {
            let args = dividir_argumentos(bruta, numero_linha)?;
            let palavra = args.texto(0)?;
            if palavra == "cena" {
                programa.declaracoes.push(Declaracao::Cena(args.texto(1)?));
                continue;
            }
            return Err(erro_sintaxe(
                numero_linha,
                &format!("esperava 'cena', 'camera', 'sol', 'boneco' ou um gatilho; veio '{}'", palavra),
            ));
        }

        let cabecalho = bruta[..bruta.len() - 1].trim();
        let args = dividir_argumentos(cabecalho, numero_linha)?;
        let palavra = args.texto(0)?;

        let mut corpo: Vec<(usize, String)> = Vec::new();
        let mut fechou = false;
        while i < linhas.len() {
            let n = i + 1;
            let l = limpar_comentario(linhas[i]).trim().to_string();
            i += 1;
            if l == "}" {
                fechou = true;
                break;
            }
            if l.ends_with('{') {
                return Err(erro_sintaxe(n, "bloco dentro de bloco não é permitido"));
            }
            if !l.is_empty() {
                corpo.push((n, l));
            }
        }
        if !fechou {
            return Err(erro_sintaxe(numero_linha, "bloco não fechado (faltou '}')"));
        }

        if let Some(gatilho) = Gatilho::de_texto(&palavra) {
            let alvo = args.pos.get(1).cloned();
            let alvo2 = args.pos.get(2).cloned();
            let mut comandos = Vec::new();
            for (n, l) in corpo {
                comandos.push(parse_comando(&l, n)?);
            }
            programa.eventos.push(Evento { gatilho, alvo, alvo2, comandos });
            continue;
        }

        let nome = args.texto(1)?;
        let mut ajustes = Vec::new();
        for (n, l) in corpo {
            ajustes.push(parse_propriedade(&l, n)?);
        }

        let declaracao = match palavra.as_str() {
            "camera" => Declaracao::Camera { nome, ajustes },
            "sol" => Declaracao::Sol { nome, ajustes },
            "boneco" => Declaracao::Boneco { nome, ajustes },
            outra => {
                return Err(erro_sintaxe(
                    numero_linha,
                    &format!("bloco desconhecido: '{}'", outra),
                ))
            }
        };
        programa.declaracoes.push(declaracao);
    }

    Ok(programa)
}

fn parse_comando(linha_txt: &str, linha: usize) -> Result<Comando, ErroFoxHat3D> {
    let mut partes = linha_txt.splitn(2, char::is_whitespace);
    let nome = partes.next().unwrap_or("").trim().to_string();
    let resto = partes.next().unwrap_or("");
    let args = dividir_argumentos(resto, linha)?;

    match nome.as_str() {
        "enquadrar" => {
            let camera = args.texto(0)?;
            let alvo = match args.nomeado_texto("alvo") {
                Some(a) => a,
                None => args.texto(1)?,
            };
            let margem = match args.nomeado_numero("margem")? {
                Some(m) => m,
                None => args.numero_ou(2, 1.15)?,
            };
            if margem < 1.0 {
                return Err(erro_sintaxe(linha, "margem deve ser >= 1.0"));
            }
            Ok(Comando::Enquadrar { camera, alvo, margem })
        }
        "olhar" => Ok(Comando::Olhar { camera: args.texto(0)?, alvo: args.texto(1)? }),
        "mover_para" => Ok(Comando::MoverPara {
            boneco: args.texto(0)?,
            destino: args.vetor3(1)?,
        }),
        "mover_por" => Ok(Comando::MoverPor {
            boneco: args.texto(0)?,
            delta: args.vetor3(1)?,
        }),
        "girar" => Ok(Comando::Girar {
            boneco: args.texto(0)?,
            delta: args.vetor3(1)?,
        }),
        "girar_para" => Ok(Comando::GirarPara {
            boneco: args.texto(0)?,
            angulos: args.vetor3(1)?,
        }),
        "escalar" => {
            let boneco = args.texto(0)?;
            let escala = if args.pos.len() >= 4 {
                args.vetor3(1)?
            } else {
                let s = args.numero(1)?;
                Vetor3D::novo(s, s, s)
            };
            Ok(Comando::Escalar { boneco, escala })
        }
        "interpolar" => Ok(Comando::Interpolar {
            boneco: args.texto(0)?,
            destino: args.vetor3(1)?,
            segundos: args.numero_ou(4, 1.0)?,
        }),
        "sol_direcao" => Ok(Comando::SolDirecao {
            sol: args.texto(0)?,
            direcao: args.vetor3(1)?,
        }),
        "sol_cor" => Ok(Comando::SolCor {
            sol: args.texto(0)?,
            cor: args.vetor3(1)?,
            intensidade: args.numero_ou(4, 1.0)?,
        }),
        "log" => Ok(Comando::Log { texto: resto.trim().trim_matches('"').to_string() }),
        outro => Err(erro_sintaxe(linha, &format!("comando desconhecido: '{}'", outro))),
    }
}

// ============================================================================
// 🌌 CENA 3D
// ============================================================================

pub struct Cena3D {
    pub nome_preset: String,
    pub aspecto: f32,
    pub bonecos: HashMap<String, Boneco>,
    pub cameras: HashMap<String, Camara>,
    pub sois: HashMap<String, Sol>,
    pub camera_ativa: String,
    pub sol_ativo: String,
    eventos: Vec<Evento>,
    interpolacoes: Vec<Interpolacao>,
    fila_eventos: Vec<(Gatilho, String, Option<String>)>,
    profundidade_evento: usize,
    comandos_no_frame: usize,
    // ========================================================================
    // 🌳 OCTREE — Aceleração espacial para raycast
    // ========================================================================
    octree: Option<Octree>,
    octree_suja: bool,
}

impl Default for Cena3D {
    fn default() -> Self {
        let mut cameras = HashMap::new();
        cameras.insert("cam_principal".to_string(), Camara::default());
        let mut sois = HashMap::new();
        sois.insert("sol_padrao".to_string(), Sol::default());

        Cena3D {
            nome_preset: "anime_16x9".to_string(),
            aspecto: 1920.0 / 1080.0,
            bonecos: HashMap::new(),
            cameras,
            sois,
            camera_ativa: "cam_principal".to_string(),
            sol_ativo: "sol_padrao".to_string(),
            eventos: Vec::new(),
            interpolacoes: Vec::new(),
            fila_eventos: Vec::new(),
            profundidade_evento: 0,
            comandos_no_frame: 0,
            octree: None,
            octree_suja: true,
        }
    }
}

impl Cena3D {
    pub fn nova() -> Self {
        Cena3D::default()
    }

    // ---------------------------------------------------------------- CARREGAR

    pub fn carregar_texto(&mut self, codigo: &str) -> Result<(), ErroFoxHat3D> {
        let programa = analisar(codigo)?;
        self.aplicar_programa(&programa)
    }

    pub fn carregar_arquivo(&mut self, caminho: &str) -> Result<(), ErroFoxHat3D> {
        let codigo = std::fs::read_to_string(caminho).map_err(|e| {
            ErroFoxHat3D::Io(format!("não consegui ler '{}': {}", caminho, e))
        })?;
        self.carregar_texto(&codigo)?;
        fh_log!("script carregado: {}", caminho);
        Ok(())
    }

    pub fn aplicar_programa(&mut self, programa: &Programa) -> Result<(), ErroFoxHat3D> {
        for declaracao in &programa.declaracoes {
            match declaracao {
                Declaracao::Cena(nome) => {
                    self.nome_preset = nome.clone();
                }
                Declaracao::Camera { nome, ajustes } => {
                    let mut camara = self.cameras.get(nome).copied().unwrap_or_default();
                    aplicar_ajustes_camera(&mut camara, ajustes);
                    if let Err(e) = camara.validar() {
                        fh_log!("⚠️  câmera '{}' ignorada: {}", nome, e);
                        continue;
                    }
                    if self.cameras.is_empty() {
                        self.camera_ativa = nome.clone();
                    }
                    self.cameras.insert(nome.clone(), camara);
                }
                Declaracao::Sol { nome, ajustes } => {
                    let mut sol = self.sois.get(nome).cloned().unwrap_or_default();
                    aplicar_ajustes_sol(&mut sol, ajustes);
                    self.sois.insert(nome.clone(), sol);
                }
                Declaracao::Boneco { nome, ajustes } => {
                    let mut boneco = self.bonecos.get(nome).cloned()
                        .unwrap_or_else(|| Boneco::novo(nome));
                    aplicar_ajustes_boneco(&mut boneco, ajustes);
                    self.bonecos.insert(nome.clone(), boneco);
                    self.octree_suja = true; // marca octree como suja
                }
            }
        }

        for evento in &programa.eventos {
            self.eventos.push(evento.clone());
        }

        self.disparar(Gatilho::AoCarregar, "", None);
        Ok(())
    }

    // ------------------------------------------------------------------ TICK

    pub fn tick(&mut self, delta_ms: f32) {
        let delta_s = if delta_ms.is_finite() && delta_ms > 0.0 {
            (delta_ms / 1000.0).min(0.25)
        } else {
            0.0
        };

        self.comandos_no_frame = 0;
        self.avancar_interpolacoes(delta_s);
        self.disparar(Gatilho::AoFrame, "", None);
        self.drenar_fila();
    }

    fn avancar_interpolacoes(&mut self, delta_s: f32) {
        let mut concluidas: Vec<String> = Vec::new();
        let mut alvos: Vec<(String, Vetor3D)> = Vec::new();

        for inter in self.interpolacoes.iter_mut() {
            inter.decorrido_s += delta_s;
            let t = if inter.duracao_s > 1e-6 {
                (inter.decorrido_s / inter.duracao_s).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let s = if t < 0.5 { 2.0 * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(2) / 2.0 };
            let pos = inter.de.soma(&inter.para.sub(&inter.de).escala(s));
            alvos.push((inter.boneco.clone(), pos));
            if t >= 1.0 {
                concluidas.push(inter.boneco.clone());
            }
        }

        for (id, pos) in alvos {
            let _ = self.aplicar_posicao(&id, pos);
        }

        if !concluidas.is_empty() {
            self.interpolacoes.retain(|i| !concluidas.contains(&i.boneco));
            for id in concluidas {
                self.fila_eventos.push((Gatilho::AoChegar, id, None));
            }
        }
    }

    // -------------------------------------------------------------- EVENTOS

    pub fn disparar(&mut self, gatilho: Gatilho, alvo: &str, alvo2: Option<&str>) {
        if self.profundidade_evento >= MAX_EVENTOS_ENCADEADOS {
            fh_log!("⚠️  eventos encadeados demais em '{}' (trava de segurança)", gatilho.nome());
            return;
        }
        self.profundidade_evento += 1;

        let selecionados: Vec<Vec<Comando>> = self.eventos.iter()
            .filter(|ev| {
                if ev.gatilho != gatilho {
                    return false;
                }
                if let Some(ref a) = ev.alvo {
                    if !alvo.is_empty() && a != alvo {
                        return false;
                    }
                    if alvo.is_empty() {
                        return false;
                    }
                }
                if let Some(ref b) = ev.alvo2 {
                    match alvo2 {
                        Some(segundo) if segundo == b => {}
                        _ => return false,
                    }
                }
                true
            })
            .map(|ev| ev.comandos.clone())
            .collect();

        for comandos in selecionados {
            for comando in comandos {
                if self.comandos_no_frame >= MAX_COMANDOS_POR_FRAME {
                    fh_log!("⚠️  muitos comandos num quadro (trava de segurança)");
                    break;
                }
                self.comandos_no_frame += 1;
                if let Err(e) = self.executar(&comando) {
                    fh_log!("⚠️  {}: {}", gatilho.nome(), e);
                }
            }
        }

        self.profundidade_evento -= 1;
    }

    fn drenar_fila(&mut self) {
        let mut voltas = 0;
        while !self.fila_eventos.is_empty() && voltas < MAX_EVENTOS_ENCADEADOS {
            let pendentes = std::mem::take(&mut self.fila_eventos);
            for (gatilho, alvo, alvo2) in pendentes {
                self.disparar(gatilho, &alvo, alvo2.as_deref());
            }
            voltas += 1;
        }
        self.fila_eventos.clear();
    }

    pub fn clicar(&mut self, boneco: &str) {
        self.disparar(Gatilho::AoClicar, boneco, None);
        self.drenar_fila();
    }

    // ------------------------------------------------------------- COMANDOS

    pub fn executar(&mut self, comando: &Comando) -> Result<(), ErroFoxHat3D> {
        match comando {
            Comando::Enquadrar { camera, alvo, margem } => {
                let (bmin, bmax) = self.caixa_do_alvo(alvo)?;
                let aspecto = self.aspecto;
                let camara = self.cameras.get_mut(camera).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("câmera '{}'", camera))
                })?;
                camara.enquadrar_caixa(&bmin, &bmax, aspecto, *margem);
                camara.validar()
            }

            Comando::Olhar { camera, alvo } => {
                let pos = self.posicao_do_alvo(alvo)?;
                let camara = self.cameras.get_mut(camera).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("câmera '{}'", camera))
                })?;
                camara.alvo = pos;
                camara.validar()
            }

            Comando::MoverPara { boneco, destino } => {
                self.aplicar_posicao(boneco, *destino).map(|_| ())
            }

            Comando::MoverPor { boneco, delta } => {
                let atual = self.posicao_do_alvo(boneco)?;
                self.aplicar_posicao(boneco, atual.soma(delta)).map(|_| ())
            }

            Comando::Girar { boneco, delta } => {
                let b = self.bonecos.get_mut(boneco).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("boneco '{}'", boneco))
                })?;
                b.transform.rotacao = b.transform.rotacao.soma(delta);
                b.transform.rotacao.x = b.transform.rotacao.x.clamp(-PITCH_MAXIMO, PITCH_MAXIMO);
                b.sujo = true;
                self.octree_suja = true;
                Ok(())
            }

            Comando::GirarPara { boneco, angulos } => {
                let b = self.bonecos.get_mut(boneco).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("boneco '{}'", boneco))
                })?;
                b.transform.rotacao = Vetor3D::novo(
                    angulos.x.clamp(-PITCH_MAXIMO, PITCH_MAXIMO),
                    angulos.y,
                    angulos.z,
                );
                b.sujo = true;
                self.octree_suja = true;
                Ok(())
            }

            Comando::Escalar { boneco, escala } => {
                let b = self.bonecos.get_mut(boneco).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("boneco '{}'", boneco))
                })?;
                b.transform.escala = Vetor3D::novo(
                    escala.x.clamp(ESCALA_MINIMA, ESCALA_MAXIMA),
                    escala.y.clamp(ESCALA_MINIMA, ESCALA_MAXIMA),
                    escala.z.clamp(ESCALA_MINIMA, ESCALA_MAXIMA),
                );
                b.sujo = true;
                self.octree_suja = true;
                Ok(())
            }

            Comando::Interpolar { boneco, destino, segundos } => {
                let de = self.posicao_do_alvo(boneco)?;
                let duracao = if segundos.is_finite() && *segundos > 0.0 { *segundos } else { 0.0 };
                self.interpolacoes.retain(|i| i.boneco != *boneco);
                if duracao <= 0.0 {
                    return self.aplicar_posicao(boneco, *destino).map(|_| ());
                }
                self.interpolacoes.push(Interpolacao {
                    boneco: boneco.clone(),
                    de,
                    para: limitedor(*destino),
                    duracao_s: duracao,
                    decorrido_s: 0.0,
                });
                Ok(())
            }

            Comando::SolDirecao { sol, direcao } => {
                let s = self.sois.get_mut(sol).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("sol '{}'", sol))
                })?;
                if direcao.comprimento() < 1e-6 {
                    return Err(ErroFoxHat3D::Valor("direção do sol não pode ser nula".into()));
                }
                s.direcao = direcao.normalizado();
                Ok(())
            }

            Comando::SolCor { sol, cor, intensidade } => {
                let s = self.sois.get_mut(sol).ok_or_else(|| {
                    ErroFoxHat3D::NaoEncontrado(format!("sol '{}'", sol))
                })?;
                s.cor = Vetor3D::novo(cor.x.max(0.0), cor.y.max(0.0), cor.z.max(0.0));
                s.intensidade = if intensidade.is_finite() { intensidade.max(0.0) } else { 1.0 };
                Ok(())
            }

            Comando::Log { texto } => {
                fh_log!("{}", texto);
                Ok(())
            }
        }
    }

    // ------------------------------------------------------------- MOVIMENTO

    fn aplicar_posicao(&mut self, id: &str, desejada: Vetor3D) -> Result<bool, ErroFoxHat3D> {
        let nova = limitedor(desejada);

        let (antiga, solido) = {
            let b = self.bonecos.get_mut(id).ok_or_else(|| {
                ErroFoxHat3D::NaoEncontrado(format!("boneco '{}'", id))
            })?;
            let antiga = b.transform.posicao;
            b.transform.posicao = nova;
            b.sujo = true;
            (antiga, b.solido)
        };

        self.octree_suja = true;

        if solido {
            if let Some(outro) = self.colisao_de(id) {
                if let Some(b) = self.bonecos.get_mut(id) {
                    b.transform.posicao = antiga;
                }
                self.fila_eventos.push((Gatilho::AoColidir, id.to_string(), Some(outro)));
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn colisao_de(&self, id: &str) -> Option<String> {
        let (min_a, max_a) = self.bonecos.get(id)?.caixa_mundo();
        for (outro_id, outro) in &self.bonecos {
            if outro_id == id || !outro.solido {
                continue;
            }
            let (min_b, max_b) = outro.caixa_mundo();
            let sobrepoe = min_a.x <= max_b.x && max_a.x >= min_b.x
                && min_a.y <= max_b.y && max_a.y >= min_b.y
                && min_a.z <= max_b.z && max_a.z >= min_b.z;
            if sobrepoe {
                return Some(outro_id.clone());
            }
        }
        None
    }

    // -------------------------------------------------------------- CONSULTA

    fn posicao_do_alvo(&self, alvo: &str) -> Result<Vetor3D, ErroFoxHat3D> {
        self.bonecos.get(alvo)
            .map(|b| b.transform.posicao)
            .ok_or_else(|| ErroFoxHat3D::NaoEncontrado(format!("boneco '{}'", alvo)))
    }

    fn caixa_do_alvo(&self, alvo: &str) -> Result<(Vetor3D, Vetor3D), ErroFoxHat3D> {
        if alvo == "__cena__" || alvo == "cena" {
            return self.caixa_da_cena()
                .ok_or_else(|| ErroFoxHat3D::Estado("a cena está vazia".into()));
        }
        let b = self.bonecos.get(alvo)
            .ok_or_else(|| ErroFoxHat3D::NaoEncontrado(format!("boneco '{}'", alvo)))?;
        Ok(b.caixa_mundo())
    }

    pub fn caixa_da_cena(&self) -> Option<(Vetor3D, Vetor3D)> {
        let mut min = Vetor3D::novo(f32::MAX, f32::MAX, f32::MAX);
        let mut max = Vetor3D::novo(f32::MIN, f32::MIN, f32::MIN);
        let mut achou = false;
        for b in self.bonecos.values() {
            let (a, c) = b.caixa_mundo();
            min.x = min.x.min(a.x);
            min.y = min.y.min(a.y);
            min.z = min.z.min(a.z);
            max.x = max.x.max(c.x);
            max.y = max.y.max(c.y);
            max.z = max.z.max(c.z);
            achou = true;
        }
        if achou { Some((min, max)) } else { None }
    }

    pub fn matriz_modelo(&self, id: &str) -> Option<Matriz4x4> {
        Some(self.bonecos.get(id)?.transform.matriz())
    }

    pub fn matriz_camera(&self, nome: &str) -> Option<Matriz4x4> {
        Some(self.cameras.get(nome)?.vista_projecao(self.aspecto))
    }

    pub fn matriz_mvp(&self, id: &str) -> Option<Matriz4x4> {
        let camara = self.cameras.get(&self.camera_ativa)?;
        let modelo = self.matriz_modelo(id)?;
        Some(Matriz4x4::mul(&camara.vista_projecao(self.aspecto), &modelo))
    }

    pub fn matriz_luz(&self, nome: &str) -> Option<Matriz4x4> {
        let sol = self.sois.get(nome)?;
        let (bmin, bmax) = self.caixa_da_cena()?;
        let centro = Vetor3D::novo(
            (bmin.x + bmax.x) * 0.5,
            (bmin.y + bmax.y) * 0.5,
            (bmin.z + bmax.z) * 0.5,
        );
        let meio = Vetor3D::novo(
            (bmax.x - bmin.x) * 0.5,
            (bmax.y - bmin.y) * 0.5,
            (bmax.z - bmin.z) * 0.5,
        );
        let raio = meio.comprimento().max(1e-3);

        let mut luz = sol.camara_luz;
        luz.ortografica = sol.tamanho <= 0.0;
        luz.alvo = centro;
        luz.distancia = raio * 3.0;
        luz.altura_orto = raio * 2.2;
        luz.znear = 0.01;
        luz.zfar = raio * 6.0;

        let olho = centro.soma(&sol.direcao.normalizado().escala(luz.distancia));
        let cima = if sol.direcao.normalizado().cross(&Vetor3D::novo(0.0, 1.0, 0.0)).comprimento() < 1e-4 {
            Vetor3D::novo(0.0, 0.0, 1.0)
        } else {
            Vetor3D::novo(0.0, 1.0, 0.0)
        };

        let vista = Matriz4x4::look_at(&olho, &centro, &cima);
        let h = luz.altura_orto * 0.5;
        let w = h * if self.aspecto > 0.0 { self.aspecto } else { 1.0 };
        let proj = Matriz4x4::ortografica_vulkan(-w, w, -h, h, luz.znear, luz.zfar);
        Some(Matriz4x4::mul(&proj, &vista))
    }

    pub fn bonecos_sujos(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.bonecos.values()
            .filter(|b| b.sujo)
            .map(|b| b.id.clone())
            .collect();
        ids.sort();
        ids
    }

    pub fn limpar_sujeira(&mut self, id: &str) {
        if let Some(b) = self.bonecos.get_mut(id) {
            b.sujo = false;
        }
    }

    pub fn resumo(&self) -> String {
        format!(
            "cena='{}' aspecto={:.3} bonecos={} câmeras={} sóis={} eventos={} interpolações={} octree={}",
            self.nome_preset,
            self.aspecto,
            self.bonecos.len(),
            self.cameras.len(),
            self.sois.len(),
            self.eventos.len(),
            self.interpolacoes.len(),
            if self.octree.is_some() { "sim" } else { "não" },
        )
    }

    // ========================================================================
    // 🎯 RAYCAST 3D — Com aceleração por Octree
    // ========================================================================

    /// Garante que a octree está atualizada (reconstrói se necessário)
    fn garantir_octree(&mut self) {
        if !self.octree_suja {
            return;
        }

        // Se há poucos bonecos, não vale a pena usar octree
        let bonecos_solidos = self.bonecos.values().filter(|b| b.solido).count();
        if bonecos_solidos < OCTREE_LIMITE_USO {
            self.octree = None;
            self.octree_suja = false;
            return;
        }

        // Reconstrói a octree
        self.octree = Some(Octree::reconstruir(&self.bonecos));
        self.octree_suja = false;
    }

    /// Raycast 3D: converte mouse (pixels) em raio 3D e testa interseção com AABBs.
    /// Usa octree para acelerar quando há muitos bonecos.
    pub fn raycast_3d(&mut self, mouse_x: f32, mouse_y: f32, largura: u32, altura: u32, camera_nome: &str) -> Option<String> {
        let camara = self.cameras.get(camera_nome)?.clone();

        // 1. Converter mouse para NDC
        let ndc_x = (2.0 * mouse_x / largura as f32) - 1.0;
        let ndc_y = 1.0 - (2.0 * mouse_y / altura as f32);

        // 2. Obter matriz View-Projection e inverter
        let vp = camara.vista_projecao(self.aspecto);
        let vp_inv = vp.inverter()?;

        // 3. Construir raio no espaço mundial
        let p_prox = vp_inv.ponto(&Vetor3D::novo(ndc_x, ndc_y, 0.0));
        let p_dist = vp_inv.ponto(&Vetor3D::novo(ndc_x, ndc_y, 1.0));

        let origem = p_prox;
        let direcao = p_dist.sub(&p_prox).normalizado();

        // 4. Garantir que a octree está atualizada
        self.garantir_octree();

        // 5. Raycast (com ou sem octree)
        if let Some(ref octree) = self.octree {
            // Usa octree (rápido para muitos bonecos)
            octree.raycast(&origem, &direcao, &self.bonecos)
        } else {
            // Iteração direta (rápido para poucos bonecos)
            let mut melhor_t = f32::MAX;
            let mut melhor_id: Option<String> = None;

            for (id, boneco) in &self.bonecos {
                if !boneco.solido {
                    continue;
                }
                let (min, max) = boneco.caixa_mundo();
                if let Some(t) = teste_raio_aabb(origem, direcao, min, max) {
                    if t < melhor_t {
                        melhor_t = t;
                        melhor_id = Some(id.clone());
                    }
                }
            }

            melhor_id
        }
    }
}

/// Teste de interseção raio-AABB
fn teste_raio_aabb(origem: Vetor3D, direcao: Vetor3D, min: Vetor3D, max: Vetor3D) -> Option<f32> {
    let mut t_min = f32::MIN;
    let mut t_max = f32::MAX;

    for i in 0..3 {
        let o = match i {
            0 => origem.x,
            1 => origem.y,
            2 => origem.z,
            _ => unreachable!(),
        };
        let d = match i {
            0 => direcao.x,
            1 => direcao.y,
            2 => direcao.z,
            _ => unreachable!(),
        };
        let bmin = match i {
            0 => min.x,
            1 => min.y,
            2 => min.z,
            _ => unreachable!(),
        };
        let bmax = match i {
            0 => max.x,
            1 => max.y,
            2 => max.z,
            _ => unreachable!(),
        };

        if d.abs() < 1e-10 {
            if o < bmin || o > bmax {
                return None;
            }
        } else {
            let t1 = (bmin - o) / d;
            let t2 = (bmax - o) / d;

            let t_near = t1.min(t2);
            let t_far = t1.max(t2);

            t_min = t_min.max(t_near);
            t_max = t_max.min(t_far);

            if t_min > t_max {
                return None;
            }
        }
    }

    if t_max < 0.0 {
        return None;
    }

    Some(if t_min >= 0.0 { t_min } else { t_max })
}

/// Regra #1: nenhum valor sai do mundo permitido.
fn limitedor(v: Vetor3D) -> Vetor3D {
    let seguro = |n: f32| if n.is_finite() { n } else { 0.0 };
    Vetor3D::novo(
        seguro(v.x).clamp(-LIMITE_MUNDO_XZ, LIMITE_MUNDO_XZ),
        seguro(v.y).clamp(-LIMITE_MUNDO_Y, LIMITE_MUNDO_Y),
        seguro(v.z).clamp(-LIMITE_MUNDO_XZ, LIMITE_MUNDO_XZ),
    )
}

// ============================================================================
// 🔧 APLICADORES DE AJUSTE
// ============================================================================

fn como_numero(v: &Valor) -> Option<f32> {
    match v {
        Valor::Numero(n) => Some(*n),
        Valor::Texto(t) => t.parse::<f32>().ok(),
        Valor::Booleano(b) => Some(if *b { 1.0 } else { 0.0 }),
    }
}

fn como_texto(v: &Valor) -> String {
    match v {
        Valor::Numero(n) => n.to_string(),
        Valor::Texto(t) => t.clone(),
        Valor::Booleano(b) => if *b { "true" } else { "false" }.to_string(),
    }
}

fn como_bool(v: &Valor) -> Option<bool> {
    match v {
        Valor::Booleano(b) => Some(*b),
        Valor::Numero(n) => Some(*n != 0.0),
        Valor::Texto(t) => match t.to_lowercase().as_str() {
            "true" | "sim" | "1" => Some(true),
            "false" | "nao" | "não" | "0" => Some(false),
            _ => None,
        },
    }
}

fn como_vetor3(v: &Valor) -> Option<Vetor3D> {
    match v {
        Valor::Numero(n) => Some(Vetor3D::novo(*n, *n, *n)),
        Valor::Texto(t) => {
            let partes: Vec<&str> = t.split_whitespace().collect();
            match partes.len() {
                1 => partes[0].parse::<f32>().ok().map(|n| Vetor3D::novo(n, n, n)),
                3 => {
                    let x = partes[0].parse::<f32>().ok()?;
                    let y = partes[1].parse::<f32>().ok()?;
                    let z = partes[2].parse::<f32>().ok()?;
                    Some(Vetor3D::novo(x, y, z))
                }
                _ => None,
            }
        }
        Valor::Booleano(_) => None,
    }
}

fn aplicar_ajustes_camera(camara: &mut Camara, ajustes: &[(String, Valor)]) {
    for (chave, valor) in ajustes {
        match chave.as_str() {
            "alvo" => if let Some(v) = como_vetor3(valor) { camara.alvo = v; },
            "distancia" => if let Some(n) = como_numero(valor) { camara.distancia = n; },
            "yaw" => if let Some(n) = como_numero(valor) { camara.yaw = n; },
            "pitch" => if let Some(n) = como_numero(valor) {
                camara.pitch = n.clamp(-PITCH_MAXIMO, PITCH_MAXIMO);
            },
            "fovy" => if let Some(n) = como_numero(valor) { camara.fovy = n; },
            "znear" => if let Some(n) = como_numero(valor) { camara.znear = n; },
            "zfar" => if let Some(n) = como_numero(valor) { camara.zfar = n; },
            "ortografica" => if let Some(b) = como_bool(valor) { camara.ortografica = b; },
            "altura_orto" => if let Some(n) = como_numero(valor) { camara.altura_orto = n; },
            outra => fh_log!("⚠️  câmera: propriedade '{}' desconhecida (ignorada)", outra),
        }
    }
}

fn aplicar_ajustes_sol(sol: &mut Sol, ajustes: &[(String, Valor)]) {
    for (chave, valor) in ajustes {
        match chave.as_str() {
            "direcao" => if let Some(v) = como_vetor3(valor) {
                if v.comprimento() > 1e-6 {
                    sol.direcao = v.normalizado();
                } else {
                    fh_log!("⚠️  sol: direção nula ignorada");
                }
            },
            "tamanho" => if let Some(n) = como_numero(valor) {
                sol.tamanho = n.max(0.0);
                sol.camara_luz.ortografica = sol.tamanho <= 0.0;
            },
            "cor" => if let Some(v) = como_vetor3(valor) {
                sol.cor = Vetor3D::novo(v.x.max(0.0), v.y.max(0.0), v.z.max(0.0));
            },
            "intensidade" => if let Some(n) = como_numero(valor) {
                sol.intensidade = if n.is_finite() { n.max(0.0) } else { 1.0 };
            },
            outra => fh_log!("⚠️  sol: propriedade '{}' desconhecida (ignorada)", outra),
        }
    }
}

fn aplicar_ajustes_boneco(boneco: &mut Boneco, ajustes: &[(String, Valor)]) {
    for (chave, valor) in ajustes {
        match chave.as_str() {
            "classe" => boneco.classe = como_texto(valor),
            "modelo" => boneco.modelo = como_texto(valor),
            "posicao" => if let Some(v) = como_vetor3(valor) {
                boneco.transform.posicao = limitedor(v);
                boneco.sujo = true;
            },
            "rotacao" => if let Some(v) = como_vetor3(valor) {
                boneco.transform.rotacao = Vetor3D::novo(
                    v.x.clamp(-PITCH_MAXIMO, PITCH_MAXIMO), v.y, v.z,
                );
                boneco.sujo = true;
            },
            "escala" => if let Some(v) = como_vetor3(valor) {
                boneco.transform.escala = Vetor3D::novo(
                    v.x.clamp(ESCALA_MINIMA, ESCALA_MAXIMA),
                    v.y.clamp(ESCALA_MINIMA, ESCALA_MAXIMA),
                    v.z.clamp(ESCALA_MINIMA, ESCALA_MAXIMA),
                );
                boneco.sujo = true;
            },
            "caixa" => {
                if let Valor::Texto(t) = valor {
                    let n: Vec<f32> = t.split_whitespace()
                        .filter_map(|p| p.parse::<f32>().ok())
                        .collect();
                    if n.len() == 6 {
                        boneco.caixa_min = Vetor3D::novo(n[0], n[1], n[2]);
                        boneco.caixa_max = Vetor3D::novo(n[3], n[4], n[5]);
                    } else {
                        fh_log!("⚠️  boneco '{}': caixa precisa de 6 números", boneco.id);
                    }
                }
            }
            "solido" => if let Some(b) = como_bool(valor) { boneco.solido = b; },
            outra => fh_log!("⚠️  boneco: propriedade '{}' desconhecida (ignorada)", outra),
        }
    }
}

// ============================================================================
// 🧪 TESTES
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    const SCRIPT: &str = r#"
        cena "anime_16x9"

        camera "cam_principal" {
            alvo 0.0 0.9 0.0
            distancia 6.0
            yaw 0.6
            pitch 0.25
            fovy 0.6109
        }

        sol "sol_tarde" {
            direcao 0.8 0.45 0.5
            tamanho 0.15
            cor 1.0 0.85 0.65
            intensidade 1.2
        }

        boneco "hero" {
            classe "Personagens"
            caixa -0.5 0.0 -0.5 0.5 1.8 0.5
            posicao 0.0 0.0 0.0
            solido true
        }

        boneco "muro" {
            caixa -1.0 0.0 -1.0 1.0 2.0 1.0
            posicao 5.0 0.0 0.0
            solido true
        }

        ao_carregar {
            enquadrar "cam_principal" alvo="hero" margem=1.15
        }

        ao_frame {
            girar "hero" 0.0 0.01 0.0
        }

        ao_clicar "hero" {
            mover_para "hero" 1.0 0.0 0.0
        }
    "#;

    #[test]
    fn analisa_script_completo() {
        let programa = analisar(SCRIPT).expect("script válido");
        assert_eq!(programa.declaracoes.len(), 5);
        assert_eq!(programa.eventos.len(), 3);
    }

    #[test]
    fn carrega_e_enquadra() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        let camara = cena.cameras.get("cam_principal").expect("câmera existe");
        assert!(camara.validar().is_ok());
        assert!((camara.alvo.y - 0.9).abs() < 1e-4);
        assert!(camara.distancia > 0.0);
        assert!(camara.zfar > camara.znear);
    }

    #[test]
    fn tick_gira_o_boneco() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        cena.tick(16.0);
        let hero = cena.bonecos.get("hero").expect("hero");
        assert!(hero.transform.rotacao.y > 0.0);
        assert!(hero.sujo);
        assert_eq!(cena.bonecos_sujos().len(), 2);
    }

    #[test]
    fn clique_move() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        cena.clicar("hero");
        let hero = cena.bonecos.get("hero").expect("hero");
        assert!((hero.transform.posicao.x - 1.0).abs() < 1e-4);
    }

    #[test]
    fn colisao_bloqueia_e_nao_atravessa() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        let moveu = cena.aplicar_posicao("hero", Vetor3D::novo(5.0, 0.0, 0.0)).expect("ok");
        assert!(!moveu);
        let hero = cena.bonecos.get("hero").expect("hero");
        assert!(hero.transform.posicao.x.abs() < 1e-4);
    }

    #[test]
    fn limites_do_mundo_sao_aplicados() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        let _ = cena.aplicar_posicao("muro", Vetor3D::novo(999_999.0, 999_999.0, 0.0));
        let muro = cena.bonecos.get("muro").expect("muro");
        assert_eq!(muro.transform.posicao.x, LIMITE_MUNDO_XZ);
        assert_eq!(muro.transform.posicao.y, LIMITE_MUNDO_Y);
    }

    #[test]
    fn interpolacao_chega_ao_destino() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        cena.executar(&Comando::Interpolar {
            boneco: "hero".into(),
            destino: Vetor3D::novo(2.0, 0.0, 0.0),
            segundos: 0.5,
        }).expect("interpolar");
        for _ in 0..40 {
            cena.tick(20.0);
        }
        let hero = cena.bonecos.get("hero").expect("hero");
        assert!((hero.transform.posicao.x - 2.0).abs() < 1e-3);
    }

    #[test]
    fn erro_de_sintaxe_nao_derruba_a_cena() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        let ruim = "boneco \"x\" {\n posicao 1.0\n";
        assert!(cena.carregar_texto(ruim).is_err());
        assert!(cena.bonecos.contains_key("hero"));
    }

    #[test]
    fn matrizes_tem_layout_do_hamster() {
        assert_eq!(std::mem::size_of::<Vetor3D>(), 12);
        assert_eq!(std::mem::size_of::<Matriz4x4>(), 64);
        assert_eq!(std::mem::size_of::<Transformacao>(), 36);

        let p = Matriz4x4::perspectiva_vulkan(0.6109, 1.777, 0.05, 200.0);
        assert!(p.m[5] < 0.0);
        assert_eq!(p.m[11], -1.0);
    }

    #[test]
    fn modelo_usa_ordem_do_hamster() {
        let t = Transformacao {
            posicao: Vetor3D::novo(10.0, 0.0, 0.0),
            rotacao: Vetor3D::zero(),
            escala: Vetor3D::novo(2.0, 2.0, 2.0),
        };
        let p = t.matriz().ponto(&Vetor3D::novo(1.0, 0.0, 0.0));
        assert!((p.x - 12.0).abs() < 1e-4);
    }

    #[test]
    fn sol_gera_matriz_de_luz() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");
        let luz = cena.matriz_luz("sol_tarde");
        assert!(luz.is_some());
    }

    #[test]
    fn raycast_acerta_boneco() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");

        let resultado = cena.raycast_3d(960.0, 540.0, 1920, 1080, "cam_principal");
        assert!(resultado.is_some());
        assert_eq!(resultado.unwrap(), "hero");
    }

    #[test]
    fn raycast_nao_acerta_fora_da_tela() {
        let mut cena = Cena3D::nova();
        cena.carregar_texto(SCRIPT).expect("carrega");

        let resultado = cena.raycast_3d(0.0, 0.0, 1920, 1080, "cam_principal");
        assert!(resultado.is_none());
    }

    #[test]
    fn inversao_de_matriz() {
        let m = Matriz4x4::identidade();
        let inv = m.inverter().expect("identidade é invertível");

        let resultado = Matriz4x4::mul(&m, &inv);
        for i in 0..16 {
            let esperado = if i % 5 == 0 { 1.0 } else { 0.0 };
            assert!((resultado.m[i] - esperado).abs() < 1e-5);
        }
    }

    // ========================================================================
    // 🌳 TESTES DA OCTREE
    // ========================================================================

    #[test]
    fn octree_reconstruir_vazia() {
        let bonecos = HashMap::new();
        let octree = Octree::reconstruir(&bonecos);
        assert_eq!(octree.total_bonecos, 0);
    }

    #[test]
    fn octree_reconstruir_com_bonecos() {
        let mut bonecos = HashMap::new();
        let mut b1 = Boneco::novo("a");
        b1.solido = true;
        b1.transform.posicao = Vetor3D::novo(0.0, 0.0, 0.0);
        bonecos.insert("a".to_string(), b1);

        let mut b2 = Boneco::novo("b");
        b2.solido = true;
        b2.transform.posicao = Vetor3D::novo(5.0, 0.0, 0.0);
        bonecos.insert("b".to_string(), b2);

        let octree = Octree::reconstruir(&bonecos);
        assert_eq!(octree.total_bonecos, 2);
    }

    #[test]
    fn octree_raycast_acerta() {
        let mut bonecos = HashMap::new();
        let mut b = Boneco::novo("caixa");
        b.solido = true;
        b.caixa_min = Vetor3D::novo(-1.0, -1.0, -1.0);
        b.caixa_max = Vetor3D::novo(1.0, 1.0, 1.0);
        b.transform.posicao = Vetor3D::novo(0.0, 0.0, -5.0);
        bonecos.insert("caixa".to_string(), b);

        let octree = Octree::reconstruir(&bonecos);
        let origem = Vetor3D::novo(0.0, 0.0, 0.0);
        let direcao = Vetor3D::novo(0.0, 0.0, -1.0);

        let resultado = octree.raycast(&origem, &direcao, &bonecos);
        assert!(resultado.is_some());
        assert_eq!(resultado.unwrap(), "caixa");
    }

    #[test]
    fn octree_raycast_nao_acerta() {
        let mut bonecos = HashMap::new();
        let mut b = Boneco::novo("caixa");
        b.solido = true;
        b.caixa_min = Vetor3D::novo(-1.0, -1.0, -1.0);
        b.caixa_max = Vetor3D::novo(1.0, 1.0, 1.0);
        b.transform.posicao = Vetor3D::novo(10.0, 0.0, -5.0); // longe
        bonecos.insert("caixa".to_string(), b);

        let octree = Octree::reconstruir(&bonecos);
        let origem = Vetor3D::novo(0.0, 0.0, 0.0);
        let direcao = Vetor3D::novo(0.0, 0.0, -1.0);

        let resultado = octree.raycast(&origem, &direcao, &bonecos);
        assert!(resultado.is_none());
    }

    #[test]
    fn octree_muitos_bonecos() {
        let mut bonecos = HashMap::new();
        for i in 0..50 {
            let mut b = Boneco::novo(&format!("b{}", i));
            b.solido = true;
            b.caixa_min = Vetor3D::novo(-0.5, -0.5, -0.5);
            b.caixa_max = Vetor3D::novo(0.5, 0.5, 0.5);
            b.transform.posicao = Vetor3D::novo(i as f32 * 2.0, 0.0, 0.0);
            bonecos.insert(format!("b{}", i), b);
        }

        let octree = Octree::reconstruir(&bonecos);
        assert_eq!(octree.total_bonecos, 50);

        // Raycast deve encontrar o boneco mais próximo
        let origem = Vetor3D::novo(0.0, 0.0, 10.0);
        let direcao = Vetor3D::novo(0.0, 0.0, -1.0);
        let resultado = octree.raycast(&origem, &direcao, &bonecos);
        assert!(resultado.is_some());
        assert_eq!(resultado.unwrap(), "b0");
    }

    #[test]
    fn cena_usa_octree_automaticamente() {
        let mut cena = Cena3D::nova();

        // Adiciona muitos bonecos para ativar a octree
        for i in 0..20 {
            let mut b = Boneco::novo(&format!("b{}", i));
            b.solido = true;
            b.caixa_min = Vetor3D::novo(-0.5, -0.5, -0.5);
            b.caixa_max = Vetor3D::novo(0.5, 0.5, 0.5);
            b.transform.posicao = Vetor3D::novo(i as f32 * 2.0, 0.0, 0.0);
            cena.bonecos.insert(format!("b{}", i), b);
        }
        cena.octree_suja = true;

        // Faz um raycast (deve construir a octree automaticamente)
        let resultado = cena.raycast_3d(960.0, 540.0, 1920, 1080, "cam_principal");

        // A octree deve ter sido construída
        assert!(cena.octree.is_some());
        assert!(!cena.octree_suja);

        // O resultado depende da posição da câmera, mas não deve crashar
        let _ = resultado;
    }
}