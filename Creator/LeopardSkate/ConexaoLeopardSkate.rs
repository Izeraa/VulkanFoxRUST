//! Conexão LeopardSkate: o telefone do LeopardSkate com o Build.rs.
//!
//! LeopardSkate é a biblioteca de especificações do FoxHat e o backend
//! da família: ela sabe o que as três lógicas do FoxHat significam —
//! `script` (JS básico traduzido para Rust), `script3D` (cena 3D) e
//! `rustscript` (Rust direto) — com o catálogo de comandos, a API do
//! subject, tipos, unidades e eventos. O LynxLogic traduz apontando
//! para esta biblioteca, e o HareBackend consome as mesmas
//! especificações ao trabalhar direto com o FoxHat.

/// Nome desta conexão
pub const NOME: &str = "LeopardSkate";
pub const PASTA: &str = "Creator/LeopardSkate";
pub const PAPEL: &str = "Biblioteca de especificações e backend do FoxHat: catálogo de comandos, API do subject, tipos, unidades e eventos das três lógicas (script, script3D, rustscript)";
pub const ESTADO: &str = "biblioteca documentada e registrada no Build; implementação ainda não existe";
pub const RECEBE_DE: &[&str] = &["FoxHat", "LynxLogic"];
pub const ENTREGA_PARA: &[&str] = &["SpiderWeb", "HareBackend"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
