//! Script3DTree3D: a árvore tipada da cena FoxHat.
//!
//! Espelho do `WolfStormTree2D.rs`: aqui moram os tipos que o parser
//! monta — Scene, Layer, TimeBlock e Command. O parser lê, a árvore
//! guarda, o LynxLogic traduz.

/// One parsed FoxHat scene: layers in declaration order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    pub layers: Vec<Layer>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub number: u32,
    pub times: Vec<TimeBlock>,
    /// Eventos declarados do personagem: `alice.on("collide") { ... }`.
    pub events: Vec<EventBlock>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventBlock {
    pub subject: String,
    /// `collide`, `animation_end`, `arrive`, `zone_enter`, `zone_exit`...
    pub event: String,
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeBlock {
    /// When the commands happen, in seconds from the scene start.
    pub at_seconds: f64,
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub subject: String,
    pub name: String,
    pub arguments: Vec<Argument>,
    /// Unit written after the closing parenthesis, e.g. `m` in
    /// `alice.movex(0.5)m`.
    pub unit: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Argument {
    Text(String),
    Number(f64),
    Ident(String),
}

impl Scene {
    pub fn command_count(&self) -> usize {
        self.layers
            .iter()
            .flat_map(|layer| &layer.times)
            .map(|time| time.commands.len())
            .sum::<usize>()
            + self
                .layers
                .iter()
                .flat_map(|layer| &layer.events)
                .map(|event| event.commands.len())
                .sum::<usize>()
    }
}
