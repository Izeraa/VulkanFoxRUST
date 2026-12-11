use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderPreset {
    Button,
    Text,
    Image,
}

impl ShaderPreset {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShaderPreset::Button => "button",
            ShaderPreset::Text => "text",
            ShaderPreset::Image => "image",
        }
    }

    pub fn all() -> Vec<ShaderPreset> {
        vec![
            ShaderPreset::Button,
            ShaderPreset::Text,
            ShaderPreset::Image,
        ]
    }
}

pub struct PresetRegistry {
    presets: HashMap<ShaderPreset, (String, String)>,
}

impl PresetRegistry {
    pub fn new() -> Self {
        let mut presets = HashMap::new();

        presets.insert(ShaderPreset::Button, (
            include_str!("../../shaders/presets/button.vert.glsl").into(),
            include_str!("../../shaders/presets/button.frag.glsl").into(),
        ));

        presets.insert(ShaderPreset::Text, (
            include_str!("../../shaders/base/vertex.glsl").into(),
            include_str!("../../shaders/presets/text.frag.glsl").into(),
        ));

        presets.insert(ShaderPreset::Image, (
            include_str!("../../shaders/base/vertex.glsl").into(),
            include_str!("../../shaders/presets/image.frag.glsl").into(),
        ));

        Self { presets }
    }

    pub fn get_sources(&self, preset: ShaderPreset) -> Option<(&str, &str)> {
        self.presets.get(&preset).map(|(v, f)| (v.as_str(), f.as_str()))
    }

    pub fn list(&self) -> Vec<ShaderPreset> {
        ShaderPreset::all()
    }
}

impl Default for PresetRegistry {
    fn default() -> Self {
        Self::new()
    }
}
