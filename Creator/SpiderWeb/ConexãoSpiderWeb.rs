//! Conexão SpiderWeb: gerador do backend Rust de cada fase (SpiderWeb.rs e .bin).

#[path = "SpiderWeb.rs"]
pub mod generator;

/// Nome desta conexão
pub const NOME: &str = "SpiderWeb";
pub const PASTA: &str = "Creator/SpiderWeb";
pub const PAPEL: &str = "Gerador: escreve o SpiderWeb.rs de cada fase (dados e lógica) para o orquestrador carregar";
pub const RECEBE_DE: &[&str] = &["LynxLogic"];
pub const ENTREGA_PARA: &[&str] = &[];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
