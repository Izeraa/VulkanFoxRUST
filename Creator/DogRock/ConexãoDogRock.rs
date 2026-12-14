//! Conexão DogRock: ponte entre o Build.rs (maestro) e esta pasta.
//! O frontend do WolfStorm: os presets Rust geram os arquivos Vulkan e Wayland
//! que a Hamster consome no pós-build.

/// Nome desta conexão
pub const NOME: &str = "DogRock";

/// Pasta desta conexão, relativa à raiz do projeto
pub const PASTA: &str = "Creator/DogRock";
pub const PAPEL: &str = "frontend WolfStorm: traduz elementos e atributos para Vulkan/Wayland";
pub const ESTADO: &str = "traduz a árvore WolfStorm (.js) em Vulkan.txt e Wayland.txt; geradores, recursos e saídas são organizados por formato e backend";
pub const PRODUZ: &[&str] = &["FrontEnd_Vulkan.txt", "FrontEnd_Wayland.txt"];
pub const RECEBE_DE: &[&str] = &["WolfStorm"];
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Arquivos que esta pasta oferece ao Build.rs copiar, se precisar.
/// Cada item é (subpasta, extensão). A subpasta é percorrida por inteiro;
/// extensão vazia ("") aceita qualquer arquivo.
pub const OFERECE: &[(&str, &str)] = &[
    ("Generators/RS", "rs"),
    ("Generators/Resources", ""),
    ("Generators/TXT", "txt"),
];

#[path = "DogRock.rs"]
pub mod tradutor;

/// Traduz os elementos do WolfStorm (lista neutra `tradutor::No`, que o Build entrega)
/// em FrontEnd_Vulkan.txt e FrontEnd_Wayland.txt.
pub fn traduzir(nos: &[tradutor::No], avisos: &[String]) -> tradutor::Traducao {
    tradutor::traduzir(nos, avisos)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
