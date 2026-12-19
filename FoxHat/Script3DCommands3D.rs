//! Script3DCommands3D: catálogo organizado dos comandos FoxHat.
//!
//! O catálogo descreve os comandos conhecidos sem limitar a linguagem a
//! esta lista. O parser continua preservando comandos desconhecidos;
//! LynxLogic poderá consultar este módulo para descobrir a categoria e
//! o significado conhecido de cada comando.

use super::command_parameters::{ParameterDefinition, ParameterKind};

/// Grupo funcional de um comando conhecido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandCategory {
    Movement,
    Animation,
    Action,
    Visibility,
    Camera,
}

/// Definição estática de um comando do Script3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDefinition {
    pub name: &'static str,
    pub category: CommandCategory,
    pub description: &'static str,
    /// None significa que a assinatura ainda não foi especificada.
    pub parameters: Option<&'static [ParameterDefinition]>,
}

/// Assinatura documentada por exemplos existentes: animation("idle").
const ANIMATION_PARAMETERS: &[ParameterDefinition] = &[ParameterDefinition {
    name: "clip",
    kind: ParameterKind::Text,
    required: true,
}];

/// Assinatura documentada pelo exemplo alice.movex(0.5)m.
const MOVEX_PARAMETERS: &[ParameterDefinition] = &[ParameterDefinition {
    name: "distance",
    kind: ParameterKind::Number,
    required: true,
}];

/// Catálogo inicial: preserva os nomes e a capitalização já usados no parser.
pub const COMMANDS: &[CommandDefinition] = &[
    CommandDefinition {
        name: "movex",
        category: CommandCategory::Movement,
        description: "Move o sujeito no eixo X.",
        parameters: Some(MOVEX_PARAMETERS),
    },
    CommandDefinition {
        name: "movey",
        category: CommandCategory::Movement,
        description: "Move o sujeito no eixo Y.",
        parameters: None,
    },
    CommandDefinition {
        name: "movez",
        category: CommandCategory::Movement,
        description: "Move o sujeito no eixo Z.",
        parameters: None,
    },
    CommandDefinition {
        name: "moveTo",
        category: CommandCategory::Movement,
        description: "Move o sujeito até uma posição.",
        parameters: None,
    },
    CommandDefinition {
        name: "walkTo",
        category: CommandCategory::Movement,
        description: "Move o sujeito caminhando até um destino.",
        parameters: None,
    },
    CommandDefinition {
        name: "animation",
        category: CommandCategory::Animation,
        description: "Seleciona ou inicia uma animação.",
        parameters: Some(ANIMATION_PARAMETERS),
    },
    CommandDefinition {
        name: "play",
        category: CommandCategory::Animation,
        description: "Reproduz um recurso ou animação.",
        parameters: None,
    },
    CommandDefinition {
        name: "idle",
        category: CommandCategory::Animation,
        description: "Coloca o sujeito em estado ocioso.",
        parameters: None,
    },
    CommandDefinition {
        name: "run",
        category: CommandCategory::Action,
        description: "Executa uma ação de corrida.",
        parameters: None,
    },
    CommandDefinition {
        name: "jump",
        category: CommandCategory::Action,
        description: "Executa uma ação de salto.",
        parameters: None,
    },
    CommandDefinition {
        name: "turn",
        category: CommandCategory::Action,
        description: "Gira o sujeito.",
        parameters: None,
    },
    CommandDefinition {
        name: "show",
        category: CommandCategory::Visibility,
        description: "Torna o sujeito visível.",
        parameters: None,
    },
    CommandDefinition {
        name: "hide",
        category: CommandCategory::Visibility,
        description: "Oculta o sujeito.",
        parameters: None,
    },
    CommandDefinition {
        name: "zoom",
        category: CommandCategory::Camera,
        description: "Altera o zoom da câmera.",
        parameters: None,
    },
];

/// Procura um comando pelo nome exato, respeitando maiúsculas e minúsculas.
pub fn find_command(name: &str) -> Option<&'static CommandDefinition> {
    COMMANDS.iter().find(|command| command.name == name)
}

/// Informa se o catálogo conhece o comando.
pub fn is_known_command(name: &str) -> bool {
    find_command(name).is_some()
}

#[cfg(test)]
mod tests {
    use super::{find_command, is_known_command, CommandCategory, ParameterKind, COMMANDS};

    #[test]
    fn catalog_preserves_all_existing_parser_commands() {
        let expected = [
            "animation", "play", "movex", "movey", "movez", "moveTo", "walkTo", "turn",
            "run", "jump", "idle", "show", "hide", "zoom",
        ];

        assert_eq!(COMMANDS.len(), expected.len());
        for name in expected {
            assert!(is_known_command(name), "missing command: {name}");
        }
    }

    #[test]
    fn commands_have_the_expected_categories() {
        assert_eq!(
            find_command("movex").unwrap().category,
            CommandCategory::Movement
        );
        assert_eq!(
            find_command("animation").unwrap().category,
            CommandCategory::Animation
        );
        assert_eq!(
            find_command("hide").unwrap().category,
            CommandCategory::Visibility
        );
        assert_eq!(
            find_command("zoom").unwrap().category,
            CommandCategory::Camera
        );
    }

    #[test]
    fn documented_parameters_are_typed_and_unknown_signatures_stay_unspecified() {
        let clip = &find_command("animation").unwrap().parameters.unwrap()[0];
        assert_eq!(clip.name, "clip");
        assert_eq!(clip.kind, ParameterKind::Text);
        assert!(clip.required);

        let distance = &find_command("movex").unwrap().parameters.unwrap()[0];
        assert_eq!(distance.name, "distance");
        assert_eq!(distance.kind, ParameterKind::Number);

        assert!(find_command("moveTo").unwrap().parameters.is_none());
    }

    #[test]
    fn unknown_commands_remain_outside_the_catalog() {
        assert!(!is_known_command("fly"));
        assert!(find_command("MoveTo").is_none());
    }
}
