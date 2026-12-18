//! Conexão LynxLogic: recebe a árvore da FoxHat e entrega ao SpiderWeb.

#[path = "LynxLogic.rs"]
pub mod translator;

/// Nome desta conexão
pub const NOME: &str = "LynxLogic";
pub const PASTA: &str = "Creator/LynxLogic";
pub const PAPEL: &str = "Tradutor: percorre a árvore da FoxHat e chama o gerador SpiderWeb por elemento";
pub const RECEBE_DE: &[&str] = &["FoxHat"];
pub const ENTREGA_PARA: &[&str] = &["SpiderWeb"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
