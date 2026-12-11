//! Conexão WolfStorm: entrega a árvore e os atributos DSL ao DogRock e BatGalaxy.

/// Nome desta conexão
pub const NOME: &str = "WolfStorm";
pub const PASTA: &str = "WolfStorm";
pub const PAPEL: &str = "DSL frontend: declara elementos, atributos, hierarquia e medidas (vw/vh)";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["DogRock", "BatGalaxy"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
