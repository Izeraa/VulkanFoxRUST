//! SpiderWeb: monta o cenário 3D da fase.
//!
//! Recebe a cena já traduzida pelo LynxLogic (pela central, Build.rs)
//! e tece a teia: sujeitos, camadas e a linha do tempo dos comandos.
//! A saída do FoxHat é `.rs` que vira `.bin`: o SpiderWeb gera o
//! `SpiderWeb.rs` da fase e o Build compila com rustc para
//! `SpiderWeb.bin`, igual ao AnubisStage no WolfStorm.

use crate::conexao_lynxlogic::translator::TranslatedScene;
use std::collections::BTreeSet;

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Gera o `SpiderWeb.rs` da fase: dados da cena em Rust de verdade,
/// com ABI C simples para o Hamster carregar o `.bin`.
pub fn generate_phase_rs(translated: &TranslatedScene) -> String {
    let subjects: BTreeSet<&str> = translated
        .commands
        .iter()
        .map(|command| command.subject.as_str())
        .collect();
    let mut commands: Vec<_> = translated.commands.iter().collect();
    commands.sort_by(|a, b| a.at_seconds.partial_cmp(&b.at_seconds).unwrap_or(std::cmp::Ordering::Equal));

    let mut out = String::from(
        "//! SpiderWeb.rs gerado pelo SpiderWeb a partir da cena FoxHat.\n\
         //! Não edite à mão: declare no FoxHat e rode o Build de novo.\n\n\
         pub struct PhaseCommand {\n\
         \x20   pub at_seconds: f64,\n\
         \x20   pub layer: u32,\n\
         \x20   pub subject: &'static str,\n\
         \x20   pub name: &'static str,\n\
         \x20   pub arguments: &'static str,\n\
         \x20   pub unit: &'static str,\n\
         }\n\n",
    );
    out.push_str(&format!(
        "pub const SUBJECTS: &[&str] = &[{}];\n\n",
        subjects.iter().map(|s| format!("\"{}\"", escape(s))).collect::<Vec<_>>().join(", ")
    ));
    out.push_str("pub const COMMANDS: &[PhaseCommand] = &[\n");
    for command in &commands {
        out.push_str(&format!(
            "    PhaseCommand {{ at_seconds: {}, layer: {}, subject: \"{}\", name: \"{}\", arguments: \"{}\", unit: \"{}\" }},\n",
            command.at_seconds,
            command.layer,
            escape(&command.subject),
            escape(&command.name),
            escape(&command.arguments.join(", ")),
            escape(command.unit.as_deref().unwrap_or(""))
        ));
    }
    out.push_str("];\n\n");
    out.push_str(
        "#[no_mangle]\n\
         pub extern \"C\" fn spiderweb_abi_version() -> u32 { 1 }\n\n\
         #[no_mangle]\n\
         pub extern \"C\" fn spiderweb_commands_total() -> usize { COMMANDS.len() }\n\n\
         #[no_mangle]\n\
         pub extern \"C\" fn spiderweb_subjects_total() -> usize { SUBJECTS.len() }\n",
    );
    out
}
