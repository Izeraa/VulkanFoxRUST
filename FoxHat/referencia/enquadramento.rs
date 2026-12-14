// ============================================================================
// 🦊 FoxHat3D_Enquadramento.rs
// Comandos de câmera e iluminação para o interpretador FoxHat3D.
// Compatível com FFI do Hamster (HwCamera, HwVec3).
// ============================================================================

use std::collections::HashMap;
use std::fmt;

// ============================================================================
// 1. TIPOS 3D (Espelho exato do Hamster_Camera.h para FFI)
// ============================================================================

/// Vetor 3D. Layout idêntico a HwVec3 { float x, y, z; }
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vetor3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vetor3D {
    pub fn novo(x: f32, y: f32, z: f32) -> Self {
        Vetor3D { x, y, z }
    }

    pub fn zero() -> Self {
        Vetor3D { x: 0.0, y: 0.0, z: 0.0 }
    }

    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalizar(&self) -> Result<Vetor3D, String> {
        let mag = self.magnitude();
        if mag < 1e-12 {
            return Err("Não é possível normalizar vetor nulo".into());
        }
        Ok(Vetor3D {
            x: self.x / mag,
            y: self.y / mag,
            z: self.z / mag,
        })
    }

    pub fn produto_escalar(&self, outro: &Vetor3D) -> f32 {
        self.x * outro.x + self.y * outro.y + self.z * outro.z
    }

    pub fn produto_vetorial(&self, outro: &Vetor3D) -> Vetor3D {
        Vetor3D {
            x: self.y * outro.z - self.z * outro.y,
            y: self.z * outro.x - self.x * outro.z,
            z: self.x * outro.y - self.y * outro.x,
        }
    }
}

/// Câmera/Preset. Layout compatível com HwCamera do Hamster.
/// A "Câmera Secundária" (Sol) usa os mesmos campos.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CamaraPreset {
    pub alvo: Vetor3D,
    pub distancia: f32,
    pub yaw: f32,       // radianos
    pub pitch: f32,     // radianos
    pub fovy: f32,      // radianos (perspectiva)
    pub znear: f32,
    pub zfar: f32,
    pub ortografica: bool,
    pub altura_orto: f32,
}

impl CamaraPreset {
    pub fn nova() -> Self {
        CamaraPreset {
            alvo: Vetor3D::zero(),
            distancia: 5.0,
            yaw: 0.0,
            pitch: 0.0,
            fovy: 0.8726646, // ~50°
            znear: 0.05,
            zfar: 200.0,
            ortografica: false,
            altura_orto: 4.0,
        }
    }

    /// Validação rigorosa (Regra 1: impede que valores ruins cheguem ao Vulkan)
    pub fn validar(&self) -> Result<(), String> {
        if self.znear <= 0.0 || self.zfar <= self.znear {
            return Err("znear deve ser > 0 e menor que zfar".into());
        }
        if !self.ortografica && (self.fovy < 0.05 || self.fovy > 3.0) {
            return Err("fovy fora do intervalo seguro (0.05..3.0 rad)".into());
        }
        if self.ortografica && self.altura_orto <= 0.0 {
            return Err("altura_orto deve ser > 0".into());
        }
        if self.distancia <= 0.0 {
            return Err("distancia deve ser > 0".into());
        }
        Ok(())
    }
}

// ============================================================================
// 2. ERROS DO ENQUADRAMENTO
// ============================================================================

#[derive(Debug, Clone)]
pub enum ErroEnquadramento {
    Sintaxe(String),
    ParametroFaltante(String),
    ValorInvalido(String),
    CamaraNaoEncontrada(String),
    ModeloNaoEncontrado(String),
    SolNaoEncontrado(String),
}

impl fmt::Display for ErroEnquadramento {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroEnquadramento::Sintaxe(msg) => write!(f, "Sintaxe: {}", msg),
            ErroEnquadramento::ParametroFaltante(msg) => write!(f, "Falta: {}", msg),
            ErroEnquadramento::ValorInvalido(msg) => write!(f, "Valor: {}", msg),
            ErroEnquadramento::CamaraNaoEncontrada(msg) => write!(f, "Câmera '{}': não existe", msg),
            ErroEnquadramento::ModeloNaoEncontrado(msg) => write!(f, "Modelo '{}': não existe", msg),
            ErroEnquadramento::SolNaoEncontrado(msg) => write!(f, "Sol '{}': não existe", msg),
        }
    }
}

