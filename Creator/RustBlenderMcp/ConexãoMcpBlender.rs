//! Conexão McpBlender: o servidor MCP do Blender escrito em Rust
//! (https://github.com/EL4CTEO/rust-blender-mcp). O Build baixa o projeto para a pasta abaixo.

/// Nome desta conexão
pub const NOME: &str = "McpBlender";
pub const PASTA: &str = "Creator/RustBlenderMcp";
pub const PAPEL: &str = "MCP do Blender em Rust: deixa uma IA controlar o Blender";
pub const ESTADO: &str = "o Build baixa o projeto externo; ainda não é compilado nem usado pelo Hamster";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &[];

/// Pasta que o Build pede para criar (relativa à raiz do projeto)
pub const DESTINO: &str = "Creator/RustBlenderMcp/rust-blender-mcp";
/// Endereços tentados em ordem
pub const REPOSITORIOS: &[&str] = &["https://github.com/EL4CTEO/rust-blender-mcp.git"];

/// Cria a pasta e baixa o repositório. Chamada pelo Build.rs.
pub fn baixar(root: &std::path::Path) -> Result<String, String> {
    crate::baixar::baixar_repositorio(&root.join(DESTINO), REPOSITORIOS)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
