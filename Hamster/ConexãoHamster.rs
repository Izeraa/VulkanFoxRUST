//! Conexão Hamster: informa ao Build quais fontes e módulos formam a engine/runtime.

/// Nome desta conexão
pub const NOME: &str = "Hamster";
pub const PASTA: &str = "Hamster";
pub const PAPEL: &str = "entregar as fontes da engine ao compilador e receber os artefatos de frontend/backend";
pub const MANIFEST: &str = "Hamster/Cargo.toml";
pub const FONTES_RUST: &[&str] = &[
    "src/lib.rs",
    "src/cargohamster.rs",
    "src/HamsterAssets.rs",
    "src/HamsterRaster.rs",
    "src/HamsterVulkan3D.rs",
    "src/HamsterCamera3D.rs",
    "src/HamsterBackendRuntime.rs",
    "src/HamsterClock.rs",
    "src/HamsterFont.rs",
    "src/HamsterGltf.rs",
    "src/HamsterInput.rs",
    "src/HamsterLayers.rs",
    "src/HamsterLayout.rs",
    "src/HamsterParse.rs",
    "src/HamsterPaths.rs",
    "src/HamsterPipeline.rs",
    "src/HamsterPng.rs",
    "src/HamsterPresets3D.rs",
    "src/HamsterRender.rs",
    "src/HamsterTypes.rs",
    "src/HamsterWindow.rs",
];
/// Auxiliares de build integrados à conexão.
pub const UTILITARIOS_COMPILACAO: &[&str] = &[
    "SyntaxHamster.rs",
    "SyntaxWayland.rs",
];
#[path = "SyntaxHamster.rs"]
pub mod syntax_hamster;
#[path = "SyntaxWayland.rs"]
pub mod syntax_wayland;
pub const RECEBE_DE: &[&str] = &["DogRock", "AnubisStage", "GLSL", "GLTF", "UFBX", "Blender"];
pub const ENTREGA_PARA: &[&str] = &["Build"];

/// `cargo build --release` do crate desta conexão (a engine Hamster e o `squirrel`).
/// Quem chama é o Build.rs (opção 13). Devolve uma frase em caso de sucesso,
/// ou o fim da saída de erro do Cargo.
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
