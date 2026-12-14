use std::fmt;

// ============================================================================
// 1. ERROS (Regra 1: A UI nunca para. Zero panic!)
// ============================================================================

#[derive(Debug, Clone)]
pub enum Erro3D {
    DivisaoPorZero(String),
    MatrizInvalida(String),
}

impl fmt::Display for Erro3D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erro3D::DivisaoPorZero(msg) => write!(f, "Divisão por zero: {}", msg),
            Erro3D::MatrizInvalida(msg) => write!(f, "Matriz inválida: {}", msg),
        }
    }
}

// ============================================================================
// 2. VETOR 3D (Layout idêntico ao HwVec3 do C)
// ============================================================================

// #[repr(C)] garante que a ordem na memória é x, y, z (igual ao C)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vetor3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vetor3D {
    pub fn novo(x: f32, y: f32, z: f32) -> Self { Vetor3D { x, y, z } }
    pub fn zero() -> Self { Vetor3D { x: 0.0, y: 0.0, z: 0.0 } }
    pub fn um() -> Self { Vetor3D { x: 1.0, y: 1.0, z: 1.0 } }

    pub fn magnitude(&self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }

    pub fn normalizar(&self) -> Result<Vetor3D, Erro3D> {
        let mag = self.magnitude();
        if mag < 1e-12 { return Err(Erro3D::DivisaoPorZero("Vetor nulo".into())); }
        Ok(Vetor3D { x: self.x / mag, y: self.y / mag, z: self.z / mag })
    }

    pub fn produto_escalar(&self, outro: &Vetor3D) -> f32 { self.x * outro.x + self.y * outro.y + self.z * outro.z }
    
    pub fn produto_vetorial(&self, outro: &Vetor3D) -> Vetor3D {
        Vetor3D {
            x: self.y * outro.z - self.z * outro.y,
            y: self.z * outro.x - self.x * outro.z,
            z: self.x * outro.y - self.y * outro.x,
        }
    }
}

// ============================================================================
// 3. MATRIZ 4x4 (Layout idêntico ao HwMat4: Column-Major [f32; 16])
// ============================================================================

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Matriz4x4 {
    pub m: [f32; 16],
}

impl Matriz4x4 {
    pub fn identidade() -> Self {
        let mut m = [0.0; 16];
        m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0;
        Matriz4x4 { m }
    }

    pub fn zero() -> Self { Matriz4x4 { m: [0.0; 16] } }