// ============================================================================
// 3. PARSER (reconhece enquadrar_camara e mover_sol)
// ============================================================================

#[derive(Debug, Clone)]
pub enum Comando3D {
    EnquadrarCamara {
        nome_camara: String,
        alvo: String,
        margem: f32,
    },
    MoverSol {
        nome_sol: String,
        x: f32,
        y: f32,
        z: f32,
    },
}

/// Parser simples que reconhece:
///   enquadrar_camara("cam", alvo="modelo", margem=1.2)
///   mover_sol("sol_tarde", x=0.8, y=0.4, z=0.5)
pub fn parsear_comando_3d(codigo: &str) -> Result<Comando3D, ErroEnquadramento> {
    let codigo = codigo.trim();
    if codigo.is_empty() {
        return Err(ErroEnquadramento::Sintaxe("linha vazia".into()));
    }

    if codigo.starts_with("enquadrar_camara") {
        return parsear_enquadrar(codigo);
    }
    if codigo.starts_with("mover_sol") {
        return parsear_mover_sol(codigo);
    }

    Err(ErroEnquadramento::Sintaxe(format!(
        "comando desconhecido: '{}'",
        codigo
    )))
}

fn extrair_parenteses(codigo: &str) -> Result<&str, ErroEnquadramento> {
    let inicio = codigo
        .find('(')
        .ok_or_else(|| ErroEnquadramento::Sintaxe("falta '('".into()))?;
    let fim = codigo
        .rfind(')')
        .ok_or_else(|| ErroEnquadramento::Sintaxe("falta ')'".into()))?;
    Ok(&codigo[inicio + 1..fim])
}

fn extrair_string(s: &str) -> Option<String> {
    let s = s.trim();
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        Some(s[1..s.len() - 1].to_string())
    } else {
        None
    }
}

fn parsear_enquadrar(codigo: &str) -> Result<Comando3D, ErroEnquadramento> {
    let args = extrair_parenteses(codigo)?;
    let partes: Vec<&str> = args.split(',').collect();

    if partes.is_empty() || partes[0].trim().is_empty() {
        return Err(ErroEnquadramento::ParametroFaltante("nome da câmera".into()));
    }

    let nome_camara = extrair_string(partes[0].trim())
        .ok_or_else(|| ErroEnquadramento::Sintaxe("nome da câmera deve estar entre aspas".into()))?;

    let mut alvo = None;
    let mut margem = 1.0f32;

    for parte in &partes[1..] {
        let parte = parte.trim();
        if parte.is_empty() {
            continue;
        }
        if let Some((chave, valor)) = parte.split_once('=') {
            let chave = chave.trim();
            let valor = valor.trim();
            match chave {
                "alvo" => {
                    alvo = extrair_string(valor)
                        .ok_or_else(|| ErroEnquadramento::Sintaxe("alvo deve estar entre aspas".into()))?;
                }
                "margem" => {
                    margem = valor
                        .parse::<f32>()
                        .map_err(|_| ErroEnquadramento::ValorInvalido(format!("margem '{}' não é número", valor)))?;
                }
                outro => {
                    return Err(ErroEnquadramento::Sintaxe(format!(
                        "parâmetro desconhecido: '{}'",
                        outro
                    )));
                }
            }
        }
    }

    let alvo = alvo.ok_or_else(|| ErroEnquadramento::ParametroFaltante("alvo".into()))?;

    if margem < 1.0 {
        return Err(ErroEnquadramento::ValorInvalido("margem deve ser >= 1.0".into()));
    }

    Ok(Comando3D::EnquadrarCamara {
        nome_camara,
        alvo,
        margem,
    })
}

