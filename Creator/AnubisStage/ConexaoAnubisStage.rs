// ConexaoAnubisStage — the AnubisStage telephone to the Build.
// Connections are Rust: Rust talks to the terminal.
pub const NAME: &str = "AnubisStage";
pub const OFFERS: &[&str] = &["respond"];
pub fn ping() -> &'static str { "pong" }
