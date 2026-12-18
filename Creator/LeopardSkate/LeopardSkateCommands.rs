//! LeopardSkateCommands: o catálogo de comandos do FoxHat.
//!
//! Quem traduz (LynxLogic) e quem executa (HareBackend, Hamster)
//! leem o mesmo catálogo: `alice.animation("walk")` significa a
//! mesma coisa nos três blocos.

pub struct CommandSpec {
    pub name: &'static str,
    pub meaning: &'static str,
    pub unit: Option<&'static str>,
}

pub const COMMANDS: &[CommandSpec] = &[
    CommandSpec { name: "animation", meaning: "change the subject animation clip", unit: None },
    CommandSpec { name: "play", meaning: "play a clip or sound", unit: None },
    CommandSpec { name: "movex", meaning: "move the subject on x", unit: Some("m") },
    CommandSpec { name: "movey", meaning: "move the subject on y", unit: Some("m") },
    CommandSpec { name: "movez", meaning: "move the subject on z", unit: Some("m") },
    CommandSpec { name: "moveTo", meaning: "move the subject to a point", unit: None },
    CommandSpec { name: "walkTo", meaning: "walk the subject to a point", unit: None },
    CommandSpec { name: "turn", meaning: "turn the subject", unit: Some("deg") },
    CommandSpec { name: "run", meaning: "run animation and movement", unit: None },
    CommandSpec { name: "jump", meaning: "jump animation and movement", unit: None },
    CommandSpec { name: "idle", meaning: "idle animation", unit: None },
    CommandSpec { name: "show", meaning: "make the subject visible", unit: None },
    CommandSpec { name: "hide", meaning: "make the subject invisible", unit: None },
    CommandSpec { name: "zoom", meaning: "camera zoom", unit: None },
];

pub fn command_spec(name: &str) -> Option<&'static CommandSpec> {
    COMMANDS.iter().find(|spec| spec.name == name)
}
