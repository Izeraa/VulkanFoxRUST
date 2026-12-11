//! Conexão GLTF: informa ao Build o backend Rust/Cargo de importação de arquivos glTF.

/// Nome desta conexão
pub const NOME: &str = "GLTF";
pub const PASTA: &str = "Creator/GLTF";
pub const PAPEL: &str = "backend de importação de arquivos glTF";
pub const ESTADO: &str = "incompleto";
pub const MANIFEST: &str = "Creator/GLTF/Cargo.toml";
pub const FONTES: &str = "Creator/GLTF/src";
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
