//! Script3DElements3D: quem pode existir na cena 3D.
//!
//! Espelho do `WolfStormElements2D.rs`: lá são Button, Main, Head;
//! aqui são os sujeitos da cena — personagem, objeto, câmera, luz.
//! O sujeito aponta para o Filebox, onde modelo e animação moram.

#[path = "Script3DAttributes3D.rs"]
pub mod attributes;

use attributes::Core3D;

/// Namespace tipado dos eventos associados ao caminho `subject.on.eventName`.
///
/// A lista é aberta: novos eventos podem ser registrados sem criar um
/// campo Rust fixo para cada evento. O parser/tradutor resolve os blocos
/// de comportamento correspondentes na árvore da cena.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StructOnEvents {
    /// Nomes dos eventos declarados para este sujeito.
    pub events: Vec<String>,
}

impl StructOnEvents {
    /// Registra um evento se ele ainda não estiver presente.
    pub fn register(&mut self, event_name: impl Into<String>) {
        let event_name = event_name.into();
        if !self.events.iter().any(|event| event == &event_name) {
            self.events.push(event_name);
        }
    }

    /// Verifica se o sujeito declara este evento.
    pub fn contains(&self, event_name: &str) -> bool {
        self.events.iter().any(|event| event == event_name)
    }
}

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
    /// Event namespace exposed in FoxHat as `alice.on.collision`.
    pub on: StructOnEvents,
    pub visible: bool,
}

#[cfg(test)]
mod tests {
    use super::StructOnEvents;

    #[test]
    fn on_events_are_open_and_deduplicated() {
        let mut on = StructOnEvents::default();
        on.register("collision");
        on.register("animationEnd");
        on.register("collision");

        assert!(on.contains("collision"));
        assert!(on.contains("animationEnd"));
        assert!(!on.contains("interact"));
        assert_eq!(on.events, vec!["collision", "animationEnd"]);
    }
}
