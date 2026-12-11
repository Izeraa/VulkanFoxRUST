//! Conexão UFBX: informa ao Build sobre o importador FBX do runtime.
//!
//! O crate `wolfstorm_fbx` embala o ufbx (C) via bindings Rust e entrega a
//! mesma forma de cena do glTF ao Hamster. O `Creator/UFBX/data` continua
//! guardando as fixtures usadas nos testes.

/// Nome desta conexão
pub const NOME: &str = "UFBX";
pub const PASTA: &str = "Creator/UFBX";
pub const PAPEL: &str = "importador FBX (crate wolfstorm_fbx sobre ufbx)";
pub const ESTADO: &str = "funcional";
pub const MANIFEST: &str = "Creator/UFBX/Cargo.toml";
pub const FONTES: &str = "Creator/UFBX/src";
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
