//! Conexão FoxHat: entrega a árvore da fase (DSL de texto) ao LynxLogic.

/// Nome desta conexão
pub const NOME: &str = "FoxHat";
pub const PASTA: &str = "FoxHat";
pub const PAPEL: &str = "DSL 3D: lê arquivos .fox (texto), monta a árvore da fase, valida e regrava";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["LynxLogic"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
