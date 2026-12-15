//! Conexão WolfStorm: lê a sintaxe do arquivo do autor e entrega os
//! elementos ao Build. O autor escreve só WolfStorm, sem flags
//! necessárias e sem `main` do Rust.

pub const NAME: &str = "WolfStorm";
pub const FOLDER: &str = "WolfStorm";
pub const ROLE: &str = "WolfStorm DSL frontend: reads elements, attributes and hierarchy from the author file";
pub const RECEIVES_FROM: &[&str] = &[];
pub const DELIVERS_TO: &[&str] = &["DogRock", "AnubisStage"];

#[path = "WolfStormParser2D.rs"]
pub mod parser;

/// True when this source is WolfStorm (`Type name() { ... }`).
pub fn recognizes(source: &str) -> bool {
    parser::recognizes(source)
}

/// Reads WolfStorm DSL text and returns neutral nodes plus warnings.
/// Build hands the nodes to DogRock; WolfStorm does not know DogRock.
pub fn read(source: &str) -> Result<(Vec<parser::Node>, Vec<String>), String> {
    let parsed = parser::parse(source)?;
    let warnings = parsed.warnings.clone();
    Ok((parsed.flatten(), warnings))
}

pub fn ping() -> &'static str {
    "pong"
}
