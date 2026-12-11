//! Hamster — matemática de câmera 3D (sem dependências, não usa Vulkan nem Wayland).
//! Portado de Hamster_Camera.h. Fica pronto para o 3D, mesmo sem uso no 2D.
//!
//! Convenções (batem com Vulkan + GLSL):
//! - Matrizes COLUNA-MAJOR: `m[coluna * 4 + linha]`. Em GLSL: `gl_Position = M * vec4(p, 1)`.
//! - Mundo destro (right-handed): +X direita, +Y para cima, a câmera olha para -Z.
//! - Clip space do Vulkan: profundidade em [0,1] e Y para BAIXO. A projeção já inverte o Y,
//!   então "+Y para cima" no mundo aparece para cima na tela.
//! - Usar com depth compare = LESS e clear depth = 1.0.

// ============================================================================
// < Vetores >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }

    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    /// Vetor nulo (comprimento ~0) devolve (0, 0, 0)
    pub fn normalize(self) -> Vec3 {
        let len = self.dot(self).sqrt();
        if len > 1e-12 {
            self.scale(1.0 / len)
        } else {
            Vec3::new(0.0, 0.0, 0.0)
        }
    }
}

// ============================================================================
// < Matrizes >
// ============================================================================

/// Matriz 4x4 coluna-major
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    pub m: [f32; 16],
}

impl Default for Mat4 {
    fn default() -> Self {
        Mat4::identity()
    }
}

impl Mat4 {
    pub fn identity() -> Mat4 {
        let mut r = Mat4 { m: [0.0; 16] };
        r.m[0] = 1.0;
        r.m[5] = 1.0;
        r.m[10] = 1.0;
        r.m[15] = 1.0;
        r
    }

    /// r = a * b (aplica b primeiro, depois a)
    pub fn mul(a: Mat4, b: Mat4) -> Mat4 {
        let mut r = Mat4 { m: [0.0; 16] };
        for c in 0..4 {
            for row in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += a.m[k * 4 + row] * b.m[c * 4 + k];
                }
                r.m[c * 4 + row] = s;
            }
        }
        r
    }

    pub fn translate(t: Vec3) -> Mat4 {
        let mut r = Mat4::identity();
        r.m[12] = t.x;
        r.m[13] = t.y;
        r.m[14] = t.z;
        r
    }

    pub fn scale(s: Vec3) -> Mat4 {
        let mut r = Mat4::identity();
        r.m[0] = s.x;
        r.m[5] = s.y;
        r.m[10] = s.z;
        r
    }

    /// Rotação em torno de X (radianos, regra da mão direita)
    pub fn rotate_x(a: f32) -> Mat4 {
        let mut r = Mat4::identity();
        let (s, c) = a.sin_cos();
        r.m[5] = c;
        r.m[6] = s;
        r.m[9] = -s;
        r.m[10] = c;
        r
    }

    /// Rotação em torno de Y (radianos, regra da mão direita)
    pub fn rotate_y(a: f32) -> Mat4 {
        let mut r = Mat4::identity();
        let (s, c) = a.sin_cos();
        r.m[0] = c;
        r.m[2] = -s;
        r.m[8] = s;
        r.m[10] = c;
        r
    }

    /// Rotação em torno de Z (radianos, regra da mão direita)
    pub fn rotate_z(a: f32) -> Mat4 {
        let mut r = Mat4::identity();
        let (s, c) = a.sin_cos();
        r.m[0] = c;
        r.m[1] = s;
        r.m[4] = -s;
        r.m[5] = c;
        r
    }

    /// Aplica a matriz a um ponto (w = 1). Só para matrizes afins (sem projeção).
    pub fn mul_point(&self, p: Vec3) -> Vec3 {
        let a = &self.m;
        Vec3::new(
            a[0] * p.x + a[4] * p.y + a[8] * p.z + a[12],
            a[1] * p.x + a[5] * p.y + a[9] * p.z + a[13],
            a[2] * p.x + a[6] * p.y + a[10] * p.z + a[14],
        )
    }

    /// Matriz de visão (mundo → câmera), mundo destro, câmera olha para -Z
    pub fn look_at(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
        let f = center.sub(eye).normalize(); // frente
        let s = f.cross(up).normalize(); // direita
        let u = s.cross(f); // cima real
        let mut r = Mat4::identity();
        r.m[0] = s.x;
        r.m[4] = s.y;
        r.m[8] = s.z;
        r.m[1] = u.x;
        r.m[5] = u.y;
        r.m[9] = u.z;
        r.m[2] = -f.x;
        r.m[6] = -f.y;
        r.m[10] = -f.z;
        r.m[12] = -s.dot(eye);
        r.m[13] = -u.dot(eye);
        r.m[14] = f.dot(eye);
        r
    }

    /// Perspectiva para Vulkan: profundidade [0,1], Y invertido. `fovy` em radianos.
    pub fn perspective(fovy: f32, aspect: f32, znear: f32, zfar: f32) -> Mat4 {
        let f = 1.0 / (fovy * 0.5).tan();
        let mut r = Mat4 { m: [0.0; 16] };
        r.m[0] = f / aspect;
        r.m[5] = -f;
        r.m[10] = zfar / (znear - zfar);
        r.m[11] = -1.0;
        r.m[14] = (znear * zfar) / (znear - zfar);
        r
    }

    /// Ortográfica para Vulkan: profundidade [0,1], Y invertido
    pub fn ortho(left: f32, right: f32, bottom: f32, top: f32, znear: f32, zfar: f32) -> Mat4 {
        let mut r = Mat4 { m: [0.0; 16] };
        r.m[0] = 2.0 / (right - left);
        r.m[5] = -2.0 / (top - bottom);
        r.m[10] = -1.0 / (zfar - znear);
        r.m[12] = -(right + left) / (right - left);
        r.m[13] = (top + bottom) / (top - bottom);
        r.m[14] = -znear / (zfar - znear);
        r.m[15] = 1.0;
        r
    }
}

