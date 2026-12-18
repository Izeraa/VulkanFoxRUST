
#![allow(dead_code)]

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// ============================================================================
// ☎️ CENTRAL TELEFÔNICA DO VULKANFOX — REGISTRO DAS CONEXÕES
//
// Build.rs é a central: conhece o mapa do projeto, registra cada telefone
// com #[path] e coordena as chamadas entre os subsistemas.
//
// Cada pasta/subsistema mantém seu próprio Conexão+Nome.rs: esse arquivo é o
// telefone da pasta. Ele conhece os caminhos concretos, manifests, arquivos,
// comandos e operações que pertencem ao próprio subsistema, e expõe ao Build
// uma interface Rust pequena e explícita.
//
// Regra de dependência:
//   - Build.rs conhece e chama as conexões.
//   - Uma conexão conhece os detalhes internos da própria pasta.
//   - Uma pasta não precisa conhecer o caminho físico de outra pasta.
//   - Conexões não devem chamar umas às outras diretamente; a comunicação
//     entre subsistemas passa pela central (Build.rs).
//
// Se uma pasta mudar de endereço, o registro #[path] desta central é o ponto
// de ligação que precisa ser atualizado. Os caminhos internos e comandos do
// subsistema devem continuar encapsulados no respectivo arquivo de conexão.
//
// Conexão*.rs são infraestrutura Rust, não arquivos de autoria da DSL.
// As conexões são módulos de infraestrutura Rust; não são fontes DSL.
// ============================================================================


#[path = "WolfStorm/ConnectionWolfStorm.rs"]
mod connection_wolfstorm;
#[path = "FoxHat/ConexãoFoxHat.rs"]
mod conexao_foxhat;
// Família FoxHat: LynxLogic traduz, SpiderWeb monta o cenário e
// LeopardSkate é a biblioteca de especificações e backend das três
// lógicas do FoxHat (script, script3D, rustscript).
#[path = "Creator/LynxLogic/ConexãoLynxLogic.rs"]
mod conexao_lynxlogic;
#[path = "Creator/SpiderWeb/ConexãoSpiderWeb.rs"]
mod conexao_spiderweb;
#[path = "Creator/LeopardSkate/ConexaoLeopardSkate.rs"]
mod conexao_leopardskate;
#[path = "Hamster/ConexãoHamster.rs"]
mod conexao_hamster;
#[path = "Creator/DogRock/ConnectionDogRock.rs"]
mod connection_dogrock;
#[path = "Creator/AnubisStage/ConexãoAnubisStage.rs"]
mod conexao_anubisstage;
#[path = "Creator/GLSL/ConexãoGLSL.rs"]
mod conexao_glsl;
#[path = "Creator/GLTF/ConexãoGLTF.rs"]
mod conexao_gltf;
#[path = "Creator/UFBX/ConexãoUFBX.rs"]
mod conexao_ufbx;
#[path = "Creator/Blender/ConexãoBlender.rs"]
mod conexao_blender;
#[path = "Creator/RustBlenderMcp/ConexãoMcpBlender.rs"]
mod conexao_mcpblender;
#[path = "Libraries/BaixarRepositorio.rs"]
mod baixar;
#[path = "Libraries/ConexãoLibraries.rs"]
mod conexao_libraries;
#[path = "Libraries/EternalLibraries/ConexãoEternalLibraries.rs"]
mod conexao_eternal_libraries;

// ============================================================
// Squirrel UI Build System — VulkanFox
// ============================================================

const MENU: &str = r#"
═══════════════════════════════════════════════════════
🦊 Squirrel UI Build System — VulkanFox
═══════════════════════════════════════════════════════
OUTPUTS (linha de ativação enviada ao Hamster)

1) 🖼  2DMAX   Squirrel UI 2D MAX — implementation pending

2) 🖼  2D      Squirrel UI 2D — escolher fonte DSL .rs em prebuild/
Layers 151-200    2D_Activate()    → Output/2D

3) 📱 1D      MiniApp
Layers 201-201    1D_Activate()    → Output/1D

4) 💡 9L      LightApps
Layers 202-210    9L_Activate()    → Output/9L

5) 🎮 3D      Games 3D
Layers 1-150      3D_Activate()    → Output/3D

6) 🏗 3DMAX   Edição 3D (200L)
Layers 1-200      200L_Activate()  → Output/3DMAX

UTILITÁRIOS

7) 🔧 Compilar TUDO (6 modos)
8) 🐿 Runtime da Squirrel UI (Hamster)
9) ▶ Executar um modo
10) 🧹 Limpar Output/
11) 📁 Listar outputs
12) 🎨 WolfStormGLSL (presets SPIR-V)
13) ➕ Nova Screen em um modo
14) 🦀 Compile everything (cargo build: Hamster, GLSL, GLTF)
15) ⬇ Baixar UFBX, Blender e Blender MCP

DSL

17) 🐺 WolfStorm — escolher fonte DSL .rs e gerar os .txt
18) 🐾 Ping — testar conexão

0) Sair
═══════════════════════════════════════════════════════
Logs: build.log
Também aceita: Build 2DMAX | 2D | 7 | 14 | 15
"#;

// ============================================================
// Log — build.log
// Todo erro grande vai para o arquivo, não para o terminal (nem para o syslog).
// O arquivo é zerado a cada execução e tem limite de tamanho.
// ============================================================

