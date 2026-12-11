//! Importação de arquivos `.blend` para o VulkanFox.
//!
//! Ler o formato binário do Blender de forma nativa é frágil: o layout muda a
//! cada versão. Em vez disso, usamos o próprio Blender em modo headless para
//! exportar um GLB temporário e entregamos esse GLB ao importador glTF que já
//! sustenta textura, skinning, animação e morph targets.
//!
//! Fluxo:
//!
//! ```text
//!   personagem.blend
//!        │  (blender -b ... --python-expr "export_scene.gltf")
//!        ▼
//!   <cache>/<hash>.glb
//!        │  wolfstorm_gltf::import_scene
//!        ▼
//!   VfoxGltfScene → Hamster
//! ```
//!
//! O cache é invalidado quando o `.blend` é mais novo que o GLB. Se o Blender
//! não estiver instalado, devolvemos um erro claro sugerindo exportar glTF/FBX
//! ou definir `VFOX_BLENDER`.

use std::path::{Path, PathBuf};
use std::process::Command;

use wolfstorm_gltf::{import_scene as importar_gltf, VfoxGltfScene};

/// Importa um `.blend`, convertendo para GLB com o Blender headless.
pub fn import_scene(path: &Path) -> Result<VfoxGltfScene, String> {
    if !path.is_file() {
        return Err(format!("arquivo .blend não encontrado: {}", path.display()));
    }
    let cache = cache_path(path);
    if cache_valido(path, &cache) {
        return importar_gltf(&cache)
            .map_err(|e| format!("cache GLB inválido para {}: {e}", path.display()));
    }
    let blender = localizar_blender()?;
    exportar(&blender, path, &cache)?;
    importar_gltf(&cache)
        .map_err(|e| format!("GLB gerado pelo Blender não pôde ser lido ({}): {e}", cache.display()))
}

/// Caminho do GLB em cache para um `.blend` (fora da pasta do asset).
pub fn cache_path(blend: &Path) -> PathBuf {
    let absoluto = std::fs::canonicalize(blend).unwrap_or_else(|_| blend.to_path_buf());
    // FNV-1a de 64 bits: estável e suficiente para nomear o cache.
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in absoluto.to_string_lossy().as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    std::env::temp_dir()
        .join("vfox_blend_cache")
        .join(format!("{hash:016x}.glb"))
}

/// O cache vale quando existe e é pelo menos tão novo quanto o `.blend`.
pub fn cache_valido(blend: &Path, cache: &Path) -> bool {
    let Ok(meta_cache) = cache.metadata() else {
        return false;
    };
    let Ok(meta_blend) = blend.metadata() else {
        return false;
    };
    match (meta_cache.modified(), meta_blend.modified()) {
        (Ok(c), Ok(b)) => c >= b,
        _ => false,
    }
}

/// Localiza o executável do Blender: `VFOX_BLENDER`, `PATH` e caminhos comuns.
pub fn localizar_blender() -> Result<PathBuf, String> {
    if let Some(definido) = std::env::var_os("VFOX_BLENDER") {
        let caminho = PathBuf::from(definido);
        if executavel(&caminho) {
            return Ok(caminho);
        }
        return Err(format!(
            "VFOX_BLENDER aponta para '{}', que não é um executável",
            caminho.display()
        ));
    }
    if let Some(caminho) = procurar_no_path("blender") {
        return Ok(caminho);
    }
    for caminho in [
        "/usr/bin/blender",
        "/usr/local/bin/blender",
        "/snap/bin/blender",
        "/var/lib/flatpak/exports/bin/org.blender.Blender",
        "/opt/blender/blender",
    ] {
        let caminho = PathBuf::from(caminho);
        if executavel(&caminho) {
            return Ok(caminho);
        }
    }
    Err(
        "Blender não encontrado. Instale o Blender ou defina VFOX_BLENDER com o caminho do \
         executável; enquanto isso, exporte o modelo como glTF/GLB ou FBX."
            .to_string(),
    )
}

fn procurar_no_path(nome: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidato = dir.join(nome);
        if executavel(&candidato) {
            return Some(candidato);
        }
    }
    None
}

#[cfg(unix)]
fn executavel(caminho: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(caminho) {
        Ok(meta) => meta.is_file() && (meta.permissions().mode() & 0o111 != 0),
        Err(_) => false,
    }
}

#[cfg(not(unix))]
fn executavel(caminho: &Path) -> bool {
    caminho.is_file()
}

/// Executa `blender -b <blend> --python-expr <export>` gravando em `glb`.
fn exportar(blender: &Path, blend: &Path, glb: &Path) -> Result<(), String> {
    if let Some(pai) = glb.parent() {
        std::fs::create_dir_all(pai)
            .map_err(|e| format!("não criei o cache '{}': {e}", pai.display()))?;
    }
    // Caminho de saída via ambiente para não brigar com aspas do Python.
    let script = "import bpy,os;bpy.ops.export_scene.gltf(\
        filepath=os.environ['VFOX_BLEND_OUT'],export_format='GLB',use_selection=False,\
        export_apply=True,export_animations=True,export_skins=True,export_morph=True)";
    let saida = Command::new(blender)
        .arg("-b")
        .arg(blend)
        .arg("--python-expr")
        .arg(script)
        .env("VFOX_BLEND_OUT", glb)
        .output()
        .map_err(|e| format!("não consegui executar '{}': {e}", blender.display()))?;
    if !saida.status.success() {
        let _ = std::fs::remove_file(glb);
        let stderr = String::from_utf8_lossy(&saida.stderr);
        let resumo: String = stderr.lines().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
        return Err(format!(
            "Blender falhou ao exportar '{}' (status {:?})\n{resumo}",
            blend.display(),
            saida.status.code()
        ));
    }
    if !glb.is_file() {
        return Err(format!(
            "Blender terminou sem gerar o GLB esperado em '{}'",
            glb.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn raiz_projeto() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("Creator/Blender deve estar na raiz do projeto")
            .to_path_buf()
    }

    #[test]
    fn cache_invalida_quando_o_blend_e_mais_novo() {
        let dir = std::env::temp_dir().join(format!("vfox_cache_teste_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let blend = dir.join("a.blend");
        let cache = dir.join("a.glb");
        std::fs::write(&blend, b"blend").unwrap();
        assert!(!cache_valido(&blend, &cache));
        std::fs::write(&cache, b"glb").unwrap();
        assert!(cache_valido(&blend, &cache));
        // Torna o blend mais novo que o cache.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&blend, b"blend2").unwrap();
        assert!(!cache_valido(&blend, &cache));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn bridge_executa_o_blender_e_importa_o_glb() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("vfox_bridge_teste_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let blend = dir.join("modelo.blend");
        std::fs::write(&blend, b"conteudo ficticio").unwrap();

        // "Blender" falso: copia um glTF autocontido para o destino pedido.
        let origem = raiz_projeto().join("Libraries/data/models/cubo.gltf");
        assert!(origem.is_file(), "fixture ausente: {}", origem.display());
        let falso = dir.join("blender");
        let script = format!(
            "#!/bin/sh\ncp '{}' \"$VFOX_BLEND_OUT\"\n",
            origem.display()
        );
        std::fs::write(&falso, script).unwrap();
        std::fs::set_permissions(&falso, std::fs::Permissions::from_mode(0o755)).unwrap();

        std::env::set_var("VFOX_BLENDER", &falso);
        let cena = import_scene(&blend).expect("bridge deve importar");
        std::env::remove_var("VFOX_BLENDER");

        assert!(cena.primitive_count() >= 1);
        assert!(cena.bounds().valid != 0);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
