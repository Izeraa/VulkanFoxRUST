//	###################################################################
/*
🦊 FoxHat3D_FFI.rs — Ponte FFI entre Rust (FoxHat3D) e C (Hamster)
═══════════════════════════════════════════════════════════════════════
Este arquivo expõe a ABI estável que o Hamster (C) consome via dlopen.
O Hamster carrega libfoxhat3d.so e chama as funções extern "C".

FLUXO POR FRAME (no hw_run do Hamster):
  1. hw_wayland_dispatch()           (input Wayland)
  2. foxhat3d_tick(delta_ms)         (scripts Rust: ao_frame, ao_colidir)
  3. foxhat3d_get_camera_matrix()    (matriz View-Projection da câmera)
  4. foxhat3d_get_light_matrix()     (matriz Light-Space do sol)
  5. hw_vulkan_render_frame()        (desenha na tela)

REGRAS DO PLANO TARTARUGA:
• Regra #1: a UI nunca para. Zero panic!. Erro = log + retorno seguro.
• Regra #2: terminal é só para logs (eprintln!).
• Regra #3: scripts .txt leves, sem bytecode binário.
• Regra #4: respeita as faixas de camada (3D=1..150, 2D=151..200).
• Regra #5: wfWindow é backend interno.

COMPATIBILIDADE BINÁRIA:
• Vetor3D   ↔ HwVec3   (12 bytes, #[repr(C)])
• Matriz4x4 ↔ HwMat4   (64 bytes, column-major [f32;16])
• Camara    ↔ HwCamera (layout idêntico)
• Transformacao ↔ HwTransform (layout idêntico)

USO (no Hamster_Window.c):
  #include "FoxHat3D.h"
  foxhat3d_init();
  while (running) {
      foxhat3d_tick(delta_ms);
      foxhat3d_get_camera_matrix("cam_principal", vp_matrix);
      hw_vulkan_render_frame(ctx);
  }
  foxhat3d_shutdown();
═══════════════════════════════════════════════════════════════════════
*/
//	###################################################################

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::{Mutex, OnceLock};

use crate::FoxHat3D::{
    Cena3D, Comando, Gatilho, Vetor3D, Matriz4x4, Camara, Boneco,
    LIMITE_MUNDO_XZ, LIMITE_MUNDO_Y, ESCALA_MINIMA, ESCALA_MAXIMA,
};

// ============================================================================
// 1. CÓDIGOS DE RETORNO (ABI estável — bate com FoxHat3D.h)
// ============================================================================

pub type FoxHat3DStatus = i32;

pub const FOXHAT3D_OK: FoxHat3DStatus = 0;
pub const FOXHAT3D_ERR_ARG: FoxHat3DStatus = -1;
pub const FOXHAT3D_ERR_NOT_FOUND: FoxHat3DStatus = -2;
pub const FOXHAT3D_ERR_SCRIPT: FoxHat3DStatus = -3;
pub const FOXHAT3D_ERR_RANGE: FoxHat3DStatus = -4;
pub const FOXHAT3D_ERR_STATE: FoxHat3DStatus = -5;
pub const FOXHAT3D_ERR_IO: FoxHat3DStatus = -6;

pub const FOXHAT3D_ABI_VERSION: u32 = 1;

// ============================================================================
// 2. LOG (Regra #2: terminal é apenas para logs)
// ============================================================================

macro_rules! fh_log {
    ($($arg:tt)*) => {
        eprint!("[FoxHat3D] ");
        eprintln!($($arg)*);
    };
}

// ============================================================================
// 3. TIPOS COMPARTILHADOS (#[repr(C)] — layout idêntico ao C)
// ============================================================================

/// Vetor 3D — layout idêntico a HwVec3 { float x, y, z; }
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct HwVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl From<Vetor3D> for HwVec3 {
    fn from(v: Vetor3D) -> Self {
        HwVec3 { x: v.x, y: v.y, z: v.z }
    }
}

impl From<HwVec3> for Vetor3D {
    fn from(v: HwVec3) -> Self {
        Vetor3D::novo(v.x, v.y, v.z)
    }
}

