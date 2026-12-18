//! ScriptOperators: Operators, modulo importante da logica JavaScript.
//!
//! Operadores do basico, muito compativeis com C. `===` e `!==`
//! viram `==` e `!=` no Rust; o resto e quase 1 para 1.

#[derive(Debug, Clone, PartialEq)]
pub struct Operator {
    pub javascript: &'static str,
    pub rust: &'static str,
}

pub const OPERATORS: &[Operator] = &[
    Operator { javascript: "+", rust: "+" },
    Operator { javascript: "-", rust: "-" },
    Operator { javascript: "*", rust: "*" },
    Operator { javascript: "/", rust: "/" },
    Operator { javascript: "%", rust: "%" },
    Operator { javascript: "=", rust: "=" },
    Operator { javascript: "===", rust: "==" },
    Operator { javascript: "!==", rust: "!=" },
    Operator { javascript: "<", rust: "<" },
    Operator { javascript: ">", rust: ">" },
    Operator { javascript: "<=", rust: "<=" },
    Operator { javascript: ">=", rust: ">=" },
    Operator { javascript: "&&", rust: "&&" },
    Operator { javascript: "||", rust: "||" },
    Operator { javascript: "!", rust: "!" },
    Operator { javascript: "++", rust: "+= 1" },
    Operator { javascript: "--", rust: "-= 1" },
];

pub fn operator(javascript: &str) -> Option<&'static Operator> {
    OPERATORS.iter().find(|op| op.javascript == javascript)
}
