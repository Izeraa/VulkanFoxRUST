//! ScriptOperators: Operators, módulo importante da lógica JavaScript
//! (somente campos, sem lógica).
//!
//! Regras:
//! - A DSL é declarativa: aqui só ficam os símbolos declarados.
//! - O que cada operador vira no Rust é o tradutor (LynxLogic) quem diz,
//!   apontando para as especificações do LeopardSkate.

// ============================================================================
// < Operadores declarados >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Operator {
    pub symbol: &'static str,
}

pub const OPERATORS: &[Operator] = &[
    Operator { symbol: "+" },
    Operator { symbol: "-" },
    Operator { symbol: "*" },
    Operator { symbol: "/" },
    Operator { symbol: "%" },
    Operator { symbol: "=" },
    Operator { symbol: "===" },
    Operator { symbol: "!==" },
    Operator { symbol: "<" },
    Operator { symbol: ">" },
    Operator { symbol: "<=" },
    Operator { symbol: ">=" },
    Operator { symbol: "&&" },
    Operator { symbol: "||" },
    Operator { symbol: "!" },
    Operator { symbol: "++" },
    Operator { symbol: "--" },
];