    // Multiplicação: r = a * b (aplica b primeiro, depois a)
    // Indexação: m[coluna * 4 + linha]
    pub fn multiplicar(a: &Matriz4x4, b: &Matriz4x4) -> Matriz4x4 {
        let mut r = Matriz4x4::zero();
        for col in 0..4 {
            for row in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += a.m[k * 4 + row] * b.m[col * 4 + k];
                }
                r.m[col * 4 + row] = s;
            }
        }
        r
    }

    pub fn translacao(t: &Vetor3D) -> Matriz4x4 {
        let mut r = Self::identidade();
        r.m[12] = t.x; r.m[13] = t.y; r.m[14] = t.z;
        r
    }

    pub fn escala(s: &Vetor3D) -> Matriz4x4 {
        let mut r = Self::identidade();
        r.m[0] = s.x; r.m[5] = s.y; r.m[10] = s.z;
        r
    }

    // Rotações (Radianos, Mão Direita)
    pub fn rotacao_x(a: f32) -> Matriz4x4 {
        let mut r = Self::identidade();
        let c = a.cos(); let s = a.sin();
        r.m[5] = c; r.m[6] = s; r.m[9] = -s; r.m[10] = c;
        r
    }

    pub fn rotacao_y(a: f32) -> Matriz4x4 {
        let mut r = Self::identidade();
        let c = a.cos(); let s = a.sin();
        r.m[0] = c; r.m[2] = -s; r.m[8] = s; r.m[10] = c;
        r
    }

    pub fn rotacao_z(a: f32) -> Matriz4x4 {
        let mut r = Self::identidade();
        let c = a.cos(); let s = a.sin();
        r.m[0] = c; r.m[1] = s; r.m[4] = -s; r.m[5] = c;
        r
    }

    // ========================================================================
    // A MÁGICA DO VULKAN (Espelhando hw_mat4_perspective e hw_mat4_look_at)
    // ========================================================================

    /// Perspectiva para Vulkan: profundidade [0,1], Y invertido. fovy em radianos.
    pub fn perspectiva_vulkan(fovy: f32, aspect: f32, znear: f32, zfar: f32) -> Matriz4x4 {
        let mut r = Matriz4x4::zero();
        let f = 1.0 / (fovy * 0.5).tan();
        
        r.m[0]  = f / aspect;
        r.m[5]  = -f; // <-- A INVERSÃO DO Y PARA O VULKAN!
        r.m[10] = zfar / (znear - zfar);
        r.m[11] = -1.0;
        r.m[14] = (znear * zfar) / (znear - zfar);
        r
    }

    /// Matriz de Visão (LookAt). Mundo destro, câmera olha para -Z.
    pub fn look_at(eye: &Vetor3D, center: &Vetor3D, up: &Vetor3D) -> Matriz4x4 {
        let f = (Vetor3D { x: center.x - eye.x, y: center.y - eye.y, z: center.z - eye.z }).normalizar().unwrap_or(Vetor3D::novo(0.0, 0.0, -1.0));
        let s = f.produto_vetorial(up).normalizar().unwrap_or(Vetor3D::novo(1.0, 0.0, 0.0));
        let u = s.produto_vetorial(&f);

        let mut r = Self::identidade();
        r.m[0] = s.x;  r.m[4] = s.y;  r.m[8]  = s.z;
        r.m[1] = u.x;  r.m[5] = u.y;  r.m[9]  = u.z;
        r.m[2] = -f.x; r.m[6] = -f.y; r.m[10] = -f.z;
        r.m[12] = -s.produto_escalar(eye);
        r.m[13] = -u.produto_escalar(eye);
        r.m[14] =  f.produto_escalar(eye);
        r
    }

    /// Aplica a matriz a um ponto (w = 1).
    pub fn aplicar_ponto(&self, p: &Vetor3D) -> Vetor3D {
        Vetor3D {
            x: self.m[0] * p.x + self.m[4] * p.y + self.m[8]  * p.z + self.m[12],
            y: self.m[1] * p.x + self.m[5] * p.y + self.m[9]  * p.z + self.m[13],
            z: self.m[2] * p.x + self.m[6] * p.y + self.m[10] * p.z + self.m[14],
        }
    }
}

// ============================================================================
// 4. TRANSFORMAÇÃO DE MODELO (Ordem exata do Hamster: T * Ry * Rx * Rz * S)
// ============================================================================

#[repr(C)]
pub struct Transformacao {
    pub posicao: Vetor3D,
    pub rotacao: Vetor3D, // x=pitch, y=yaw, z=roll (em radianos)
    pub escala: Vetor3D,
}

impl Transformacao {
    pub fn nova() -> Self {
        Transformacao { posicao: Vetor3D::zero(), rotacao: Vetor3D::zero(), escala: Vetor3D::um() }
    }

    pub fn para_matriz(&self) -> Matriz4x4 {
        // Ordem do Hamster_Camera.h: T * Ry * Rx * Rz * S
        let s = Matriz4x4::escala(&self.escala);
        let rz = Matriz4x4::rotacao_z(self.rotacao.z);
        let rx = Matriz4x4::rotacao_x(self.rotacao.x);
        let ry = Matriz4x4::rotacao_y(self.rotacao.y);
        let t = Matriz4x4::translacao(&self.posicao);

        // Multiplicando na ordem: T * (Ry * (Rx * (Rz * S)))
        let mut r = Matriz4x4::multiplicar(&rx, &rz);
        r = Matriz4x4::multiplicar(&ry, &r);
        r = Matriz4x4::multiplicar(&r, &s);
        Matriz4x4::multiplicar(&t, &r)
    }
}