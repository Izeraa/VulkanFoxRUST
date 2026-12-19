//! Conexão FoxHat: o telefone do FoxHat com o Build.rs.
//! O parser Rust da forma layer/Time já lê a cena; LynxLogic (tradutor)
//! e SpiderWeb (cenário) ainda não existem, então a saída de prova é o
//! texto da cena lida (`FoxHat_Scene.txt`).

#[path = "FoxHatParser.rs"]
pub mod parser;
#[path = "Script3DAttributes3D.rs"]
pub mod attributes;
#[path = "Script3DElements3D.rs"]
pub mod elements;
#[path = "Script3DLayers.rs"]
pub mod layers;
#[path = "Script3DSpecialElements.rs"]
pub mod special_elements;
#[path = "Script3DCommandParameters3D.rs"]
pub mod command_parameters;
#[path = "Script3DCommands3D.rs"]
pub mod commands;
#[path = "ScriptTree.rs"]
pub mod script_tree;

/// Nome desta conexão
pub const NOME: &str = "FoxHat";
pub const PASTA: &str = "FoxHat";
pub const PAPEL: &str = "DSL 3D e de backend: layers, Time, subjects e comandos";
pub const ESTADO: &str = "parser Rust layer/Time lê a cena; LynxLogic e SpiderWeb ainda não existem";
pub const RECEBE_DE: &[&str] = &[];
pub const ENTREGA_PARA: &[&str] = &["LynxLogic", "SpiderWeb"];

/// O arquivo é do FoxHat na forma layer/Time?
pub fn reconhece(fonte: &str) -> bool {
    parser::recognizes(fonte)
}

/// Lê a fonte FoxHat e devolve a cena tipada com os avisos.
pub fn ler(fonte: &str) -> Result<parser::Parsed, String> {
    parser::parse(fonte)
}

/// Texto de prova da cena lida, até o LynxLogic gerar a fase de verdade.
pub fn texto_da_cena(cena: &parser::Scene) -> String {
    parser::scene_text(cena)
}

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}
#[path = "RustScriptTree.rs"]
pub mod rustscript_tree;

#[path = "Script3DBlocos.rs"]
pub mod blocks;
