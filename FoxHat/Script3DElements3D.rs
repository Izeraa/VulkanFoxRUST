//! Script3DElements3D: quem pode existir na cena 3D.
//!
//! Espelho do `WolfStormElements2D.rs`: lá são Button, Main, Head;
//! aqui são os sujeitos da cena — personagem, objeto, câmera, luz.
//! O sujeito aponta para o Filebox, onde modelo e animação moram.

#[path = "Script3DAttributes3D.rs"]
pub mod attributes;

use attributes::Core3D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element3DKind {
    Character,
    Object,
    Camera,
    Light,
    Scenery,
}

impl Element3DKind {
    pub fn name(self) -> &'static str {
        match self {
            Element3DKind::Character => "Character",
            Element3DKind::Object => "Object",
            Element3DKind::Camera => "Camera",
            Element3DKind::Light => "Light",
            Element3DKind::Scenery => "Scenery",
        }
    }
}

/// One subject of the scene, e.g. `alice` in `alice.movex(0.5)m`.
#[derive(Debug, Clone, PartialEq)]
pub struct Element3D {
    pub id: String,
    pub kind: Element3DKind,
    /// Filebox path of the subject, e.g. `Characters/Alice`.
    pub filebox_path: String,
    pub core: Core3D,
    pub visible: bool,
}