const LOG_ARQUIVO: &str = "build.log";
/// Tamanho máximo do build.log por execução
const LOG_MAX_BYTES: usize = 5 * 1024 * 1024;
/// Máximo de linhas gravadas por mensagem
const LOG_MAX_LINHAS: usize = 200;
/// Máximo de caracteres por linha
const LOG_MAX_COLUNAS: usize = 500;
/// Linhas de detalhe mostradas no terminal (o resto fica só no arquivo)
const TERMINAL_MAX_LINHAS: usize = 5;

static LOG_BYTES: AtomicUsize = AtomicUsize::new(0);
static LOG_CHEIO: AtomicBool = AtomicBool::new(false);

/// Zera o build.log (chamar uma vez, no início do programa)
fn init_log() {
    LOG_BYTES.store(0, Ordering::Relaxed);
    LOG_CHEIO.store(false, Ordering::Relaxed);
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(LOG_ARQUIVO)
    {
        let _ = writeln!(f, "🦊 Squirrel UI Build System — log iniciado");
    }
}

/// Corta a mensagem em número de linhas e de colunas
fn limitar(msg: &str) -> String {
    let total = msg.lines().count();
    let mut saida = String::new();
    for linha in msg.lines().take(LOG_MAX_LINHAS) {
        if linha.chars().count() > LOG_MAX_COLUNAS {
            saida.extend(linha.chars().take(LOG_MAX_COLUNAS));
            saida.push_str(" […]");
        } else {
            saida.push_str(linha);
        }
        saida.push('\n');
    }
    if total > LOG_MAX_LINHAS {
        saida.push_str(&format!(
            "[…] {} linha(s) omitida(s)\n",
            total - LOG_MAX_LINHAS
        ));
    }
    saida
}

/// Grava no build.log, respeitando os limites. Nunca grava depois de cheio.
fn log_write(msg: &str) {
    if LOG_CHEIO.load(Ordering::Relaxed) {
        return;
    }
    let texto = limitar(msg);
    if texto.is_empty() {
        return;
    }
    let bytes = LOG_BYTES.load(Ordering::Relaxed);
    let (texto, cheio) = if bytes + texto.len() > LOG_MAX_BYTES {
        (
            format!(
                "[!] build.log atingiu o limite de {} MB; o restante não será gravado\n",
                LOG_MAX_BYTES / (1024 * 1024)
            ),
            true,
        )
    } else {
        (texto, false)
    };
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(LOG_ARQUIVO) {
        if f.write_all(texto.as_bytes()).is_ok() {
            LOG_BYTES.fetch_add(texto.len(), Ordering::Relaxed);
        }
    }
    if cheio {
        LOG_CHEIO.store(true, Ordering::Relaxed);
    }
}

fn info(msg: impl AsRef<str>) {
    println!("[✓] {}", msg.as_ref());
    log_write(&format!("[✓] {}", msg.as_ref()));
}

fn warn(msg: impl AsRef<str>) {
    println!("[!] {}", msg.as_ref());
    log_write(&format!("[!] {}", msg.as_ref()));
}

fn err(msg: impl AsRef<str>) {
    println!("[✗] {}", msg.as_ref());
    log_write(&format!("[✗] {}", msg.as_ref()));
}

fn log(msg: impl AsRef<str>) {
    println!("[i] {}", msg.as_ref());
    log_write(&format!("[i] {}", msg.as_ref()));
}

/// Erro com saída longa (ex.: stderr do gcc): o terminal mostra só o começo,
/// e o build.log guarda o texto (limitado).
fn err_com_detalhes(titulo: &str, detalhes: &str) {
    err(titulo);
    let total = detalhes.lines().count();
    for linha in detalhes.lines().take(TERMINAL_MAX_LINHAS) {
        let curta: String = linha.chars().take(LOG_MAX_COLUNAS).collect();
        println!("    {}", curta);
    }
    if total > TERMINAL_MAX_LINHAS {
        println!(
            "    […] {} linha(s) a mais — veja {}",
            total - TERMINAL_MAX_LINHAS,
            LOG_ARQUIVO
        );
    }
    log_write(detalhes);
}

// ============================================================
// Entrada do terminal
// ============================================================

fn ler_entrada(mensagem: &str) -> String {
    print!("{}", mensagem);
    io::stdout().flush().unwrap();

    let mut entrada = String::new();

    io::stdin()
    .read_line(&mut entrada)
    .expect("Erro ao ler entrada");

    entrada.trim().to_string()
}

// ============================================================
// Selecionar arquivo — função reutilizável pelo menu
// ============================================================

