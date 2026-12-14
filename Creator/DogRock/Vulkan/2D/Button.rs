//! Preset Vulkan 2D do Button.
//! Botão.
//!
//! Gera o pedaço de FrontEnd_Vulkan.txt deste elemento a partir dos atributos dele.
//! Índice, camada e pai são acrescentados pelo WolfTranslate, na ordem do WolfTree.

use super::comum;
use crate::elements::Button;

const PADROES: comum::Padroes = comum::Padroes {
    largura_vw: Some(8.0),
    altura_vh: Some(5.0),
    raio_vw: Some(0.5),
    fonte_vh: Some(2.0),
    fundo: Some(comum::AZUL),
    texto: Some(comum::BRANCO),
    alinhamento: Some("center"),
    ..comum::SEM_PADROES
};

/// Gera o pedaço de .txt Vulkan deste elemento
pub fn gerar(e: &Button) -> String {
    comum::escrever_base("button", &e.core, &PADROES)
}
