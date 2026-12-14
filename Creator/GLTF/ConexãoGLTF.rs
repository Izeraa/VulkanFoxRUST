//! Conexão GLTF: informa ao Build o backend Rust/Cargo de importação de arquivos glTF.

/// Nome desta conexão
pub const NOME: &str = "GLTF";
pub const PASTA: &str = "Creator/GLTF";
pub const PAPEL: &str = "backend de importação de arquivos glTF";
pub const ESTADO: &str = "incompleto";
pub const MANIFEST: &str = "Creator/GLTF/Cargo.toml";
pub const FONTES: &str = "Creator/GLTF/src";
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// `cargo build --release` do crate desta conexão. Quem chama é o Build.rs (opção 13).
/// Devolve uma frase em caso de sucesso, ou o fim da saída de erro do Cargo.
pub fn cargo_build_release(root: &std::path::Path) -> Result<String, String> {
    let manifest = root.join(MANIFEST);
    if !manifest.is_file() {
        return Err(format!("manifest ausente: {}", manifest.display()));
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
