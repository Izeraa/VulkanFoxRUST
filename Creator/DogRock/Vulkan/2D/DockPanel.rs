//! Preset Vulkan 2D do DockPanel.
//! Painel encaixável e arrastável.
//!
//! Gera o pedaço de FrontEnd_Vulkan.txt deste elemento a partir dos atributos dele.
//! Índice, camada e pai são acrescentados pelo WolfTranslate, na ordem do WolfTree.

use super::comum;
use crate::elements::DockPanel;

const PADROES: comum::Padroes = comum::SEM_PADROES;

/// Gera o pedaço de .txt Vulkan deste elemento
pub fn gerar(e: &DockPanel) -> String {
    let mut txt = comum::escrever_base("dockpanel", &e.core, &PADROES);
    txt.push_str(&comum::extra_dock(&e.dock));
    txt
}
