//! LeopardSkateRustScript: as especificações do bloco `rustscript`.
//!
//! Rust direto, mas dentro da casa: entende as coisas do VulkanFox —
//! mudar de screen, `onclick` e as ações que o AnubisStage responde.

pub struct RustScriptSpec {
    pub name: &'static str,
    pub meaning: &'static str,
}

pub const RUSTSCRIPT_SPECS: &[RustScriptSpec] = &[
    RustScriptSpec { name: "screen:<n>", meaning: "change to screen n (Screen 1 is settings)" },
    RustScriptSpec { name: "window:close", meaning: "close the window" },
    RustScriptSpec { name: "onclick", meaning: "element click action, answered by the backend" },
    RustScriptSpec { name: "toggle_sidebar", meaning: "open or close the left hamburger" },
    RustScriptSpec { name: "toggle_sidebar_right", meaning: "open or close the right hamburger" },
    RustScriptSpec { name: "toggle_menu_baixo", meaning: "open or close the bottom menu" },
    RustScriptSpec { name: "layer:<name>", meaning: "show or hide a layer" },
];
