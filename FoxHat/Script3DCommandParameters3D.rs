//! Script3DCommandParameters3D: tipos reutilizáveis para especificar parâmetros.
//!
//! Uma assinatura ausente significa "ainda não especificada", não
//! "o comando não aceita argumentos".

/// Tipo de valor que um parâmetro espera receber.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterKind {
    Text,
    Number,
    Identifier,
    Any,
}

/// Descrição de um parâmetro posicional de comando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParameterDefinition {
    pub name: &'static str,
    pub kind: ParameterKind,
    pub required: bool,
}
