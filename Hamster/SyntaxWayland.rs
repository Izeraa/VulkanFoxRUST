//! Geração ou reaproveitamento do protocolo xdg-shell usado pela Hamster.
//! Portado do SyntaxWayland antigo para `Libraries/EternalLibraries/`.

use std::path::{Path, PathBuf};
use std::process::Command;

pub const OUTPUT_DIR: &str = "Libraries/EternalLibraries";
pub const SCANNER: &str = "wayland-scanner";
pub const PROTOCOLS: &[(&str, &str)] = &[("xdg-shell", "stable/xdg-shell/xdg-shell.xml")];
const DEFAULT_PROTOCOLS_DIR: &str = "/usr/share/wayland-protocols";

#[derive(Debug, Clone)]
pub struct WaylandFile {
    pub name: String,
    pub header: PathBuf,
    pub source: PathBuf,
    pub regenerated: bool,
}

#[derive(Debug, Clone)]
pub struct WaylandResult {
    pub files: Vec<WaylandFile>,
}

impl WaylandResult {
    pub fn is_success(&self) -> bool {
        !self.files.is_empty() && self.files.iter().all(|f| f.header.is_file() && f.source.is_file())
    }
}

/// Procura o XML em WAYLAND_PROTOCOLS_DIR, no caminho do sistema e via pkg-config.
pub fn find_xml(relative: &str) -> Option<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(path) = std::env::var("WAYLAND_PROTOCOLS_DIR") {
        if !path.is_empty() {
            roots.push(PathBuf::from(path));
        }
    }
    roots.push(PathBuf::from(DEFAULT_PROTOCOLS_DIR));
    if let Ok(result) = Command::new("pkg-config")
        .args(["--variable=pkgdatadir", "wayland-protocols"])
        .output()
    {
        let path = String::from_utf8_lossy(&result.stdout).trim().to_string();
        if result.status.success() && !path.is_empty() {
            roots.push(PathBuf::from(path));
        }
    }
    roots.into_iter().map(|root| root.join(relative)).find(|p| p.is_file())
}

fn run_scanner(kind: &str, xml: &Path, output: &Path) -> Result<(), String> {
    let result = Command::new(SCANNER)
        .arg(kind)
        .arg(xml)
        .arg(output)
        .output()
        .map_err(|e| format!("não consegui executar {}: {}", SCANNER, e))?;
    if result.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{} {} falhou: {}",
            SCANNER,
            kind,
            String::from_utf8_lossy(&result.stderr)
        ))
    }
}

/// Gera os bindings xdg-shell ou usa os arquivos existentes na pasta externa.
pub fn generate(root: &Path) -> Result<WaylandResult, String> {
    let out_dir = root.join(OUTPUT_DIR);
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("não consegui criar {}: {}", out_dir.display(), e))?;

    let mut files = Vec::new();
    for (name, relative_xml) in PROTOCOLS {
        let header = out_dir.join(format!("{}-client-protocol.h", name));
        let source = out_dir.join(format!("{}-protocol.c", name));
        match find_xml(relative_xml) {
            Some(xml) => {
                run_scanner("client-header", &xml, &header)?;
                run_scanner("private-code", &xml, &source)?;
                files.push(WaylandFile { name: name.to_string(), header, source, regenerated: true });
            }
            None if header.is_file() && source.is_file() => {
                files.push(WaylandFile { name: name.to_string(), header, source, regenerated: false });
            }
            None => return Err(format!(
                "{} não encontrado; instale wayland-protocols ou defina WAYLAND_PROTOCOLS_DIR",
                relative_xml
            )),
        }
    }
    Ok(WaylandResult { files })
}
