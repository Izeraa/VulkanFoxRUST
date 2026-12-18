//! ScriptVariables: Variables, módulo importante da lógica JavaScript
//! (somente campos, sem lógica).
//!
//! Regras:
//! - A DSL é declarativa: a struct só declara a peça.
//! - Só o tradutor (LynxLogic) diz o que ela é e como funciona.
//! - Só o básico de curso: `let` e `const`, palavra cheia e legível.

// ============================================================================
// < Variável >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum VariableKind {
    Let,
    Const,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Variable {
    pub kind: Option<VariableKind>,
    pub name: String,
    pub value: Option<String>,
}