fn selecionar_arquivo(
    diretorio: &Path,
    extensao: Option<&str>,
) -> Option<PathBuf> {
    let mut arquivos = Vec::new();

    let entradas = match fs::read_dir(diretorio) {
        Ok(entradas) => entradas,
        Err(erro) => {
            err(format!("Erro ao listar arquivos: {}", erro));
            return None;
        }
    };

    for entrada in entradas {
        let entrada = match entrada {
            Ok(entrada) => entrada,
            Err(erro) => {
                err(format!("Erro ao acessar entrada: {}", erro));
                continue;
            }
        };

        let caminho = entrada.path();

        if !caminho.is_file() {
            continue;
        }

        if let Some(extensao) = extensao {
            let corresponde = caminho
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case(extensao))
                .unwrap_or(false);

            if !corresponde {
                continue;
            }
        }

        arquivos.push(caminho);
    }

    arquivos.sort();

    if arquivos.is_empty() {
        println!("Nenhum arquivo encontrado.");
        return None;
    }

    println!("\nARQUIVOS DISPONÍVEIS\n");

    for (indice, arquivo) in arquivos.iter().enumerate() {
        let nome = arquivo
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();

        println!("[{}] {} ({})", indice + 1, nome, arquivo.display());
    }

    loop {
        let entrada = ler_entrada("\nEscolha um arquivo (0 para voltar): ");

        let numero: usize = match entrada.parse() {
            Ok(numero) => numero,
            Err(_) => {
                println!("Digite um número válido.");
                continue;
            }
        };

        if numero == 0 {
            return None;
        }

        if numero <= arquivos.len() {
            let arquivo = arquivos[numero - 1].clone();

            println!("\nArquivo selecionado: {}\n", arquivo.display());

            return Some(arquivo);
        }

        println!("Opção inválida.");
    }
}

// ============================================================
// Funções de compilação
// ============================================================

/// Resolve a raiz do projeto sem depender do diretório usado para iniciar o Build.
fn raiz_projeto() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let raiz_valida = |p: &Path| p.join("WolfStorm").is_dir() && p.join("Build.rs").is_file();
    if let Some(p) = cwd.ancestors().find(|p| raiz_valida(p)) { return p.to_path_buf(); }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(p) = exe.ancestors().find(|p| raiz_valida(p)) { return p.to_path_buf(); }
    }
    cwd
}

/// Compila a entrada binária da Squirrel. Um erro aqui é registrado pelo chamador;
/// não impede as etapas independentes de geração e empacotamento da UI.
fn compilar_squirrel(root: &Path) -> Option<PathBuf> {
    let manifest = root.join("Hamster/Cargo.toml");
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("Output/.stage/cargo-target"));
    let output = match Command::new("cargo")
        .current_dir(root)
        .arg("build")
        .arg("--release")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--bin")
        .arg("squirrel")
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            err(format!("não consegui iniciar Cargo para compilar squirrel: {error}"));
            return None;
        }
    };
    if !output.status.success() {
        err_com_detalhes(
            "falha ao compilar o executável squirrel",
            &String::from_utf8_lossy(&output.stderr),
        );
        return None;
    }
    let executable = target_dir.join("release/squirrel");
    if !executable.is_file() {
        err(format!("Cargo terminou, mas não encontrei {}", executable.display()));
        return None;
    }
    info("executável squirrel compilado (release)");
    Some(executable)
}

/// Extrai apenas a seção de eventos do arquivo Wayland entregue pelo WolfStorm.
fn extrair_eventos_wayland(texto: &str) -> String {
    let mut ativo = false;
    let mut eventos = Vec::new();
    for linha in texto.lines() {
        let secao = linha.trim();
        if secao.starts_with('[') && secao.ends_with(']') {
            ativo = secao.eq_ignore_ascii_case("[EVENTS]");
            continue;
        }
        if ativo && !secao.is_empty() && !secao.starts_with('#') {
            eventos.push(secao.to_string());
        }
    }
    eventos.join("\n")
}

