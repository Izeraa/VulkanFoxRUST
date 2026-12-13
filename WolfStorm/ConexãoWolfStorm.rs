//! Conexão WolfStorm: entrega a árvore e os atributos DSL ao DogRock e AnubisStage.

/// Nome desta conexão
pub const NOME: &str = "WolfStorm";
pub const PASTA: &str = "WolfStorm";
pub const PAPEL: &str = "DSL frontend: declara elementos, atributos, hierarquia e medidas (vw/vh)";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["DogRock", "AnubisStage"];

#[path = "WolfStormTree2D.rs"]
pub mod tree;

/// Este arquivo é do WolfStorm? (hoje: tudo que não for FoxHat)
pub fn reconhece(fonte: &str) -> bool {
    !crate::conexao_foxhat::reconhece(fonte)
}

/// Lê a sintaxe WolfStorm (arquivo .js) e devolve a árvore.
pub fn ler(fonte: &str) -> Result<tree::Arvore, String> {
    tree::ler(fonte)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