fn parsear_mover_sol(codigo: &str) -> Result<Comando3D, ErroEnquadramento> {
    let args = extrair_parenteses(codigo)?;
    let partes: Vec<&str> = args.split(',').collect();

    if partes.is_empty() || partes[0].trim().is_empty() {
        return Err(ErroEnquadramento::ParametroFaltante("nome do sol".into()));
    }

    let nome_sol = extrair_string(partes[0].trim())
        .ok_or_else(|| ErroEnquadramento::Sintaxe("nome do sol deve estar entre aspas".into()))?;

    let mut x = None;
    let mut y = None;
    let mut z = None;

    for parte in &partes[1..] {
        let parte = parte.trim();
        if parte.is_empty() {
            continue;
        }
        if let Some((chave, valor)) = parte.split_once('=') {
            let chave = chave.trim();
            let valor = valor.trim();
            let v: f32 = valor
                .parse::<f32>()
                .map_err(|_| ErroEnquadramento::ValorInvalido(format!("'{}' não é número", valor)))?;
            match chave {
                "x" => x = Some(v),
                "y" => y = Some(v),
                "z" => z = Some(v),
                outro => {
                    return Err(ErroEnquadramento::Sintaxe(format!(
                        "parâmetro desconhecido: '{}'",
                        outro
                    )));
                }
            }
        }
    }

    let x = x.ok_or_else(|| ErroEnquadramento::ParametroFaltante("x".into()))?;
    let y = y.ok_or_else(|| ErroEnquadramento::ParametroFaltante("y".into()))?;
    let z = z.ok_or_else(|| ErroEnquadramento::ParametroFaltante("z".into()))?;

    Ok(Comando3D::MoverSol { nome_sol, x, y, z })
}

// ============================================================================
// 4. EXECUTOR
// ============================================================================

/// Aplica o enquadramento automático (hw_p3d_frame_bounds)
pub fn executar_enquadramento(
    comando: &Comando3D,
    camaras: &mut HashMap<String, CamaraPreset>,
    modelos: &HashMap<String, (Vetor3D, Vetor3D)>, // nome -> (bmin, bmax)
    aspecto: f32,
) -> Result<(), ErroEnquadramento> {
    match comando {
        Comando3D::EnquadrarCamara {
            nome_camara,
            alvo,
            margem,
        } => {
            let camara = camaras
                .get_mut(nome_camara)
                .ok_or_else(|| ErroEnquadramento::CamaraNaoEncontrada(nome_camara.clone()))?;

            let (bmin, bmax) = modelos
                .get(alvo)
                .ok_or_else(|| ErroEnquadramento::ModeloNaoEncontrado(alvo.clone()))?;

            aplicar_enquadramento(camara, bmin, bmax, aspecto, *margem)?;

            println!(
                "[FoxHat3D] Câmera '{}' enquadrada no modelo '{}' (margem={:.2})",
                nome_camara, alvo, margem
            );
            Ok(())
        }

        Comando3D::MoverSol { nome_sol, x, y, z } => {
            let sol = camaras
                .get_mut(nome_sol)
                .ok_or_else(|| ErroEnquadramento::SolNaoEncontrado(nome_sol.clone()))?;

            // A "câmera secundária" (sol) aponta do alvo para a direção da luz
            // Aqui apenas reposicionamos o alvo (que para o sol representa a direção)
            sol.alvo = Vetor3D::novo(*x, *y, *z);

            // Normaliza para garantir que seja um vetor direção válido
            if let Ok(dir) = sol.alvo.normalizar() {
                sol.alvo = dir;
            }

            println!(
                "[FoxHat3D] Sol '{}' movido para direção ({:.3}, {:.3}, {:.3})",
                nome_sol, x, y, z
            );
            Ok(())
        }
    }
}

