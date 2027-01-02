//! Script3DLayers: layers e Time da cena.
//!
//! Espelho do `WolfStormLayers.rs`. No 3D as layers são 1-150;
//! no 3DMAX, 1-200. O `Time (mm:ss)` diz quando os comandos acontecem.

pub const LAYER_MIN_3D: u32 = 1;
pub const LAYER_MAX_3D: u32 = 150;
pub const LAYER_MIN_3DMAX: u32 = 1;
pub const LAYER_MAX_3DMAX: u32 = 200;

pub fn layer_in_3d(number: u32) -> bool {
    (LAYER_MIN_3D..=LAYER_MAX_3D).contains(&number)
}

pub fn layer_in_3dmax(number: u32) -> bool {
    (LAYER_MIN_3DMAX..=LAYER_MAX_3DMAX).contains(&number)
}