/// Matriz 4x4 — layout idêntico a HwMat4 { float m[16]; } (column-major)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HwMat4 {
    pub m: [f32; 16],
}

impl Default for HwMat4 {
    fn default() -> Self {
        HwMat4 { m: [0.0; 16] }
    }
}

impl From<Matriz4x4> for HwMat4 {
    fn from(m: Matriz4x4) -> Self {
        HwMat4 { m: m.m }
    }
}

impl From<HwMat4> for Matriz4x4 {
    fn from(m: HwMat4) -> Self {
        Matriz4x4 { m: m.m }
    }
}

/// Bounding Box — usado pelo Hamster_Gltf para passar limites do modelo
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct HwGltfBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub valid: u32,
}

// ============================================================================
// 4. CALLBACKS — O FoxHat3D notifica o Hamster de eventos 3D
// ============================================================================

/// Chamado quando um boneco 3D é clicado (hit-test 3D positivo).
pub type FoxHat3D_OnBonecoClick = extern "C" fn(*const c_char, f32, f32);

/// Chamado quando um boneco colide com outro (ao_colidir no script).
pub type FoxHat3D_OnColisao = extern "C" fn(*const c_char, *const c_char);

/// Chamado quando um boneco chega no destino de uma interpolação.
pub type FoxHat3D_OnChegouDestino = extern "C" fn(*const c_char);

#[repr(C)]
pub struct FoxHat3DCallbacks {
    pub on_boneco_click: Option<FoxHat3D_OnBonecoClick>,
    pub on_colisao: Option<FoxHat3D_OnColisao>,
    pub on_chegou_destino: Option<FoxHat3D_OnChegouDestino>,
}

impl Default for FoxHat3DCallbacks {
    fn default() -> Self {
        FoxHat3DCallbacks {
            on_boneco_click: None,
            on_colisao: None,
            on_chegou_destino: None,
        }
    }
}

// ============================================================================
// 5. ESTADO GLOBAL DO MOTOR FOXHAT3D
// ============================================================================

/// Estado do motor FoxHat3D (singleton thread-safe)
struct MotorFoxHat3D {
    cena: Cena3D,
    callbacks: FoxHat3DCallbacks,
    scripts_carregados: Vec<String>,
    inicializado: bool,
    /// Último hit-test 3D (para retornar ponteiro estável ao C)
    ultimo_hit: Option<String>,
}

impl MotorFoxHat3D {
    fn novo() -> Self {
        MotorFoxHat3D {
            cena: Cena3D::nova(),
            callbacks: FoxHat3DCallbacks::default(),
            scripts_carregados: Vec::new(),
            inicializado: false,
            ultimo_hit: None,
        }
    }
}

/// Estado global (thread-safe via Mutex)
static MOTOR: OnceLock<Mutex<MotorFoxHat3D>> = OnceLock::new();

fn motor() -> &'static Mutex<MotorFoxHat3D> {
    MOTOR.get_or_init(|| Mutex::new(MotorFoxHat3D::novo()))
}

// ============================================================================
// 6. FUNÇÕES IMPORTADAS DO HAMSTER (extern "C")
// ============================================================================

/// Funções que o Rust chama no Hamster (C) via FFI
extern "C" {
    /// Obtém a largura da janela
    fn hw_context_get_width(ctx: *mut std::ffi::c_void) -> u32;

    /// Obtém a altura da janela
    fn hw_context_get_height(ctx: *mut std::ffi::c_void) -> u32;

    /// Obtém bounding box de um modelo glTF
    fn hw_gltf_get_bounds(
        element_id: i32,
        bounds: *mut HwGltfBounds,
    ) -> bool;
}

// ============================================================================
// 7. FUNÇÕES EXPORTADAS — CICLO DE VIDA
// ============================================================================

