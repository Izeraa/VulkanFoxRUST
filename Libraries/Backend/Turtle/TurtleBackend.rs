//! TurtleBackend — backend de Screen e Filebox em um único módulo Rust.
//! Mantém a ABI C usada pela engine e não depende de shell para operações de arquivo.

use std::ffi::{CStr, c_char, c_int};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const TURTLE_ABI_VERSION: u32 = 1;
const SCREEN_MAX: i32 = 999_999;

fn log(mensagem: &str) { eprintln!("[turtle] {mensagem}"); }

unsafe fn texto<'a>(ptr: *const c_char) -> Option<&'a CStr> {
    if ptr.is_null() { None } else { Some(unsafe { CStr::from_ptr(ptr) }) }
}

fn caminho(ptr: *const c_char) -> Option<PathBuf> {
    let bytes = unsafe { texto(ptr) }?.to_bytes();
    if bytes.is_empty() { return None; }
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
}

fn nome_valido(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > 255 || bytes[0] == b'-' || bytes[0] == b' ' || *bytes.last().unwrap_or(&0) == b' ' { return false; }
    if bytes == b"." || bytes == b".." || bytes.contains(&b'/') || bytes.contains(&b'\\') { return false; }
    if bytes.iter().any(|b| *b < 0x20 || *b == 0x7f) { return false; }
    std::str::from_utf8(bytes).is_ok()
}

fn nome_c(ptr: *const c_char) -> Option<String> {
    let bytes = unsafe { texto(ptr) }?.to_bytes();
    if !nome_valido(bytes) { return None; }
    std::str::from_utf8(bytes).ok().map(str::to_owned)
}

fn resultado(status: std::process::ExitStatus) -> c_int {
    status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}

#[no_mangle]
pub extern "C" fn turtle_abi_version() -> u32 { TURTLE_ABI_VERSION }

#[no_mangle]
pub unsafe extern "C" fn eh_send_command(command: *const c_char, destination: c_int) -> c_int {
    if destination != 0 { return -1; }
    let Some(command) = (unsafe { texto(command) }).and_then(|s| s.to_str().ok()) else { return -1; };
    match Command::new("sh").args(["-c", command]).status() {
        Ok(status) => resultado(status),
        Err(error) => { log(&format!("não consegui iniciar shell: {error}")); -1 }
    }
}

#[no_mangle]
pub unsafe extern "C" fn turtle_term_run(argv: *const *const c_char) -> c_int {
    if argv.is_null() { return -1; }
    let mut args = Vec::new();
    for i in 0..4096usize {
        let ptr = unsafe { *argv.add(i) };
        if ptr.is_null() { break; }
        let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
        args.push(std::ffi::OsString::from(std::ffi::OsStr::from_bytes(bytes)));
    }
    if args.is_empty() || args.len() == 4096 { return -1; }
    let mut command = Command::new(&args[0]);
    command.args(&args[1..]);
    match command.status() {
        Ok(status) => resultado(status),
        Err(error) => { log(&format!("não consegui executar {:?}: {error}", args[0])); 127 }
    }
}

