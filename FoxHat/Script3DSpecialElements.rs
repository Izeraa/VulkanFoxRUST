//! Script3DSpecialElements: sujeitos especiais da cena.
//!
//! Espelho do `WolfStormSpecialElements.rs`: peças que não são
//! personagem nem objeto comum — spawn, zona, colisor, gatilho.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialElement3D {
    Spawn,
    Zone,
    Collider,
    Trigger,
    Checkpoint,
}

impl SpecialElement3D {
    pub fn name(self) -> &'static str {
        match self {
            SpecialElement3D::Spawn => "Spawn",
            SpecialElement3D::Zone => "Zone",
            SpecialElement3D::Collider => "Collider",
            SpecialElement3D::Trigger => "Trigger",
            SpecialElement3D::Checkpoint => "Checkpoint",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Spawn" => Some(SpecialElement3D::Spawn),
            "Zone" => Some(SpecialElement3D::Zone),
            "Collider" => Some(SpecialElement3D::Collider),
            "Trigger" => Some(SpecialElement3D::Trigger),
            "Checkpoint" => Some(SpecialElement3D::Checkpoint),
            _ => None,
        }
    }
}