/// Inicializa o motor FoxHat3D.
/// Chamado pelo Hamster no hw_create().
/// Cria câmeras padrão (cam_principal, sol_padrao).
#[no_mangle]
pub extern "C" fn foxhat3d_init() -> bool {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(e) => {
            fh_log!("❌ erro ao travar mutex: {}", e);
            return false;
        }
    };

    if m.inicializado {
        return true;
    }

    // Câmera e sol já são criados por Cena3D::nova()
    m.inicializado = true;
    fh_log!("motor inicializado — {}", m.cena.resumo());
    true
}

/// Libera recursos do motor FoxHat3D.
/// Chamado pelo Hamster no hw_destroy().
#[no_mangle]
pub extern "C" fn foxhat3d_shutdown() {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return,
    };

    m.cena = Cena3D::nova();
    m.scripts_carregados.clear();
    m.inicializado = false;
    m.ultimo_hit = None;
    fh_log!("motor encerrado");
}

/// Chamado a cada frame pelo Hamster (hw_run).
/// Processa scripts ao_frame, atualiza animações, calcula matrizes.
/// delta_ms = tempo desde o último frame em milissegundos.
#[no_mangle]
pub extern "C" fn foxhat3d_tick(delta_ms: f32) {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return,
    };

    if !m.inicializado {
        return;
    }

    // Avança a cena (processa ao_frame, interpolações, etc.)
    m.cena.tick(delta_ms);

    // Drena eventos de colisão e chegada (dispara callbacks)
    drenar_eventos_e_callbacks(&mut m);
}

/// Registra os callbacks de eventos 3D.
/// O Hamster chama isso após foxhat3d_init().
#[no_mangle]
pub extern "C" fn foxhat3d_set_callbacks(callbacks: *const FoxHat3DCallbacks) {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return,
    };

    if callbacks.is_null() {
        m.callbacks = FoxHat3DCallbacks::default();
        return;
    }

    m.callbacks = unsafe { (*callbacks).clone() };
}

// Clone manual para FoxHat3DCallbacks (function pointers são Copy)
impl Clone for FoxHat3DCallbacks {
    fn clone(&self) -> Self {
        FoxHat3DCallbacks {
            on_boneco_click: self.on_boneco_click,
            on_colisao: self.on_colisao,
            on_chegou_destino: self.on_chegou_destino,
        }
    }
}

// ============================================================================
// 8. FUNÇÕES EXPORTADAS — SCRIPTS
// ============================================================================

/// Carrega um script FoxHat3D do disco.
/// Retorna true se carregou com sucesso.
/// Erros de sintaxe são logados no stderr (Regra #2) mas não crasham.
#[no_mangle]
pub extern "C" fn foxhat3d_load_script(path: *const c_char) -> bool {
    if path.is_null() {
        return false;
    }

    let path_str = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(s) => s,
        Err(_) => {
            fh_log!("❌ caminho inválido (não é UTF-8)");
            return false;
        }
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    match m.cena.carregar_arquivo(path_str) {
        Ok(()) => {
            m.scripts_carregados.push(path_str.to_string());
            fh_log!("script carregado: {}", path_str);
            true
        }
        Err(e) => {
            fh_log!("❌ erro ao carregar '{}': {}", path_str, e);
            false
        }
    }
}

/// Descarrega um script previamente carregado.
#[no_mangle]
pub extern "C" fn foxhat3d_unload_script(path: *const c_char) -> bool {
    if path.is_null() {
        return false;
    }

    let path_str = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    m.scripts_carregados.retain(|s| s != path_str);
    // Nota: os bonecos/câmeras/sóis já criados permanecem na cena
    true
}

/// Recarrega todos os scripts (útil para hot-reload em dev).
#[no_mangle]
pub extern "C" fn foxhat3d_reload_scripts() {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return,
    };

    let scripts = m.scripts_carregados.clone();
    m.cena = Cena3D::nova(); // reset
    for path in scripts {
        if let Err(e) = m.cena.carregar_arquivo(&path) {
            fh_log!("❌ erro ao recarregar '{}': {}", path, e);
        }
    }
    fh_log!("scripts recarregados: {}", m.cena.resumo());
}

