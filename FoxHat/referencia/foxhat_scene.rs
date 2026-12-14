// ============================================================================
// 🦊 FoxHat_Cena.rs — Gerenciador de Entidades e Lógica de Cena 3D
// Integra HareBackend (dados), FoxHat_Types_3D (matemática) e FFI (render).
// ============================================================================

use std::collections::HashMap;
use std::fmt;

// Assumindo que estes tipos estão no seu crate (ex: crate::types_3d::*)
use crate::{Vetor3D, Matriz4x4, Transformacao, CamaraPreset};

// ============================================================================
// 1. CONSTANTES DE SEGURANÇA (Regra #1: Limites do Mundo)
// ============================================================================

const LIMITE_MUNDO_XZ: f32 = 10_000.0;  // ±10km
const LIMITE_MUNDO_Y: f32 = 1_000.0;    // ±1km
const ESCALA_MINIMA: f32 = 0.01;
const ESCALA_MAXIMA: f32 = 100.0;
const PITCH_MAXIMO: f32 = 1.5533;       // ~89° (igual à câmera do Hamster)

// ============================================================================
// 2. ERROS DA CENA (Zero panic!)
// ============================================================================

#[derive(Debug, Clone)]
pub enum ErroCena {
    EntidadeNaoEncontrada(String),
    ColisaoDetectada(String, String),
    LimiteMundoExcedido(String, String),
}

impl fmt::Display for ErroCena {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroCena::EntidadeNaoEncontrada(id) => write!(f, "Entidade '{}' não existe na cena", id),
            ErroCena::ColisaoDetectada(a, b) => write!(f, "Colisão entre '{}' e '{}'", a, b),
            ErroCena::LimiteMundoExcedido(id, motivo) => write!(f, "Entidade '{}' excedeu limite: {}", id, motivo),
        }
    }
}

// ============================================================================
// 3. ENTIDADE 3D (O "Sujeito" do Filebox com Transformação)
// ============================================================================

#[derive(Debug, Clone)]
pub struct Entidade3D {
    pub id: String,
    pub classe: String,          // Ex: "Personagens", "Cenarios"
    pub transform: Transformacao, // Posição, Rotação (pitch, yaw, roll), Escala
    pub bounds_min: Vetor3D,     // Caixa delimitadora local (do modelo glTF)
    pub bounds_max: Vetor3D,
    pub sujo: bool,              // Precisa ser salvo no HareBackend?
}

impl Entidade3D {
    pub fn novo(id: &str, classe: &str, bmin: Vetor3D, bmax: Vetor3D) -> Self {
        Entidade3D {
            id: id.to_string(),
            classe: classe.to_string(),
            transform: Transformacao::nova(),
            bounds_min: bmin,
            bounds_max: bmax,
            sujo: false,
        }
    }

    /// Calcula a Bounding Box no Espaço Mundial (aplicando a transformação)
    pub fn obter_caixa_mundial(&self) -> (Vetor3D, Vetor3D) {
        // Simplificação: aplica a escala e translação à caixa local.
        // Para rotação precisa, seria necessário transformar os 8 cantos da caixa.
        let s = &self.transform.escala;
        let p = &self.transform.posicao;

        let min_mundial = Vetor3D::novo(
            p.x + self.bounds_min.x * s.x,
            p.y + self.bounds_min.y * s.y,
            p.z + self.bounds_min.z * s.z,
        );
        let max_mundial = Vetor3D::novo(
            p.x + self.bounds_max.x * s.x,
            p.y + self.bounds_max.y * s.y,
            p.z + self.bounds_max.z * s.z,
        );
        (min_mundial, max_mundial)
    }
}

// ============================================================================
// 4. GERENCIADOR DE CENA
// ============================================================================

pub struct Cena3D {
    pub nome_preset: String,               // Ex: "anime_16x9"
    pub entidades: HashMap<String, Entidade3D>,
    pub camera_principal: CamaraPreset,
    pub sol_secundario: CamaraPreset,      // Atua como fonte de luz (Light-Space)
}

impl Cena3D {
    pub fn nova(preset: &str) -> Self {
        let mut cam_principal = CamaraPreset::nova();
        let mut sol = CamaraPreset::nova();
        sol.ortografica = true; // Sol usa projeção ortográfica para shadow mapping

        Cena3D {
            nome_preset: preset.to_string(),
            entidades: HashMap::new(),
            camera_principal: cam_principal,
            sol_secundario: sol,
        }
    }

    pub fn adicionar_entidade(&mut self, entidade: Entidade3D) {
        self.entidades.insert(entidade.id.clone(), entidade);
    }

    pub fn remover_entidade(&mut self, id: &str) -> bool {
        self.entidades.remove(id).is_some()
    }

    // ========================================================================
    // MOVIMENTAÇÃO (Com validação de limites - Regra #1)
    // ========================================================================

    pub fn mover_para(&mut self, id: &str, x: f32, y: f32, z: f32) -> Result<(), ErroCena> {
        let ent = self.entidades.get_mut(id)
            .ok_or_else(|| ErroCena::EntidadeNaoEncontrada(id.to_string()))?;

        // Validação de limites
        if x.abs() > LIMITE_MUNDO_XZ || z.abs() > LIMITE_MUNDO_XZ {
            eprintln!("[FoxHat] ⚠️  Entidade '{}' tentou sair do limite XZ. Clamando.", id);
        }
        if y.abs() > LIMITE_MUNDO_Y {
            eprintln!("[FoxHat] ⚠️  Entidade '{}' tentou sair do limite Y. Clamando.", id);
        }

        ent.transform.posicao.x = x.clamp(-LIMITE_MUNDO_XZ, LIMITE_MUNDO_XZ);
        ent.transform.posicao.y = y.clamp(-LIMITE_MUNDO_Y, LIMITE_MUNDO_Y);
        ent.transform.posicao.z = z.clamp(-LIMITE_MUNDO_XZ, LIMITE_MUNDO_XZ);
        
        ent.sujo = true;
        Ok(())
    }

