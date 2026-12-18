//! RustScriptEvents: os eventos do WolfStorm que o Rust direto escuta
//! (somente campos, sem lógica).
//!
//! Regras:
//! - O principal é o `onclick`: o elemento declara a ação em texto e
//!   o backend liga id -> ação e responde ao clique.
//! - A struct só declara o evento; só o tradutor e o backend dizem
//!   como ele funciona.

// ============================================================================
// < Evento declarado >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Event {
    /// Id do elemento, registrado pelo Turtle e entregue pelo Hare.
    pub element_id: String,
    /// `onclick` e os próximos eventos do WolfStorm.
    pub name: String,
    /// Ação em texto, por exemplo `screen:2` ou `window:close`.
    pub action: String,
}
