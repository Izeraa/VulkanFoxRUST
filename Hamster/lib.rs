//! Raiz da biblioteca Rust da engine Hamster.
//! O runtime Wayland/Vulkan inicial agora oferece abertura de janela e apresentação da cor de fundo.

#[path = "HamsterCamera3D.rs"]
pub mod hamster_camera_3d;
#[path = "HamsterAssets.rs"]
pub mod hamster_assets;
#[path = "HamsterVulkan3D.rs"]
pub mod hamster_vulkan_3d;
#[path = "HamsterBackendRuntime.rs"]
pub mod hamster_backend_runtime;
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
#[path = "HamsterRender.rs"]
pub mod hamster_render;
#[path = "HamsterRaster.rs"]
pub mod hamster_raster;
#[path = "HamsterTypes.rs"]
pub mod hamster_types;

#[path = "HamsterWindow.rs"]
pub mod hamster_window;
