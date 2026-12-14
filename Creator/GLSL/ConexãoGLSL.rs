//! Conexão GLSL: registra a origem, o cache SPIR-V e o destino de cada shader.
//! O Build reutiliza o SPIR-V existente; quando faltar, executa o compilador deste crate.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Nome desta conexão
pub const NOME: &str = "GLSL";
pub const PASTA: &str = "Creator/GLSL";
pub const PAPEL: &str = "compilar shaders GLSL para SPIR-V e entregar os artefatos ao frontend Vulkan";
pub const MANIFEST: &str = "Creator/GLSL/Cargo.toml";
pub const FONTES: &str = "Creator/GLSL/shaders";
pub const SAIDA: &str = "Creator/GLSL/output";
pub const ENTREGA_PARA: &[&str] = &["Build", "DogRock", "Hamster"];

#[derive(Debug, Clone, Copy)]
pub struct ShaderArtifact {
    /// Fonte GLSL relativa à pasta Creator/GLSL.
    pub source: &'static str,
    /// SPIR-V compilado relativo à pasta Creator/GLSL.
    pub compiled: &'static str,
    /// Caminho no diretório shaders/ do frontend empacotado.
    pub packaged: &'static str,
}

/// Catálogo do que o runtime procura e dos presets mantidos pelo compilador GLSL.
pub const SHADERS: &[ShaderArtifact] = &[
    ShaderArtifact { source: "shaders/base/vertex.glsl", compiled: "output/presets/text.vert.spv", packaged: "ghost.vert.spv" },
    ShaderArtifact { source: "shaders/presets/button.frag.glsl", compiled: "output/presets/button.frag.spv", packaged: "ghost.frag.spv" },
    ShaderArtifact { source: "shaders/presets/text.frag.glsl", compiled: "output/presets/text.frag.spv", packaged: "ghost.textfrag.spv" },
    ShaderArtifact { source: "shaders/presets/button.vert.glsl", compiled: "output/presets/button.vert.spv", packaged: "presets/button.vert.spv" },
    ShaderArtifact { source: "shaders/presets/button.frag.glsl", compiled: "output/presets/button.frag.spv", packaged: "presets/button.frag.spv" },
    ShaderArtifact { source: "shaders/base/vertex.glsl", compiled: "output/presets/text.vert.spv", packaged: "presets/text.vert.spv" },
    ShaderArtifact { source: "shaders/presets/text.frag.glsl", compiled: "output/presets/text.frag.spv", packaged: "presets/text.frag.spv" },
    ShaderArtifact { source: "shaders/base/vertex.glsl", compiled: "output/presets/image.vert.spv", packaged: "presets/image.vert.spv" },
    ShaderArtifact { source: "shaders/presets/image.frag.glsl", compiled: "output/presets/image.frag.spv", packaged: "presets/image.frag.spv" },
    ShaderArtifact { source: "shaders/3d/mesh3d.vert", compiled: "mesh3d.vert.spv", packaged: "mesh3d.vert.spv" },
    ShaderArtifact { source: "shaders/3d/unlit.frag", compiled: "unlit.frag.spv", packaged: "unlit.frag.spv" },
];

const PRESET_OUTPUTS: &[&str] = &[
    "output/presets/button.vert.spv",
    "output/presets/button.frag.spv",
    "output/presets/text.vert.spv",
    "output/presets/text.frag.spv",
    "output/presets/image.vert.spv",
    "output/presets/image.frag.spv",
];

/// Garante os artefatos registrados. Presets são compilados pelo modo padrão do crate;
/// shaders 3D usam seu modo de arquivo. Retorna erro recuperável para o Build logar e seguir.
pub fn ensure_compiled(root: &Path) -> Result<Vec<PathBuf>, String> {
    let crate_dir = root.join(PASTA);
    let manifest = crate_dir.join("Cargo.toml");
    if !manifest.is_file() {
        return Err(format!("manifest GLSL ausente: {}", manifest.display()));
    }

    let mut generated = Vec::new();
    if PRESET_OUTPUTS.iter().any(|p| !crate_dir.join(p).is_file()) {
        run_compiler(&crate_dir, &manifest, None)?;
        generated.push(crate_dir.join("output/presets"));
    }

    for (source, output) in [
        ("shaders/3d/mesh3d.vert", "mesh3d.vert.spv"),
        ("shaders/3d/unlit.frag", "unlit.frag.spv"),
    ] {
        let fonte = crate_dir.join(source);
        let saida = crate_dir.join(output);
        let desatualizado = match (fs::metadata(&fonte), fs::metadata(&saida)) {
            (Ok(f), Ok(s)) => match (f.modified(), s.modified()) {
                (Ok(fm), Ok(sm)) => fm > sm,
                _ => !saida.is_file(),
            },
            (Ok(_), Err(_)) => true,
            _ => false,
        };
        if desatualizado {
            if !fonte.is_file() {
                return Err(format!("fonte GLSL ausente: {}", fonte.display()));
            }
            run_compiler(&crate_dir, &manifest, Some((source, output)))?;
            generated.push(saida);
        }
    }

    let faltando: Vec<_> = SHADERS
        .iter()
        .filter(|shader| !crate_dir.join(shader.compiled).is_file())
        .map(|shader| shader.compiled)
        .collect();
    if !faltando.is_empty() {
        return Err(format!("SPIR-V não gerado: {}", faltando.join(", ")));
    }
    Ok(generated)
}

fn run_compiler(crate_dir: &Path, manifest: &Path, file_mode: Option<(&str, &str)>) -> Result<(), String> {
    let mut command = Command::new("cargo");
    command.current_dir(crate_dir).arg("run").arg("--manifest-path").arg(manifest);
    if let Some((source, output)) = file_mode {
        command.arg("--").arg(source).arg(output);
    }
    let result = command.output().map_err(|e| format!("não consegui iniciar o compilador GLSL: {e}"))?;
    if !result.status.success() {
        return Err(format!("compilador GLSL falhou:\n{}", String::from_utf8_lossy(&result.stderr)));
    }
    Ok(())
}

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
