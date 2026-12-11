//! Preset Vulkan 2D do Fullscreen.
//! Emite o alvo e o estado desejado de tela cheia.

use super::comum;
use crate::elements::Fullscreen;

const PADROES: comum::Padroes = comum::SEM_PADROES;

/// Gera o pedaço de FrontEnd_Vulkan.txt deste elemento.
pub fn gerar(e: &Fullscreen) -> String {
    let mut txt = comum::escrever_base("fullscreen", &e.core, &PADROES);
    comum::kv_texto(&mut txt, "fullscreen_target", &e.target);
    comum::kv(&mut txt, "fullscreen_enabled", e.enabled);
    txt
}