#[no_mangle]
pub unsafe extern "C" fn turtle_term_valid_name(name: *const c_char) -> c_int {
    unsafe { texto(name) }.map(|s| c_int::from(nome_valido(s.to_bytes()))).unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn turtle_term_mkdir_p(path: *const c_char) -> c_int {
    let Some(path) = caminho(path) else { return -1; };
    match fs::create_dir_all(path) { Ok(()) => 0, Err(e) => { log(&format!("mkdir: {e}")); -1 } }
}

#[no_mangle]
pub unsafe extern "C" fn turtle_term_touch(path: *const c_char) -> c_int {
    let Some(path) = caminho(path) else { return -1; };
    match fs::OpenOptions::new().create(true).append(true).open(path) {
        Ok(_) => 0,
        Err(e) => { log(&format!("touch: {e}")); -1 }
    }
}

#[no_mangle]
pub unsafe extern "C" fn turtle_term_copy_tree(src: *const c_char, dst: *const c_char) -> c_int {
    let (Some(src), Some(dst)) = (caminho(src), caminho(dst)) else { return -1; };
    match Command::new("cp").args(["-a", "--"]).arg(src).arg(dst).status() {
        Ok(status) if status.success() => 0,
        Ok(status) => { log(&format!("cp terminou com código {:?}", status.code())); -1 }
        Err(e) => { log(&format!("não consegui iniciar cp: {e}")); -1 }
    }
}

fn screen_dir(root: &Path) -> PathBuf { root.join("Screen") }

fn next_screen(root: &Path) -> Result<i32, ()> {
    if !root.is_dir() { return Err(()); }
    let dir = screen_dir(root);
    if !dir.is_dir() { return Ok(0); }
    let mut max = -1i32;
    let entries = fs::read_dir(dir).map_err(|_| ())?;
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) { continue; }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.is_empty() || name.len() > 6 || !name.bytes().all(|b| b.is_ascii_digit()) { continue; }
        if let Ok(number) = name.parse::<i32>() { max = max.max(number); }
    }
    if max >= SCREEN_MAX { Err(()) } else { Ok(max + 1) }
}

#[no_mangle]
pub unsafe extern "C" fn turtle_screen_next(root: *const c_char) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    next_screen(&root).unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn turtle_screen_add(root: *const c_char, index: c_int, from: c_int) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    if !root.is_dir() { log("raiz do projeto não existe"); return -1; }
    let index = if index < 0 { match next_screen(&root) { Ok(n) => n, Err(()) => return -1 } } else { index };
    if index > SCREEN_MAX || from > SCREEN_MAX { return -1; }
    let screens = screen_dir(&root);
    let target = screens.join(index.to_string());
    if target.exists() { log(&format!("Screen/{index} já existe; nada foi alterado")); return 1; }
    if from == index { log("não dá para clonar a Screen nela mesma"); return -1; }
    if from >= 0 {
        let src = screens.join(from.to_string());
        if !src.is_dir() { log(&format!("Screen/{from} (origem do clone) não existe")); return -1; }
        let status = match Command::new("cp").args(["-a", "--"]).arg(&src).arg(&target).status() {
            Ok(s) => s,
            Err(e) => { log(&format!("não consegui clonar Screen: {e}")); return -1; }
        };
        if !status.success() { log("a cópia da Screen falhou"); return -1; }
    }
    if fs::create_dir_all(target.join("FrontEnd/shaders")).is_err() || fs::create_dir_all(target.join("BackEnd")).is_err() {
        log(&format!("não consegui preparar Screen/{index}")); return -1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn turtle_screen_list(root: *const c_char) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    if !root.is_dir() { log("raiz do projeto não existe"); return -1; }
    let dir = screen_dir(&root);
    if !dir.is_dir() { println!("Nenhuma Screen (a pasta {} não existe)", dir.display()); return 0; }
    let mut screens = match fs::read_dir(&dir) { Ok(it) => it.flatten().collect::<Vec<_>>(), Err(e) => { log(&format!("não consegui ler Screens: {e}")); return -1; } };
    screens.retain(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()));
    screens.sort_by_key(|e| e.file_name().to_string_lossy().parse::<u32>().unwrap_or(u32::MAX));
    for entry in &screens {
        let p = entry.path();
        let completa = p.join("FrontEnd").is_dir() && p.join("BackEnd").is_dir();
        println!("Screen/{:<6} {:<40} FrontEnd_Vulkan.txt: {}", entry.file_name().to_string_lossy(), if completa { "completa" } else { "INCOMPLETA" }, if p.join("FrontEnd/FrontEnd_Vulkan.txt").is_file() { "sim" } else { "não" });
    }
    println!("{} Screen(s)", screens.len());
    0
}

