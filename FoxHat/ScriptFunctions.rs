//! ScriptFunctions: Functions, modulo importante da logica JavaScript.
//!
//! O autor escreve `function`, palavra cheia e legivel; o LynxLogic
//! traduz para `fn` no Rust por baixo.

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<String>,
}

impl Function {
    pub fn javascript_keyword(&self) -> &'static str {
        "function"
    }

    pub fn rust_keyword(&self) -> &'static str {
        "fn"
    }
}
