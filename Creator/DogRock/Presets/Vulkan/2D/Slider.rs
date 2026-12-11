//! Preset Vulkan 2D do Slider.
//! Controle deslizante.
//!
//! Gera o pedaço de FrontEnd_Vulkan.txt deste elemento a partir dos atributos dele.
//! Índice, camada e pai são acrescentados pelo WolfTranslate, na ordem do WolfTree.

use super::comum;
use crate::elements::Slider;

const PADROES: comum::Padroes = comum::Padroes {
    largura_vw: Some(16.0),
    altura_vh: Some(2.0),
    ..comum::SEM_PADROES
};

/// Gera o pedaço de .txt Vulkan deste elemento
pub fn gerar(e: &Slider) -> String {
    let mut txt = comum::escrever_base("slider", &e.core, &PADROES);
    txt.push_str(&comum::extra_widget(&e.widget));
    txt
}
