//! Conexão FoxHat: reserva a futura DSL de backend para games e outros usos.

/// Nome desta conexão
pub const NOME: &str = "FoxHat";
pub const PASTA: &str = "FoxHat";
pub const PAPEL: &str = "futura DSL de backend para games e outros usos";
pub const ESTADO: &str = "planejado";
pub const ENTREGA_PARA: &[&str] = &["Build", "BatGalaxy", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
