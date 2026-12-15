//! Elementos especiais da DSL WolfStorm.
//!
//! Estes tipos são conectados ao enum `Element` em `WolfStormElements2D.rs`.

use super::super::wolfstorm_attributes_2d::{AdaptationAttributes, BalloonAttributes};
use super::{Core, Element};

/// Contêiner associado à API do corpo da interface.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BodyAPI {
    pub core: Core,
    /// Adaptation properties for this special element.
    pub adaptation: AdaptationAttributes,
    /// Elementos filhos associados ao corpo.
    pub children: Vec<Element>,
    /// Identificador do corpo ou da API que este elemento representa.
    pub target: String,
}

/// Declara o estado de tela cheia de um alvo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fullscreen {
    pub core: Core,
    /// Adaptation properties for this special element.
    pub adaptation: AdaptationAttributes,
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
pub struct FullscreenAPI {
    pub core: Core,
    /// Adaptation properties for this special element.
    pub adaptation: AdaptationAttributes,
    /// ID do elemento alvo; vazio representa a janela.
    pub target: String,
    pub operation: FullscreenOperation,
}

/// Elemento especial de entrada: mouse. Recebe a propriedade Balloon.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mouse {
    pub core: Core,
    /// Adaptation properties for this special element.
    pub adaptation: AdaptationAttributes,
    /// Conteúdo do balão associado ao mouse.
    pub children: Vec<Element>,
    /// ID do elemento alvo; vazio representa a janela.
    pub target: String,
    /// Propriedade BalloonAdaptation deste elemento especial.
    pub balloon: BalloonAttributes,
}

/// Elemento especial de entrada: teclado. Recebe a propriedade Balloon.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Keyboard {
    pub core: Core,
    /// Adaptation properties for this special element.
    pub adaptation: AdaptationAttributes,
    /// Conteúdo do balão associado ao teclado.
    pub children: Vec<Element>,
    /// ID do elemento alvo; vazio representa a janela.
    pub target: String,
    /// Propriedade BalloonAdaptation deste elemento especial.
    pub balloon: BalloonAttributes,
}

/// Elemento especial de entrada: joystick. Recebe a propriedade Balloon.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Joystick {
    pub core: Core,
    /// Adaptation properties for this special element.
    pub adaptation: AdaptationAttributes,
    /// Conteúdo do balão associado ao joystick.
    pub children: Vec<Element>,
    /// ID do elemento alvo; vazio representa a janela.
    pub target: String,
    /// Propriedade BalloonAdaptation deste elemento especial.
    pub balloon: BalloonAttributes,
}
