//! Conexão FoxHat: o telefone do FoxHat com o Build.rs.
//! Hoje o Build só gera saída pelo WolfStorm; o FoxHat é reconhecido e avisado.

/// Nome desta conexão
pub const NOME: &str = "FoxHat";
pub const PASTA: &str = "FoxHat";
pub const PAPEL: &str = "DSL 3D e de backend: layers, Time, subjects e comandos";
pub const ESTADO: &str = "protótipo JS (layer/Time); tradutor e gerador ainda não existem";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["LynxLogic", "SpiderWeb"];

/// O arquivo é do FoxHat? Procura `layer N {` e `Time (`.
pub fn reconhece(fonte: &str) -> bool {
    let tem_time = fonte.match_indices("Time").any(|(i, _)| fonte[i + 4..].trim_start().starts_with('('));
    let tem_layer = fonte.match_indices("layer").any(|(i, _)| {
        let resto = fonte[i + 5..].trim_start();
        resto.chars().next().map_or(false, |c| c.is_ascii_digit())
            && resto.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start().starts_with('{')
    });
    tem_time && tem_layer
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
