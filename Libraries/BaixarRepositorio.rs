//! Baixa um repositório para uma pasta. Usado pelas conexões UFBX, Blender e McpBlender.
//!
//! Tenta `git clone --depth 1` em cada endereço, na ordem. Se o git não existir e o
//! endereço for do GitHub, baixa o tarball com curl e extrai com tar.
//! Pasta de destino que já tem arquivos não é tocada.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

fn tem_arquivos(pasta: &Path) -> bool {
    fs::read_dir(pasta).map_or(false, |mut d| d.next().is_some())
}

/// https://github.com/dono/repo(.git) -> https://codeload.github.com/dono/repo/tar.gz/HEAD
fn tarball_github(url: &str) -> Option<String> {
    let resto = url.strip_prefix("https://github.com/")?;
    let resto = resto.trim_end_matches('/').trim_end_matches(".git");
    Some(format!("https://codeload.github.com/{}/tar.gz/HEAD", resto))
}

fn limpar(destino: &Path) {
    let _ = fs::remove_dir_all(destino);
}

fn detalhe(saida: &std::process::Output) -> String {
    let t = String::from_utf8_lossy(&saida.stderr);
    t.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("sem detalhes").trim().to_string()
}

/// Cria `destino` e coloca nele o repositório. Devolve uma frase com o que aconteceu.
pub fn baixar_repositorio(destino: &Path, urls: &[&str]) -> Result<String, String> {
    if tem_arquivos(destino) {
        return Ok(format!("{} já existe e não está vazia; nada baixado", destino.display()));
    }
    if let Some(pai) = destino.parent() {
        fs::create_dir_all(pai).map_err(|e| format!("não consegui criar {}: {e}", pai.display()))?;
    }
    let mut falhas: Vec<String> = Vec::new();
    for url in urls {
        limpar(destino);
        match Command::new("git").arg("clone").arg("--depth").arg("1").arg(url).arg(destino).output() {
            Ok(o) if o.status.success() => {
                return Ok(format!("{} baixado de {}", destino.display(), url));
            }
            Ok(o) => {
                falhas.push(format!("git clone {url}: {}", detalhe(&o)));
                continue;
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                // sem git: tenta o tarball do GitHub
                let Some(tarball) = tarball_github(url) else {
                    falhas.push(format!("{url}: o git não está instalado e o endereço não é do GitHub"));
                    continue;
                };
                if let Err(e) = fs::create_dir_all(destino) {
                    falhas.push(format!("não consegui criar {}: {e}", destino.display()));
                    continue;
                }
                let arquivo = destino.join(".download.tar.gz");
                let baixou = Command::new("curl").arg("-fL").arg("-o").arg(&arquivo).arg(&tarball).output();
                match baixou {
                    Ok(o) if o.status.success() => {
                        let extraiu = Command::new("tar")
                            .arg("-xzf").arg(&arquivo).arg("--strip-components=1").arg("-C").arg(destino)
                            .output();
                        let _ = fs::remove_file(&arquivo);
                        match extraiu {
                            Ok(o) if o.status.success() => {
                                return Ok(format!("{} baixado de {} (tarball, sem git)", destino.display(), url));
                            }
                            Ok(o) => falhas.push(format!("tar: {}", detalhe(&o))),
                            Err(e) => falhas.push(format!("não consegui iniciar o tar: {e}")),
                        }
                    }
                    Ok(o) => falhas.push(format!("curl {tarball}: {}", detalhe(&o))),
                    Err(e) => falhas.push(format!("sem git e sem curl: {e}")),
                }
            }
            Err(e) => falhas.push(format!("não consegui iniciar o git: {e}")),
        }
    }
    limpar(destino);
    Err(falhas.join(" | "))
}
