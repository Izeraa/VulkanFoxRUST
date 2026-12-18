//! ScriptElements: acesso ao elemento pelo id na lógica JavaScript
//! (somente campos, sem lógica).
//!
//! Regras:
//! - Tudo no WolfStorm tem id, feito para isso.
//! - A nossa forma é `getElementByIdD("btn_jogar") { ... }` (D a mais),
//!   melhoria sobre o JS: dentro do bloco a pessoa está dentro do
//!   elemento, com os grupos `core.htmlatt`, `core.styleatt` e
//!   `core.scriptatt`, e pode ter `if` dentro.
//! - O `getElementById` comum fica livre para traduzir JS diretamente
//!   no futuro, com o funcionamento comum.
//! - A struct só declara o elemento; só o tradutor (LynxLogic) diz o
//!   que ele é e como funciona.

// ============================================================================
// < Bloco do elemento >
// ============================================================================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ElementGroup {
    /// `core.htmlatt`, `core.styleatt` ou `core.scriptatt`.
    pub group: String,
    pub fields: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ElementBlock {
    pub id: String,
    pub groups: Vec<ElementGroup>,
    /// Linhas de lógica dentro do bloco, por exemplo um `if`.
    pub logic: Vec<String>,
}
