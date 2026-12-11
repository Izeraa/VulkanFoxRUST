//! Conexão separada para bibliotecas externas necessárias ao projeto.

/// Nome desta conexão
pub const NOME: &str = "EternalLibraries";
pub const PASTA: &str = "Libraries/EternalLibraries";
pub const PAPEL: &str = "entregar dependências externas e seus arquivos de integração";
pub const OFERECE: &[&str] = &[
    "stb_truetype.h",
    "xdg-shell-client-protocol.h",
    "xdg-shell-protocol.c",
];
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
