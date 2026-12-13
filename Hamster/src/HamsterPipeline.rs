//! Planejamento dos pipelines Vulkan usados pelo conteúdo renderizável.
//!
//! Este módulo fica fora de HamsterLayers: layers organizam os elementos; este módulo
//! seleciona quais famílias de pipeline o modo e o conteúdo realmente precisam.
//! Ainda não cria objetos Vulkan. HamsterWindow/HamsterVulkan consumirão este plano
//! quando os pipelines gráficos estiverem conectados ao runtime.

use super::hamster_layers::{
    is_valid, LayerMode, LayerState, LAYER_1D, LAYER_3D_MAX, LAYER_2D_MAX, LAYER_2D_MIN,
    LAYER_MAX,
};
use super::hamster_types::{Element, Tag};

/// Famílias de pipelines gráficas. Clear não é pipeline: é a operação mínima do frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum PipelineKind {
    Shape2D,
    Text,
    Texture2D,
    Mesh3D,
}

const PIPELINES: [PipelineKind; 4] = [
    PipelineKind::Shape2D,
    PipelineKind::Text,
    PipelineKind::Texture2D,
    PipelineKind::Mesh3D,
];

/// Densidade de UI oferecida ao programa. Não escolhe layers nem substitui pipelines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiTier {
    Minimal,
    Standard2D,
    Scene3D,
    FullEditor,
}

/// Perfil derivado do modo de operação para montar uma UI adequada ao programa.
/// O Build deverá gravar/escolher esse modo no pacote; em modos leves, recursos avançados
/// ficam indisponíveis e não são inicializados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationProfile {
    pub mode: LayerMode,
    pub layer_range: (u32, u32),
    pub ui_tier: UiTier,
    pub allow_2d: bool,
    pub allow_3d: bool,
    pub allow_timeline: bool,
    pub allow_docking: bool,
}

impl OperationProfile {
    pub fn from_layers(layers: &LayerState) -> Self {
        let (allow_2d, allow_3d, ui_tier, allow_timeline, allow_docking) = match layers.mode {
            LayerMode::TwoD => (true, false, UiTier::Standard2D, false, true),
            LayerMode::ThreeD => (false, true, UiTier::Scene3D, false, false),
            LayerMode::ThreeDMax => (true, true, UiTier::FullEditor, true, true),
            LayerMode::OneD | LayerMode::NineL => {
                (true, false, UiTier::Minimal, false, false)
            }
            LayerMode::Custom => {
                let has_3d = layers.min <= LAYER_3D_MAX as u32;
                let has_2d = layers.max >= LAYER_2D_MIN as u32;
                let tier = if layers.min >= LAYER_1D as u32 {
                    UiTier::Minimal
                } else if has_2d && has_3d {
                    UiTier::FullEditor
                } else if has_3d {
                    UiTier::Scene3D
                } else {
                    UiTier::Standard2D
                };
                (has_2d, has_3d, tier, has_2d && has_3d, has_2d && has_3d)
            }
        };
        Self {
            mode: layers.mode,
            layer_range: (layers.min, layers.max.min(LAYER_MAX as u32)),
            ui_tier,
            allow_2d,
            allow_3d,
            allow_timeline,
            allow_docking,
        }
    }
}

/// Tipos de desenho que um item pode exigir. Um botão, por exemplo, pode exigir forma e texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderRequirements {
    pub shape_2d: bool,
    pub text: bool,
    pub texture_2d: bool,
    pub mesh_3d: bool,
}

/// Contrato de conteúdo renderizável, independente da organização em layers.
/// Tipos de aplicação (imagem, frame de vídeo, objeto 3D ou componente de UI) podem implementar
/// este trait e declarar suas necessidades sem criar ou reservar uma layer por pipeline.
pub trait Renderable {
    fn layer_index(&self) -> i32;
    fn render_requirements(&self) -> RenderRequirements;
}

impl Renderable for Element {
    fn layer_index(&self) -> i32 {
        self.layer
    }

    fn render_requirements(&self) -> RenderRequirements {
        let text = !self.label.is_empty();
        let is_text_only = matches!(self.tag, Tag::Text | Tag::Message);
        let is_non_visual_container = matches!(self.tag, Tag::Layer | Tag::Children);
        let is_3d_viewport = self.tag == Tag::Body3d;
        let has_mesh = is_3d_viewport && self.gltf.0.is_some();
        let format = self.asset_format.trim().to_ascii_lowercase();
        let texture_2d = !is_3d_viewport
            && matches!(format.as_str(), "png" | "jpg" | "jpeg" | "webp" | "image2d" | "video_frame");

        RenderRequirements {
            shape_2d: !is_text_only && !is_non_visual_container && !is_3d_viewport,
            text,
            texture_2d,
            mesh_3d: has_mesh,
        }
    }
}

/// Plano enxuto do frame: sempre limpa a imagem e ativa só pipelines demandados
/// por conteúdo visível dentro da faixa de layers selecionada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderPlan {
    pub clear_frame: bool,
    pub profile: OperationProfile,
    enabled: [bool; 4],
}

impl RenderPlan {
    pub fn from_scene<T: Renderable>(layers: &LayerState, items: &[T]) -> Self {
        let profile = OperationProfile::from_layers(layers);
        let mut plan = Self { clear_frame: true, profile, enabled: [false; 4] };

        for item in items {
            let layer = item.layer_index();
            if !is_valid(layer) || !layers.is_drawn(layer) {
                continue;
            }

            let needs = item.render_requirements();
            if profile.allow_2d
                && ((LAYER_2D_MIN..=LAYER_2D_MAX).contains(&layer) || layer > LAYER_2D_MAX)
            {
                plan.enable(PipelineKind::Shape2D, needs.shape_2d);
                plan.enable(PipelineKind::Text, needs.text);
                plan.enable(PipelineKind::Texture2D, needs.texture_2d);
            }
            if profile.allow_3d && layer <= LAYER_3D_MAX && layers.needs_3d() {
                plan.enable(PipelineKind::Mesh3D, needs.mesh_3d);
            }
        }

        plan
    }

    fn enable(&mut self, kind: PipelineKind, requested: bool) {
        if requested {
            self.enabled[kind as usize] = true;
        }
    }

    pub fn is_enabled(&self, kind: PipelineKind) -> bool {
        self.enabled[kind as usize]
    }

    pub fn active_pipelines(&self) -> impl Iterator<Item = PipelineKind> + '_ {
        PIPELINES.into_iter().filter(|kind| self.is_enabled(*kind))
    }

    /// Recursos de 3D só são necessários quando existe malha ativa, não apenas porque
    /// o modo permite 3D.
    pub fn needs_3d_resources(&self) -> bool {
        self.is_enabled(PipelineKind::Mesh3D)
    }
}
