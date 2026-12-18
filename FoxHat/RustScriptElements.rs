//! RustScriptElements: o elemento do WolfStorm visto do Rust direto
//! (somente campos, sem lógica).
//!
//! Regras:
//! - O rustscript é Rust direto, mas dentro da casa: só precisa das
//!   funções do WolfStorm, nada além disso.
//! - Tudo no WolfStorm tem id. Turtle registra, Hare entrega; aqui a
//!   struct só declara qual elemento a lógica quer.
//! - Só o tradutor e o backend dizem o que ele é e como funciona.

// ============================================================================
// < Elemento pelo id >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ElementGroup {
    /// `core.htmlatt`, `core.styleatt` ou `core.scriptatt`.
    pub group: String,
    pub fields: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    pub id: String,
    pub groups: Vec<ElementGroup>,
}