/// Compila os backends ABI usados pela Screen 0. Cada falha é isolada e logada.
fn preparar_backends_2d(root: &Path, destino: &Path, frontend_wayland: Option<&Path>) {
    let backend_comum = destino.join("Libraries/BackEnd");
    let backend_screen = destino.join("Screen/0/BackEnd");
    if let Err(e) = fs::create_dir_all(&backend_comum).and_then(|_| fs::create_dir_all(&backend_screen)) {
        err(format!("não consegui preparar as pastas dos backends: {e}"));
        return;
    }
    for antigo in ["TurtleBackend.bin", "HareBackend.bin"] {
        if let Err(e) = fs::remove_file(backend_screen.join(antigo)) {
            if e.kind() != io::ErrorKind::NotFound {
                warn(format!("não consegui remover cópia antiga de Screen/0/BackEnd/{antigo}: {e}"));
            }
        }
    }

    let turtle_src = root.join("Libraries/Backend/Turtle/TurtleBackend.rs");
    if turtle_src.is_file() {
        let output = Command::new("rustc")
            .current_dir(root).arg("--edition=2021").arg("--crate-type=cdylib")
            .arg(&turtle_src).arg("-o").arg(backend_comum.join("TurtleBackend.bin")).output();
        match output {
            Ok(o) if o.status.success() => info("TurtleBackend compilado para Libraries/BackEnd"),
            Ok(o) => err_com_detalhes("falha ao compilar TurtleBackend", &String::from_utf8_lossy(&o.stderr)),
            Err(e) => err(format!("não consegui iniciar rustc para TurtleBackend: {e}")),
        }
    } else {
        warn("fonte TurtleBackend.rs ausente; seguindo sem TurtleBackend");
    }

    let hare_manifest = root.join("Libraries/Backend/Hare/Cargo.toml");
    if hare_manifest.is_file() {
        let output = Command::new("cargo")
            .current_dir(root)
            .arg("build").arg("--release").arg("--manifest-path").arg(&hare_manifest)
            .output();
        match output {
            Ok(o) if o.status.success() => {
                let built = root.join("Libraries/Backend/Hare/target/release/libhare_backend.so");
                match fs::copy(&built, backend_comum.join("HareBackend.bin")) {
                    Ok(_) => info("HareBackend compilado para Libraries/BackEnd"),
                    Err(e) => err(format!("não consegui publicar HareBackend.bin: {e}")),
                }
            }
            Ok(o) => err_com_detalhes("falha ao compilar HareBackend", &String::from_utf8_lossy(&o.stderr)),
            Err(e) => err(format!("não consegui iniciar cargo para HareBackend: {e}")),
        }
    } else {
        warn("Cargo.toml do HareBackend ausente; seguindo sem HareBackend");
    }

    let eventos = frontend_wayland
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| extrair_eventos_wayland(&s))
        .unwrap_or_default();
    // Só os elementos que declaram ação precisam de backend: eles passam pelo AnubisStage.
    let entradas: Vec<(String, String, String)> = eventos.lines().filter_map(|linha| {
        let (chave, acao) = linha.split_once('=')?;
        let (id, evento) = chave.rsplit_once('.')?;
        Some((id.trim().to_owned(), evento.trim().to_owned(), acao.trim().to_owned()))
    }).collect();
    for antigo in ["AnubisStage.rs", "AnubisStage.bin", "AnubisStage.events.txt"] {
        let _ = fs::remove_file(backend_screen.join(antigo));
    }
    if entradas.is_empty() {
        info("nenhum elemento declara ação: a Screen 0 não precisa do AnubisStage");
        return;
    }
    let quantidade = entradas.len();
    let eventos_path = backend_screen.join("AnubisStage.events.txt");
    if let Err(e) = fs::write(&eventos_path, &eventos) {
        err(format!("não consegui gravar {}: {e}", eventos_path.display()));
    }
    let fonte = backend_screen.join("AnubisStage.rs");
    if let Err(e) = fs::write(&fonte, conexao_anubisstage::fonte_backend(0, &entradas)) {
        err(format!("não consegui gerar AnubisStage.rs: {e}"));
    } else {
        let output = Command::new("rustc").current_dir(root)
            .arg("--edition=2021").arg("--crate-type=cdylib").arg(&fonte)
            .arg("-o").arg(backend_screen.join("AnubisStage.bin")).output();
        match output {
            Ok(o) if o.status.success() => info(format!("AnubisStage da Screen 0 compilado ({} handlers declarados)", quantidade)),
            Ok(o) => err_com_detalhes("falha ao compilar AnubisStage", &String::from_utf8_lossy(&o.stderr)),
            Err(e) => err(format!("não consegui iniciar rustc para AnubisStage: {e}")),
        }
    }
}

/// Lê uma fonte .rs como texto DSL e gera os dois frontends por meio
/// do parser WolfStorm e do tradutor DogRock. A fonte DSL não é compilada
/// com rustc: a extensão .rs identifica a entrada DSL, não um módulo Rust.
fn gerar_frontends_rs(fonte: &Path, arquivos: &Path) -> bool {
    let texto = match fs::read_to_string(fonte) {
        Ok(t) => t,
        Err(e) => {
            err(format!("não consegui ler {}: {e}", fonte.display()));
            return false;
        }
    };

    if conexao_foxhat::reconhece(&texto) {
        log("FoxHat: lendo a cena layer/Time do arquivo .rs");
        match conexao_foxhat::ler(&texto) {
            Ok(lido) => {
                for aviso in &lido.warnings { warn(aviso); }
                let _ = fs::remove_dir_all(arquivos);
                if let Err(e) = fs::create_dir_all(arquivos) {
                    err(format!("não consegui criar {}: {e}", arquivos.display()));
                    return false;
                }
                let cena = arquivos.join("FoxHat_Scene.txt");
                if let Err(e) = fs::write(&cena, conexao_foxhat::texto_da_cena(&lido.scene)) {
                    err(format!("não consegui gravar {}: {e}", cena.display()));
                    return false;
                }
                info(format!(
                    "FoxHat: cena lida com {} layer(s) e {} comando(s); prova em {}",
                    lido.scene.layers.len(),
                    lido.scene.command_count(),
                    cena.display()
                ));
                // Família FoxHat trabalhando junta, pela central:
                // FoxHat declara, LynxLogic traduz conferindo no
                // LeopardSkate, SpiderWeb monta a fase.
                let traduzida = conexao_lynxlogic::translator::translate(&lido.scene);
                for aviso in &traduzida.warnings { warn(aviso); }
                let caminho_traduzida = arquivos.join("LynxLogic_Translated.txt");
                if let Err(e) = fs::write(&caminho_traduzida, conexao_lynxlogic::translator::translated_text(&traduzida)) {
                    err(format!("não consegui gravar {}: {e}", caminho_traduzida.display()));
                    return false;
                }
                // Saída do FoxHat é .rs que vira .bin, igual ao
                // AnubisStage: SpiderWeb gera SpiderWeb.rs e o Build
                // compila com rustc para SpiderWeb.bin.
                let fase_rs = arquivos.join("SpiderWeb.rs");
                if let Err(e) = fs::write(&fase_rs, conexao_spiderweb::generator::generate_phase_rs(&traduzida)) {
                    err(format!("não consegui gravar {}: {e}", fase_rs.display()));
                    return false;
                }
                let fase_bin = arquivos.join("SpiderWeb.bin");
                let output = Command::new("rustc")
                    .arg("--edition=2021").arg("--crate-type=cdylib").arg(&fase_rs)
                    .arg("-o").arg(&fase_bin).output();
                match output {
                    Ok(o) if o.status.success() => info(format!(
                        "FoxHat: LynxLogic traduziu {} comando(s), SpiderWeb gerou {} e compilou {}",
                        traduzida.commands.len(),
                        fase_rs.display(),
                        fase_bin.display()
                    )),
                    Ok(o) => err_com_detalhes("falha ao compilar SpiderWeb.rs", &String::from_utf8_lossy(&o.stderr)),
                    Err(e) => err(format!("não consegui iniciar rustc para SpiderWeb: {e}")),
                }
            }
            Err(e) => err_com_detalhes("FoxHat: sintaxe inválida", &e),
        }
        return false;
    }
    if !connection_wolfstorm::recognizes(&texto) {
        err(format!("{}: não parece WolfStorm (Tipo nome() {{ ... }}) nem FoxHat", fonte.display()));
        return false;
    }

    log("WolfStorm: lendo a sintaxe DSL do arquivo .rs");
    let (nodes, read_warnings) = match connection_wolfstorm::read(&texto) {
        Ok(a) => a,
        Err(e) => {
            err_com_detalhes("WolfStorm: sintaxe inválida", &e);
            return false;
        }
    };

    log("DogRock: translating to FrontEnd_Vulkan.txt and FrontEnd_Wayland.txt");
    let translation = connection_dogrock::translate(&nodes, &read_warnings);
    for warning in &translation.warnings { warn(warning); }

    let _ = fs::remove_dir_all(arquivos);
    if let Err(e) = fs::create_dir_all(arquivos) {
        err(format!("não consegui criar {}: {e}", arquivos.display()));
        return false;
    }
    for (nome, conteudo) in [
        ("FrontEnd_Vulkan.txt", &translation.vulkan),
        ("FrontEnd_Wayland.txt", &translation.wayland),
    ] {
        if let Err(e) = fs::write(arquivos.join(nome), conteudo) {
            err(format!("não consegui gravar {nome}: {e}"));
            return false;
        }
    }
    info(format!(
        "frontends gerados: {} elemento(s), {} ação(ões) para o AnubisStage",
        translation.vulkan.matches("[ELEMENT_").count(),
        translation.events.len()
    ));
    true
}