    pub fn rotacionar_para(&mut self, id: &str, pitch: f32, yaw: f32, roll: f32) -> Result<(), ErroCena> {
        let ent = self.entidades.get_mut(id)
            .ok_or_else(|| ErroCena::EntidadeNaoEncontrada(id.to_string()))?;

        // Limita o pitch para evitar gimbal lock ou inversão estranha (igual à câmera)
        ent.transform.rotacao.x = pitch.clamp(-PITCH_MAXIMO, PITCH_MAXIMO);
        ent.transform.rotacao.y = yaw;
        ent.transform.rotacao.z = roll;
        
        ent.sujo = true;
        Ok(())
    }

    pub fn escalar_para(&mut self, id: &str, sx: f32, sy: f32, sz: f32) -> Result<(), ErroCena> {
        let ent = self.entidades.get_mut(id)
            .ok_or_else(|| ErroCena::EntidadeNaoEncontrada(id.to_string()))?;

        ent.transform.escala.x = sx.clamp(ESCALA_MINIMA, ESCALA_MAXIMA);
        ent.transform.escala.y = sy.clamp(ESCALA_MINIMA, ESCALA_MAXIMA);
        ent.transform.escala.z = sz.clamp(ESCALA_MINIMA, ESCALA_MAXIMA);
        
        ent.sujo = true;
        Ok(())
    }

    // ========================================================================
    // COLISÃO AABB (Axis-Aligned Bounding Box)
    // ========================================================================

    /// Verifica se duas entidades estão colidindo.
    pub fn checar_colisao(&self, id_a: &str, id_b: &str) -> bool {
        let ent_a = match self.entidades.get(id_a) {
            Some(e) => e,
            None => return false,
        };
        let ent_b = match self.entidades.get(id_b) {
            Some(e) => e,
            None => return false,
        };

        let (min_a, max_a) = ent_a.obter_caixa_mundial();
        let (min_b, max_b) = ent_b.obter_caixa_mundial();

        // Lógica padrão de sobreposição de caixas 3D
        min_a.x <= max_b.x && max_a.x >= min_b.x &&
        min_a.y <= max_b.y && max_a.y >= min_b.y &&
        min_a.z <= max_b.z && max_a.z >= min_b.z
    }

    /// Verifica colisão de uma entidade com TODAS as outras.
    /// Retorna o ID da primeira entidade com a qual colidiu, ou None.
    pub fn verificar_colisoes_com_todos(&self, id_alvo: &str) -> Option<String> {
        for id in self.entidades.keys() {
            if id == id_alvo { continue; }
            if self.checar_colisao(id_alvo, id) {
                return Some(id.clone());
            }
        }
        None
    }

    // ========================================================================
    // INTEGRAÇÃO COM RENDER (FFI)
    // ========================================================================

    /// Obtém a matriz de modelo (Model Matrix) pronta para o Vulkan.
    /// Layout idêntico a HwMat4 (column-major [f32; 16]).
    pub fn obter_matriz_modelo(&self, id: &str) -> Option<[f32; 16]> {
        let ent = self.entidades.get(id)?;
        let matriz_rust = ent.transform.para_matriz();
        Some(matriz_rust.m) // Já é [f32; 16] #[repr(C)]
    }
}

// ============================================================================
// 5. TESTES
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_movimento_com_clamp() {
        let mut cena = Cena3D::nova("teste");
        cena.adicionar_entidade(Entidade3D::novo("hero", "Personagens", Vetor3D::novo(-1.0, -1.0, -1.0), Vetor3D::novo(1.0, 1.0, 1.0)));

        // Tenta mover para fora do limite
        let _ = cena.mover_para("hero", 15000.0, 0.0, 0.0);
        
        let ent = cena.entidades.get("hero").unwrap();
        assert_eq!(ent.transform.posicao.x, LIMITE_MUNDO_XZ); // Foi clamado
        assert!(ent.sujo);
    }

    #[test]
    fn test_colisao_aabb() {
        let mut cena = Cena3D::nova("teste");
        
        let mut caixa1 = Entidade3D::novo("caixa1", "Cenario", Vetor3D::novo(0.0, 0.0, 0.0), Vetor3D::novo(2.0, 2.0, 2.0));
        caixa1.transform.posicao = Vetor3D::novo(0.0, 0.0, 0.0);
        
        let mut caixa2 = Entidade3D::novo("caixa2", "Cenario", Vetor3D::novo(0.0, 0.0, 0.0), Vetor3D::novo(2.0, 2.0, 2.0));
        caixa2.transform.posicao = Vetor3D::novo(1.0, 1.0, 1.0); // Sobreposto

        cena.adicionar_entidade(caixa1);
        cena.adicionar_entidade(caixa2);

        assert!(cena.checar_colisao("caixa1", "caixa2"));
        
        // Move a caixa2 para longe
        let _ = cena.mover_para("caixa2", 10.0, 10.0, 10.0);
        assert!(!cena.checar_colisao("caixa1", "caixa2"));
    }
}