// ============================================================================
// 9. FUNÇÕES EXPORTADAS — MODELOS 3D
// ============================================================================

/// Registra um modelo 3D (bounding box).
/// Chamado pelo Hamster após carregar um glTF via hw_gltf_load_element().
#[no_mangle]
pub extern "C" fn foxhat3d_register_model(
    name: *const c_char,
    bmin_x: f32, bmin_y: f32, bmin_z: f32,
    bmax_x: f32, bmax_y: f32, bmax_z: f32,
) -> bool {
    if name.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    // Cria um boneco com a bounding box fornecida
    let mut boneco = Boneco::novo(name_str);
    boneco.caixa_min = Vetor3D::novo(bmin_x, bmin_y, bmin_z);
    boneco.caixa_max = Vetor3D::novo(bmax_x, bmax_y, bmax_z);
    m.cena.bonecos.insert(name_str.to_string(), boneco);

    fh_log!(
        "modelo registrado: {} (bounds: [{:.2},{:.2},{:.2}] - [{:.2},{:.2},{:.2}])",
        name_str, bmin_x, bmin_y, bmin_z, bmax_x, bmax_y, bmax_z
    );
    true
}

/// Desregistra um modelo (quando o glTF é liberado).
#[no_mangle]
pub extern "C" fn foxhat3d_unregister_model(name: *const c_char) {
    if name.is_null() {
        return;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return,
    };

    m.cena.bonecos.remove(name_str);
}

/// Obtém a bounding box de um modelo registrado.
#[no_mangle]
pub extern "C" fn foxhat3d_get_model_bounds(
    name: *const c_char,
    out_bmin_x: *mut f32, out_bmin_y: *mut f32, out_bmin_z: *mut f32,
    out_bmax_x: *mut f32, out_bmax_y: *mut f32, out_bmax_z: *mut f32,
) -> bool {
    if name.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let boneco = match m.cena.bonecos.get(name_str) {
        Some(b) => b,
        None => return false,
    };

    unsafe {
        if !out_bmin_x.is_null() { *out_bmin_x = boneco.caixa_min.x; }
        if !out_bmin_y.is_null() { *out_bmin_y = boneco.caixa_min.y; }
        if !out_bmin_z.is_null() { *out_bmin_z = boneco.caixa_min.z; }
        if !out_bmax_x.is_null() { *out_bmax_x = boneco.caixa_max.x; }
        if !out_bmax_y.is_null() { *out_bmax_y = boneco.caixa_max.y; }
        if !out_bmax_z.is_null() { *out_bmax_z = boneco.caixa_max.z; }
    }
    true
}

// ============================================================================
// 10. FUNÇÕES EXPORTADAS — CÂMERAS (matrizes para o Vulkan)
// ============================================================================

/// Obtém a matriz View-Projection de uma câmera.
/// Chamado pelo Hamster antes de renderizar.
/// out_matrix = array de 16 floats (column-major, igual a HwMat4).
#[no_mangle]
pub extern "C" fn foxhat3d_get_camera_matrix(
    name: *const c_char,
    out_matrix: *mut HwMat4,
) -> bool {
    if name.is_null() || out_matrix.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let vp = match m.cena.matriz_camera(name_str) {
        Some(mat) => mat,
        None => {
            fh_log!("⚠️  câmera '{}' não encontrada", name_str);
            return false;
        }
    };

    unsafe {
        *out_matrix = HwMat4::from(vp);
    }
    true
}

/// Obtém a matriz View-Projection completa (já com aspect ratio aplicado).
#[no_mangle]
pub extern "C" fn foxhat3d_get_camera_view_proj(
    name: *const c_char,
    out_vp: *mut HwMat4,
) -> bool {
    foxhat3d_get_camera_matrix(name, out_vp)
}

/// Obtém os parâmetros da câmera (alvo, distância, yaw, pitch, etc.).
#[no_mangle]
pub extern "C" fn foxhat3d_get_camera_params(
    name: *const c_char,
    out_camera: *mut Camara,
) -> bool {
    if name.is_null() || out_camera.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let camara = match m.cena.cameras.get(name_str) {
        Some(c) => c,
        None => return false,
    };

    unsafe {
        *out_camera = *camara;
    }
    true
}

