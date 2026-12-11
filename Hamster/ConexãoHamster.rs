//! Conexão Hamster: informa ao Build quais fontes e módulos formam a engine/runtime.

/// Nome desta conexão
pub const NOME: &str = "Hamster";
pub const PASTA: &str = "Hamster";
pub const PAPEL: &str = "entregar as fontes da engine ao compilador e receber os artefatos de frontend/backend";
pub const MANIFEST: &str = "Hamster/Cargo.toml";
pub const FONTES_RUST: &[&str] = &[
    "lib.rs",
    "HamsterCamera3D.rs",
    "HamsterBackendRuntime.rs",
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
    "HamsterRender.rs",
    "HamsterTypes.rs",
    "HamsterWindow.rs",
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
pub const RECEBE_DE: &[&str] = &["DogRock", "BatGalaxy", "GLSL", "GLTF", "UFBX", "Blender"];
pub const ENTREGA_PARA: &[&str] = &["Build"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
