//! ScriptElements: acesso ao elemento pelo id na logica JavaScript.
//!
//! Tudo no WolfStorm tem id, feito para isso. A nossa forma e
//! `getElementByIdD("btn_jogar") { ... }` (D a mais), melhoria
//! sobre o JS: dentro do bloco a pessoa esta dentro do elemento,
//! com os grupos `core.htmlatt`, `core.styleatt` e
//! `core.scriptatt`, e pode ter `if` dentro. O `getElementById`
//! comum fica livre para traduzir JS diretamente no futuro.

#[derive(Debug, Clone, PartialEq)]
pub struct ElementGroup {
    /// `core.htmlatt`, `core.styleatt` ou `core.scriptatt`.
    pub group: String,
    pub fields: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElementBlock {
    pub id: String,
    pub groups: Vec<ElementGroup>,
    /// Linhas de logica dentro do bloco, por exemplo um `if`.
    pub logic: Vec<String>,
}

impl ElementBlock {
    pub fn javascript_name(&self) -> &'static str {
        "getElementByIdD"
    }
}
