//! Conexão UFBX: importador de modelos FBX para o Hamster.
//! Projeto externo em Rust: ufbx/ufbx-rust, as bindings oficiais do ufbx
//! (crate `ufbx`). O Build baixa para a pasta abaixo (opção 14) e
//! compila com cargo build (opção 13).

pub const NOME: &str = "UFBX";
pub const PASTA: &str = "Creator/UFBX";
pub const PAPEL: &str = "importador de modelos FBX (ufbx-rust)";
pub const ESTADO: &str = "projeto externo Rust; o Build baixa e compila";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["Hamster"];

/// Pasta que o Build pede para criar (relativa à raiz do projeto)
pub const DESTINO: &str = "Creator/UFBX/ufbx-rust";
/// Endereços tentados em ordem
pub const REPOSITORIOS: &[&str] = &["https://github.com/ufbx/ufbx-rust.git"];

/// Ferramenta de download que o Build entrega: (pasta de destino, endereços) -> mensagem.
pub type Baixador = fn(&std::path::Path, &[&str]) -> Result<String, String>;

/// Cria a pasta e baixa o repositório, usando a ferramenta que o Build entrega.
pub fn baixar(root: &std::path::Path, baixador: Baixador) -> Result<String, String> {
    baixador(&root.join(DESTINO), REPOSITORIOS)
}


/// Manifest do projeto baixado (relativo à raiz).
pub const MANIFEST: &str = "Creator/UFBX/ufbx-rust/Cargo.toml";

/// `cargo build --release` do projeto baixado. Quem chama é o Build.rs
/// (opção 13). Se o projeto ainda não foi baixado (opção 14), pula sem erro.
pub fn cargo_build_release(root: &std::path::Path) -> Result<String, String> {
    let manifest = root.join(MANIFEST);
    if !manifest.is_file() {
        return Ok(format!("ainda não baixado, pulando ({MANIFEST})"));
    }
    let saida = std::process::Command::new("cargo")
        .current_dir(root)
        .arg("build")
        .arg("--release")
        .arg("--manifest-path")
        .arg(&manifest)
        .output()
        .map_err(|e| format!("não consegui iniciar o Cargo: {e}"))?;
    if saida.status.success() {
        Ok(format!("cargo build --release concluído ({MANIFEST})"))
    } else {
        Err(String::from_utf8_lossy(&saida.stderr).into_owned())
    }
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
