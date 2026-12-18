//! LeopardSkateScript3D: as especificações do bloco `script3d`.
//!
//! O script3d é a forma criada no FoxHat — layer, Time,
//! `alice.movex(0.5)m`. Ele conhece os objetos do Filebox e as
//! estruturas do SpiderWeb, inclusive a pasta `assets` do pós-build.

/// Where a subject lives before the build: Filebox organization.
pub const FILEBOX_ROOT: &str = "Filebox";

/// Post-build folders SpiderWeb generates for a phase.
pub const WORLDS_FOLDER: &str = "worlds";
pub const ASSETS_FOLDER: &str = "assets";

pub struct Script3DSpec {
    pub name: &'static str,
    pub meaning: &'static str,
}

pub const SCRIPT3D_SPECS: &[Script3DSpec] = &[
    Script3DSpec { name: "layer", meaning: "scene layer (3D 1-150, 3DMAX 1-200)" },
    Script3DSpec { name: "Time", meaning: "when commands happen, mm:ss" },
    Script3DSpec { name: "subject.command", meaning: "subject from Filebox plus command" },
    Script3DSpec { name: "assets", meaning: "post-build meshes, bitmaps and animations" },
    Script3DSpec { name: "worlds", meaning: "post-build worlds, phases and scenarios" },
];
