//! LeopardSkateScript: as funções básicas de JS do bloco `script`.
//!
//! O `script` é escrito com nomes básicos de JavaScript e o
//! LynxLogic traduz literalmente o básico para Rust. Esta é a lista
//! honesta do que a tradução conhece; fora dela, avisa em vez de fingir.

pub struct JsSpec {
    pub javascript: &'static str,
    pub rust: &'static str,
}

pub const JS_BASICS: &[JsSpec] = &[
    JsSpec { javascript: "let", rust: "let" },
    JsSpec { javascript: "const", rust: "let" },
    JsSpec { javascript: "function", rust: "fn" },
    JsSpec { javascript: "if / else", rust: "if / else" },
    JsSpec { javascript: "for / while", rust: "for / while" },
    JsSpec { javascript: "===", rust: "==" },
    JsSpec { javascript: "!==", rust: "!=" },
    JsSpec { javascript: "true / false", rust: "true / false" },
    JsSpec { javascript: "console.log", rust: "println!" },
    JsSpec { javascript: "Math.abs", rust: "f64::abs" },
    JsSpec { javascript: "Math.sqrt", rust: "f64::sqrt" },
    JsSpec { javascript: "Math.min / Math.max", rust: "f64::min / f64::max" },
];
