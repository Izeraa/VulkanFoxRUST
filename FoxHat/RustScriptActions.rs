//! RustScriptActions: as ações do WolfStorm que o Rust direto pede
//! (somente campos, sem lógica).
//!
//! Regras:
//! - Só as funções que precisamos do WolfStorm: mudar de screen,
//!   fechar a janela, hambúrgueres, menu de baixo e camada.
//! - A struct só declara a ação; quem responde é o backend
//!   (AnubisStage no visual, Hare entregando os ids).

// ============================================================================
// < Ação declarada >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// `screen:<n>` — Screen 1 é configuração por padrão.
    Screen(u32),
    /// `window:close`
    WindowClose,
    /// `toggle_sidebar` — hambúrguer da esquerda.
    ToggleSidebar,
    /// `toggle_sidebar_right` — hambúrguer da direita.
    ToggleSidebarRight,
    /// `toggle_menu_baixo` — menu estilo Xubuntu/Windows antigo.
    ToggleBottomMenu,
    /// `layer:<name>` — mostrar ou esconder uma camada.
    Layer(String),
}