// ============================================================================
// < Transformação de um modelo na cena >
// ============================================================================

/// Posição, rotação e escala. `rotation` em radianos: x = pitch, y = yaw, z = roll.
/// Matriz do modelo = T * Ry * Rx * Rz * S: primeiro escala, depois gira
/// (roll Z, pitch X, yaw Y) e por fim move para a posição.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }
}

impl Transform {
    pub fn matrix(&self) -> Mat4 {
        let mut r = Mat4::mul(Mat4::rotate_x(self.rotation.x), Mat4::rotate_z(self.rotation.z));
        r = Mat4::mul(Mat4::rotate_y(self.rotation.y), r);
        r = Mat4::mul(r, Mat4::scale(self.scale));
        Mat4::mul(Mat4::translate(self.position), r)
    }
}

// ============================================================================
// < Câmera orbital (gira em volta de um alvo) >
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Ponto observado
    pub target: Vec3,
    /// Distância até o alvo
    pub distance: f32,
    /// Rotação horizontal (rad); 0 = olhando de +Z para o alvo
    pub yaw: f32,
    /// Rotação vertical (rad), limitada a ±~89°
    pub pitch: f32,
    /// Campo de visão vertical (rad), na perspectiva
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
    /// true = ortográfica
    pub ortho: bool,
    /// Altura visível (unidades do mundo) quando ortográfica
    pub ortho_height: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            target: Vec3::new(0.0, 0.0, 0.0),
            distance: 5.0,
            yaw: 0.0,
            pitch: 0.0,
            fovy: 0.872_664_6, // 50°
            znear: 0.05,
            zfar: 200.0,
            ortho: false,
            ortho_height: 4.0,
        }
    }
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        const LIM: f32 = 1.553_343; // ~89°
        let p = self.pitch.clamp(-LIM, LIM);
        let cp = p.cos();
        let off = Vec3::new(
            self.distance * cp * self.yaw.sin(),
            self.distance * p.sin(),
            self.distance * cp * self.yaw.cos(),
        );
        self.target.add(off)
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at(self.eye(), self.target, Vec3::new(0.0, 1.0, 0.0))
    }

    pub fn proj(&self, aspect: f32) -> Mat4 {
        if self.ortho {
            let h = self.ortho_height * 0.5;
            let w = h * aspect;
            Mat4::ortho(-w, w, -h, h, self.znear, self.zfar)
        } else {
            Mat4::perspective(self.fovy, aspect, self.znear, self.zfar)
        }
    }

    /// proj * view: a matriz que o shader de vértices multiplica pela posição
    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        Mat4::mul(self.proj(aspect), self.view())
    }

    /// MVP de um modelo: proj * view * model. É a matriz que vai ao shader.
    pub fn mvp(&self, aspect: f32, model: &Transform) -> Mat4 {
        Mat4::mul(self.view_proj(aspect), model.matrix())
    }
}

