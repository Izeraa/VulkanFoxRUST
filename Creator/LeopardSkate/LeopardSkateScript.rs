//! LeopardSkateScript: as funções básicas de JS da lógica JavaScript.
//!
//! A lógica JavaScript terá um nome diferente de `script` (ainda não
//! decidido). A intenção não é traduzir tudo de JS: só o básico,
//! tipo o básico de um curso de programação, muito compatível com C
//! e com palavras cheias e legíveis (`function`, não `fn`). O
//! LynxLogic traduz literalmente o básico para Rust. Esta é a lista
//! honesta do que a tradução conhece; fora dela, avisa em vez de fingir.
//!
//! Peça importante: `getElementByIdD` com bloco, melhoria sobre o JS.
//! O nome muda só um pouco (D a mais) para o `getElementById` comum
//! ficar livre: se no futuro alguém quiser traduzir JS diretamente,
//! pega o funcionamento comum do JS sem colidir com a nossa forma.
//! Tudo no WolfStorm tem id, feito para isso. Dentro do bloco a
//! pessoa está dentro do elemento, com os grupos `core.htmlatt`,
//! `core.styleatt` e `core.scriptatt`, e pode ter `if` dentro:
//!
//! ```text
//! getElementByIdD("btn_jogar") {
//!     if (save_exists) {
//!         core.htmlatt { .text = "Continuar" }
//!     } else {
//!         core.htmlatt { .text = "Novo jogo" }
//!     }
//!     core.scriptatt { .onclick = "screen:2" }
//! }
//! ```

/// Módulos marcados como importantes (2026-12-18), de onze propostos.
pub const JS_MODULES_IMPORTANT: &[&str] = &[
    "Variables",
    "Operators",
    "Control Structures and Loops",
    "Functions",
    "Object-Oriented Programming",
    "Asynchronous Programming",
];

/// Módulos fora por enquanto; não traduzir tudo de JS.
pub const JS_MODULES_OUT: &[&str] = &[
    "Data Structures",
    "Data Manipulation",
    "Communication and Networking",
    "Advanced Features",
    "Modules",
];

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
    JsSpec {
        javascript: "getElementByIdD(\"id\") { ... }",
        rust: "element struct by id, block = inside the element",
    },
];
