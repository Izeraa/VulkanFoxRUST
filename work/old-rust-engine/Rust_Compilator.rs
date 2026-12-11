use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Crates conhecidas: nome usado no código (`use nome::`) -> linha do Cargo.toml.
const CONHECIDAS: &[(&str, &str)] = &[
    ("ash", r#"ash = "0.38""#),
    ("wayland_client", r#"wayland-client = "0.31""#),
    (
        "wayland_protocols",
        r#"wayland-protocols = { version = "0.32", features = ["client"] }"#,
    ),
    ("libc", r#"libc = "0.2""#),
];

/// Necessária sempre que `wayland_client` é usada: expõe `display_ptr()` e `as_ptr()`.
const BACKEND_SYSTEM: &str = r#"wayland-backend = { version = "0.3", features = ["client_system"] }"#;

/// Raízes de `use` que nunca são crates externas.
const IGNORADAS: &[&str] = &["std", "core", "alloc", "crate", "self", "super", "proc_macro", "test"];

const PASTA_PROJETO: &str = "projeto";
/// Opção [6]: o `cargo build` do projeto da pasta atual grava aqui (CARGO_TARGET_DIR).
const PASTA_CARGO_LOCAL: &str = "Cargo";
const PASTA_VULKANFOX: &str = "VulkanFox";
const PASTA_CONF: &str = "conf";
/// Executável que a opção [11] gera para o Hambster_Window; vira `VulkanFox/windows.bin`.
const EXECUTAVEL_HAMBSTER: &str = "Hambster_Window";
/// Arquivos que o `windows.bin` carrega de `VulkanFox/Libraries/`.
const ARQUIVOS_BASE: [&str; 8] = [
    "FrontEnd_Vulkan.txt",
    "FrontEnd_Wayland.txt",
    "Style.txt",
    "shaders/ghost.SPIR-V",
    "BackEnD.bin",
    "Extras.bin",
    "Basic.bin",
    "EagleHeart.bin",
];
const ARQUIVO_PANDA: &str = "PandaVulkan.rs";

// ----------------------------------------------------------------------------
// Entrada e saída
// ----------------------------------------------------------------------------

fn ler(pergunta: &str) -> String {
    print!("{pergunta}");
    let _ = io::stdout().flush();
    let mut linha = String::new();
    let _ = io::stdin().read_line(&mut linha);
    linha.trim().to_string()
}

fn existe_comando(nome: &str) -> bool {
    Command::new(nome)
        .arg("--version")
        .output()
        .map(|saida| saida.status.success())
        .unwrap_or(false)
}

fn executar(cmd: &mut Command) -> bool {
    println!("\n$ {cmd:?}");
    match cmd.status() {
        Ok(status) => status.success(),
        Err(erro) => {
            eprintln!("Erro ao executar o comando: {erro}");
            false
        }
    }
}

fn listar_rs() -> io::Result<Vec<String>> {
    let mut arquivos = Vec::new();
    for entrada in fs::read_dir(".")? {
        let caminho = entrada?.path();
        let eh_rs = caminho.extension().and_then(|ext| ext.to_str()) == Some("rs");
        if caminho.is_file() && eh_rs {
            if let Some(nome) = caminho.file_name().and_then(|nome| nome.to_str()) {
                arquivos.push(nome.to_string());
            }
        }
    }
    arquivos.sort();
    Ok(arquivos)
}

/// Perfil (debug/release) já escolhido. Só a opção [20] o preenche, durante a execução dela,
/// para todos os passos usarem o MESMO perfil (as engines não podem misturar perfis).
/// Termina a opção [20] e ele é limpo: as outras opções voltam a perguntar.
static PERFIL_ESCOLHIDO: Mutex<Option<(bool, &'static str)>> = Mutex::new(None);

fn definir_perfil(perfil: Option<(bool, &'static str)>) {
    if let Ok(mut guarda) = PERFIL_ESCOLHIDO.lock() {
        *guarda = perfil;
    }
}

fn escolher_perfil() -> (bool, &'static str) {
    if let Ok(guarda) = PERFIL_ESCOLHIDO.lock() {
        if let Some(perfil) = *guarda {
            return perfil;
        }
    }
    let resposta = ler("Perfil [1] debug  [2] release (padrão 1): ");
    if resposta == "2" {
        (true, "release")
    } else {
        (false, "debug")
    }
}

fn pasta_projeto() -> Result<PathBuf, String> {
    let base = env::current_dir()
        .map_err(|erro| format!("Não consegui obter o diretório atual: {erro}"))?
        .join(PASTA_PROJETO);
    fs::create_dir_all(&base).map_err(|erro| format!("Não consegui criar {}: {erro}", base.display()))?;
    Ok(base)
}

fn exigir_cargo() -> Result<(), String> {
    if existe_comando("cargo") {
        Ok(())
    } else {
        Err("cargo não foi encontrado. Instale o Rust completo (rustup).".into())
    }
}

// ----------------------------------------------------------------------------
// Análise do código-fonte (funções puras, testadas abaixo)
// ----------------------------------------------------------------------------

/// Nome de crate válido a partir do nome do arquivo (`Wayland_Engine_Violin` -> `wayland_engine_violin`).
fn nome_crate(nome: &str) -> String {
    let limpo: String = nome
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();

    match limpo.chars().next() {
        None => "crate_panda".to_string(),
        Some(c) if c.is_ascii_digit() => format!("c_{limpo}"),
        Some(_) => limpo,
    }
}

/// Primeiro segmento de cada `use` / `extern crate` do arquivo.
fn raizes_use(fonte: &str) -> BTreeSet<String> {
    let mut raizes = BTreeSet::new();

    for linha in fonte.lines() {
        let linha = linha.trim_start();
        if linha.starts_with("//") {
            continue;
        }
        let linha = linha
            .strip_prefix("pub(crate) ")
            .or_else(|| linha.strip_prefix("pub "))
            .unwrap_or(linha);

        let resto = if let Some(resto) = linha.strip_prefix("use ") {
            resto
        } else if let Some(resto) = linha.strip_prefix("extern crate ") {
            resto
        } else {
            continue;
        };

        let raiz: String = resto
            .trim_start_matches("::")
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();

        if !raiz.is_empty() {
            raizes.insert(raiz);
        }
    }

    raizes
}

/// Módulos declarados no próprio arquivo (`mod x` / `pub mod x`): não são crates.
fn modulos_locais(fonte: &str) -> BTreeSet<String> {
    let mut modulos = BTreeSet::new();

    for linha in fonte.lines() {
        let linha = linha.trim_start();
        let linha = linha.strip_prefix("pub ").unwrap_or(linha);
        if let Some(resto) = linha.strip_prefix("mod ") {
            let nome: String = resto
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !nome.is_empty() {
                modulos.insert(nome);
            }
        }
    }

    modulos
}

/// Remove o trecho entre `// principal:inicio` e `// principal:fim`: código que só existe
/// no executável (`--cfg principal`) e cujas crates não valem para a biblioteca.
fn remover_secao_principal(fonte: &str) -> String {
    let mut dentro = false;
    let mut saida = String::new();

    for linha in fonte.lines() {
        match linha.trim() {
            "// principal:inicio" => dentro = true,
            "// principal:fim" => dentro = false,
            _ if !dentro => {
                saida.push_str(linha);
                saida.push('\n');
            }
            _ => {}
        }
    }

    saida
}

fn tem_main(fonte: &str) -> bool {
    fonte.lines().any(|linha| {
        let linha = linha.trim_start();
        linha.starts_with("fn main(") || linha.starts_with("pub fn main(")
    })
}

/// `wayland-client = "0.31"` -> `wayland_client` (nome usado no código e no --extern).
fn nome_da_linha(linha: &str) -> Option<String> {
    let nome = linha.split('=').next()?.trim();
    if nome.is_empty() {
        None
    } else {
        Some(nome.replace('-', "_"))
    }
}

/// Resultado da leitura dos `use` de um arquivo.
struct Analise {
    /// (nome no código, linha do Cargo.toml): crates usadas diretamente.
    externas: Vec<(String, String)>,
    /// Linhas do Cargo.toml sem `use` direto (ex.: wayland-backend).
    extras: Vec<String>,
    /// O arquivo usa `panda_vulkan` (vem de PandaVulkan.rs).
    usa_panda: bool,
    /// Raízes de `use` que não são std, módulo local nem crate conhecida.
    desconhecidas: Vec<String>,
    /// (nome da crate, caminho): rlibs `lib<nome>.rlib` achadas na pasta atual.
    locais: Vec<(String, String)>,
}

fn analisar(fonte: &str) -> Analise {
    let locais = modulos_locais(fonte);
    let mut analise = Analise {
        externas: Vec::new(),
        extras: Vec::new(),
        usa_panda: false,
        desconhecidas: Vec::new(),
        locais: Vec::new(),
    };

    for raiz in raizes_use(fonte) {
        if IGNORADAS.contains(&raiz.as_str()) || locais.contains(&raiz) {
            continue;
        }
        if raiz == "panda_vulkan" {
            analise.usa_panda = true;
            continue;
        }
        if let Some((_, linha)) = CONHECIDAS.iter().find(|(conhecida, _)| *conhecida == raiz) {
            analise.externas.push((raiz.clone(), (*linha).to_string()));
            if raiz == "wayland_client" && !analise.extras.iter().any(|extra| extra == BACKEND_SYSTEM) {
                analise.extras.push(BACKEND_SYSTEM.to_string());
            }
        } else {
            analise.desconhecidas.push(raiz);
        }
    }

    analise
}

/// Todas as linhas de `[dependencies]` (diretas + extras).
fn linhas_toml(analise: &Analise) -> Vec<String> {
    let mut linhas: Vec<String> = analise.externas.iter().map(|(_, linha)| linha.clone()).collect();
    linhas.extend(analise.extras.iter().cloned());
    linhas
}

/// Resolve as crates que o programa não conhece. Com `aceitar_rlib_local`, uma
/// `lib<nome>.rlib` na pasta atual (ex.: libwayland_engine_violin.rlib) é usada
/// como está; as demais viram uma pergunta pela linha do Cargo.toml.
fn resolver_desconhecidas(analise: &mut Analise, aceitar_rlib_local: bool) {
    let lista = std::mem::take(&mut analise.desconhecidas);
    let mut perguntar: Vec<String> = Vec::new();

    for raiz in lista {
        let achada = if aceitar_rlib_local { achar_rlib_local(&raiz) } else { None };

        match achada {
            Some(caminho) => analise.locais.push((raiz, caminho)),
            None => perguntar.push(raiz),
        }
    }

    if !perguntar.is_empty() {
        println!("\nCrates que o programa não conhece:");
    }
    for raiz in perguntar {
        println!("  - {raiz}  (desconhecida)");
        let linha = ler("    Linha do Cargo.toml (ex.: nome = \"1.0\"), vazio para ignorar: ");
        if linha.is_empty() {
            continue;
        }
        let ident = nome_da_linha(&linha).unwrap_or_else(|| raiz.clone());
        analise.externas.push((ident, linha));
    }
}

fn imprimir_analise(arquivo: &str, analise: &Analise) {
    println!("\nDependências detectadas em {arquivo}:");
    for (nome, linha) in &analise.externas {
        println!("  - {nome}  ->  {linha}");
    }
    for extra in &analise.extras {
        println!("  - (extra)  ->  {extra}");
    }
    for (nome, rlib) in &analise.locais {
        println!("  - {nome}  ->  rlib local: {rlib}");
    }
    if analise.usa_panda {
        println!("  - panda_vulkan (local: {ARQUIVO_PANDA})");
    }
    if analise.externas.is_empty() && analise.locais.is_empty() && !analise.usa_panda {
        println!("  (nenhuma crate externa)");
    }
}

// ----------------------------------------------------------------------------
// Projetos Cargo temporários e artefatos
// ----------------------------------------------------------------------------

fn escrever_projeto(dir: &Path, nome: &str, fonte: &str, binario: bool, deps: &[String]) -> io::Result<()> {
    fs::create_dir_all(dir.join("src"))?;

    let alvo = if binario { "main.rs" } else { "lib.rs" };
    fs::write(dir.join("src").join(alvo), fonte)?;

    let mut toml = format!("[package]\nname = \"{nome}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n");
    if !binario {
        toml.push_str("[lib]\npath = \"src/lib.rs\"\n\n");
    }
    toml.push_str("[dependencies]\n");
    for dep in deps {
        toml.push_str(dep);
        toml.push('\n');
    }
    // Torna o projeto raiz de si mesmo: evita o erro "believes it's in a workspace"
    // quando `projeto/` fica dentro de outro workspace Cargo.
    toml.push_str("\n[workspace]\n");

    fs::write(dir.join("Cargo.toml"), toml)
}

/// `cargo build [--release]` em `dir`, com o target em `alvo_dir`.
fn cargo_build(dir: &Path, alvo_dir: &Path, release: bool) -> bool {
    let mut cmd = Command::new("cargo");
    cmd.arg("build");
    if release {
        cmd.arg("--release");
    }
    cmd.current_dir(dir).env("CARGO_TARGET_DIR", alvo_dir);
    executar(&mut cmd)
}

/// rlib mais recente de `crate_ident` dentro de `deps_dir` (`lib<nome>-<hash>.rlib`).
fn achar_rlib(deps_dir: &Path, crate_ident: &str) -> Option<PathBuf> {
    let prefixo = format!("lib{crate_ident}-");
    let mut melhor: Option<(SystemTime, PathBuf)> = None;

    for entrada in fs::read_dir(deps_dir).ok()?.flatten() {
        let nome = entrada.file_name().to_string_lossy().to_string();
        if nome.starts_with(&prefixo) && nome.ends_with(".rlib") {
            let data = entrada.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
            let mais_novo = melhor.as_ref().map_or(true, |(atual, _)| data > *atual);
            if mais_novo {
                melhor = Some((data, entrada.path()));
            }
        }
    }

    melhor.map(|(_, caminho)| caminho)
}

/// Copia bibliotecas e executáveis de `target/<perfil>/` para `destino`.
fn copiar_artefatos(dir_perfil: &Path, destino: &Path) -> Vec<String> {
    let mut copiados = Vec::new();

    if let Ok(entradas) = fs::read_dir(dir_perfil) {
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if !caminho.is_file() {
                continue;
            }
            let nome = match caminho.file_name().and_then(|n| n.to_str()) {
                Some(nome) => nome.to_string(),
                None => continue,
            };
            if nome.starts_with('.') {
                continue;
            }
            let util = match caminho.extension().and_then(|ext| ext.to_str()) {
                None => true, // executável (Linux)
                Some("rlib") | Some("so") | Some("a") | Some("dylib") => true,
                Some(_) => false,
            };
            if util && fs::copy(&caminho, destino.join(&nome)).is_ok() {
                copiados.push(nome);
            }
        }
    }

    copiados.sort();
    copiados
}

// ----------------------------------------------------------------------------
// Dependências para compilações com rustc
// ----------------------------------------------------------------------------

// ----------------------------------------------------------------------------
// VulkanFox: onde ficam as bibliotecas e as dependências delas
// ----------------------------------------------------------------------------
//
//   VulkanFox/Libraries/Packages/<lib>/lib<lib>.rlib   biblioteca compilada (opção [16])
//   VulkanFox/Libraries/Packages/<lib>/Packages/       dependências dessa lib (opção [16]; [11] a [14])
//   VulkanFox/Libraries/Cargo/<lib>/                   projeto Cargo e saída da lib (opção [17])
//   VulkanFox/Libraries/Cargo/<lib>/Packages/          dependências dessa lib (opção [17])

fn vulkanfox_raiz() -> Result<PathBuf, String> {
    Ok(env::current_dir()
        .map_err(|erro| format!("Não consegui obter o diretório atual: {erro}"))?
        .join(PASTA_VULKANFOX))
}

/// `VulkanFox/Libraries/Packages/<lib>`
fn pasta_lib_packages(vulkanfox: &Path, lib: &str) -> PathBuf {
    vulkanfox.join("Libraries").join("Packages").join(lib)
}

/// `VulkanFox/Libraries/Cargo/<lib>`
fn pasta_lib_cargo(vulkanfox: &Path, lib: &str) -> PathBuf {
    vulkanfox.join("Libraries").join("Cargo").join(lib)
}

/// Onde procurar `lib<nome>.rlib`, em ordem: VulkanFox (opção [16]), VulkanFox (opção [17]),
/// a pasta atual e `projeto/`.
fn achar_rlib_local(nome: &str) -> Option<String> {
    let arquivo = format!("lib{nome}.rlib");
    let candidatos = [
        format!("{PASTA_VULKANFOX}/Libraries/Packages/{nome}/{arquivo}"),
        format!("{PASTA_VULKANFOX}/Libraries/Cargo/{nome}/{arquivo}"),
        arquivo.clone(),
        format!("{PASTA_PROJETO}/{arquivo}"),
    ];
    candidatos.into_iter().find(|caminho| Path::new(caminho).is_file())
}

/// A pasta tem alguma `.rlib`?
fn tem_rlib(pasta: &Path) -> bool {
    fs::read_dir(pasta)
        .map(|entradas| {
            entradas
                .flatten()
                .any(|entrada| entrada.path().extension().and_then(|ext| ext.to_str()) == Some("rlib"))
        })
        .unwrap_or(false)
}

/// Pasta `deps` com as crates externas já compiladas (ash, wayland-client...), que as rlibs
/// locais esperam achar. Procura nas dependências de cada lib em `VulkanFox/Libraries/Packages`
/// (e devolve só UMA: crates iguais em pastas diferentes dão E0464) e, por último, em pastas antigas.
fn achar_deps_local(vulkanfox: &Path) -> Option<PathBuf> {
    let packages = vulkanfox.join("Libraries").join("Packages");

    // Pasta única (`Hambster_Window --dependencias-unir`): uma cópia de cada crate, sem conflito.
    let unica = packages.join("deps_unicas");
    if tem_rlib(&unica) {
        return fs::canonicalize(unica).ok();
    }
    if let Ok(entradas) = fs::read_dir(&packages) {
        let mut libs: Vec<PathBuf> = entradas.flatten().map(|entrada| entrada.path()).filter(|p| p.is_dir()).collect();
        libs.sort();

        for perfil in ["debug", "release"] {
            for lib in &libs {
                let deps = lib.join("Packages").join("target").join(perfil).join("deps");
                if deps.is_dir() {
                    return fs::canonicalize(deps).ok();
                }
            }
        }
    }

    // Dependências das opções locais [7] e [9]: ./<nome_da_lib>/Packages/target/<perfil>/deps
    if let Some(atual) = vulkanfox.parent() {
        if let Ok(entradas) = fs::read_dir(atual) {
            let mut pastas: Vec<PathBuf> = entradas
                .flatten()
                .map(|entrada| entrada.path())
                .filter(|p| p.is_dir() && !p.ends_with(PASTA_VULKANFOX) && !p.ends_with(PASTA_PROJETO))
                .collect();
            pastas.sort();
            for perfil in ["debug", "release"] {
                for pasta in &pastas {
                    let deps = pasta.join("Packages").join("target").join(perfil).join("deps");
                    if deps.is_dir() {
                        return fs::canonicalize(deps).ok();
                    }
                }
            }
        }
    }

    let antigas = [
        "projeto/dependencias/target/debug/deps",
        "projeto/dependencias/target/release/deps",
        "projeto/target/debug/deps",
        "projeto/target/release/deps",
        "target/debug/deps",
        "target/release/deps",
    ];
    antigas
        .iter()
        .map(PathBuf::from)
        .find(|caminho| caminho.is_dir())
        .and_then(|caminho| fs::canonicalize(caminho).ok())
}

fn deps_local(vulkanfox: &Path) -> Result<PathBuf, String> {
    if let Some(dir) = achar_deps_local(vulkanfox) {
        println!("\nDependências das rlibs locais: {}", dir.display());
        return Ok(dir);
    }

    let resposta = ler("\nPasta com as dependências compiladas das rlibs (ex.: VulkanFox/Libraries/Packages/<lib>/Packages/target/debug/deps): ");
    let caminho = PathBuf::from(&resposta);
    if resposta.is_empty() || !caminho.is_dir() {
        return Err(
            "pasta de dependências não encontrada. As rlibs locais precisam das crates compiladas junto \
             (compile as engines pela opção [16] para gerá-las em VulkanFox/Libraries/Packages/<lib>/Packages)."
                .into(),
        );
    }
    fs::canonicalize(&caminho).map_err(|erro| erro.to_string())
}

/// Compila o PandaVulkan.rs com rustc em `VulkanFox/Libraries/Packages/panda_vulkan/`
/// (sempre atualizado; é o mesmo arquivo que a opção [16] gera para ele).
/// Sem o fonte, usa uma `libpanda_vulkan.rlib` já compilada (no VulkanFox ou na pasta atual).
fn garantir_panda(vulkanfox: &Path) -> Result<PathBuf, String> {
    let destino_dir = pasta_lib_packages(vulkanfox, "panda_vulkan");
    fs::create_dir_all(&destino_dir).map_err(|erro| erro.to_string())?;
    let saida = destino_dir.join("libpanda_vulkan.rlib");

    if Path::new(ARQUIVO_PANDA).is_file() {
        println!("\nCompilando {ARQUIVO_PANDA} -> {}", saida.display());

        let mut cmd = Command::new("rustc");
        cmd.args(["--edition", "2021", "--crate-type", "lib", "--crate-name", "panda_vulkan", "-O"])
            .arg(ARQUIVO_PANDA)
            .arg("-o")
            .arg(&saida);

        if executar(&mut cmd) {
            return Ok(saida);
        }
        return Err(format!("Erro ao compilar {ARQUIVO_PANDA}."));
    }

    if saida.is_file() {
        return Ok(saida);
    }

    let existente = PathBuf::from("libpanda_vulkan.rlib");
    if existente.is_file() {
        return Ok(env::current_dir().map_err(|erro| erro.to_string())?.join(existente));
    }

    Err(format!(
        "Este arquivo usa panda_vulkan, mas nem {ARQUIVO_PANDA} nem libpanda_vulkan.rlib foram encontrados."
    ))
}

/// Baixa e compila as crates externas com o cargo (em `VulkanFox/Libraries/Packages/<lib>/Packages/`)
/// e devolve os argumentos extras do rustc (`--extern`, `-L`). `lib` é o nome da biblioteca que está
/// sendo compilada.
fn preparar_para_rustc(analise: &Analise, vulkanfox: &Path, pasta_da_lib: &Path) -> Result<Vec<String>, String> {
    let mut extras: Vec<String> = Vec::new();

    if !analise.externas.is_empty() {
        exigir_cargo()?;
        let (release, perfil) = escolher_perfil();

        let dep_dir = pasta_da_lib.join("Packages");
        let alvo_dir = dep_dir.join("target");
        escrever_projeto(&dep_dir, "panda_dependencias", "", false, &linhas_toml(analise))
            .map_err(|erro| format!("Não consegui criar o projeto de dependências: {erro}"))?;

        println!("\nBaixando as dependências com cargo em {}...", dep_dir.display());
        if !cargo_build(&dep_dir, &alvo_dir, release) {
            return Err("Erro ao baixar/compilar as dependências com o cargo.".into());
        }

        let deps_dir = alvo_dir.join(perfil).join("deps");
        for (nome, _) in &analise.externas {
            let rlib = achar_rlib(&deps_dir, nome)
                .ok_or_else(|| format!("rlib da crate `{nome}` não encontrada em {}", deps_dir.display()))?;
            extras.push("--extern".into());
            extras.push(format!("{nome}={}", rlib.display()));
        }
        extras.push("-L".into());
        extras.push(format!("dependency={}", deps_dir.display()));
    }

    if !analise.locais.is_empty() {
        let deps_dir = deps_local(vulkanfox)?;
        for (nome, rlib) in &analise.locais {
            extras.push("--extern".into());
            extras.push(format!("{nome}={rlib}"));

            // Uma rlib local pode depender de outra (ex.: Violin -> hambster_window):
            // o rustc só a acha se a pasta dela estiver no -L.
            let pasta = Path::new(rlib)
                .parent()
                .filter(|pai| !pai.as_os_str().is_empty())
                .map(|pai| pai.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."));
            let busca = format!("dependency={}", pasta.display());
            if !extras.contains(&busca) {
                extras.push("-L".into());
                extras.push(busca);
            }
        }
        if analise.externas.is_empty() {
            extras.push("-L".into());
            extras.push(format!("dependency={}", deps_dir.display()));
        }

        // As rlibs locais (Hambster, engines) dependem do panda_vulkan de
        // `VulkanFox/Libraries/Packages/panda_vulkan/`: o rustc precisa achá-lo mesmo quando
        // este arquivo não usa `panda_vulkan` diretamente.
        let pasta_panda = pasta_lib_packages(vulkanfox, "panda_vulkan");
        if pasta_panda.join("libpanda_vulkan.rlib").is_file() {
            let busca = format!("dependency={}", pasta_panda.display());
            if !extras.contains(&busca) {
                extras.push("-L".into());
                extras.push(busca);
            }
        }
    }

    // O panda_vulkan SEMPRE vem do PandaVulkan.rs (mesma fonte e mesmas opções da opção [16]):
    // assim o hash é o mesmo em todas as rlibs e não há E0460/E0464.
    if analise.usa_panda {
        let rlib = garantir_panda(vulkanfox)?;
        extras.push("--extern".into());
        extras.push(format!("panda_vulkan={}", rlib.display()));
    }

    Ok(extras)
}

// ----------------------------------------------------------------------------
// VulkanFox: base de pastas e Interface principal (opções [18] e [19])
// ----------------------------------------------------------------------------

/// Subpastas criadas dentro de `VulkanFox/` (`create_dir_all` cria também as de cima).
const SUBPASTAS_VULKANFOX: [&str; 8] = [
    "Libraries/Packages",
    "Libraries/Cargo",
    "Libraries/shaders",
    "Screen/0",
    "Filebox/Category/Subject/Models/src",
    "Filebox/Category/Subject/Models/Music",
    "Filebox/Category/Subject/Models/ETC",
    "Music",
];

const LEIA_ME_VULKANFOX: &str = "\
VulkanFox: estrutura base do programa
(`...` nesta lista significa \"etc.\": mais itens do mesmo tipo)

VulkanFox/
VulkanFox/windows.bin
    Linux Executable (ELF): é o Hambster_Window compilado (opção [11] do Rust_Compilator).
    Carrega as instruções de VulkanFox/Libraries/:
    FrontEnd_Vulkan.txt, FrontEnd_Wayland.txt, Style.txt, shaders/ghost.SPIR-V,
    BackEnD.bin, Extras.bin, Basic.bin e EagleHeart.bin.

VulkanFox/Libraries/
    Bibliotecas ou arquivos individuais .rs, .h e .cpp, e as dependências deles.
    Coordena a comunicação entre o backend e o frontend, atualiza os componentes visuais quando o
    estado da aplicação é alterado e sincroniza a renderização do frontend com a execução do backend.
VulkanFox/Libraries/Packages/<lib>/Packages/    dependências da lib (opção [16])
VulkanFox/Libraries/Cargo/<lib>/Packages/       dependências da lib (opção [17])
VulkanFox/Libraries/shaders/                    shaders SPIR-V (ghost.SPIR-V)

VulkanFox/Screen/0/     FrontEnd_Vulkan.txt, FrontEnd_Wayland.txt, Style.txt, BackEnD.bin, Extras.bin
VulkanFox/Screen/1/     ...
VulkanFox/Screen/...    ...

VulkanFox/Filebox/
    Filebox é um tipo de variável (struct declarada no EagleHeart.bin) que lista e lê as pastas,
    se for pedida. Por enquanto só é declarada; o uso vem depois.
VulkanFox/Filebox/Category/Subject/Models/src
VulkanFox/Filebox/Category/Subject/Models/Music
VulkanFox/Filebox/Category/Subject/Models/ETC
VulkanFox/Filebox/...

VulkanFox/Music/
";

/// Cria `VulkanFox/` e as subpastas (e o LEIA-ME.txt, se ainda não existir).
/// Devolve quantas pastas ainda não existiam.
fn criar_base_vulkanfox(base: &Path) -> Result<usize, String> {
    let mut novas = 0;
    let mut todas = vec![base.to_path_buf()];
    todas.extend(SUBPASTAS_VULKANFOX.iter().map(|sub| base.join(sub)));

    for pasta in todas {
        if !pasta.is_dir() {
            novas += 1;
        }
        fs::create_dir_all(&pasta).map_err(|erro| format!("Não consegui criar {}: {erro}", pasta.display()))?;
    }

    let leia_me = base.join("LEIA-ME.txt");
    if !leia_me.exists() {
        fs::write(&leia_me, LEIA_ME_VULKANFOX)
            .map_err(|erro| format!("Não consegui gravar {}: {erro}", leia_me.display()))?;
    }
    Ok(novas)
}

/// Copia os 5 arquivos base de `conf` para `destino`. Devolve (copiados, faltando).
fn copiar_conf(conf: &Path, destino: &Path) -> (Vec<String>, Vec<String>) {
    let mut copiados = Vec::new();
    let mut faltando = Vec::new();

    for nome in ARQUIVOS_BASE {
        let origem = conf.join(nome);
        if !origem.is_file() {
            faltando.push(nome.to_string());
            continue;
        }
        let alvo = destino.join(nome);
        if let Some(pasta) = alvo.parent() {
            let _ = fs::create_dir_all(pasta); // ex.: shaders/
        }
        match fs::copy(&origem, &alvo) {
            Ok(_) => copiados.push(nome.to_string()),
            Err(erro) => faltando.push(format!("{nome} (erro ao copiar: {erro})")),
        }
    }

    (copiados, faltando)
}

/// Opção [18]: cria a base de pastas VulkanFox no diretório atual.
fn criar_base() -> Result<(), String> {
    let base = vulkanfox_raiz()?;
    let novas = criar_base_vulkanfox(&base)?;
    println!("\nBase VulkanFox pronta em {} ({novas} pasta(s) nova(s)).", base.display());
    println!("Veja {}/LEIA-ME.txt para a descrição de cada pasta.", PASTA_VULKANFOX);
    Ok(())
}

/// Opção [19]: Interface principal (estrutura fundamental do programa).
/// Cria a base VulkanFox, copia FrontEnd.txt, Style.txt, BackEnD.bin, Extras.bin e EagleHeart.bin
/// de `conf/` para `VulkanFox/Libraries/` e, se o Hambster_Window já foi compilado, o coloca em
/// `VulkanFox/windows.bin`.
fn interface_principal() -> Result<(), String> {
    let atual = env::current_dir().map_err(|erro| erro.to_string())?;
    let base = atual.join(PASTA_VULKANFOX);
    criar_base_vulkanfox(&base)?;

    let conf = atual.join(PASTA_CONF);
    let libraries = base.join("Libraries");
    if conf.is_dir() {
        let (copiados, faltando) = copiar_conf(&conf, &libraries);
        println!("\nconf/ -> {}", libraries.display());
        for nome in &copiados {
            println!("  copiado:  {nome}");
        }
        for nome in &faltando {
            println!("  faltando: {nome}");
        }
    } else {
        println!("\nPasta {}/ não encontrada: crie-a com os 5 arquivos e rode de novo.", PASTA_CONF);
        println!("  ({})", ARQUIVOS_BASE.join(", "));
    }

    let executavel = atual.join(EXECUTAVEL_HAMBSTER);
    let windows_bin = base.join("windows.bin");
    if executavel.is_file() {
        fs::copy(&executavel, &windows_bin)
            .map_err(|erro| format!("Não consegui criar {}: {erro}", windows_bin.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&windows_bin, fs::Permissions::from_mode(0o755));
        }
        println!("\nwindows.bin: {} -> {}", EXECUTAVEL_HAMBSTER, windows_bin.display());
    } else if windows_bin.exists() {
        println!("\nwindows.bin já existe (nenhum {EXECUTAVEL_HAMBSTER} novo para copiar).");
    } else {
        println!("\n{EXECUTAVEL_HAMBSTER} não encontrado: compile o Hambster_Window pela opção [11] e rode esta opção de novo.");
    }
    Ok(())
}

// ----------------------------------------------------------------------------
// Modos com Cargo ([17] em VulkanFox/Libraries/Cargo; [15] em projeto/)
// ----------------------------------------------------------------------------

/// Opção [17]: monta o projeto Cargo da lib em `VulkanFox/Libraries/Cargo/<lib>/`, baixa as
/// dependências em `.../<lib>/Packages/` e deixa a saída em `.../<lib>/`.
fn modo_automatico(arquivo: &str, nome: &str) -> Result<(), String> {
    exigir_cargo()?;

    let fonte = fs::read_to_string(arquivo).map_err(|erro| format!("Não consegui ler {arquivo}: {erro}"))?;
    let mut analise = analisar(&fonte);
    resolver_desconhecidas(&mut analise, false);
    imprimir_analise(arquivo, &analise);

    let (release, perfil) = escolher_perfil();

    let vulkanfox = vulkanfox_raiz()?;
    let cargo_dir = vulkanfox.join("Libraries").join("Cargo");

    let eh_panda = arquivo == ARQUIVO_PANDA;
    let crate_nome = if eh_panda { "panda_vulkan".to_string() } else { nome_crate(nome) };
    let dir_crate = pasta_lib_cargo(&vulkanfox, &crate_nome);
    let alvo_dir = dir_crate.join("Packages"); // dependências da lib

    let mut deps = linhas_toml(&analise);

    if analise.usa_panda && !eh_panda {
        let fonte_panda = fs::read_to_string(ARQUIVO_PANDA)
            .map_err(|_| format!("Este arquivo usa panda_vulkan, mas {ARQUIVO_PANDA} não está neste diretório."))?;
        escrever_projeto(&cargo_dir.join("panda_vulkan"), "panda_vulkan", &fonte_panda, false, &[])
            .map_err(|erro| erro.to_string())?;
        deps.push(r#"panda_vulkan = { path = "../panda_vulkan" }"#.to_string());
    }

    let binario = tem_main(&fonte);
    escrever_projeto(&dir_crate, &crate_nome, &fonte, binario, &deps).map_err(|erro| erro.to_string())?;

    println!("\nProjeto temporário: {}", dir_crate.display());
    println!("Baixando dependências e compilando com cargo...");

    if !cargo_build(&dir_crate, &alvo_dir, release) {
        return Err("Erro durante a compilação Cargo.".into());
    }

    let (origem, destino): (PathBuf, PathBuf) = if binario {
        (alvo_dir.join(perfil).join(&crate_nome), dir_crate.join(nome))
    } else {
        let nome_lib = format!("lib{crate_nome}.rlib");
        (alvo_dir.join(perfil).join(&nome_lib), dir_crate.join(nome_lib))
    };

    fs::copy(&origem, &destino).map_err(|erro| format!("Não consegui copiar {}: {erro}", origem.display()))?;

    println!("\nCompilação concluída com sucesso!");
    println!("Saída: {}", destino.display());
    if !binario {
        println!(
            "Aviso: a rlib depende das crates compiladas em {}/deps.",
            alvo_dir.join(perfil).display()
        );
        println!("       Para usá-la em outro projeto, prefira declará-la como dependência no Cargo.");
    }
    Ok(())
}

/// Opção [15]: `cargo build` no projeto da pasta atual, com a saída em `projeto/`.
fn modo_cargo() -> Result<(), String> {
    exigir_cargo()?;
    if !Path::new("Cargo.toml").exists() {
        return Err("Cargo.toml não encontrado no diretório atual.\nEntre na pasta raiz do projeto e execute novamente.".into());
    }

    let (release, perfil) = escolher_perfil();
    let projeto = pasta_projeto()?;
    let alvo_dir = projeto.join("target");
    let atual = env::current_dir().map_err(|erro| erro.to_string())?;

    if !cargo_build(&atual, &alvo_dir, release) {
        return Err("Erro durante a compilação Cargo.".into());
    }

    let copiados = copiar_artefatos(&alvo_dir.join(perfil), &projeto);
    println!("\nCompilação Cargo concluída com sucesso!");
    println!("Saída: {}/", projeto.display());
    if copiados.is_empty() {
        println!("(nenhum artefato final para copiar; veja {}/{})", alvo_dir.display(), perfil);
    } else {
        for nome in copiados {
            println!("  - {nome}");
        }
    }
    Ok(())
}

// ----------------------------------------------------------------------------
// Programa principal
// ----------------------------------------------------------------------------

// ----------------------------------------------------------------------------
// Opções "Local" ([1] a [6]): rustc e cargo simples, saída na pasta atual
// ----------------------------------------------------------------------------

/// Opções [1] a [5]: (argumentos do rustc, arquivo de saída). Sem dependências automáticas.
///   [1] rustc <arquivo>                                     (o rustc escolhe o nome do executável)
///   [2] rustc --edition 2021 --crate-type=lib       <arquivo> -o lib<nome>.rlib
///   [3] rustc --edition 2021 --crate-type=cdylib    <arquivo> -o lib<nome>.so
///   [4] rustc --edition 2021 --crate-type=staticlib <arquivo> -o lib<nome>.a
///   [5] rustc --edition 2021 <arquivo> -o <nome>
fn comando_local(opcao: &str, arquivo: &str) -> Option<(Vec<String>, String)> {
    let nome = arquivo.trim_end_matches(".rs");
    let biblioteca = |tipo: &str, extensao: &str| {
        let saida = format!("lib{nome}.{extensao}");
        let args = vec![
            "--edition".to_string(),
            "2021".to_string(),
            format!("--crate-type={tipo}"),
            arquivo.to_string(),
            "-o".to_string(),
            saida.clone(),
        ];
        (args, saida)
    };

    match opcao {
        "1" => Some((vec![arquivo.to_string()], nome.to_string())),
        "2" => Some(biblioteca("lib", "rlib")),
        "3" => Some(biblioteca("cdylib", "so")),
        "4" => Some(biblioteca("staticlib", "a")),
        "5" => Some((
            vec![
                "--edition".to_string(),
                "2021".to_string(),
                arquivo.to_string(),
                "-o".to_string(),
                nome.to_string(),
            ],
            nome.to_string(),
        )),
        _ => None,
    }
}

fn compilar_local(opcao: &str, arquivo: &str) -> Result<(), String> {
    let (args, saida) = comando_local(opcao, arquivo).ok_or("Formato inválido.")?;

    println!("\nCompilando: {arquivo}");
    println!("Saída: {saida}  (na pasta atual)");

    let mut cmd = Command::new("rustc");
    cmd.args(&args);
    if executar(&mut cmd) {
        println!("Compilação concluída com sucesso!");
        Ok(())
    } else {
        Err("Erro durante a compilação.".into())
    }
}

/// Opção [6]: `cargo build` no projeto da pasta atual, com a saída em `Cargo/` (no local).
fn cargo_local() -> Result<(), String> {
    if !existe_comando("cargo") {
        return Err("cargo não foi encontrado. Instale o Rust completo.".into());
    }
    if !Path::new("Cargo.toml").exists() {
        return Err("Cargo.toml não encontrado no diretório atual.\nEntre na pasta raiz do projeto Cargo e execute novamente.".into());
    }

    let alvo = env::current_dir().map_err(|erro| erro.to_string())?.join(PASTA_CARGO_LOCAL);

    println!("\nExecutando: cargo build");
    let mut cmd = Command::new("cargo");
    cmd.arg("build").env("CARGO_TARGET_DIR", &alvo);

    if executar(&mut cmd) {
        println!("Compilação Cargo concluída com sucesso!");
        println!("Saída padrão: {PASTA_CARGO_LOCAL}/debug/");
        Ok(())
    } else {
        Err("Erro durante a compilação Cargo.".into())
    }
}

/// Nome do pacote em `[package]` do Cargo.toml.
fn nome_do_pacote_cargo(cargo_toml: &str) -> Option<String> {
    let mut no_pacote = false;
    for linha in cargo_toml.lines() {
        let linha = linha.trim();
        if linha.starts_with('[') {
            no_pacote = linha == "[package]";
            continue;
        }
        if !no_pacote {
            continue;
        }
        if let Some(resto) = linha.strip_prefix("name") {
            if let Some(valor) = resto.trim_start().strip_prefix('=') {
                let nome = valor.trim().trim_matches('"').trim_matches('\'');
                if !nome.is_empty() {
                    return Some(nome.to_string());
                }
            }
        }
    }
    None
}

/// Opção [8]: como a [6], mas o cargo baixa as dependências necessárias (`cargo fetch`) e depois
/// compila, com as dependências e a saída em `<nome_da_lib>/Packages/` (nome_da_lib = nome do pacote).
fn cargo_com_dependencias() -> Result<(), String> {
    exigir_cargo()?;
    if !Path::new("Cargo.toml").exists() {
        return Err("Cargo.toml não encontrado no diretório atual.\nEntre na pasta raiz do projeto Cargo e execute novamente.".into());
    }

    let texto = fs::read_to_string("Cargo.toml").map_err(|erro| format!("Não consegui ler o Cargo.toml: {erro}"))?;
    let atual = env::current_dir().map_err(|erro| erro.to_string())?;
    let nome = nome_do_pacote_cargo(&texto)
        .or_else(|| atual.file_name().map(|pasta| pasta.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "projeto".to_string());
    let lib = nome_crate(&nome);
    let alvo = atual.join(&lib).join("Packages");

    println!("\nBaixando as dependências de {lib}: cargo fetch");
    let mut baixar = Command::new("cargo");
    baixar.arg("fetch");
    if !executar(&mut baixar) {
        return Err("Erro ao baixar as dependências (cargo fetch).".into());
    }

    println!("\nExecutando: cargo build (dependências e saída em {lib}/Packages/)");
    let mut cmd = Command::new("cargo");
    cmd.arg("build").env("CARGO_TARGET_DIR", &alvo);
    if executar(&mut cmd) {
        println!("Compilação Cargo concluída com sucesso!");
        println!("Saída padrão: {lib}/Packages/debug/");
        Ok(())
    } else {
        Err("Erro durante a compilação Cargo.".into())
    }
}

// ----------------------------------------------------------------------------
// Menu (laço do-while até a opção [50])
// ----------------------------------------------------------------------------

fn imprimir_menu() {
    println!("\nCompilar em:");
    println!("[0]  - - - 🏠 Local - - -");
    println!("[1]  executável (rustc)");
    println!("[2]  rlib       (.rlib)");
    println!("[3]  dinâmica   (.so)");
    println!("[4]  estática   (.a)");
    println!("[5]  executável (rustc --edition 2021)");
    println!("[6]  📦 Cargo   (cargo build; saída em {PASTA_CARGO_LOCAL}/)");
    println!("[7]  executável (rustc --edition 2021; dependências em <nome_da_lib>/Packages/)");
    println!("[8]  📦 Cargo   (cargo fetch + cargo build; dependências em <nome_da_lib>/Packages/)");
    println!("[9]  rlib       (.rlib; dependências em <nome_da_lib>/Packages/)");
    println!("[10] - - - MODO PANDA 🐼 - - -");
    println!("[11] executável (rustc)");
    println!("[12] rlib       (.rlib; dependências em VulkanFox/Libraries/Packages/<nome_da_lib>/Packages/)");
    println!("[13] dinâmica   (.so)");
    println!("[14] estática   (.a)");
    println!("[15] Cargo      (cargo build; saída em projeto/)");
    println!("[16] Biblioteca Panda (rustc, Rust 2021; saída em VulkanFox/Libraries/Packages/<lib>/)");
    println!("[17] Automático: projeto Cargo em VulkanFox/Libraries/Cargo/<lib>/ com dependências baixadas");
    println!("[18] Criar a base VulkanFox (pastas)");
    println!("[19] Interface principal: copiar conf/ para VulkanFox/Libraries e criar o windows.bin");
    println!("[20] PANDA MODO DE ORDEM AUTOMÁTICA: compila tudo na ordem certa, de uma vez");
    println!("[50] fechar");
    println!("\nAs opções de 1 a 6 salvam no local, sem dependências. As [7] e [9] baixam as dependências em ./<nome_da_lib>/Packages/;");
    println!("a [8] faz o cargo baixá-las. As opções com rustc do modo Panda ([11] a [14] e [16])");
    println!("baixam sozinhas as dependências, em VulkanFox/Libraries/Packages/<lib>/Packages/.");
}

/// Lista os `.rs` da pasta atual e pergunta qual compilar.
fn escolher_arquivo() -> Result<String, String> {
    let arquivos = listar_rs().map_err(|erro| format!("Não consegui listar o diretório: {erro}"))?;
    if arquivos.is_empty() {
        return Err("Nenhum arquivo .rs encontrado no diretório atual.".into());
    }

    println!("\nArquivos Rust encontrados:");
    for (indice, arquivo) in arquivos.iter().enumerate() {
        println!("[{}] {}", indice + 1, arquivo);
    }

    let escolha: usize = ler("Selecione o arquivo: ")
        .parse()
        .map_err(|_| "Seleção inválida.".to_string())?;
    if escolha < 1 || escolha > arquivos.len() {
        return Err("Seleção inválida.".into());
    }
    Ok(arquivos[escolha - 1].clone())
}

/// Executa UMA opção do menu (o [50] é tratado pelo laço). [0] e [10] são separadores: não fazem nada.
fn executar_opcao(opcao: &str) -> Result<(), String> {
    match opcao {
        "0" | "10" => Ok(()),
        "1" | "2" | "3" | "4" | "5" => {
            let arquivo = escolher_arquivo()?;
            compilar_local(opcao, &arquivo)
        }
        "6" => cargo_local(),
        // [7] = [5] com dependências automáticas; [9] = [12] com as dependências na pasta local da lib
        "7" => {
            let arquivo = escolher_arquivo()?;
            compilar_arquivo_em("11", &arquivo, DepsEm::Local)
        }
        "8" => cargo_com_dependencias(),
        "9" => {
            let arquivo = escolher_arquivo()?;
            compilar_arquivo_em("12", &arquivo, DepsEm::Local)
        }
        "11" | "12" | "13" | "14" | "16" | "17" => {
            let arquivo = escolher_arquivo()?;
            compilar_arquivo(opcao, &arquivo)
        }
        "15" => modo_cargo(),
        "18" => criar_base(),
        "19" => interface_principal(),
        "20" => modo_ordem_automatica(),
        _ => Err("Formato inválido.".into()),
    }
}

/// O laço do menu, estilo do-while: mostra o menu, lê a opção, executa e repete, até a opção [50].
/// Um erro numa opção é mostrado e o menu volta. Fim da entrada (3 linhas vazias seguidas) também encerra.
fn ciclo_do_menu(
    mostrar_menu: &dyn Fn(),
    ler_opcao: &mut dyn FnMut(&str) -> String,
    executar: &mut dyn FnMut(&str) -> Result<(), String>,
) {
    let mut vazias = 0;

    loop {
        mostrar_menu();
        let opcao = ler_opcao("Escolha o tipo de compilação (50 = fechar): ");

        if opcao.is_empty() {
            vazias += 1;
            if vazias >= 3 {
                println!("\nEntrada encerrada.");
                break;
            }
            continue;
        }
        vazias = 0;

        if opcao == "50" {
            println!("Fechando.");
            break;
        }

        if let Err(erro) = executar(&opcao) {
            eprintln!("Erro: {erro}");
        }
    }
}

fn executar_programa() -> Result<(), String> {
    if !existe_comando("rustc") {
        return Err("rustc não foi encontrado. Instale o compilador Rust primeiro.".into());
    }

    ciclo_do_menu(
        &imprimir_menu,
        &mut |pergunta: &str| ler(pergunta),
        &mut |opcao: &str| executar_opcao(opcao),
    );
    Ok(())
}

/// Compila UM arquivo com a opção `formato` ("11", "12", "13", "14", "16" ou "17"). É o que as opções
/// do menu fazem depois de escolher o arquivo, e o que a opção [20] repete em cada passo.
fn compilar_arquivo(formato: &str, arquivo: &str) -> Result<(), String> {
    compilar_arquivo_em(formato, arquivo, DepsEm::Vulkanfox)
}

/// Onde ficam as dependências (`Packages/`) de uma lib compilada com dependências automáticas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DepsEm {
    /// `VulkanFox/Libraries/Packages/<nome_da_lib>/Packages/`: modo Panda ([11] a [14], [16], [20]).
    Vulkanfox,
    /// `./<nome_da_lib>/Packages/`: opções locais [7] e [9].
    Local,
}

/// A pasta da lib: dentro dela, `Packages/` guarda as dependências.
fn pasta_da_lib(deps_em: DepsEm, vulkanfox: &Path, lib: &str) -> Result<PathBuf, String> {
    match deps_em {
        DepsEm::Vulkanfox => Ok(pasta_lib_packages(vulkanfox, lib)),
        DepsEm::Local => Ok(env::current_dir().map_err(|erro| erro.to_string())?.join(lib)),
    }
}

/// O mesmo que `compilar_arquivo`, escolhendo onde as dependências ficam.
fn compilar_arquivo_em(formato: &str, arquivo: &str, deps_em: DepsEm) -> Result<(), String> {
    let nome = arquivo.trim_end_matches(".rs").to_string();
    let vulkanfox = vulkanfox_raiz()?;

    // Argumentos do rustc (sem as dependências e sem o `-o`) e o nome do arquivo de saída.
    let (mut args, saida): (Vec<String>, String) = match formato {
        "12" | "13" | "14" => {
            let (tipo, extensao) = match formato {
                "12" => ("lib", "rlib"),
                "13" => ("cdylib", "so"),
                _ => ("staticlib", "a"),
            };
            let args = vec![
                "--edition".into(),
                "2021".into(),
                format!("--crate-type={tipo}"),
                "--crate-name".into(),
                nome_crate(&nome),
                arquivo.to_string(),
            ];
            (args, format!("lib{nome}.{extensao}"))
        }
        "11" => (vec!["--edition".into(), "2021".into(), arquivo.to_string()], nome.clone()),
        "16" => {
            let crate_nome = if arquivo == ARQUIVO_PANDA { "panda_vulkan".to_string() } else { nome_crate(&nome) };
            // A biblioteca vai para VulkanFox/Libraries/Packages/<lib>/lib<lib>.rlib
            let pasta_saida = pasta_lib_packages(&vulkanfox, &crate_nome);
            fs::create_dir_all(&pasta_saida).map_err(|erro| format!("Não consegui criar {}: {erro}", pasta_saida.display()))?;
            let saida = pasta_saida.join(format!("lib{crate_nome}.rlib")).display().to_string();
            let args = vec![
                "--edition".into(),
                "2021".into(),
                "--crate-type".into(),
                "lib".into(),
                "--crate-name".into(),
                crate_nome,
                "-O".into(),
                arquivo.to_string(),
            ];
            (args, saida)
        }
        "17" => return modo_automatico(arquivo, &nome),
        _ => return Err("Formato inválido.".into()),
    };

    // 📥 Dependências automáticas para o rustc
    let fonte = fs::read_to_string(arquivo).map_err(|erro| format!("Não consegui ler {arquivo}: {erro}"))?;
    let principal = formato == "11" && fonte.contains("cfg(principal)");
    let fonte_analise = if formato == "11" { fonte.clone() } else { remover_secao_principal(&fonte) };
    let mut analise = analisar(&fonte_analise);
    resolver_desconhecidas(&mut analise, true);

    if !analise.externas.is_empty() || analise.usa_panda || !analise.locais.is_empty() {
        imprimir_analise(arquivo, &analise);
        let crate_lib = if formato == "16" && arquivo == ARQUIVO_PANDA { "panda_vulkan".to_string() } else { nome_crate(&nome) };
        let pasta = pasta_da_lib(deps_em, &vulkanfox, &crate_lib)?;
        args.extend(preparar_para_rustc(&analise, &vulkanfox, &pasta)?);
    }

    if principal {
        println!("\nPrograma principal: compilando com --cfg principal.");
        args.push("--cfg".into());
        args.push("principal".into());
    }

    args.push("-o".into());
    args.push(saida.clone());

    println!("\nCompilando: {arquivo}");
    println!("Saída: {saida}");

    let mut cmd = Command::new("rustc");
    cmd.args(&args);

    if executar(&mut cmd) {
        println!("Compilação concluída com sucesso!");
        Ok(())
    } else {
        println!("\nDica: se o erro citar várias versões da mesma crate (E0464), apague a pasta");
        println!("      {PASTA_VULKANFOX}/Libraries/Packages e compile tudo de novo, na ordem.");
        Err("Erro durante a compilação.".into())
    }
}

// ----------------------------------------------------------------------------
// PANDA MODO DE ORDEM AUTOMÁTICA (opção [20])
// ----------------------------------------------------------------------------

/// Passos, na ordem certa: (arquivo, opção, descrição, obrigatório).
/// Cada passo depende dos anteriores (mesmo PandaVulkan em todas as rlibs).
const ORDEM_AUTOMATICA: [(&str, &str, &str, bool); 7] = [
    ("PandaVulkan.rs", "16", "biblioteca das linguagens", true),
    ("Hambster_Window.rs", "16", "biblioteca do Hambster (todo o Wayland)", true),
    ("Wayland_Engine_Violin.rs", "16", "engine real, sem Cargo", true),
    ("Wayland_Engine_Trumpet.rs", "16", "engine real, versão Cargo", true),
    ("Wayland_Simulador_Engine_Guitar.rs", "16", "engine simulada", true),
    ("Hambster_Window.rs", "11", "executável (ELF) do Hambster", true),
    ("Compilador_PandaVulkan.rs", "11", "compilador das linguagens (opcional)", false),
];

/// Monta o plano: os passos cujo arquivo existe, na ordem. Se faltar algum arquivo obrigatório,
/// devolve a lista dos que faltam (sem repetir).
fn plano_ordem_automatica(
    existe: &dyn Fn(&str) -> bool,
) -> Result<Vec<(&'static str, &'static str, &'static str)>, Vec<String>> {
    let mut plano = Vec::new();
    let mut faltando: Vec<String> = Vec::new();

    for (arquivo, opcao, descricao, obrigatorio) in ORDEM_AUTOMATICA {
        if existe(arquivo) {
            plano.push((arquivo, opcao, descricao));
        } else if obrigatorio && !faltando.iter().any(|nome| nome == arquivo) {
            faltando.push(arquivo.to_string());
        }
    }

    if faltando.is_empty() {
        Ok(plano)
    } else {
        Err(faltando)
    }
}

/// Opção [20]: compila tudo, na ordem, parando no primeiro erro. Pergunta debug/release uma vez só.
fn modo_ordem_automatica() -> Result<(), String> {
    println!("\n🐼 PANDA MODO DE ORDEM AUTOMÁTICA");

    let plano = plano_ordem_automatica(&|arquivo| Path::new(arquivo).is_file())
        .map_err(|faltando| format!("faltam estes arquivos na pasta atual: {}", faltando.join(", ")))?;

    println!("Passos:");
    for (indice, (arquivo, opcao, descricao)) in plano.iter().enumerate() {
        println!("  {}) {arquivo}  opção [{opcao}]  {descricao}", indice + 1);
    }
    println!();

    // O mesmo perfil em todos os passos; no fim ele é limpo e as outras opções voltam a perguntar.
    let perfil = escolher_perfil();
    definir_perfil(Some(perfil));
    let resultado = rodar_passos(&plano);
    definir_perfil(None);
    resultado?;

    println!("\n✅ Ordem automática concluída ({} passos).", plano.len());
    println!("Executável: ./{EXECUTAVEL_HAMBSTER}");
    println!("Para criar o VulkanFox/windows.bin e copiar a pasta conf/, use a opção [19].");
    Ok(())
}

/// Roda os passos do plano, em ordem; o primeiro erro para tudo.
fn rodar_passos(plano: &[(&'static str, &'static str, &'static str)]) -> Result<(), String> {
    let total = plano.len();
    for (indice, (arquivo, opcao, descricao)) in plano.iter().enumerate() {
        println!("\n══ Passo {}/{total}: {arquivo} (opção [{opcao}]: {descricao}) ══", indice + 1);
        if let Err(erro) = compilar_arquivo(opcao, arquivo) {
            println!("\nParou no passo {}/{total} ({arquivo}).", indice + 1);
            return Err(erro);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match executar_programa() {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("Erro: {mensagem}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_crate_normaliza_o_nome_do_arquivo() {
        assert_eq!(nome_crate("Wayland_Engine_Violin"), "wayland_engine_violin");
        assert_eq!(nome_crate("meu-app v2"), "meu_app_v2");
        assert_eq!(nome_crate("9lives"), "c_9lives");
        assert_eq!(nome_crate(""), "crate_panda");
    }

    #[test]
    fn raizes_use_pega_o_primeiro_segmento() {
        let fonte = "use ash::{khr, vk};\n    use wayland_client::Connection;\npub use std::fmt;\n// use comentario::x;\nuse {a, b};\nextern crate libc;\n";
        let raizes = raizes_use(fonte);
        assert!(raizes.contains("ash"));
        assert!(raizes.contains("wayland_client"));
        assert!(raizes.contains("std"));
        assert!(raizes.contains("libc"));
        assert!(!raizes.contains("comentario"));
    }

    #[test]
    fn modulos_locais_nao_viram_dependencias() {
        let fonte = "pub mod gpu {\n    use ash::vk;\n}\nmod wayland {}\n";
        let locais = modulos_locais(fonte);
        assert!(locais.contains("gpu"));
        assert!(locais.contains("wayland"));
        assert!(!locais.contains("ash"));
    }

    #[test]
    fn tem_main_distingue_biblioteca_de_binario() {
        assert!(tem_main("fn main() {}"));
        assert!(tem_main("    pub fn main() {}"));
        assert!(!tem_main("pub fn initialize() {}"));
    }

    #[test]
    fn secao_principal_sai_da_analise_da_biblioteca() {
        let fonte = "use panda_vulkan::wayland_env;\n// principal:inicio\nuse wayland_engine_violin::Violin;\n// principal:fim\nuse std::fmt;\n";
        let limpo = remover_secao_principal(fonte);
        assert!(limpo.contains("panda_vulkan"));
        assert!(limpo.contains("std::fmt"));
        assert!(!limpo.contains("wayland_engine_violin"));

        let raizes = raizes_use(&limpo);
        assert!(!raizes.contains("wayland_engine_violin"));
        assert!(raizes_use(fonte).contains("wayland_engine_violin"));
    }

    #[test]
    fn nome_do_pacote_vem_do_cargo_toml() {
        let cargo = "[package]\nname = \"minha-lib\"\nversion = \"0.1.0\"\n\n[dependencies]\nname = \"nao_e_este\"\n";
        assert_eq!(nome_do_pacote_cargo(cargo), Some("minha-lib".to_string()));
        assert_eq!(nome_crate("minha-lib"), "minha_lib");

        // `name_extra` antes do `name` não atrapalha; aspas simples também valem
        let outro = "[package]\nname_extra = 1\nname='abc'\n";
        assert_eq!(nome_do_pacote_cargo(outro), Some("abc".to_string()));

        assert_eq!(nome_do_pacote_cargo("[dependencies]\nname = \"x\"\n"), None);
        assert_eq!(nome_do_pacote_cargo(""), None);
    }

    #[test]
    fn dependencias_ficam_em_vulkanfox_ou_na_pasta_local_da_lib() {
        let base = Path::new("/tmp/projeto_x/VulkanFox");
        assert_eq!(
            pasta_da_lib(DepsEm::Vulkanfox, base, "minha_lib").unwrap(),
            PathBuf::from("/tmp/projeto_x/VulkanFox/Libraries/Packages/minha_lib")
        );

        let local = pasta_da_lib(DepsEm::Local, base, "minha_lib").unwrap();
        assert!(local.ends_with("minha_lib"));
        assert!(!local.to_string_lossy().contains("VulkanFox"));
        // as dependências de uma lib são sempre `<pasta da lib>/Packages`
        assert!(local.join("Packages").ends_with("minha_lib/Packages"));
    }

    #[test]
    fn deps_das_opcoes_locais_sao_achadas_em_nome_da_lib_packages() {
        let dir = env::temp_dir().join(format!("vulkanfox_local_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("minha_lib/Packages/target/debug/deps")).unwrap();

        // sem VulkanFox: vale ./<nome_da_lib>/Packages/target/<perfil>/deps
        let achada = achar_deps_local(&dir.join("VulkanFox")).expect("deveria achar a pasta local");
        assert!(achada.ends_with("minha_lib/Packages/target/debug/deps"));

        // com a pasta do VulkanFox, ela vem primeiro
        fs::create_dir_all(dir.join("VulkanFox/Libraries/Packages/outra/Packages/target/debug/deps")).unwrap();
        let achada = achar_deps_local(&dir.join("VulkanFox")).unwrap();
        assert!(achada.ends_with("outra/Packages/target/debug/deps"));
        let _ = fs::remove_dir_all(&dir);
    }

    fn textos(itens: &[&str]) -> Vec<String> {
        itens.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn opcoes_locais_montam_o_comando_do_rustc() {
        // [1] rustc "$arquivo": sem --edition e sem -o
        let (args, saida) = comando_local("1", "hello.rs").unwrap();
        assert_eq!(args, textos(&["hello.rs"]));
        assert_eq!(saida, "hello");

        // [2] [3] [4]: --edition 2021 --crate-type=<tipo> -o lib<nome>.<ext>
        let (args, saida) = comando_local("2", "minha.rs").unwrap();
        assert_eq!(args, textos(&["--edition", "2021", "--crate-type=lib", "minha.rs", "-o", "libminha.rlib"]));
        assert_eq!(saida, "libminha.rlib");

        let (args, saida) = comando_local("3", "minha.rs").unwrap();
        assert_eq!(args, textos(&["--edition", "2021", "--crate-type=cdylib", "minha.rs", "-o", "libminha.so"]));
        assert_eq!(saida, "libminha.so");

        let (args, saida) = comando_local("4", "minha.rs").unwrap();
        assert_eq!(args, textos(&["--edition", "2021", "--crate-type=staticlib", "minha.rs", "-o", "libminha.a"]));
        assert_eq!(saida, "libminha.a");

        // [5] executável com --edition 2021: -o <nome>
        let (args, saida) = comando_local("5", "minha.rs").unwrap();
        assert_eq!(args, textos(&["--edition", "2021", "minha.rs", "-o", "minha"]));
        assert_eq!(saida, "minha");

        // separadores, Cargo e opções do Panda não são comandos locais
        for outra in ["0", "6", "10", "11", "50", "x"] {
            assert!(comando_local(outra, "minha.rs").is_none(), "{outra}");
        }
    }

    #[test]
    fn o_menu_repete_ate_a_opcao_50() {
        use std::cell::Cell;

        let mostrado = Cell::new(0);
        let mostrar = || mostrado.set(mostrado.get() + 1);
        let mut respostas = ["0", "10", "99", "50", "1"].into_iter();
        let mut ler_opcao = |_: &str| respostas.next().unwrap_or("").to_string();
        let mut vistas: Vec<String> = Vec::new();
        let mut executar = |opcao: &str| -> Result<(), String> {
            vistas.push(opcao.to_string());
            Ok(())
        };

        ciclo_do_menu(&mostrar, &mut ler_opcao, &mut executar);

        // executou 0, 10 e 99; parou no 50 e nunca chegou ao "1"
        assert_eq!(vistas, textos(&["0", "10", "99"]));
        assert_eq!(mostrado.get(), 4); // do-while: mostra o menu antes de cada leitura
    }

    #[test]
    fn o_menu_mostra_pelo_menos_uma_vez_e_um_erro_nao_fecha() {
        use std::cell::Cell;

        // do-while: mesmo que a primeira resposta seja 50, o menu apareceu uma vez
        let mostrado = Cell::new(0);
        let mostrar = || mostrado.set(mostrado.get() + 1);
        let mut so_50 = ["50"].into_iter();
        let mut ler_50 = |_: &str| so_50.next().unwrap_or("").to_string();
        let mut nunca = |_: &str| -> Result<(), String> { panic!("não deveria executar nada") };
        ciclo_do_menu(&mostrar, &mut ler_50, &mut nunca);
        assert_eq!(mostrado.get(), 1);

        // erro numa opção: mostra e continua até o 50
        let mut respostas = ["1", "1", "50"].into_iter();
        let mut ler_opcao = |_: &str| respostas.next().unwrap_or("").to_string();
        let mut chamadas = 0;
        let mut falha = |_: &str| -> Result<(), String> {
            chamadas += 1;
            Err("deu errado".to_string())
        };
        ciclo_do_menu(&|| {}, &mut ler_opcao, &mut falha);
        assert_eq!(chamadas, 2);
    }

    #[test]
    fn o_menu_encerra_quando_a_entrada_acaba() {
        let mut vazio = |_: &str| String::new();
        let mut nunca = |_: &str| -> Result<(), String> { panic!("não deveria executar nada") };
        ciclo_do_menu(&|| {}, &mut vazio, &mut nunca); // 3 linhas vazias seguidas: sai
    }

    #[test]
    fn perfil_da_ordem_automatica_e_limpo_no_fim() {
        definir_perfil(Some((true, "release")));
        assert_eq!(escolher_perfil(), (true, "release"));
        definir_perfil(Some((false, "debug")));
        assert_eq!(escolher_perfil(), (false, "debug"));
        definir_perfil(None);
        assert!(PERFIL_ESCOLHIDO.lock().unwrap().is_none());
    }

    #[test]
    fn ordem_automatica_segue_a_ordem_e_acusa_arquivos_faltando() {
        let todos = |_: &str| true;
        let plano = plano_ordem_automatica(&todos).unwrap();
        assert_eq!(plano.len(), 7);
        assert_eq!(plano[0].0, "PandaVulkan.rs");

        let pos = |nome: &str, opcao: &str| {
            plano
                .iter()
                .position(|(arquivo, op, _)| *arquivo == nome && *op == opcao)
                .unwrap()
        };
        assert!(pos("PandaVulkan.rs", "16") < pos("Hambster_Window.rs", "16"));
        assert!(pos("Hambster_Window.rs", "16") < pos("Wayland_Engine_Violin.rs", "16"));
        assert!(pos("Wayland_Simulador_Engine_Guitar.rs", "16") < pos("Hambster_Window.rs", "11"));

        // o Hambster aparece em dois passos, mas só é acusado uma vez
        let sem_hambster = |arquivo: &str| arquivo != "Hambster_Window.rs";
        assert_eq!(
            plano_ordem_automatica(&sem_hambster).unwrap_err(),
            vec!["Hambster_Window.rs".to_string()]
        );

        // o Compilador_PandaVulkan é opcional
        let sem_compilador = |arquivo: &str| arquivo != "Compilador_PandaVulkan.rs";
        assert_eq!(plano_ordem_automatica(&sem_compilador).unwrap().len(), 6);
    }

    #[test]
    fn caminhos_das_libs_ficam_em_vulkanfox() {
        let base = Path::new("VulkanFox");
        assert_eq!(
            pasta_lib_packages(base, "wayland_engine_violin"),
            PathBuf::from("VulkanFox/Libraries/Packages/wayland_engine_violin")
        );
        assert_eq!(
            pasta_lib_cargo(base, "panda_vulkan"),
            PathBuf::from("VulkanFox/Libraries/Cargo/panda_vulkan")
        );
    }

    #[test]
    fn base_vulkanfox_cria_as_pastas_e_e_idempotente() {
        let dir = env::temp_dir().join(format!("vulkanfox_base_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let base = dir.join("VulkanFox");

        let novas = criar_base_vulkanfox(&base).unwrap();
        assert!(novas >= 8);
        for sub in SUBPASTAS_VULKANFOX {
            assert!(base.join(sub).is_dir(), "faltou {sub}");
        }
        assert!(base.join("Libraries").is_dir());
        assert!(base.join("LEIA-ME.txt").is_file());

        assert_eq!(criar_base_vulkanfox(&base).unwrap(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn copiar_conf_separa_copiados_e_faltando() {
        let dir = env::temp_dir().join(format!("vulkanfox_conf_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let conf = dir.join("conf");
        let destino = dir.join("Libraries");
        fs::create_dir_all(conf.join("shaders")).unwrap();
        fs::create_dir_all(&destino).unwrap();
        fs::write(conf.join("FrontEnd_Vulkan.txt"), "a").unwrap();
        fs::write(conf.join("EagleHeart.bin"), "b").unwrap();
        fs::write(conf.join("shaders/ghost.SPIR-V"), "c").unwrap();

        let (copiados, faltando) = copiar_conf(&conf, &destino);
        assert_eq!(
            copiados,
            vec!["FrontEnd_Vulkan.txt".to_string(), "shaders/ghost.SPIR-V".to_string(), "EagleHeart.bin".to_string()]
        );
        assert_eq!(
            faltando,
            vec![
                "FrontEnd_Wayland.txt".to_string(),
                "Style.txt".to_string(),
                "BackEnD.bin".to_string(),
                "Extras.bin".to_string(),
                "Basic.bin".to_string(),
            ]
        );
        assert!(destino.join("EagleHeart.bin").is_file());
        assert!(destino.join("shaders/ghost.SPIR-V").is_file()); // a subpasta shaders/ é criada
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pasta_unica_de_dependencias_tem_prioridade() {
        let dir = env::temp_dir().join(format!("vulkanfox_unica_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let base = dir.join("VulkanFox");
        fs::create_dir_all(base.join("Libraries/Packages/wayland_engine_violin/Packages/target/debug/deps")).unwrap();

        // sem a pasta única: vale a deps da lib
        let da_lib = achar_deps_local(&base).unwrap();
        assert!(da_lib.ends_with("wayland_engine_violin/Packages/target/debug/deps"));

        // com uma rlib dentro de deps_unicas: ela passa a valer
        let unica = base.join("Libraries/Packages/deps_unicas");
        fs::create_dir_all(&unica).unwrap();
        assert_eq!(achar_deps_local(&base).unwrap(), da_lib); // vazia não conta
        fs::write(unica.join("libash-aaa111.rlib"), b"x").unwrap();
        assert!(achar_deps_local(&base).unwrap().ends_with("Libraries/Packages/deps_unicas"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deps_da_lib_sao_achadas_em_packages() {
        let dir = env::temp_dir().join(format!("vulkanfox_deps_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let base = dir.join("VulkanFox");
        let deps = base.join("Libraries/Packages/wayland_engine_violin/Packages/target/debug/deps");
        fs::create_dir_all(&deps).unwrap();

        let achada = achar_deps_local(&base).expect("deveria achar as dependências");
        assert!(achada.ends_with("wayland_engine_violin/Packages/target/debug/deps"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nome_da_linha_troca_hifen_por_underscore() {
        assert_eq!(nome_da_linha(r#"wayland-client = "0.31""#), Some("wayland_client".to_string()));
        assert_eq!(nome_da_linha("= 1"), None);
    }

    #[test]
    fn analisar_detecta_o_violin() {
        let fonte = "\
use panda_vulkan::wayland_env;
use wayland_client::Connection;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;
pub mod gpu {
    use ash::{khr, vk};
    use super::Algo;
}
use serde::Serialize;
";
        let analise = analisar(fonte);
        let nomes: Vec<&str> = analise.externas.iter().map(|(nome, _)| nome.as_str()).collect();

        assert!(analise.usa_panda);
        assert!(nomes.contains(&"wayland_client"));
        assert!(nomes.contains(&"wayland_protocols"));
        assert!(nomes.contains(&"ash"));
        assert_eq!(analise.extras, vec![BACKEND_SYSTEM.to_string()]);
        assert_eq!(analise.desconhecidas, vec!["serde".to_string()]);
    }

    #[test]
    fn linhas_toml_inclui_o_backend_system() {
        let analise = analisar("use wayland_client::Connection;\n");
        let linhas = linhas_toml(&analise);
        assert!(linhas.iter().any(|linha| linha.starts_with("wayland-client")));
        assert!(linhas.iter().any(|linha| linha.contains("client_system")));
    }

    #[test]
    fn achar_rlib_escolhe_o_arquivo_certo() {
        let dir = env::temp_dir().join(format!("panda_teste_rlib_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("libash-abc123.rlib"), b"x").unwrap();
        fs::write(dir.join("libash_outra-zzz.rlib"), b"x").unwrap();
        fs::write(dir.join("libwayland_client-111.rlib"), b"x").unwrap();

        let ash = achar_rlib(&dir, "ash").unwrap();
        assert!(ash.ends_with("libash-abc123.rlib"));
        assert!(achar_rlib(&dir, "wayland_client").is_some());
        assert!(achar_rlib(&dir, "inexistente").is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