/// Pasta onde ficam as fontes DSL .rs escritas por quem usa a engine.
const PASTA_PREBUILD: &str = "prebuild";

/// Devolve `<raiz>/prebuild`, criando a pasta se não existir.
fn pasta_prebuild(root: &Path) -> PathBuf {
    let pasta = root.join(PASTA_PREBUILD);
    if !pasta.is_dir() {
        match fs::create_dir_all(&pasta) {
            Ok(()) => info(format!("pasta {PASTA_PREBUILD}/ criada: coloque nela os seus arquivos DSL .rs")),
            Err(e) => err(format!("não consegui criar {}: {e}", pasta.display())),
        }
    }
    pasta
}

fn compilar_2d() {
    let root = raiz_projeto();
    let prebuild = pasta_prebuild(&root);
    let Some(fonte) = selecionar_arquivo(&prebuild, Some("rs")) else {
        warn(format!("nenhuma fonte DSL (.rs) escolhida em {}; build 2D cancelado", prebuild.display()));
        return;
    };
    log(format!("Lendo fonte WolfStorm DSL .rs: {}", fonte.display()));
    let stage = root.join("Output/.stage");
    let arquivos = stage.join("calculadora");
    let destino = root.join("Output/2D");

    if let Err(e) = fs::create_dir_all(&stage) {
        err(format!("não consegui criar staging {}: {}", stage.display(), e));
        return;
    }
    let frontends_ok = gerar_frontends_rs(&fonte, &arquivos);

    // Compilar o runtime não depende da geração do frontend. O build ainda segue
    // para preparar os demais recursos mesmo se Cargo falhar.
    let squirrel = compilar_squirrel(&root);
    match conexao_glsl::ensure_compiled(&root) {
        Ok(gerados) if gerados.is_empty() => info("SPIR-V existente reutilizado pela conexão GLSL"),
        Ok(gerados) => info(format!("conexão GLSL gerou {} conjunto(s) de shaders", gerados.len())),
        Err(e) => err(format!("conexão GLSL: {}; seguindo com os artefatos disponíveis", e)),
    }

    let frontends_ok = frontends_ok
        && arquivos.join("FrontEnd_Vulkan.txt").is_file()
        && arquivos.join("FrontEnd_Wayland.txt").is_file();
    if !frontends_ok {
        err("o gerador não entregou os dois arquivos de frontend");
    }

    let frontend_wayland = frontends_ok.then(|| arquivos.join("FrontEnd_Wayland.txt"));
    preparar_backends_2d(&root, &destino, frontend_wayland.as_deref());

    let conf = "mode=2d\nactivate=2D\nactivation_call=2D_Activate()\nlayer_min=151\nlayer_max=200\nlayout=libraries\nui_tier=standard\nunits=vw,vh\n";
    let diretorios_frontend = [
        destino.join("Libraries/FrontEnd"),
        destino.join("Screen/0/FrontEnd"),
    ];
    for frontend in &diretorios_frontend {
        if let Err(e) = fs::create_dir_all(frontend.join("shaders/presets")) {
            err(format!("não consegui preparar {}: {}", frontend.display(), e));
            continue;
        }
        if frontends_ok {
            for nome in ["FrontEnd_Vulkan.txt", "FrontEnd_Wayland.txt"] {
                if let Err(e) = fs::copy(arquivos.join(nome), frontend.join(nome)) {
                    err(format!("falha publicando {}: {}", nome, e));
                }
            }
        }

        // O projeto GLSL já mantém estes SPIR-V compilados. O pós-build precisa
        // entregá-los junto da interface; criar apenas as pastas deixa a UI sem shaders.
        for shader in conexao_glsl::SHADERS {
            let source = root.join(conexao_glsl::PASTA).join(shader.compiled);
            let target = frontend.join("shaders").join(shader.packaged);
            if !source.is_file() {
                warn(format!("SPIR-V ausente para a fonte {}: {}", shader.source, source.display()));
                continue;
            }
            if let Some(parent) = target.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    err(format!("não consegui preparar pasta de shader {}: {}", parent.display(), e));
                    continue;
                }
            }
            if let Err(e) = fs::copy(&source, &target) {
                err(format!("não consegui copiar shader {}: {}", source.display(), e));
            } else {
                info(format!("shader empacotado: {}", target.strip_prefix(&destino).unwrap_or(&target).display()));
            }
        }
    }
    publicar_modelos(&root, &destino);
    if let Err(e) = fs::create_dir_all(destino.join("Libraries/conf")) {
        err(format!("não consegui preparar Libraries/conf: {}", e));
    } else if let Err(e) = fs::write(destino.join("Libraries/conf/mode.conf"), conf) {
        err(format!("falha gravando mode.conf: {}", e));
    }
    if let Err(e) = fs::create_dir_all(destino.join("Screen/0/BackEnd")) {
        err(format!("não consegui preparar Screen/0/BackEnd: {}", e));
    }
    if let Some(executable) = squirrel {
        let final_path = destino.join("squirrel");
        let staged_path = destino.join(".squirrel.next");
        match fs::copy(&executable, &staged_path) {
            Err(e) => err(format!("falha preparando squirrel para publicação: {}", e)),
            Ok(_) => match fs::rename(&staged_path, &final_path) {
                Ok(()) => info(format!("executável publicado em {}", final_path.display())),
                Err(e) => err(format!("falha publicando squirrel: {}", e)),
            },
        }
    } else {
        warn("squirrel não foi empacotado; as outras etapas do modo 2D foram mantidas");
    }
    if frontends_ok {
        info(format!("frontends 2D publicados em Libraries/FrontEnd e Screen/0/FrontEnd; ativação Hamster: 2D_Activate() (Layers 151–200) — {}", destino.display()));
    } else {
        warn("Output/2D ficou parcial: continuei a montagem, mas os frontends não foram gerados");
    }
}