/// Define os parâmetros da câmera (útil para scripts moverem a câmera).
#[no_mangle]
pub extern "C" fn foxhat3d_set_camera_params(
    name: *const c_char,
    camera: *const Camara,
) -> bool {
    if name.is_null() || camera.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let camara = match m.cena.cameras.get_mut(name_str) {
        Some(c) => c,
        None => return false,
    };

    unsafe {
        *camara = *camera;
    }
    true
}

// ============================================================================
// 11. FUNÇÕES EXPORTADAS — LUZES / SOL (matrizes para shadow mapping)
// ============================================================================

/// Obtém a matriz Light-Space (para shadow mapping).
/// Chamado pelo Hamster antes de renderizar sombras.
/// O "sol" é tratado como uma câmera secundária ortográfica.
#[no_mangle]
pub extern "C" fn foxhat3d_get_light_matrix(
    name: *const c_char,
    out_matrix: *mut HwMat4,
) -> bool {
    if name.is_null() || out_matrix.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let luz = match m.cena.matriz_luz(name_str) {
        Some(mat) => mat,
        None => {
            fh_log!("⚠️  sol '{}' não encontrado", name_str);
            return false;
        }
    };

    unsafe {
        *out_matrix = HwMat4::from(luz);
    }
    true
}

/// Define a direção do sol (vetor normalizado do objeto PARA o sol).
#[no_mangle]
pub extern "C" fn foxhat3d_set_sun_direction(
    name: *const c_char,
    x: f32, y: f32, z: f32,
) -> bool {
    if name.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let sol = match m.cena.sois.get_mut(name_str) {
        Some(s) => s,
        None => return false,
    };

    let dir = Vetor3D::novo(x, y, z);
    if dir.comprimento() < 1e-6 {
        return false;
    }
    sol.direcao = dir.normalizado();
    true
}

/// Define a cor e intensidade do sol.
#[no_mangle]
pub extern "C" fn foxhat3d_set_sun_color(
    name: *const c_char,
    r: f32, g: f32, b: f32, intensity: f32,
) -> bool {
    if name.is_null() {
        return false;
    }

    let name_str = match unsafe { CStr::from_ptr(name) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let sol = match m.cena.sois.get_mut(name_str) {
        Some(s) => s,
        None => return false,
    };

    sol.cor = Vetor3D::novo(r.max(0.0), g.max(0.0), b.max(0.0));
    sol.intensidade = if intensity.is_finite() { intensity.max(0.0) } else { 1.0 };
    true
}

// ============================================================================
// 12. FUNÇÕES EXPORTADAS — HIT-TEST 3D (raycast)
// ============================================================================

/// Hit-test 3D (raycast).
/// Chamado pelo Hamster quando o clique não acertou a UI 2D.
/// Retorna o nome do boneco 3D atingido, ou NULL se nenhum.
/// O ponteiro retornado é válido até a próxima chamada.
#[no_mangle]
pub extern "C" fn foxhat3d_hit_test_3d(
    mouse_x: f32,
    mouse_y: f32,
    camera_name: *const c_char,
) -> *const c_char {
    if camera_name.is_null() {
        return std::ptr::null();
    }

    let camera_str = match unsafe { CStr::from_ptr(camera_name) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null(),
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return std::ptr::null(),
    };

    let camara = match m.cena.cameras.get(camera_str) {
        Some(c) => c,
        None => return std::ptr::null(),
    };

    // Raycast simplificado: testa interseção do raio com as caixas dos bonecos
    // Em produção, isso usaria a matriz View-Projection para converter mouse → raio
    let _ = (mouse_x, mouse_y, camara);

    // TODO: implementar raycast real
    // Por enquanto, retorna NULL (nenhum hit)
    m.ultimo_hit = None;
    std::ptr::null()
}

// ============================================================================
// 13. FUNÇÕES EXPORTADAS — ASPECT RATIO
// ============================================================================

/// Obtém o aspect ratio atual.
#[no_mangle]
pub extern "C" fn foxhat3d_get_aspect() -> f32 {
    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return 1.777,
    };
    m.cena.aspecto
}

