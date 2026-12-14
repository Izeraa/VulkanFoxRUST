// src/enquadramento.rs

use crate::Vetor3D;
use crate::Matriz4x4;
use crate::CamaraPreset;

// ============================================================================
// COMANDO: enquadrar_camara("nome", alvo, margem)
// ============================================================================

pub struct ComandoEnquadramento {
    pub nome_camara: String,
    pub alvo: Vetor3D,
    pub margem: f32,
}

impl ComandoEnquadramento {
    pub fn novo(nome: &str, bmin: &Vetor3D, bmax: &Vetor3D, margem: f32) -> Self {
        // Calcula o centro da caixa delimitadora
        let centro = Vetor3D::novo(
            (bmin.x + bmax.x) * 0.5,
            (bmin.y + bmax.y) * 0.5,
            (bmin.z + bmax.z) * 0.5,
        );

        ComandoEnquadramento {
            nome_camara: nome.to_string(),
            alvo: centro,
            margem: if margem < 1.0 { 1.0 } else { margem },
        }
    }

    // Aplica o enquadramento na câmera (modifica os campos diretamente)
    pub fn aplicar(&self, camara: &mut CamaraPreset, aspecto: f32) -> Result<(), String> {
        // Validação básica (Regra 1: nunca crashar)
        if aspecto <= 0.0 {
            return Err("aspecto deve ser > 0".into());
        }

        // Calcula o raio da esfera que contém a caixa
        let meio = Vetor3D::novo(
            (bmax.x - bmin.x) * 0.5,
            (bmax.y - bmin.y) * 0.5,
            (bmax.z - bmin.z) * 0.5,
        );
        let mut raio = (meio.x * meio.x + meio.y * meio.y + meio.z * meio.z).sqrt();
        if raio < 1e-4 {
            raio = 1e-4; // Evita divisão por zero
        }
        let r = raio * self.margem;

        // Atualiza o alvo da câmera
        camara.alvo = self.alvo;

        // Calcula a distância (Perspectiva vs Ortográfica)
        if camara.ortografica {
            let diametro = 2.0 * r;
            camara.altura_orto = if diametro > diametro / aspecto {
                diametro
            } else {
                diametro / aspecto
            };
            camara.distancia = r * 3.0; // Distância arbitrária para orto
        } else {
            let vhalf = camara.fovy * 0.5;
            let hhalf = (vhalf.tan() * aspecto).atan();
            let h = if vhalf < hhalf { vhalf } else { hhalf };
            camara.distancia = r / h.sin();
        }

        // Ajusta os planos de corte (crucial para Vulkan Z=[0,1])
        let mut near_ = camara.distancia - r;
        camara.znear = if near_ > 0.01 { near_ * 0.5 } else { 0.01 };
        camara.zfar = camara.distancia + r * 2.0;

        // Validação final
        camara.validar()?;

        Ok(())
    }
}

// ============================================================================
// EXEMPLO DE USO NO INTERPRETADOR
// ============================================================================

pub fn executar_enquadramento(
    codigo: &str,
    camaras: &mut HashMap<String, CamaraPreset>,
    modelos: &HashMap<String, (Vetor3D, Vetor3D)>, // nome -> (bmin, bmax)
) -> Result<(), String> {
    // Parser simplificado (vamos expandir depois)
    // Exemplo: enquadrar_camara("cam_principal", alvo="mesa", margem=1.2)
    
    if !codigo.contains("enquadrar_camara") {
        return Ok(());
    }

    // Extrai os parâmetros (simplificado)
    let nome_camara = extrair_parametro(codigo, "enquadrar_camara", 0)?;
    let alvo_nome = extrair_parametro(codigo, "alvo", 1)?;
    let margem: f32 = extrair_parametro(codigo, "margem", 2)?.parse().unwrap_or(1.0);

    // Busca a câmera
    let camara = camaras.get_mut(&nome_camara)
        .ok_or_else(|| format!("câmera '{}' não encontrada", nome_camara))?;

    // Busca o modelo
    let (bmin, bmax) = modelos.get(&alvo_nome)
        .ok_or_else(|| format!("modelo '{}' não encontrado", alvo_nome))?;

    // Cria e aplica o comando
    let comando = ComandoEnquadramento::novo(&nome_camara, bmin, bmax, margem);
    comando.aplicar(camara, 1.777)?; // 16:9

    println!("[FoxHat3D] Câmera '{}' enquadrada no modelo '{}'", nome_camara, alvo_nome);
    Ok(())
}

// Helper para extrair parâmetros (simplificado)
fn extrair_parametro(codigo: &str, chave: &str, indice: usize) -> Result<String, String> {
    // Implementação básica - vamos melhorar no Passo 2
    Ok("placeholder".to_string())
}