/// Copia uma árvore de arquivos (subpastas inclusive), sem abortar em erro.
fn copiar_arvore(origem: &Path, destino: &Path, rotulo: &str) {
    let entradas = match fs::read_dir(origem) {
        Ok(e) => e,
        Err(e) => {
            warn(format!("não consegui ler {} ({}): {e}", origem.display(), rotulo));
            return;
        }
    };
    if let Err(e) = fs::create_dir_all(destino) {
        err(format!("não consegui criar {}: {e}", destino.display()));
        return;
    }
    for entrada in entradas.flatten() {
        let de = entrada.path();
        let para = destino.join(entrada.file_name());
        match entrada.file_type() {
            Ok(tipo) if tipo.is_dir() => copiar_arvore(&de, &para, rotulo),
            Ok(_) => {
                if let Err(e) = fs::copy(&de, &para) {
                    warn(format!("falha copiando {} → {}: {e}", de.display(), para.display()));
                }
            }
            Err(e) => warn(format!("não consegui inspecionar {}: {e}", de.display())),
        }
    }
}

/// Publica os assets 3D (Libraries/data/models) junto do executável.
/// O runtime resolve `asset_file` relativo à raiz do programa, então o caminho
/// declarado no exemplo é `Libraries/data/models/<arquivo>`.
fn publicar_modelos(root: &Path, destino: &Path) {
    let origem = root.join("Libraries/data/models");
    if !origem.is_dir() {
        return;
    }
    let alvo = destino.join("Libraries/data/models");
    copiar_arvore(&origem, &alvo, "modelos 3D");
    info(format!("modelos 3D publicados em {}", alvo.display()));
}

fn build_2dmax() {
    log("Building 2DMAX mode...");
    warn("2DMAX is not implemented yet; Output/2DMAX was not produced");
}

fn compilar_1d() {
    log("Compilando MiniApp 1D...");
    warn("sem exemplo/gerador WolfStorm 1D; Output/1D não foi produzido");
}fn compilar_9l() {
    log("Compilando LightApps...");
    warn("sem exemplo/gerador WolfStorm 9L; Output/9L não foi produzido");
}

fn prepare_3d_output_folders(mode: &str) {
    let root = raiz_projeto();
    let output = root.join("Output").join(mode);
    let folders = [
        "worlds",
        "assets",
        "Filebox",
        "Libraries/FrontEnd/shaders",
        "Libraries/BackEnd",
        "Libraries/conf",
        "Libraries/data/models",
        "Screen/0/FrontEnd/shaders",
        "Screen/0/BackEnd",
    ];
    for folder in folders {
        let path = output.join(folder);
        if let Err(error) = fs::create_dir_all(&path) {
            err(format!("não consegui criar {}: {}", path.display(), error));
        }
    }
    info(format!("pastas {} preparadas em {}", mode, output.display()));
}