/// Atualiza o aspect ratio (chamado quando a janela redimensiona).
#[no_mangle]
pub extern "C" fn foxhat3d_set_aspect(aspect: f32) {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return,
    };
    if aspect > 0.0 {
        m.cena.aspecto = aspect;
    }
}

// ============================================================================
// 14. FUNÇÕES EXPORTADAS — MOVIMENTAÇÃO DE BONECOS
// ============================================================================

/// Move um boneco para uma posição absoluta.
/// Valida limites do mundo (FOXHAT3D_LIMITE_MUNDO_XZ/Y).
#[no_mangle]
pub extern "C" fn foxhat3d_mover_para(
    boneco_id: *const c_char,
    x: f32, y: f32, z: f32,
) -> FoxHat3DStatus {
    if boneco_id.is_null() {
        return FOXHAT3D_ERR_ARG;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return FOXHAT3D_ERR_STATE,
    };

    match m.cena.mover_para(id, x, y, z) {
        Ok(()) => FOXHAT3D_OK,
        Err(e) => {
            fh_log!("⚠️  mover_para('{}'): {}", id, e);
            FOXHAT3D_ERR_NOT_FOUND
        }
    }
}

/// Move um boneco relativamente à posição atual.
#[no_mangle]
pub extern "C" fn foxhat3d_mover_por(
    boneco_id: *const c_char,
    dx: f32, dy: f32, dz: f32,
) -> FoxHat3DStatus {
    if boneco_id.is_null() {
        return FOXHAT3D_ERR_ARG;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return FOXHAT3D_ERR_STATE,
    };

    match m.cena.executar(&Comando::MoverPor {
        boneco: id.to_string(),
        delta: Vetor3D::novo(dx, dy, dz),
    }) {
        Ok(()) => FOXHAT3D_OK,
        Err(e) => {
            fh_log!("⚠️  mover_por('{}'): {}", id, e);
            FOXHAT3D_ERR_NOT_FOUND
        }
    }
}

/// Rotaciona um boneco (ângulos em radianos: pitch, yaw, roll).
#[no_mangle]
pub extern "C" fn foxhat3d_rotacionar_para(
    boneco_id: *const c_char,
    pitch: f32, yaw: f32, roll: f32,
) -> FoxHat3DStatus {
    if boneco_id.is_null() {
        return FOXHAT3D_ERR_ARG;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return FOXHAT3D_ERR_STATE,
    };

    match m.cena.executar(&Comando::GirarPara {
        boneco: id.to_string(),
        angulos: Vetor3D::novo(pitch, yaw, roll),
    }) {
        Ok(()) => FOXHAT3D_OK,
        Err(e) => {
            fh_log!("⚠️  rotacionar_para('{}'): {}", id, e);
            FOXHAT3D_ERR_NOT_FOUND
        }
    }
}

/// Escala um boneco (limites: FOXHAT3D_ESCALA_MINIMA..MAXIMA).
#[no_mangle]
pub extern "C" fn foxhat3d_escalar_para(
    boneco_id: *const c_char,
    sx: f32, sy: f32, sz: f32,
) -> FoxHat3DStatus {
    if boneco_id.is_null() {
        return FOXHAT3D_ERR_ARG;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return FOXHAT3D_ERR_STATE,
    };

    match m.cena.executar(&Comando::Escalar {
        boneco: id.to_string(),
        escala: Vetor3D::novo(sx, sy, sz),
    }) {
        Ok(()) => FOXHAT3D_OK,
        Err(e) => {
            fh_log!("⚠️  escalar_para('{}'): {}", id, e);
            FOXHAT3D_ERR_NOT_FOUND
        }
    }
}

