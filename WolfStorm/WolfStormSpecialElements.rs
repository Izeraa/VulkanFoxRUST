//! Elementos especiais da DSL WolfStorm.
//!
//! Estes tipos são conectados ao enum `Element` em `WolfStormElements2D.rs`.

use super::{Core, Element};

/// Contêiner associado à API do corpo da interface.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BodyApi {
    pub core: Core,
    /// Elementos filhos associados ao corpo.
    pub children: Vec<Element>,
    /// Identificador do corpo ou da API que este elemento representa.
    pub target: String,
}

/// Declara o estado de tela cheia de um alvo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fullscreen {
    pub core: Core,
    /// ID do elemento que deve ocupar a tela inteira; vazio representa a janela.
    pub target: String,
    /// Estado desejado para a tela cheia.
    pub enabled: bool,
}

/// Operações explícitas disponíveis pela API de tela cheia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FullscreenOperation {
    #[default]
    Request,
    Exit,
    Toggle,
    Query,
}

/// Comando da API de tela cheia para um alvo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FullscreenApi {
    pub core: Core,
    /// ID do elemento alvo; vazio representa a janela.
    pub target: String,
    pub operation: FullscreenOperation,
}
