//! ScriptVariables: Variables, modulo importante da logica JavaScript.
//!
//! So o basico de curso: `let` e `const`, palavra cheia e legivel.
//! O LynxLogic traduz para Rust por baixo; aqui fica a struct.

#[derive(Debug, Clone, PartialEq)]
pub enum VariableKind {
    Let,
    Const,
}

impl VariableKind {
    pub fn javascript(&self) -> &'static str {
        match self {
            VariableKind::Let => "let",
            VariableKind::Const => "const",
        }
    }

    /// Em Rust os dois viram `let`; `const` do autor e so leitura.
    pub fn rust(&self) -> &'static str {
        "let"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    pub kind: VariableKind,
    pub name: String,
    pub value: Option<String>,
}
