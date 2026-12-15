//! Conexão WolfStorm: entrega a árvore e os atributos DSL ao DogRock e AnubisStage.

/// Nome desta conexão
pub const NOME: &str = "WolfStorm";
pub const PASTA: &str = "WolfStorm";
pub const PAPEL: &str = "DSL frontend: declara elementos, atributos, hierarquia e medidas (vw/vh)";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["DogRock", "AnubisStage"];

#[path = "WolfStormTree2D.rs"]
pub mod tree;

/// Este arquivo é do WolfStorm? (a forma `Tipo nome() {`)
pub fn reconhece(fonte: &str) -> bool {
    tree::reconhece(fonte)
}

/// Lê a sintaxe WolfStorm DSL recebida como texto. Devolve a árvore em lista plana neutra
/// (`tree::No`, só tipos da std) e os avisos da leitura. Quem entrega isso a quem
/// traduz é o Build: o WolfStorm não conhece o DogRock.
pub fn ler(fonte: &str) -> Result<(Vec<tree::No>, Vec<String>), String> {
    let arvore = tree::ler(fonte)?;
    Ok((arvore.achatar(), arvore.avisos))
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
