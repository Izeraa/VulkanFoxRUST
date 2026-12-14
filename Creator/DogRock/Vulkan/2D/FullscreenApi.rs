//! Preset Vulkan 2D do FullscreenApi.
//! Emite a operação de tela cheia solicitada pelo WolfStorm.

use super::comum;
use crate::elements::FullscreenApi;

const PADROES: comum::Padroes = comum::SEM_PADROES;

/// Gera o pedaço de FrontEnd_Vulkan.txt deste elemento.
pub fn gerar(e: &FullscreenApi) -> String {
    let mut txt = comum::escrever_base("fullscreenapi", &e.core, &PADROES);
    comum::kv_texto(&mut txt, "fullscreenapi_target", &e.target);
    comum::kv(
        &mut txt,
        "fullscreenapi_operation",
        format!("{:?}", e.operation).to_lowercase(),
    );
    txt
}
