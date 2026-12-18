//! ScriptControlStructuresAndLoops: Control Structures and Loops,
//! módulo importante da lógica JavaScript (somente campos, sem lógica).
//!
//! Regras:
//! - A DSL é declarativa: a struct só declara a peça.
//! - Só o tradutor (LynxLogic) diz o que ela é e como funciona.
//! - Pode ter `if` dentro do bloco `getElementByIdD("id") { ... }`.

// ============================================================================
// < Estrutura de controle >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum ControlKind {
    If,
    Else,
    For,
    While,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ControlStructure {
    pub kind: Option<ControlKind>,
    pub condition: String,
    pub body: Vec<String>,
}
