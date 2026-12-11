//! Conexão Libraries: entrega ao Build os recursos internos compartilhados,
//! como backend, fontes e dados do projeto.

/// Nome desta conexão
pub const NOME: &str = "Libraries";
pub const PASTA: &str = "Libraries";
pub const PAPEL: &str = "recursos internos compartilhados: backend, fontes e dados";
pub const OFERECE: &[(&str, &str)] = &[("Backend", ""), ("Fonts", ""), ("data", "")];
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
