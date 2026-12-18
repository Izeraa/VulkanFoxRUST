//! ScriptObjectOrientedProgramming: Object-Oriented Programming,
//! modulo importante da logica JavaScript.
//!
//! `class` do autor vira struct + `impl` no Rust: a mesma sintaxe
//! de structs com blocos do WolfStorm e do FoxHat. O ponto ja
//! navega a struct, igual em JavaScript, C e Rust.

#[derive(Debug, Clone, PartialEq)]
pub struct ClassField {
    pub name: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Class {
    pub name: String,
    pub fields: Vec<ClassField>,
    pub methods: Vec<String>,
}

impl Class {
    pub fn javascript_keyword(&self) -> &'static str {
        "class"
    }

    /// Em Rust: `struct Nome { ... }` + `impl Nome { ... }`.
    pub fn rust_shape(&self) -> &'static str {
        "struct + impl"
    }
}
