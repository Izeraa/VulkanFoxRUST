//! Gera um PNG da cena 3D sem abrir janela (verificação headless).
//!
//! Uso, na raiz do projeto:
//!   cargo run --manifest-path Hamster/Cargo.toml --bin preview-cena -- \
//!       Libraries/data/models/cubo.gltf Output/preview-cena.png
//!
//! O primeiro argumento é o modelo; o segundo, o PNG de saída. Sem argumentos,
//! usa o cubo de exemplo e grava Output/preview-cena.png.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use hamster_engine::hamster_assets;
use hamster_engine::hamster_layers::{LayerMode, LayerState};
use hamster_engine::hamster_parse;
use hamster_engine::hamster_raster;
use hamster_engine::hamster_types::UiState;

const LARGURA: u32 = 960;
const ALTURA: u32 = 640;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let modelo = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("Libraries/data/models/cubo.gltf"));
    let saida = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("Output/preview-cena.png"));

    let raiz = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let modelo_rel = caminho_relativo(&raiz, &modelo);

    let frontend = format!(
        "[ELEMENT_0]\ntag=viewport\nid=cena\nasset_file={}\nasset_format=\n\
         width=100vw\nheight=100vh\nbg_rgba=0.02,0.03,0.05,1\n",
        modelo_rel
    );
    let parsed = hamster_parse::parse_frontend(&frontend);
    let mut elementos = parsed.elements;
    for aviso in &parsed.warnings {
        eprintln!("[preview] warning: {aviso}");
    }
    for aviso in hamster_assets::carregar_cenas(&mut elementos, &raiz) {
        eprintln!("[preview] warning: {aviso}");
    }

    let mut ui = UiState::default();
    ui.responsive_enabled = true;
    let camadas = LayerState::new(LayerMode::TwoD);
    let (min, max, _) = camadas.apply_ui();
    ui.active_layer_min = min;
    ui.active_layer_max = max;
    hamster_engine::hamster_layout::layout(&mut elementos, &mut ui, LARGURA, ALTURA);

    let pixels = hamster_raster::render_rgba(
        &elementos,
        &ui,
        &camadas,
        LARGURA,
        ALTURA,
        [0.02, 0.03, 0.05, 1.0],
    );

    if let Some(pai) = saida.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    match hamster_engine::hamster_png::write_rgba(&saida, LARGURA, ALTURA, &pixels, 0) {
        Ok(()) => {
            println!("[preview] {} → {}", modelo.display(), saida.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("[preview] não consegui gravar {}: {e}", saida.display());
            ExitCode::FAILURE
        }
    }
}

/// Deixa o caminho do modelo relativo à raiz (o runtime resolve asset_file a partir dela).
fn caminho_relativo(raiz: &Path, modelo: &Path) -> String {
    if modelo.is_absolute() {
        if let Ok(rel) = modelo.strip_prefix(raiz) {
            return rel.to_string_lossy().replace('\\', "/");
        }
        return modelo.to_string_lossy().replace('\\', "/");
    }
    modelo.to_string_lossy().replace('\\', "/")
}
