//! cargohamster: mapa único dos arquivos-fonte que o Cargo compila.
//!
//! O `lib.rs` apenas carrega este módulo. Cada arquivo `.rs` da engine é
//! declarado aqui (com `#[path]`, porque os nomes dos arquivos são PascalCase).
//! Para adicionar um módulo novo: crie o `.rs` em `src/`, declare-o abaixo
//! e acrescente o nome em `FONTES`.

#[path = "HamsterAssets.rs"]
pub mod hamster_assets;
#[path = "HamsterBackendRuntime.rs"]
pub mod hamster_backend_runtime;
#[path = "HamsterCamera3D.rs"]
pub mod hamster_camera_3d;
#[path = "HamsterClock.rs"]
pub mod hamster_clock;
#[path = "HamsterFont.rs"]
pub mod hamster_font;
#[path = "HamsterGltf.rs"]
pub mod hamster_gltf;
#[path = "HamsterInput.rs"]
pub mod hamster_input;
#[path = "HamsterLayers.rs"]
pub mod hamster_layers;
#[path = "HamsterLayout.rs"]
pub mod hamster_layout;
#[path = "HamsterParse.rs"]
pub mod hamster_parse;
#[path = "HamsterPaths.rs"]
pub mod hamster_paths;
#[path = "HamsterPipeline.rs"]
pub mod hamster_pipeline;
#[path = "HamsterPng.rs"]
pub mod hamster_png;
#[path = "HamsterPresets3D.rs"]
pub mod hamster_presets_3d;
#[path = "HamsterRaster.rs"]
pub mod hamster_raster;
#[path = "HamsterRender.rs"]
pub mod hamster_render;
#[path = "HamsterTypes.rs"]
pub mod hamster_types;
#[path = "HamsterVulkan3D.rs"]
pub mod hamster_vulkan_3d;
#[path = "HamsterWindow.rs"]
pub mod hamster_window;

/// Manifest e alvos gerados pelo Cargo.
pub const MANIFEST: &str = "Hamster/Cargo.toml";
pub const BIBLIOTECA: &str = "hamster_engine";
pub const BINARIOS: &[&str] = &["squirrel", "preview-cena"];

/// Arquivos em `src/` que formam a biblioteca (o que gera o `target`).
pub const FONTES: &[&str] = &[
    "lib.rs",
    "cargohamster.rs",
    "HamsterAssets.rs",
    "HamsterBackendRuntime.rs",
    "HamsterCamera3D.rs",
    "HamsterClock.rs",
    "HamsterFont.rs",
    "HamsterGltf.rs",
    "HamsterInput.rs",
    "HamsterLayers.rs",
    "HamsterLayout.rs",
    "HamsterParse.rs",
    "HamsterPaths.rs",
    "HamsterPipeline.rs",
    "HamsterPng.rs",
    "HamsterPresets3D.rs",
    "HamsterRaster.rs",
    "HamsterRender.rs",
    "HamsterTypes.rs",
    "HamsterVulkan3D.rs",
    "HamsterWindow.rs",
];
