//! RustScriptTree: árvore do Rust direto (somente campos, sem lógica).
//!
//! Regras:
//! - Um trabalho por arquivo: elemento, ação e evento têm a sua
//!   struct; a árvore só junta as peças declaradas.
//! - A árvore não executa nada; só o tradutor e o backend dizem o
//!   que cada peça é e como funciona.

#[path = "RustScriptElements.rs"]
pub mod elements;
#[path = "RustScriptActions.rs"]
pub mod actions;
#[path = "RustScriptEvents.rs"]
pub mod events;

// ============================================================================
// < Peça e árvore >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Element(elements::Element),
    Action(actions::Action),
    Event(events::Event),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RustScriptTree {
    pub statements: Vec<Statement>,
}