fn compilar_3d() {
    log("Compilando Games 3D...");
    prepare_3d_output_folders("3D");
    warn("sem exemplo/gerador de cena FoxHat/SpiderWeb 3D; pastas Output/3D preparadas vazias");
}

fn compilar_3dmax() {
    log("Compilando modo 3DMAX...");
    prepare_3d_output_folders("3DMAX");
    warn("sem exemplo/gerador FoxHat/SpiderWeb 3DMAX; pastas Output/3DMAX preparadas vazias");
}

// ============================================================
// Utilitários
// ============================================================

/// Compile everything. Quem compila é cada conexão: Hamster, GLSL e GLTF têm
/// `cargo_build_release()` dentro delas e o Build só chama.
/// Uma falha é registrada e não impede as demais.
fn compile_everything() {
    let root = raiz_projeto();
    log("Compile everything: cargo build --release via conexões Hamster, GLSL e GLTF");
    type Release = fn(&Path) -> Result<String, String>;
    let alvos: [(&str, Release); 5] = [
        (conexao_hamster::NOME, conexao_hamster::cargo_build_release),
        (conexao_glsl::NOME, conexao_glsl::cargo_build_release),
        (conexao_gltf::NOME, conexao_gltf::cargo_build_release),
        (conexao_ufbx::NOME, conexao_ufbx::cargo_build_release),
        (conexao_blender::NOME, conexao_blender::cargo_build_release),
    ];
    let mut falhas = 0;
    for (nome, cargo_build_release) in alvos {
        log(format!("[{nome}] cargo build --release"));
        match cargo_build_release(&root) {
            Ok(msg) => info(format!("[{nome}] {msg}")),
            Err(e) => {
                falhas += 1;
                err_com_detalhes(&format!("[{nome}] falha no cargo build --release"), &e);
            }
        }
    }
    if falhas == 0 {
        info(format!("Compile everything: {} de {} compilados.", alvos.len(), alvos.len()));
    } else {
        warn(format!("Compile everything: {} de {} falharam — veja {}", falhas, alvos.len(), LOG_ARQUIVO));
    }
}

/// Pede a cada conexão (UFBX, Blender, McpBlender) que crie a sua pasta e baixe o projeto.
/// Cada falha é registrada e não impede as outras.
fn baixar_dependencias() {
    let root = raiz_projeto();
    log("Baixar UFBX, Blender e Blender MCP: cada conexão cria a sua pasta");
    type Baixar = fn(&Path, fn(&Path, &[&str]) -> Result<String, String>) -> Result<String, String>;
    let alvos: [(&str, &str, Baixar, bool); 3] = [
        (conexao_ufbx::NOME, conexao_ufbx::DESTINO, conexao_ufbx::baixar, false),
        (conexao_blender::NOME, conexao_blender::DESTINO, conexao_blender::baixar, conexao_blender::DOWNLOAD_GRANDE),
        (conexao_mcpblender::NOME, conexao_mcpblender::DESTINO, conexao_mcpblender::baixar, false),
    ];
    let mut falhas = 0;
    for (nome, destino, baixar, grande) in alvos {
        if grande && !root.join(destino).is_dir() {
            let resposta = ler_entrada(&format!("[{nome}] o download é grande (pode passar de centenas de MB). Baixar agora? [s/N] "));
            if !resposta.eq_ignore_ascii_case("s") {
                warn(format!("[{nome}] download ignorado a pedido"));
                continue;
            }
        }
        log(format!("[{nome}] baixando para {destino} (pode demorar)"));
        match baixar(&root, baixar::baixar_repositorio) {
            Ok(msg) => info(format!("[{nome}] {msg}")),
            Err(e) => {
                falhas += 1;
                err_com_detalhes(&format!("[{nome}] falha no download"), &e);
            }
        }
    }
    if falhas > 0 {
        warn(format!("{falhas} download(s) falharam — veja {}", LOG_ARQUIVO));
    }
}

fn compilar_tudo() {
    build_2dmax();
    compilar_2d();
    compilar_1d();
    compilar_9l();
    compilar_3d();
    compilar_3dmax();
}

fn executar_runtime() {
    log("Iniciando Runtime da Squirrel UI (Hamster)...");

    // TODO: iniciar o executável do Hamster
}

fn executar_modo() {
    log("Executar um modo selecionado.");

    // TODO: perguntar qual modo executar
}

fn limpar_output() {
    log("Limpando diretório Output/");

    // TODO: remover os arquivos de Output/
}

fn listar_outputs() {
    log("Listando outputs disponíveis.");

    // TODO: listar arquivos e diretórios de Output/
}

fn wolfstorm_glsl() {
    log("WolfStormGLSL — Presets SPIR-V");

    // TODO: selecionar preset e gerar SPIR-V
}

fn nova_screen() {
    log("Criar uma nova Screen.");

    // TODO: selecionar modo e criar Screen
}

