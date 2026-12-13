//! Carregamento resiliente dos backends que acompanham cada Screen.
//! As bibliotecas permanecem vivas durante toda a janela para manter válidos
//! seus símbolos e instâncias.

use libloading::Library;
use std::ffi::{c_void, CStr, CString};
use std::os::raw::c_char;
use std::path::Path;

const ABI_VERSION: u32 = 1;

pub struct Backends {
    _turtle: Option<Library>,
    _hare: Option<Library>,
    _anubisstage: Option<Library>,
    hare_instance: *mut c_void,
    hare_free: Option<unsafe extern "C" fn(*mut c_void)>,
    anubisstage_stop: Option<unsafe extern "C" fn()>,
    anubisstage_action_for: Option<unsafe extern "C" fn(*const c_char, *const c_char) -> *const c_char>,
}

impl Backends {
    pub fn start(root: &Path, screen: u32) -> Self {
        let mut loaded = Self {
            _turtle: None,
            _hare: None,
            _anubisstage: None,
            hare_instance: std::ptr::null_mut(),
            hare_free: None,
            anubisstage_stop: None,
            anubisstage_action_for: None,
        };
        let dir = root.join("Libraries/BackEnd");
        let screen_dir = root.join("Screen").join(screen.to_string()).join("BackEnd");

        loaded._turtle = Self::open(&dir.join("TurtleBackend.bin"), "TurtleBackend");
        if let Some(lib) = loaded._turtle.as_ref() {
            let result = unsafe { lib.get::<unsafe extern "C" fn() -> u32>(b"turtle_abi_version\0") };
            match result {
                Ok(version) if unsafe { version() } == ABI_VERSION => eprintln!("[Hamster] TurtleBackend ativo (ABI 1)"),
                Ok(_) => { eprintln!("[Hamster] warning: ABI incompatível em TurtleBackend"); loaded._turtle = None; }
                Err(e) => { eprintln!("[Hamster] warning: TurtleBackend sem ABI conhecida: {e}"); loaded._turtle = None; }
            }
        }

        loaded._hare = Self::open(&dir.join("HareBackend.bin"), "HareBackend");
        if let Some(lib) = loaded._hare.as_ref() {
            unsafe {
                let abi = lib.get::<unsafe extern "C" fn() -> u32>(b"hare_abi_version\0");
                let create = lib.get::<unsafe extern "C" fn() -> *mut c_void>(b"hare_new\0");
                let free = lib.get::<unsafe extern "C" fn(*mut c_void)>(b"hare_free\0");
                match (abi, create, free) {
                    (Ok(abi), Ok(create), Ok(free)) if abi() == ABI_VERSION => {
                        let instance = create();
                        if instance.is_null() {
                            eprintln!("[Hamster] warning: HareBackend não criou instância; módulo ignorado");
                            loaded._hare = None;
                        } else {
                            loaded.hare_instance = instance;
                            loaded.hare_free = Some(*free);
                            eprintln!("[Hamster] HareBackend ativo (ABI 1)");
                        }
                    }
                    _ => {
                        eprintln!("[Hamster] warning: contrato ABI do HareBackend inválido; módulo ignorado");
                        loaded._hare = None;
                    }
                }
            }
        }

        loaded._anubisstage = Self::open(&screen_dir.join("AnubisStage.bin"), "AnubisStage");
        if let Some(lib) = loaded._anubisstage.as_ref() {
            unsafe {
                let abi = lib.get::<unsafe extern "C" fn() -> u32>(b"anubisstage_abi_version\0");
                let start = lib.get::<unsafe extern "C" fn(u32) -> i32>(b"anubisstage_start\0");
                let action_for = lib.get::<unsafe extern "C" fn(*const c_char, *const c_char) -> *const c_char>(b"anubisstage_action_for\0");
                let stop = lib.get::<unsafe extern "C" fn()>(b"anubisstage_stop\0");
                match (abi, start, action_for, stop) {
                    (Ok(abi), Ok(start), Ok(action_for), Ok(stop)) if abi() == ABI_VERSION => {
                        let handlers = start(screen);
                        if handlers < 0 {
                            eprintln!("[Hamster] warning: AnubisStage recusou a Screen {screen}");
                            loaded._anubisstage = None;
                        } else {
                            loaded.anubisstage_stop = Some(*stop);
                            loaded.anubisstage_action_for = Some(*action_for);
                            eprintln!("[Hamster] AnubisStage ativo na Screen {screen} ({handlers} handlers declarados)");
                        }
                    }
                    _ => {
                        eprintln!("[Hamster] warning: contrato ABI do AnubisStage inválido; módulo ignorado");
                        loaded._anubisstage = None;
                    }
                }
            }
        }
        loaded
    }

    fn open(path: &Path, nome: &str) -> Option<Library> {
        if !path.is_file() {
            eprintln!("[Hamster] warning: {nome} ausente em {}; seguindo sem ele", path.display());
            return None;
        }
        match unsafe { Library::new(path) } {
            Ok(lib) => Some(lib),
            Err(e) => {
                eprintln!("[Hamster] warning: falha ao carregar {nome} ({}): {e}", path.display());
                None
            }
        }
    }

    /// Resolve o callback que o WolfStorm declarou para um elemento/evento.
    pub fn action_for(&self, id: &str, event: &str) -> Option<String> {
        let resolver = self.anubisstage_action_for?;
        let id = CString::new(id).ok()?;
        let event = CString::new(event).ok()?;
        let action = unsafe { resolver(id.as_ptr(), event.as_ptr()) };
        if action.is_null() { return None; }
        unsafe { CStr::from_ptr(action) }.to_str().ok().map(str::to_owned)
    }
}

impl Drop for Backends {
    fn drop(&mut self) {
        unsafe {
            if !self.hare_instance.is_null() {
                if let Some(free) = self.hare_free { free(self.hare_instance); }
                self.hare_instance = std::ptr::null_mut();
            }
            if let Some(stop) = self.anubisstage_stop { stop(); }
        }
    }
}
