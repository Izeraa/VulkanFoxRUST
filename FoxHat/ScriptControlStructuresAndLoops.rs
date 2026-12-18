//! ScriptControlStructuresAndLoops: Control Structures and Loops,
//! modulo importante da logica JavaScript.
//!
//! `if`/`else`, `for` e `while` do basico de curso, iguais em
//! JavaScript, C e Rust. Pode ter `if` dentro do bloco
//! `getElementByIdD("id") { ... }`.

#[derive(Debug, Clone, PartialEq)]
pub enum ControlKind {
    If,
    Else,
    For,
    While,
}

impl ControlKind {
    pub fn javascript(&self) -> &'static str {
        match self {
            ControlKind::If => "if",
            ControlKind::Else => "else",
            ControlKind::For => "for",
            ControlKind::While => "while",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ControlStructure {
    pub kind: ControlKind,
    pub condition: String,
    pub body: Vec<String>,
}
