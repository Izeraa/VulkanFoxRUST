// Gerado pelo Build.rs; não editar manualmente.
use std::ffi::CStr;
use std::os::raw::c_char;
pub const SCREEN_ID: u32 = 0;
static EVENTS: &[(&str, &str, &[u8])] = &[
];
#[no_mangle]
pub extern "C" fn batgalaxy_abi_version() -> u32 { 1 }
#[no_mangle]
pub extern "C" fn batgalaxy_start(screen: u32) -> i32 {
    if screen == SCREEN_ID { EVENTS.len() as i32 } else { -1 }
}
#[no_mangle]
pub unsafe extern "C" fn batgalaxy_action_for(id: *const c_char, event: *const c_char) -> *const c_char {
    if id.is_null() || event.is_null() { return std::ptr::null(); }
    let id = CStr::from_ptr(id).to_string_lossy();
    let event = CStr::from_ptr(event).to_string_lossy();
    EVENTS.iter().find(|(element, kind, _)| *element == id && *kind == event)
        .map_or(std::ptr::null(), |(_, _, action)| action.as_ptr() as *const c_char)
}
#[no_mangle]
pub extern "C" fn batgalaxy_stop() {}
