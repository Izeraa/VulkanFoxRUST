//! SpiderWeb: monta o cenário 3D da fase.
//!
//! Recebe a cena já traduzida pelo LynxLogic (pela central, Build.rs)
//! e tece a teia: sujeitos, camadas e a linha do tempo dos comandos,
//! pronta para o Hamster consumir. Não é exatamente um backend: é
//! quem organiza o cenário com bonecos e lógica.

use crate::conexao_lynxlogic::translator::TranslatedScene;
use std::collections::BTreeSet;

/// Gera o texto da fase: sujeitos da cena e comandos em ordem de hora.
pub fn generate_phase(translated: &TranslatedScene) -> String {
    let subjects: BTreeSet<&str> = translated
        .commands
        .iter()
        .map(|command| command.subject.as_str())
        .collect();
    let mut out = String::from("# SpiderWeb: fase montada a partir da cena FoxHat\n");
    out.push_str(&format!("# sujeitos: {}\n", subjects.into_iter().collect::<Vec<_>>().join(", ")));
    let mut commands: Vec<_> = translated.commands.iter().collect();
    commands.sort_by(|a, b| a.at_seconds.partial_cmp(&b.at_seconds).unwrap_or(std::cmp::Ordering::Equal));
    for command in commands {
        out.push_str(&format!(
            "time {:.2} layer {} subject {} command {} args [{}] unit {}\n",
            command.at_seconds,
            command.layer,
            command.subject,
            command.name,
            command.arguments.join(", "),
            command.unit.as_deref().unwrap_or("-")
        ));
    }
    out
}
