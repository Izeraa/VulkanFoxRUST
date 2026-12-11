//! Conexão Blender: informa ao Build sobre a importação de arquivos `.blend`.
//!
//! O crate `wolfstorm_blender` não lê o formato binário do Blender: ele chama
//! o Blender em modo headless (`blender -b`) para exportar um GLB em cache e
//! entrega esse GLB ao importador glTF já existente. Sem Blender instalado, o
//! runtime devolve um erro claro sugerindo exportar glTF/GLB ou FBX.

/// Nome desta conexão
pub const NOME: &str = "Blender";
pub const PASTA: &str = "Creator/Blender";
pub const PAPEL: &str = "converte .blend em GLB via Blender headless e entrega ao importador glTF";
pub const ESTADO: &str = "funcional";
pub const MANIFEST: &str = "Creator/Blender/Cargo.toml";
pub const FONTES: &str = "Creator/Blender/src";
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
