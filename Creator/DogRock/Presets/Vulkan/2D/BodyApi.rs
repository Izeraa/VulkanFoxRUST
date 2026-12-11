//! Preset Vulkan 2D do BodyApi.
//! Emite o vínculo com o corpo/API declarado no WolfStorm.

use super::comum;
use crate::elements::BodyApi;

const PADROES: comum::Padroes = comum::SEM_PADROES;

/// Gera o pedaço de FrontEnd_Vulkan.txt deste elemento.
pub fn gerar(e: &BodyApi) -> String {
    let mut txt = comum::escrever_base("bodyapi", &e.core, &PADROES);
    comum::kv_texto(&mut txt, "bodyapi_target", &e.target);
    txt
}