// ============================================================================
// < Projeção de ponto para a tela >
// ============================================================================

/// Projeta um ponto do mundo para a tela. Devolve (sx, sy, profundidade), com sx e sy em
/// pixels (0,0 = canto superior esquerdo) e profundidade em [0,1].
/// None se o ponto está atrás da câmera (w <= 0).
pub fn project_point(vp: &Mat4, p: Vec3, width: f32, height: f32) -> Option<(f32, f32, f32)> {
    let m = &vp.m;
    let x = m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12];
    let y = m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13];
    let z = m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14];
    let w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
    if w <= 1e-9 {
        return None;
    }
    let (nx, ny, nz) = (x / w, y / w, z / w);
    // Y já invertido pela projeção
    Some(((nx * 0.5 + 0.5) * width, (ny * 0.5 + 0.5) * height, nz))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quase(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn identidade_nao_muda_um_ponto() {
        let p = Vec3::new(1.0, 2.0, 3.0);
        let q = Mat4::mul(Mat4::identity(), Mat4::identity()).mul_point(p);
        assert_eq!(p, q);
    }

    #[test]
    fn transform_padrao_e_identidade_e_a_posicao_move() {
        assert_eq!(Transform::default().matrix(), Mat4::identity());
        let t = Transform {
            position: Vec3::new(1.0, 2.0, 3.0),
            ..Transform::default()
        };
        assert_eq!(t.matrix().mul_point(Vec3::default()), Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn camera_padrao_olha_de_mais_z_para_a_origem() {
        let c = Camera::default();
        let e = c.eye();
        assert!(quase(e.x, 0.0) && quase(e.y, 0.0) && quase(e.z, 5.0));
        // na visão, o alvo fica a `distance` na frente da câmera (-Z)
        let alvo = c.view().mul_point(c.target);
        assert!(quase(alvo.z, -5.0));
    }

    #[test]
    fn pitch_e_limitado_a_89_graus() {
        let c = Camera { pitch: 10.0, ..Camera::default() };
        let e = c.eye();
        assert!(e.y > 4.99 && e.y < 5.0);
    }

    #[test]
    fn o_alvo_projeta_no_centro_e_mais_y_sobe_na_tela() {
        let c = Camera::default();
        let vp = c.view_proj(16.0 / 9.0);
        let (sx, sy, prof) = project_point(&vp, c.target, 1920.0, 1080.0).unwrap();
        assert!(quase(sx, 960.0) && quase(sy, 540.0));
        assert!(prof > 0.0 && prof < 1.0);
        let (_, sy_cima, _) = project_point(&vp, Vec3::new(0.0, 1.0, 0.0), 1920.0, 1080.0).unwrap();
        assert!(sy_cima < sy);
    }

    #[test]
    fn ponto_atras_da_camera_nao_projeta() {
        let c = Camera::default();
        let vp = c.view_proj(1.0);
        assert!(project_point(&vp, Vec3::new(0.0, 0.0, 20.0), 100.0, 100.0).is_none());
    }

    #[test]
    fn ortografica_tambem_centraliza_o_alvo() {
        let c = Camera { ortho: true, ..Camera::default() };
        let vp = c.view_proj(1.0);
        let (sx, sy, _) = project_point(&vp, c.target, 100.0, 100.0).unwrap();
        assert!(quase(sx, 50.0) && quase(sy, 50.0));
    }
}
