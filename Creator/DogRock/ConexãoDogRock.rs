//! Conexão DogRock: ponte entre o Build.rs (maestro) e esta pasta.
//! O frontend do WolfStorm: os presets Rust geram os arquivos Vulkan e Wayland
//! que a Hamster consome no pós-build.

/// Nome desta conexão
pub const NOME: &str = "DogRock";

/// Pasta desta conexão, relativa à raiz do projeto
pub const PASTA: &str = "Creator/DogRock";
pub const PAPEL: &str = "frontend WolfStorm: traduz elementos e atributos para Vulkan/Wayland";
pub const ESTADO: &str = "traduz a árvore WolfStorm (.js) em Vulkan.txt e Wayland.txt; presets por elemento ainda parciais";
pub const PRODUZ: &[&str] = &["FrontEnd_Vulkan.txt", "FrontEnd_Wayland.txt"];
pub const RECEBE_DE: &[&str] = &["WolfStorm"];
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Arquivos que esta pasta oferece ao Build.rs copiar, se precisar.
/// Cada item é (subpasta, extensão). A subpasta é percorrida por inteiro;
/// extensão vazia ("") aceita qualquer arquivo.
pub const OFERECE: &[(&str, &str)] = &[
    ("Presets", "rs"),
];

#[path = "DogRock.rs"]
pub mod tradutor;

/// Traduz a árvore do WolfStorm em FrontEnd_Vulkan.txt e FrontEnd_Wayland.txt.
pub fn traduzir(arvore: &crate::conexao_wolfstorm::tree::Arvore) -> tradutor::Traducao {
    tradutor::traduzir(arvore)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
