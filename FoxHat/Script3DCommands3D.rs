//! Script3DCommands3D: catálogo organizado dos comandos FoxHat.
//!
//! O catálogo descreve os comandos conhecidos sem limitar a linguagem a
//! esta lista. O parser continua preservando comandos desconhecidos;
//! LynxLogic poderá consultar este módulo para descobrir a categoria e
//! o significado conhecido de cada comando.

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
}

/// Catálogo inicial: preserva os nomes e a capitalização já usados no parser.
pub const COMMANDS: &[CommandDefinition] = &[
    CommandDefinition {
        name: "movex",
        category: CommandCategory::Movement,
        description: "Move o sujeito no eixo X.",
    },
    CommandDefinition {
        name: "movey",
        category: CommandCategory::Movement,
        description: "Move o sujeito no eixo Y.",
    },
    CommandDefinition {
        name: "movez",
        category: CommandCategory::Movement,
        description: "Move o sujeito no eixo Z.",
    },
    CommandDefinition {
        name: "moveTo",
        category: CommandCategory::Movement,
        description: "Move o sujeito até uma posição.",
    },
    CommandDefinition {
        name: "walkTo",
        category: CommandCategory::Movement,
        description: "Move o sujeito caminhando até um destino.",
    },
    CommandDefinition {
        name: "animation",
        category: CommandCategory::Animation,
        description: "Seleciona ou inicia uma animação.",
    },
    CommandDefinition {
        name: "play",
        category: CommandCategory::Animation,
        description: "Reproduz um recurso ou animação.",
    },
    CommandDefinition {
        name: "idle",
        category: CommandCategory::Animation,
        description: "Coloca o sujeito em estado ocioso.",
    },
    CommandDefinition {
        name: "run",
        category: CommandCategory::Action,
        description: "Executa uma ação de corrida.",
    },
    CommandDefinition {
        name: "jump",
        category: CommandCategory::Action,
        description: "Executa uma ação de salto.",
    },
    CommandDefinition {
        name: "turn",
        category: CommandCategory::Action,
        description: "Gira o sujeito.",
    },
    CommandDefinition {
        name: "show",
        category: CommandCategory::Visibility,
        description: "Torna o sujeito visível.",
    },
    CommandDefinition {
        name: "hide",
        category: CommandCategory::Visibility,
        description: "Oculta o sujeito.",
    },
    CommandDefinition {
        name: "zoom",
        category: CommandCategory::Camera,
        description: "Altera o zoom da câmera.",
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
    use super::{find_command, is_known_command, CommandCategory, COMMANDS};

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
    fn unknown_commands_remain_outside_the_catalog() {
        assert!(!is_known_command("fly"));
        assert!(find_command("MoveTo").is_none());
    }
}
