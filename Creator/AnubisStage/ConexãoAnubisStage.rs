//! Conexão AnubisStage: o backend do WolfStorm.
//! Recebe do DogRock a tabela (id, evento, ação) dos elementos que precisam de
//! backend e gera o AnubisStage.rs de cada Screen; o Build compila para AnubisStage.bin.

/// Nome desta conexão
pub const NOME: &str = "AnubisStage";
pub const PASTA: &str = "Creator/AnubisStage";
pub const PAPEL: &str = "backend WolfStorm: tabela id + evento -> ação, gera AnubisStage.rs e AnubisStage.bin";
pub const ESTADO: &str = "gera AnubisStage.rs por Screen a partir dos eventos traduzidos pelo DogRock";
pub const RECEBE_DE: &[&str] = &["DogRock"];
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}

/// Gera o backend (ABI C) de uma Screen com a tabela de ações declarada no WolfStorm.
/// A Hamster procura estes símbolos em Screen/N/BackEnd/AnubisStage.bin.
pub fn fonte_backend(screen: u32, eventos: &[(String, String, String)]) -> String {
    let entradas = eventos
        .iter()
        .map(|(id, evento, acao)| {
            format!("    ({:?}, {:?}, concat!({:?}, \"\\0\").as_bytes()),\n", id, evento, acao)
        })
        .collect::<String>();
    format!(
        r#"// Gerado pelo Build.rs (AnubisStage); não editar manualmente.
use std::ffi::CStr;
use std::os::raw::c_char;
pub const SCREEN_ID: u32 = {screen};
static EVENTS: &[(&str, &str, &[u8])] = &[
{entradas}];
#[no_mangle]
pub extern "C" fn anubisstage_abi_version() -> u32 {{ 1 }}
#[no_mangle]
pub extern "C" fn anubisstage_start(screen: u32) -> i32 {{
    if screen == SCREEN_ID {{ EVENTS.len() as i32 }} else {{ -1 }}
}}
#[no_mangle]
pub unsafe extern "C" fn anubisstage_action_for(id: *const c_char, event: *const c_char) -> *const c_char {{
    if id.is_null() || event.is_null() {{ return std::ptr::null(); }}
    let id = CStr::from_ptr(id).to_string_lossy();
    let event = CStr::from_ptr(event).to_string_lossy();
    EVENTS.iter().find(|(element, kind, _)| *element == id && *kind == event)
        .map_or(std::ptr::null(), |(_, _, action)| action.as_ptr() as *const c_char)
}}
#[no_mangle]
pub extern "C" fn anubisstage_stop() {{}}
"#
    )
}
