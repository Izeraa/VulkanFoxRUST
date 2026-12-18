//! Script3DAttributes3D: os grupos de propriedades do 3D.
//!
//! Espelho do `WolfStormAttributes2D.rs`: no 2D os grupos são
//! `core.htmlatt`, `core.styleatt`, `core.inputatt`; no 3D são
//! `core.transformatt` e `core.animationatt`. Propriedade agrupada
//! dentro do bloco, igual ao WolfStorm.

/// `core.transformatt { .x = 0m, .y = 0m, .z = 0m }`
#[derive(Debug, Clone, PartialEq)]
pub struct TransformAttributes {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw_deg: f64,
    pub pitch_deg: f64,
    pub roll_deg: f64,
    pub scale: f64,
}

impl Default for TransformAttributes {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, yaw_deg: 0.0, pitch_deg: 0.0, roll_deg: 0.0, scale: 1.0 }
    }
}

/// `core.animationatt { .clip = "idle", .loop = true, .speed = 1 }`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationAttributes {
    pub clip: String,
    pub looping: bool,
    pub speed: f64,
}

/// The grouped core every 3D element carries, like WolfStorm's Core.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Core3D {
    pub transform: TransformAttributes,
    pub animation: AnimationAttributes,
}