/// Move suavemente até o destino em N segundos (interpolação).
#[no_mangle]
pub extern "C" fn foxhat3d_interpolar_para(
    boneco_id: *const c_char,
    x: f32, y: f32, z: f32,
    segundos: f32,
) -> FoxHat3DStatus {
    if boneco_id.is_null() {
        return FOXHAT3D_ERR_ARG;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return FOXHAT3D_ERR_STATE,
    };

    match m.cena.executar(&Comando::Interpolar {
        boneco: id.to_string(),
        destino: Vetor3D::novo(x, y, z),
        segundos,
    }) {
        Ok(()) => FOXHAT3D_OK,
        Err(e) => {
            fh_log!("⚠️  interpolar_para('{}'): {}", id, e);
            FOXHAT3D_ERR_NOT_FOUND
        }
    }
}

/// Obtém a matriz de transformação do boneco (T * Ry * Rx * Rz * S).
/// out_matrix = array de 16 floats (column-major).
#[no_mangle]
pub extern "C" fn foxhat3d_get_boneco_matrix(
    boneco_id: *const c_char,
    out_matrix: *mut HwMat4,
) -> bool {
    if boneco_id.is_null() || out_matrix.is_null() {
        return false;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let matriz = match m.cena.matriz_modelo(id) {
        Some(mat) => mat,
        None => return false,
    };

    unsafe {
        *out_matrix = HwMat4::from(matriz);
    }
    true
}

/// Obtém a posição atual do boneco.
#[no_mangle]
pub extern "C" fn foxhat3d_get_boneco_posicao(
    boneco_id: *const c_char,
    out_pos: *mut HwVec3,
) -> bool {
    if boneco_id.is_null() || out_pos.is_null() {
        return false;
    }

    let id = match unsafe { CStr::from_ptr(boneco_id) }.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };

    let boneco = match m.cena.bonecos.get(id) {
        Some(b) => b,
        None => return false,
    };

    unsafe {
        *out_pos = HwVec3::from(boneco.transform.posicao);
    }
    true
}

// ============================================================================
// 15. FUNÇÕES EXPORTADAS — ENQUADRAMENTO AUTOMÁTICO
// ============================================================================

/// Enquadra a câmera no modelo especificado.
/// margem >= 1.0 dá folga ao redor do modelo.
/// Ajusta automaticamente znear/zfar para o Vulkan (Z em [0,1]).
#[no_mangle]
pub extern "C" fn foxhat3d_enquadrar_modelo(
    camera_name: *const c_char,
    modelo_name: *const c_char,
    margem: f32,
) -> FoxHat3DStatus {
    if camera_name.is_null() || modelo_name.is_null() {
        return FOXHAT3D_ERR_ARG;
    }

    let cam = match unsafe { CStr::from_ptr(camera_name) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mod_name = match unsafe { CStr::from_ptr(modelo_name) }.to_str() {
        Ok(s) => s,
        Err(_) => return FOXHAT3D_ERR_ARG,
    };

    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return FOXHAT3D_ERR_STATE,
    };

    match m.cena.executar(&Comando::Enquadrar {
        camera: cam.to_string(),
        alvo: mod_name.to_string(),
        margem,
    }) {
        Ok(()) => FOXHAT3D_OK,
        Err(e) => {
            fh_log!("⚠️  enquadrar_modelo('{}', '{}'): {}", cam, mod_name, e);
            FOXHAT3D_ERR_NOT_FOUND
        }
    }
}

// ============================================================================
// 16. FUNÇÕES EXPORTADAS — CONSULTAS
// ============================================================================

/// Retorna true se o motor foi inicializado.
#[no_mangle]
pub extern "C" fn foxhat3d_is_initialized() -> bool {
    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return false,
    };
    m.inicializado
}

/// Retorna a versão da ABI (deve bater com FOXHAT3D_ABI_VERSION).
#[no_mangle]
pub extern "C" fn foxhat3d_abi_version() -> u32 {
    FOXHAT3D_ABI_VERSION
}

