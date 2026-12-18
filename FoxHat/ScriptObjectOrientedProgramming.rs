//! ScriptObjectOrientedProgramming: Object-Oriented Programming,
//! módulo importante da lógica JavaScript (somente campos, sem lógica).
//!
//! Regras:
//! - A DSL é declarativa: a struct só declara a peça.
//! - A struct se aproxima do backend dizer "isso é um elemento";
//!   só o tradutor (LynxLogic) diz o que ela é e como funciona.

// ============================================================================
// < Classe >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ClassField {
    pub name: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Class {
    pub name: String,
    pub fields: Vec<ClassField>,
    pub methods: Vec<String>,
}
