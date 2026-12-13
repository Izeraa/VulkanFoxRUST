// ConexaoFoxHat — the FoxHat telephone to the Build.
// Connections are Rust: Rust talks to the terminal.
pub const NAME: &str = "FoxHat";
pub const OFFERS: &[&str] = &["declare", "translate"];
pub fn ping() -> &'static str { "pong" }
