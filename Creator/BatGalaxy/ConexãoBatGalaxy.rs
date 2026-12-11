//! Conexão BatGalaxy: gera o módulo de eventos específico de cada Screen.

/// Nome desta conexão
pub const NOME: &str = "BatGalaxy";
pub const PASTA: &str = "Creator/BatGalaxy";
pub const PAPEL: &str = "backend WolfStorm: presets de cliques e eventos para Vulkan/Wayland";
pub const ESTADO: &str = "gera módulo dinâmico por Screen e inicia junto com a UI";
pub const RECEBE_DE: &[&str] = &["WolfStorm"];
pub const ENTREGA_PARA: &[&str] = &["Build", "Hamster"];

/// Responde ao ping do Build.rs
pub fn ping() -> &'static str {
    "pong"
}

/// Gera o backend ABI por Screen com a tabela de ações declarada pelo WolfStorm.
pub fn fonte_backend(screen: u32, eventos: &[(String, String, String)]) -> String {
    let entradas = eventos.iter().map(|(id, evento, acao)| {
        format!("    ({:?}, {:?}, concat!({:?}, \"\\0\").as_bytes()),\n", id, evento, acao)
    }).collect::<String>();
    format!(r#"// Gerado pelo Build.rs; não editar manualmente.
use std::ffi::CStr;
use std::os::raw::c_char;
pub const SCREEN_ID: u32 = {screen};
static EVENTS: &[(&str, &str, &[u8])] = &[
{entradas}];
#[no_mangle]
pub extern "C" fn batgalaxy_abi_version() -> u32 {{ 1 }}
#[no_mangle]
pub extern "C" fn batgalaxy_start(screen: u32) -> i32 {{
    if screen == SCREEN_ID {{ EVENTS.len() as i32 }} else {{ -1 }}
}}
#[no_mangle]
pub unsafe extern "C" fn batgalaxy_action_for(id: *const c_char, event: *const c_char) -> *const c_char {{
    if id.is_null() || event.is_null() {{ return std::ptr::null(); }}
    let id = CStr::from_ptr(id).to_string_lossy();
    let event = CStr::from_ptr(event).to_string_lossy();
    EVENTS.iter().find(|(element, kind, _)| *element == id && *kind == event)
        .map_or(std::ptr::null(), |(_, _, action)| action.as_ptr() as *const c_char)
}}
#[no_mangle]
pub extern "C" fn batgalaxy_stop() {{}}
"#)
}
