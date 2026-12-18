//! ScriptAsynchronousProgramming: Asynchronous Programming,
//! módulo importante da lógica JavaScript (somente campos, sem lógica).
//!
//! Regras:
//! - A DSL é declarativa: a struct só declara a peça.
//! - Esperar sem travar a tela é funcionamento; quem diz como é o
//!   tradutor (LynxLogic) e o backend, não esta struct.

// ============================================================================
// < Função assíncrona >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AsyncFunction {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<String>,
}
