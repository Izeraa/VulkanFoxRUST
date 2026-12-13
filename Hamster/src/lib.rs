//! Raiz da biblioteca Rust da engine Hamster.
//! Os módulos ficam declarados em `cargohamster.rs`; aqui só são reexportados,
//! então `hamster_engine::hamster_window` etc. continuam funcionando.

#[path = "cargohamster.rs"]
pub mod cargohamster;
pub use cargohamster::*;
