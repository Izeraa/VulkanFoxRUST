//! 🔍 Validador de SPIR-V — módulo SEPARADO e OPCIONAL
//!
//! Este arquivo é autocontido: só depende de `thiserror`. Pode ser movido para
//! outro lugar e devolvido depois sem mexer no compilador.
//!
//! PONTOS DE LIGAÇÃO (procure por `[VALIDADOR]` no projeto):
//!   • src/lib.rs   → `pub mod validator;`, `pub use validator::...` e o método
//!                    `WolfStormGLSL::validate_spirv`
//!   • src/main.rs  → o bloco que chama `WolfStormGLSL::validate_spirv`
//! Para REMOVER: apague esses pontos (o resto compila sem ele).
//! Para DEVOLVER: coloque este arquivo em src/ e restaure os pontos acima.

use thiserror::Error;

/// Magic number que abre todo módulo SPIR-V.
pub const SPIRV_MAGIC: u32 = 0x0723_0203;

/// O cabeçalho SPIR-V tem 5 palavras (magic, versão, gerador, bound, schema).
pub const SPIRV_HEADER_WORDS: usize = 5;

#[derive(Error, Debug)]
pub enum SpirvValidationError {
    #[error("SPIR-V vazio")]
    Empty,
    #[error("SPIR-V curto demais ({0} palavras; o cabeçalho tem 5)")]
    TooShort(usize),
    #[error("Magic number do SPIR-V inválido: 0x{0:08X}")]
    BadMagic(u32),
}

/// Valida o cabeçalho de um array SPIR-V (checagem leve, não valida instruções).
pub fn validate_spirv(spirv: &[u32]) -> Result<(), SpirvValidationError> {
    if spirv.is_empty() {
        return Err(SpirvValidationError::Empty);
    }
    if spirv.len() < SPIRV_HEADER_WORDS {
        return Err(SpirvValidationError::TooShort(spirv.len()));
    }
    if spirv[0] != SPIRV_MAGIC {
        return Err(SpirvValidationError::BadMagic(spirv[0]));
    }
    Ok(())
}