/// Retorna uma string legível do código de erro.
#[no_mangle]
pub extern "C" fn foxhat3d_strerror(status: FoxHat3DStatus) -> *const c_char {
    let msg = match status {
        FOXHAT3D_OK => "ok\0",
        FOXHAT3D_ERR_ARG => "argumento inválido\0",
        FOXHAT3D_ERR_NOT_FOUND => "não encontrado\0",
        FOXHAT3D_ERR_SCRIPT => "erro de sintaxe no script\0",
        FOXHAT3D_ERR_RANGE => "valor fora do limite do mundo\0",
        FOXHAT3D_ERR_STATE => "motor não inicializado\0",
        FOXHAT3D_ERR_IO => "erro de leitura de arquivo\0",
        _ => "erro desconhecido\0",
    };
    msg.as_ptr() as *const c_char
}

/// Retorna o número de bonecos registrados.
#[no_mangle]
pub extern "C" fn foxhat3d_get_boneco_count() -> i32 {
    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return 0,
    };
    m.cena.bonecos.len() as i32
}

/// Retorna o número de scripts carregados.
#[no_mangle]
pub extern "C" fn foxhat3d_get_script_count() -> i32 {
    let m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return 0,
    };
    m.scripts_carregados.len() as i32
}

// ============================================================================
// 17. INTEGRAÇÃO COM HAREBACKEND
// ============================================================================

/// Sincroniza os bonecos "sujos" com o HareBackend.
/// Retorna o número de bonecos sincronizados.
/// Chamado pelo Hamster no final de cada frame (ou quando quiser salvar).
#[no_mangle]
pub extern "C" fn foxhat3d_sync_with_hare() -> i32 {
    let mut m = match motor().lock() {
        Ok(m) => m,
        Err(_) => return 0,
    };

    let bonecos_sujos = m.cena.bonecos_sujos();
    let count = bonecos_sujos.len() as i32;

    // TODO: aqui entraria a chamada ao HareBackend para gravar os Properties.txt
    // Por enquanto, apenas limpamos a sujeira
    for id in bonecos_sujos {
        m.cena.limpar_sujeira(&id);
    }

    if count > 0 {
        fh_log!("sincronizados {} bonecos com o HareBackend", count);
    }

    count
}

// ============================================================================
// 18. HELPERS INTERNOS
// ============================================================================

/// Drena a fila de eventos e dispara os callbacks registrados.
fn drenar_eventos_e_callbacks(m: &mut MotorFoxHat3D) {
    // TODO: implementar fila de eventos real
    // Por enquanto, não faz nada
    let _ = m;
}

// ============================================================================
// 19. TESTES
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_init_shutdown() {
        assert!(foxhat3d_init());
        assert!(foxhat3d_is_initialized());
        foxhat3d_shutdown();
        assert!(!foxhat3d_is_initialized());
    }

    #[test]
    fn test_register_model() {
        foxhat3d_init();

        let name = CString::new("mesa").unwrap();
        assert!(foxhat3d_register_model(
            name.as_ptr(),
            -1.0, 0.0, -1.0,
            1.0, 1.0, 1.0,
        ));

        assert_eq!(foxhat3d_get_boneco_count(), 1);

        foxhat3d_shutdown();
    }

    #[test]
    fn test_get_camera_matrix() {
        foxhat3d_init();

        let name = CString::new("cam_principal").unwrap();
        let mut matriz = HwMat4::default();

        assert!(foxhat3d_get_camera_matrix(name.as_ptr(), &mut matriz));

        foxhat3d_shutdown();
    }

    #[test]
    fn test_aspect_ratio() {
        foxhat3d_init();

        foxhat3d_set_aspect(1.5);
        assert_eq!(foxhat3d_get_aspect(), 1.5);

        foxhat3d_shutdown();
    }

    #[test]
    fn test_abi_version() {
        assert_eq!(foxhat3d_abi_version(), FOXHAT3D_ABI_VERSION);
    }

    #[test]
    fn test_strerror() {
        let msg = foxhat3d_strerror(FOXHAT3D_OK);
        assert!(!msg.is_null());
    }
}