/// Lógica matemática do enquadramento (espelho de hw_p3d_frame_bounds)
fn aplicar_enquadramento(
    camara: &mut CamaraPreset,
    bmin: &Vetor3D,
    bmax: &Vetor3D,
    aspecto: f32,
    margem: f32,
) -> Result<(), ErroEnquadramento> {
    let margem_segura = if margem < 1.0 { 1.0 } else { margem };
    let aspecto_seguro = if aspecto <= 0.0 { 1.0 } else { aspecto };

    // Centro da caixa delimitadora
    let centro = Vetor3D::novo(
        (bmin.x + bmax.x) * 0.5,
        (bmin.y + bmax.y) * 0.5,
        (bmin.z + bmax.z) * 0.5,
    );

    // Raio da esfera que contém a caixa
    let meio = Vetor3D::novo(
        (bmax.x - bmin.x) * 0.5,
        (bmax.y - bmin.y) * 0.5,
        (bmax.z - bmin.z) * 0.5,
    );
    let mut raio = meio.magnitude();
    if raio < 1e-4 {
        raio = 1e-4;
    }
    let r = raio * margem_segura;

    camara.alvo = centro;

    if camara.ortografica {
        let diametro = 2.0 * r;
        camara.altura_orto = if diametro > diametro / aspecto_seguro {
            diametro
        } else {
            diametro / aspecto_seguro
        };
        camara.distancia = r * 3.0;
    } else {
        let vhalf = camara.fovy * 0.5;
        let hhalf = (vhalf.tan() * aspecto_seguro).atan();
        let h = if vhalf < hhalf { vhalf } else { hhalf };
        camara.distancia = r / h.sin();
    }

    // Planos de corte (crucial para Vulkan Z=[0,1])
    let near_ = camara.distancia - r;
    camara.znear = if near_ > 0.01 { near_ * 0.5 } else { 0.01 };
    camara.zfar = camara.distancia + r * 2.0;

    camara
        .validar()
        .map_err(|e| ErroEnquadramento::ValorInvalido(e))?;

    Ok(())
}

// ============================================================================
// 5. TESTES
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_parsear_enquadrar_completo() {
        let codigo = r#"enquadrar_camara("cam_principal", alvo="mesa", margem=1.2)"#;
        match parsear_comando_3d(codigo).unwrap() {
            Comando3D::EnquadrarCamara {
                nome_camara,
                alvo,
                margem,
            } => {
                assert_eq!(nome_camara, "cam_principal");
                assert_eq!(alvo, "mesa");
                assert_eq!(margem, 1.2);
            }
            _ => panic!("comando errado"),
        }
    }

    #[test]
    fn test_parsear_enquadrar_margem_padrao() {
        let codigo = r#"enquadrar_camara("cam_heroi", alvo="hero")"#;
        match parsear_comando_3d(codigo).unwrap() {
            Comando3D::EnquadrarCamara { margem, .. } => {
                assert_eq!(margem, 1.0);
            }
            _ => panic!("comando errado"),
        }
    }

    #[test]
    fn test_parsear_mover_sol() {
        let codigo = r#"mover_sol("sol_tarde", x=0.8, y=0.4, z=0.5)"#;
        match parsear_comando_3d(codigo).unwrap() {
            Comando3D::MoverSol {
                nome_sol,
                x,
                y,
                z,
            } => {
                assert_eq!(nome_sol, "sol_tarde");
                assert_eq!(x, 0.8);
                assert_eq!(y, 0.4);
                assert_eq!(z, 0.5);
            }
            _ => panic!("comando errado"),
        }
    }

    #[test]
    fn test_enquadramento_matematico() {
        let mut camara = CamaraPreset::nova();
        let bmin = Vetor3D::novo(-1.0, -1.0, -1.0);
        let bmax = Vetor3D::novo(1.0, 1.0, 1.0);

        aplicar_enquadramento(&mut camara, &bmin, &bmax, 1.777, 1.2).unwrap();

        assert_eq!(camara.alvo, Vetor3D::zero());
        assert!(camara.distancia > 0.0);
        assert!(camara.znear > 0.0);
        assert!(camara.zfar > camara.znear);
    }

    #[test]
    fn test_mover_sol_normaliza_direcao() {
        let mut camaras = HashMap::new();
        camaras.insert("sol_tarde".to_string(), CamaraPreset::nova());

        let modelos = HashMap::new();
        let comando = Comando3D::MoverSol {
            nome_sol: "sol_tarde".to_string(),
            x: 2.0,
            y: 0.0,
            z: 0.0,
        };

        executar_enquadramento(&comando, &mut camaras, &modelos, 1.777).unwrap();

        let sol = &camaras["sol_tarde"];
        // Deve ter normalizado para (1, 0, 0)
        assert!((sol.alvo.x - 1.0).abs() < 1e-5);
        assert!(sol.alvo.y.abs() < 1e-5);
        assert!(sol.alvo.z.abs() < 1e-5);
    }
}