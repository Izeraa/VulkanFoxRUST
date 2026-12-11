//! Compilador da biblioteca Rust da engine Hamster.
//! Portado do SyntaxHamster antigo: agora compila `Hamster/Cargo.toml` em vez da engine C.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MANIFEST: &str = "Hamster/Cargo.toml";
pub const LOCAL_ARTIFACT: &str = "Hamster/target/release/libhamster_engine.rlib";

pub const ENGINE_SOURCES: &[&str] = &[
    "Hamster/lib.rs",
    "Hamster/HamsterCamera3D.rs",
    "Hamster/HamsterBackendRuntime.rs",
    "Hamster/HamsterClock.rs",
    "Hamster/HamsterFont.rs",
    "Hamster/HamsterGltf.rs",
    "Hamster/HamsterInput.rs",
    "Hamster/HamsterLayers.rs",
    "Hamster/HamsterLayout.rs",
    "Hamster/HamsterParse.rs",
    "Hamster/HamsterPaths.rs",
    "Hamster/HamsterPipeline.rs",
    "Hamster/HamsterPng.rs",
    "Hamster/HamsterPresets3D.rs",
    "Hamster/HamsterRender.rs",
    "Hamster/HamsterTypes.rs",
    "Hamster/HamsterWindow.rs",
];

#[derive(Debug, Clone)]
pub struct CompileResult {
    pub artifact: PathBuf,
    pub bytes: u64,
    pub sources_compiled: Vec<PathBuf>,
}

/// Compila os módulos Rust atuais como biblioteca e copia o `.rlib` ao destino pedido.
/// O binário `squirrel` usa os módulos atuais de janela Wayland e renderização Vulkan.
pub fn compile_engine(root: &Path, destination: &Path) -> Result<CompileResult, String> {
    let manifest = root.join(MANIFEST);
    if !manifest.is_file() {
        return Err(format!("manifest da engine não encontrado: {}", manifest.display()));
    }

    let output = Command::new("cargo")
        .args(["build", "--release", "--manifest-path"])
        .arg(&manifest)
        .current_dir(root)
        .output()
        .map_err(|e| format!("não consegui executar cargo: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo build da Hamster falhou:\n{}", stderr));
    }

    let artifact = root.join(LOCAL_ARTIFACT);
    if !artifact.is_file() {
        return Err(format!("Cargo terminou sem gerar {}", artifact.display()));
    }

    let destination = if destination.is_absolute() {
        destination.to_path_buf()
    } else {
        root.join(destination)
    };
    if artifact != destination {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("não consegui criar {}: {}", parent.display(), e))?;
        }
        fs::copy(&artifact, &destination)
            .map_err(|e| format!("não consegui copiar {} para {}: {}", artifact.display(), destination.display(), e))?;
    }

    let metadata = fs::metadata(&destination)
        .map_err(|e| format!("não consegui ler {}: {}", destination.display(), e))?;
    let sources_compiled = ENGINE_SOURCES
        .iter()
        .map(|s| root.join(s))
        .filter(|p| p.is_file())
        .collect();

    Ok(CompileResult {
        artifact: destination,
        bytes: metadata.len(),
        sources_compiled,
    })
}

/// Lista os arquivos-fonte conhecidos e indica quais estão presentes.
pub fn list_sources(root: &Path) -> Vec<(PathBuf, bool)> {
    ENGINE_SOURCES
        .iter()
        .map(|s| {
            let path = root.join(s);
            let present = path.is_file();
            (path, present)
        })
        .collect()
}
