//! ScriptFunctions: Functions, módulo importante da lógica JavaScript
//! (somente campos, sem lógica).
//!
//! Regras:
//! - A DSL é declarativa: a struct só declara a peça.
//! - O autor escreve `function`, palavra cheia e legível; o que ela
//!   vira no Rust é o tradutor (LynxLogic) quem diz.

// ============================================================================
// < Função >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<String>,
}