#[no_mangle]
pub unsafe extern "C" fn turtle_filebox_add(root: *const c_char, category: *const c_char, subject: *const c_char) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    let Some(category) = nome_c(category) else { log("nome de Categoria inválido"); return -1; };
    if !root.is_dir() { log("raiz do projeto não existe"); return -1; }
    let cat = root.join("Filebox").join(category);
    let subject = if subject.is_null() {
        None
    } else {
        let Some(subject) = nome_c(subject) else { log("nome de Subject inválido"); return -1; };
        Some(subject)
    };
    if let Some(subject) = subject {
        let dir = cat.join(subject);
        if let Err(e) = fs::create_dir_all(dir.join("Models")) { log(&format!("não consegui criar Models: {e}")); return -1; }
        let props = dir.join("Properties.sqlite");
        if !props.exists() && fs::write(&props, "").is_err() { log(&format!("não consegui inicializar {}", props.display())); return -1; }
    } else if let Err(e) = fs::create_dir_all(&cat) { log(&format!("não consegui criar Categoria: {e}")); return -1; }
    0
}

#[no_mangle]
pub unsafe extern "C" fn turtle_filebox_list(root: *const c_char) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    if !root.is_dir() { log("raiz do projeto não existe"); return -1; }
    let fb = root.join("Filebox");
    if !fb.is_dir() { println!("Filebox vazio (a pasta {} não existe)", fb.display()); return 0; }
    let mut categorias = match fs::read_dir(&fb) { Ok(it) => it.flatten().collect::<Vec<_>>(), Err(e) => { log(&format!("não consegui ler Filebox: {e}")); return -1; } };
    categorias.retain(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false));
    categorias.sort_by_key(|e| e.file_name());
    let mut subjects = 0usize;
    for cat in &categorias {
        println!("{}/", cat.file_name().to_string_lossy());
        let mut filhos = match fs::read_dir(cat.path()) { Ok(it) => it.flatten().collect::<Vec<_>>(), Err(_) => continue };
        filhos.retain(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false));
        filhos.sort_by_key(|e| e.file_name());
        for subject in filhos {
            let models = subject.path().join("Models");
            let count = fs::read_dir(models).map(|it| it.flatten().count()).unwrap_or(0);
            println!("  {}  ({} modelo{})", subject.file_name().to_string_lossy(), count, if count == 1 { "" } else { "s" });
            subjects += 1;
        }
    }
    println!("{} categoria(s), {} subject(s)", categorias.len(), subjects);
    0
}

// ============================================================================
// IDs: Turtle registra, Hare entrega (2026-12-18)
// Ao montar a estrutura, o Turtle escreve a lista oficial dos ids
// declarados em Elements.txt (uma linha `id=tipo` por elemento).
// O Hare lê essa lista e entrega o elemento pelo id com o programa
// rodando. Um registro só, dois trabalhos.
// ============================================================================

fn elements_file(root: &Path) -> PathBuf { root.join("Elements.txt") }

fn register_element(root: &Path, id: &str, tipo: &str) -> c_int {
    if !root.is_dir() { log("raiz do projeto não existe"); return -1; }
    let file = elements_file(root);
    let current = fs::read_to_string(&file).unwrap_or_default();
    let mut lines: Vec<String> = current
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with(&format!("{id}=")))
        .map(str::to_owned)
        .collect();
    lines.push(format!("{id}={tipo}"));
    lines.sort();
    match fs::write(&file, lines.join("\n") + "\n") {
        Ok(()) => 0,
        Err(e) => { log(&format!("não consegui registrar id {id}: {e}")); -1 }
    }
}

#[no_mangle]
pub unsafe extern "C" fn turtle_element_register(root: *const c_char, id: *const c_char, tipo: *const c_char) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    let Some(id) = nome_c(id) else { log("id de elemento inválido"); return -1; };
    let Some(tipo) = nome_c(tipo) else { log("tipo de elemento inválido"); return -1; };
    register_element(&root, &id, &tipo)
}

#[no_mangle]
pub unsafe extern "C" fn turtle_elements_total(root: *const c_char) -> c_int {
    let Some(root) = caminho(root) else { return -1; };
    match fs::read_to_string(elements_file(&root)) {
        Ok(text) => text.lines().filter(|line| !line.trim().is_empty()).count() as c_int,
        Err(_) => 0,
    }
}