fn wolfstorm_dsl() {
    log("WolfStorm — escolher uma fonte DSL .rs e gerar FrontEnd_Vulkan.txt e FrontEnd_Wayland.txt");
    let root = raiz_projeto();
    let prebuild = pasta_prebuild(&root);
    let Some(fonte) = selecionar_arquivo(&prebuild, Some("rs")) else {
        warn(format!("Nenhum arquivo DSL .rs selecionado em {}.", prebuild.display()));
        return;
    };
    let nome = fonte.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "saida".into());
    let destino = root.join("Output/.stage").join(nome);
    if gerar_frontends_rs(&fonte, &destino) {
        info(format!("arquivos em {}", destino.display()));
    }
}

// ============================================================
// Comunicação — Ping das conexões
// ============================================================

fn ping() {
    log("🐾 Enviando ping para todas as conexões...");

    let respostas = [
        (connection_wolfstorm::NAME, connection_wolfstorm::FOLDER, connection_wolfstorm::ROLE, connection_wolfstorm::ping()),
        (conexao_foxhat::NOME, conexao_foxhat::PASTA, conexao_foxhat::PAPEL, conexao_foxhat::ping()),
        (conexao_lynxlogic::NOME, conexao_lynxlogic::PASTA, conexao_lynxlogic::PAPEL, conexao_lynxlogic::ping()),
        (conexao_spiderweb::NOME, conexao_spiderweb::PASTA, conexao_spiderweb::PAPEL, conexao_spiderweb::ping()),
        (conexao_leopardskate::NOME, conexao_leopardskate::PASTA, conexao_leopardskate::PAPEL, conexao_leopardskate::ping()),
        (conexao_hamster::NOME, conexao_hamster::PASTA, conexao_hamster::PAPEL, conexao_hamster::ping()),
        (connection_dogrock::NAME, connection_dogrock::FOLDER, connection_dogrock::ROLE, connection_dogrock::ping()),
        (conexao_anubisstage::NOME, conexao_anubisstage::PASTA, conexao_anubisstage::PAPEL, conexao_anubisstage::ping()),
        (conexao_glsl::NOME, conexao_glsl::PASTA, conexao_glsl::PAPEL, conexao_glsl::ping()),
        (conexao_gltf::NOME, conexao_gltf::PASTA, conexao_gltf::PAPEL, conexao_gltf::ping()),
        (conexao_ufbx::NOME, conexao_ufbx::PASTA, conexao_ufbx::PAPEL, conexao_ufbx::ping()),
        (conexao_mcpblender::NOME, conexao_mcpblender::PASTA, conexao_mcpblender::PAPEL, conexao_mcpblender::ping()),
        (conexao_blender::NOME, conexao_blender::PASTA, conexao_blender::PAPEL, conexao_blender::ping()),
        (conexao_libraries::NOME, conexao_libraries::PASTA, conexao_libraries::PAPEL, conexao_libraries::ping()),
        (conexao_eternal_libraries::NOME, conexao_eternal_libraries::PASTA, conexao_eternal_libraries::PAPEL, conexao_eternal_libraries::ping()),
    ];

    let mut falhas = 0;
    for (nome, pasta, papel, resposta) in respostas {
        if resposta == "pong" {
            info(format!("{} [{}]: {} — pong", nome, pasta, papel));
        } else {
            falhas += 1;
            err(format!("{}: resposta inesperada ({})", nome, resposta));
        }
    }

    if falhas == 0 {
        info(format!("Todas as {} conexões responderam pong.", respostas.len()));
    } else {
        warn(format!("{} conexão(ões) não responderam pong.", falhas));
    }
}

// ============================================================
// Menu principal
// ============================================================

fn menu_principal() {
    loop {
        println!("{}", MENU);

        let entrada = ler_entrada("Escolha uma opção: ");
        log_write(&format!("Opção: {}", entrada));

        match entrada.as_str() {
            "1" => build_2dmax(),
            "2" => compilar_2d(),
            "3" => compilar_1d(),
            "4" => compilar_9l(),
            "5" => compilar_3d(),
            "6" => compilar_3dmax(),
            "7" => compilar_tudo(),
            "8" => executar_runtime(),
            "9" => executar_modo(),
            "10" => limpar_output(),
            "11" => listar_outputs(),
            "12" => wolfstorm_glsl(),
            "13" => nova_screen(),
            "14" => compile_everything(),
            "15" => baixar_dependencias(),
            "17" => wolfstorm_dsl(),
            "18" => ping(),
            "0" => {
                log("Encerrando Squirrel UI Build System.");
                break;
            }
            _ => println!("Opção inválida."),
        }

        println!();
        let _ = ler_entrada("Pressione ENTER para continuar...");
    }
}

// ============================================================
// MAIN
// ============================================================

fn main() {
    init_log();
    println!("Squirrel UI Build System — VulkanFox");
    if let Some(arg) = std::env::args().nth(1) {
        match arg.to_ascii_uppercase().as_str() {
            "2DMAX" | "1" => build_2dmax(),
            "2D" | "2" => compilar_2d(),
            "1D" | "3" => compilar_1d(),
            "9L" | "4" => compilar_9l(),
            "3D" | "5" => compilar_3d(),
            "3DMAX" | "6" => compilar_3dmax(),
            "7" | "ALL" => compilar_tudo(),
            "14" | "CARGO" => compile_everything(),
            "15" | "BAIXAR" => baixar_dependencias(),
            "18" | "PING" => ping(),
            _ => {
                err(format!("argumento desconhecido: {}", arg));
                println!("Uso: Build [2DMAX|2D|1D|9L|3D|3DMAX|7|14|15|18]");
            }
        }
        return;
    }
    menu_principal();
}
