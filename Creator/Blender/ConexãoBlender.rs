//! Conexão Blender: importador de modelos para a Hamster.
//! Nesta versão só existe o run.sh; o crate ainda não foi escrito.

pub const NOME: &str = "Blender";
pub const PASTA: &str = "Creator/Blender";
pub const PAPEL: &str = "importador de modelos Blender (plano)";
pub const ESTADO: &str = "plano: só run.sh";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["Hamster"];

/// Pasta que o Build pede para criar (relativa à raiz do projeto)
pub const DESTINO: &str = "Creator/Blender/blender";
/// Endereços tentados em ordem
pub const REPOSITORIOS: &[&str] = &["https://projects.blender.org/blender/blender.git", "https://github.com/blender/blender.git"];
/// O código do Blender é grande: o Build pergunta antes de baixar.
pub const DOWNLOAD_GRANDE: bool = true;

/// Cria a pasta e baixa o repositório. Chamada pelo Build.rs.
pub fn baixar(root: &std::path::Path) -> Result<String, String> {
    crate::baixar::baixar_repositorio(&root.join(DESTINO), REPOSITORIOS)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
