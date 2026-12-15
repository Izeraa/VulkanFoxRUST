//! Conexão DogRock: ponte entre o Build.rs (maestro) e esta pasta.
//! O frontend do WolfStorm: os presets Rust geram os arquivos Vulkan e Wayland
//! que a Hamster consome no pós-build.

/// Name of this connection
pub const NAME: &str = "DogRock";

/// Folder of this connection, relative to the project root
pub const FOLDER: &str = "Creator/DogRock";
pub const ROLE: &str = "WolfStorm frontend: translates elements and attributes to Vulkan/Wayland";
pub const STATE: &str = "translates the WolfStorm DSL tree into Vulkan.txt and Wayland.txt; generators, resources and outputs are organized by format and backend";
pub const PRODUCES: &[&str] = &["FrontEnd_Vulkan.txt", "FrontEnd_Wayland.txt"];
pub const RECEIVES_FROM: &[&str] = &["WolfStorm"];
pub const DELIVERS_TO: &[&str] = &["Build", "Hamster"];

/// Files this folder offers for Build.rs to copy, if needed.
/// Each item is (subfolder, extension). The subfolder is walked in full;
/// an empty extension ("") accepts any file.
pub const OFFERS: &[(&str, &str)] = &[
    ("Generators/RS", "rs"),
    ("Generators/Resources", ""),
    ("Generators/TXT", "txt"),
];

#[path = "DogRock.rs"]
pub mod translator;

/// Translates WolfStorm elements (neutral `translator::Node` list, delivered by Build)
/// into FrontEnd_Vulkan.txt and FrontEnd_Wayland.txt.
pub fn translate(nodes: &[translator::Node], warnings: &[String]) -> translator::Translation {
    translator::translate(nodes, warnings)
}

/// Answers the Build.rs ping
pub fn ping() -> &'static str {
    "pong"
}
