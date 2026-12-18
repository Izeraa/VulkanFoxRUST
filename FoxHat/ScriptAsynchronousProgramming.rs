//! ScriptAsynchronousProgramming: Asynchronous Programming,
//! modulo importante da logica JavaScript.
//!
//! `async`/`await` do basico: esperar sem travar a tela, a UI
//! nunca para. A traducao para o Rust e o runtime ainda nao
//! existem; aqui fica a struct e a palavra do autor.

#[derive(Debug, Clone, PartialEq)]
pub struct AsyncFunction {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<String>,
}

impl AsyncFunction {
    pub fn javascript_keywords(&self) -> &'static str {
        "async function / await"
    }

    pub fn rust_keywords(&self) -> &'static str {
        "async fn / .await"
    }
}
