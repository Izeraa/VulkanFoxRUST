//! LynxLogic: o tradutor do FoxHat.
//!
//! A DSL é declarativa; só o tradutor diz o que cada peça é e como
//! funciona. O LynxLogic percorre a árvore que o parser do FoxHat
//! montou, confere cada comando no catálogo do LeopardSkate e entrega
//! a cena traduzida para o SpiderWeb montar o cenário. A comunicação
//! passa pela central (Build.rs): esta peça não chama as outras.

use crate::conexao_foxhat::parser::{Argument, Scene};
use crate::conexao_leopardskate::commands::command_spec;

#[derive(Debug, Clone, PartialEq)]
pub struct TranslatedCommand {
    pub layer: u32,
    pub at_seconds: f64,
    pub subject: String,
    pub name: String,
    pub arguments: Vec<String>,
    pub unit: Option<String>,
    /// O comando existe no catálogo do LeopardSkate?
    pub known: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TranslatedEvent {
    pub layer: u32,
    pub subject: String,
    pub event: String,
    pub commands: Vec<TranslatedCommand>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TranslatedScene {
    pub commands: Vec<TranslatedCommand>,
    pub events: Vec<TranslatedEvent>,
    pub warnings: Vec<String>,
}

fn argument_text(argument: &Argument) -> String {
    match argument {
        Argument::Text(text) => format!("\"{text}\""),
        Argument::Number(number) => number.to_string(),
        Argument::Ident(ident) => ident.clone(),
    }
}

/// Traduz a cena declarada: achata layer/Time em comandos com hora,
/// conferindo cada um no catálogo de especificações do LeopardSkate.
pub fn translate(scene: &Scene) -> TranslatedScene {
    let mut translated = TranslatedScene::default();
    for layer in &scene.layers {
        for time in &layer.times {
            for command in &time.commands {
                let known = command_spec(&command.name).is_some();
                if !known {
                    translated.warnings.push(format!(
                        "LynxLogic: comando '{}' fora do catálogo do LeopardSkate",
                        command.name
                    ));
                }
                translated.commands.push(TranslatedCommand {
                    layer: layer.number,
                    at_seconds: time.at_seconds,
                    subject: command.subject.clone(),
                    name: command.name.clone(),
                    arguments: command.arguments.iter().map(argument_text).collect(),
                    unit: command.unit.clone(),
                    known,
                });
            }
        }
    }
    for layer in &scene.layers {
        for event in &layer.events {
            let commands = event
                .commands
                .iter()
                .map(|command| TranslatedCommand {
                    layer: layer.number,
                    at_seconds: 0.0,
                    subject: command.subject.clone(),
                    name: command.name.clone(),
                    arguments: command.arguments.iter().map(argument_text).collect(),
                    unit: command.unit.clone(),
                    known: command_spec(&command.name).is_some(),
                })
                .collect();
            translated.events.push(TranslatedEvent {
                layer: layer.number,
                subject: event.subject.clone(),
                event: event.event.clone(),
                commands,
            });
        }
    }
    translated
}

/// Texto da cena traduzida, uma linha por comando com a sua hora.
pub fn translated_text(translated: &TranslatedScene) -> String {
    let mut out = String::from("# LynxLogic: cena FoxHat traduzida\n");
    for command in &translated.commands {
        out.push_str(&format!(
            "layer {} at {:.2}s {}.{}({}){}\n",
            command.layer,
            command.at_seconds,
            command.subject,
            command.name,
            command.arguments.join(", "),
            command.unit.as_deref().unwrap_or("")
        ));
    }
    out
}
