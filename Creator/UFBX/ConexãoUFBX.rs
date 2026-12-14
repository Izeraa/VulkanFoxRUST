//! Conexão UFBX: importador de modelos para a Hamster.
//! Nesta versão só existe o run.sh; o crate ainda não foi escrito.

pub const NOME: &str = "UFBX";
pub const PASTA: &str = "Creator/UFBX";
pub const PAPEL: &str = "importador de modelos UFBX (plano)";
pub const ESTADO: &str = "plano: só run.sh";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["Hamster"];

/// Pasta que o Build pede para criar (relativa à raiz do projeto)
pub const DESTINO: &str = "Creator/UFBX/UFBX";
/// Endereços tentados em ordem
pub const REPOSITORIOS: &[&str] = &["https://github.com/ufbx/ufbx.git"];

/// Ferramenta de download que o Build entrega: (pasta de destino, endereços) -> mensagem.
pub type Baixador = fn(&std::path::Path, &[&str]) -> Result<String, String>;

/// Cria a pasta e baixa o repositório, usando a ferramenta que o Build entrega.
pub fn baixar(root: &std::path::Path, baixador: Baixador) -> Result<String, String> {
    baixador(&root.join(DESTINO), REPOSITORIOS)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
