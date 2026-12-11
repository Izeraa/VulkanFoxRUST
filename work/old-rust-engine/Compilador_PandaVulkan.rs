use panda_vulkan::foxhat::{example_js_script, JsToRustTranslator};
use panda_vulkan::laser_owl_markup;
use panda_vulkan::laser_owl_to_vulkan;
use panda_vulkan::lion_dancing::{mapping_for, CssProperty, CSS_TO_VULKAN_MAP};
use panda_vulkan::vulkan_txt::DEFAULT_FILE_NAME;
use panda_vulkan::{CSS_LANGUAGE_NAME, MARKUP_LANGUAGE_NAME, SCRIPT_LANGUAGE_NAME};

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

const EXEMPLO_LASER_OWL: &str = "\
// Laser_Owl: exemplo
@title Minha janela
@app_id panda.exemplo

window app {
    width: 1280px;
    height: 720px;
    background-color: #0b1020;

    button start.primary {
        width: 100%;
    }
}
";

const EXEMPLO_DANCING: &str = "\
/* Lion_Dancing: CSS -> Vulkan */
window {
    width: 1280px;
    height: 720px;
    background-color: #0b1020;
    color: #ffffff;
}
";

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

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    fs::read_to_string(caminho).map_err(|erro| format!("não consegui ler '{caminho}': {erro}"))
}

fn gravar_arquivo(caminho: &str, conteudo: &str) -> Result<(), String> {
    fs::write(caminho, conteudo).map_err(|erro| format!("não consegui gravar '{caminho}': {erro}"))
}

fn formatar_erros(entrada: &str, erros: &[String]) -> String {
    erros
        .iter()
        .map(|erro| format!("{entrada}: {erro}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `pasta/Foxhat.txt` -> `pasta/Foxhat.rs` (nunca sobrescreve um `.rs` de entrada).
fn saida_rs(entrada: &str) -> String {
    let caminho = Path::new(entrada);
    let base = caminho.file_stem().and_then(|nome| nome.to_str()).unwrap_or("saida");

    let nome = if caminho.extension().and_then(|ext| ext.to_str()) == Some("rs") {
        format!("{base}_foxhat.rs")
    } else {
        format!("{base}.rs")
    };

    match caminho.parent() {
        Some(pasta) if !pasta.as_os_str().is_empty() => pasta.join(&nome).to_string_lossy().into_owned(),
        _ => nome,
    }
}

// ----------------------------------------------------------------------------
// Lion_Dancing: CSS -> declarações
// ----------------------------------------------------------------------------

/// Remove `/* ... */` e linhas iniciadas por `//`.
fn remover_comentarios(css: &str) -> String {
    let mut sem_bloco = String::new();
    let mut resto = css;

    while let Some(inicio) = resto.find("/*") {
        sem_bloco.push_str(&resto[..inicio]);
        let depois = &resto[inicio + 2..];
        let fim = depois.find("*/");
        match fim {
            Some(posicao) => resto = &depois[posicao + 2..],
            None => {
                resto = "";
                break;
            }
        }
    }
    sem_bloco.push_str(resto);

    sem_bloco
        .lines()
        .filter(|linha| !linha.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn empurrar_declaracao(buffer: &mut String, saida: &mut Vec<(String, String)>) {
    let texto = std::mem::take(buffer);
    let texto = texto.trim();
    if texto.is_empty() {
        return;
    }
    match texto.split_once(':') {
        Some((propriedade, valor)) => saida.push((propriedade.trim().to_string(), valor.trim().to_string())),
        None => saida.push((texto.to_string(), String::new())),
    }
}

/// Pares (propriedade, valor) do CSS. Seletores (tudo antes de `{`) são ignorados;
/// o `;` é opcional no fim da linha. Mantenha o seletor e o `{` na mesma linha.
fn extrair_declaracoes(css: &str) -> Vec<(String, String)> {
    let limpo = remover_comentarios(css);
    let mut saida = Vec::new();
    let mut buffer = String::new();

    for ch in limpo.chars() {
        match ch {
            '{' => buffer.clear(),
            ';' | '}' | '\n' => empurrar_declaracao(&mut buffer, &mut saida),
            _ => buffer.push(ch),
        }
    }
    empurrar_declaracao(&mut buffer, &mut saida);
    saida
}

/// Linhas legíveis `css -> comando alvo valor` e a lista de erros.
fn traduzir_declaracoes(declaracoes: &[(String, String)]) -> (Vec<String>, Vec<String>) {
    let mut linhas = Vec::new();
    let mut erros = Vec::new();

    for (propriedade, valor) in declaracoes {
        match CssProperty::parse(propriedade) {
            None if valor.is_empty() => {
                erros.push(format!("esperado `propriedade: valor`, encontrado `{propriedade}`"));
            }
            None => erros.push(format!("propriedade não suportada `{propriedade}`")),
            Some(_) if valor.is_empty() => erros.push(format!("a propriedade `{propriedade}` está sem valor")),
            Some(css) => match mapping_for(css) {
                Some(mapeamento) => {
                    linhas.push(format!(
                        "{} -> {} {} {}",
                        css.as_str(),
                        mapeamento.vulkan_command.as_str(),
                        mapeamento.target,
                        valor
                    ));
                }
                None => erros.push(format!("`{}` não tem mapeamento Vulkan", css.as_str())),
            },
        }
    }

    (linhas, erros)
}

fn imprimir_tabela() {
    println!("{CSS_LANGUAGE_NAME}: propriedade CSS -> comando Vulkan\n");
    println!("{:<18} {:<24} {}", "CSS", "VULKAN", "ALVO");
    for mapeamento in CSS_TO_VULKAN_MAP {
        println!(
            "{:<18} {:<24} {}",
            mapeamento.css_property.as_str(),
            mapeamento.vulkan_command.as_str(),
            mapeamento.target
        );
    }
}

// ----------------------------------------------------------------------------
// Compiladores
// ----------------------------------------------------------------------------

/// FoxHat 🦊🎩 (JavaScript-like) -> Rust.
fn compilar_foxhat(entrada: &str, saida: &str) -> Result<(), String> {
    let fonte = ler_arquivo(entrada)?;
    let (rust, diagnosticos) = JsToRustTranslator::new().translate_checked(&fonte);

    for diagnostico in &diagnosticos {
        eprintln!("aviso: {entrada}: {diagnostico}");
    }
    gravar_arquivo(saida, &rust)?;

    println!(
        "{SCRIPT_LANGUAGE_NAME}: {entrada} -> {saida} ({} linhas de Rust, {} aviso(s))",
        rust.lines().count(),
        diagnosticos.len()
    );
    Ok(())
}

/// Laser_Owl 🦉 (HTML-like) -> vulkan.txt.
fn compilar_laser_owl(entrada: &str, saida: &str) -> Result<(), String> {
    let fonte = ler_arquivo(entrada)?;
    let doc = laser_owl_markup::compile(&fonte).map_err(|erros| formatar_erros(entrada, &erros))?;
    doc.write_file(saida)?;

    let janela = doc.window_spec();
    println!(
        "{MARKUP_LANGUAGE_NAME}: {entrada} -> {saida} ({} bloco(s))",
        doc.nodes.len()
    );
    println!(
        "  janela: \"{}\" ({}) {}x{}",
        janela.title, janela.app_id, janela.width, janela.height
    );
    Ok(())
}

/// Lion_Dancing 🦁 (CSS) -> comandos Vulkan -> vulkan.txt.
fn compilar_dancing(entrada: &str, saida: &str) -> Result<(), String> {
    let fonte = ler_arquivo(entrada)?;
    let declaracoes = extrair_declaracoes(&fonte);
    if declaracoes.is_empty() {
        return Err(format!("{entrada}: nenhuma declaração `propriedade: valor;` encontrada"));
    }

    let (linhas, erros) = traduzir_declaracoes(&declaracoes);
    if !erros.is_empty() {
        return Err(formatar_erros(entrada, &erros));
    }

    println!("{CSS_LANGUAGE_NAME}: {entrada}");
    for linha in &linhas {
        println!("  {linha}");
    }

    let normalizado = declaracoes
        .iter()
        .map(|(propriedade, valor)| format!("{propriedade}: {valor};"))
        .collect::<Vec<_>>()
        .join("\n");
    let texto = laser_owl_to_vulkan(&normalizado).map_err(|erros| formatar_erros(entrada, &erros))?;
    gravar_arquivo(saida, &texto)?;

    println!("  -> {saida} ({} declaração(ões))", declaracoes.len());
    Ok(())
}

fn criar_exemplos() -> Result<(), String> {
    let exemplos: [(&str, String); 3] = [
        ("exemplo_foxhat.txt", example_js_script().trim().to_string()),
        ("exemplo_laser_owl.txt", EXEMPLO_LASER_OWL.to_string()),
        ("exemplo_dancing.css", EXEMPLO_DANCING.to_string()),
    ];

    for (nome, conteudo) in exemplos.iter() {
        if Path::new(nome).exists() {
            println!("{nome}: já existe, mantido.");
        } else {
            gravar_arquivo(nome, conteudo)?;
            println!("{nome}: criado.");
        }
    }
    Ok(())
}

// ----------------------------------------------------------------------------
// Linha de comando e menu
// ----------------------------------------------------------------------------

fn ajuda() -> String {
    format!(
        "\
Uso:
  panda_foxhat                                 menu interativo
  panda_foxhat foxhat    <entrada> [saida.rs]      {SCRIPT_LANGUAGE_NAME} -> Rust
  panda_foxhat laser_owl <entrada> [{DEFAULT_FILE_NAME}]   {MARKUP_LANGUAGE_NAME} -> vulkan.txt
  panda_foxhat dancing   <entrada> [{DEFAULT_FILE_NAME}]   {CSS_LANGUAGE_NAME} (CSS) -> Vulkan
  panda_foxhat tabela                          tabela CSS -> Vulkan
  panda_foxhat exemplos                        cria arquivos de exemplo"
    )
}

fn argumento<'a>(args: &'a [String], posicao: usize, uso: &str) -> Result<&'a str, String> {
    args.get(posicao).map(|texto| texto.as_str()).ok_or_else(|| uso.to_string())
}

fn executar_args(args: &[String]) -> Result<(), String> {
    match args[0].as_str() {
        "foxhat" | "fox" => {
            let entrada = argumento(args, 1, "uso: foxhat <entrada> [saida.rs]")?;
            let saida = args.get(2).cloned().unwrap_or_else(|| saida_rs(entrada));
            compilar_foxhat(entrada, &saida)
        }
        "laser_owl" | "laserowl" | "owl" => {
            let entrada = argumento(args, 1, "uso: laser_owl <entrada> [vulkan.txt]")?;
            let saida = args.get(2).map(|texto| texto.as_str()).unwrap_or(DEFAULT_FILE_NAME);
            compilar_laser_owl(entrada, saida)
        }
        "dancing" | "lion_dancing" | "css" => {
            let entrada = argumento(args, 1, "uso: dancing <entrada> [vulkan.txt]")?;
            let saida = args.get(2).map(|texto| texto.as_str()).unwrap_or(DEFAULT_FILE_NAME);
            compilar_dancing(entrada, saida)
        }
        "tabela" => {
            imprimir_tabela();
            Ok(())
        }
        "exemplos" => criar_exemplos(),
        "ajuda" | "-h" | "--help" | "--ajuda" => {
            println!("{}", ajuda());
            Ok(())
        }
        outro => Err(format!("comando desconhecido `{outro}`.\n\n{}", ajuda())),
    }
}

/// Arquivos da pasta atual com uma das extensões, ordenados.
fn listar_com_extensoes(extensoes: &[&str]) -> Vec<String> {
    let mut arquivos = Vec::new();
    if let Ok(entradas) = fs::read_dir(".") {
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            let extensao = caminho
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.to_ascii_lowercase());
            let serve = match extensao {
                Some(ext) => extensoes.contains(&ext.as_str()),
                None => false,
            };
            if caminho.is_file() && serve {
                if let Some(nome) = caminho.file_name().and_then(|nome| nome.to_str()) {
                    arquivos.push(nome.to_string());
                }
            }
        }
    }
    arquivos.sort();
    arquivos
}

fn escolher_arquivo(extensoes: &[&str]) -> Result<String, String> {
    let candidatos = listar_com_extensoes(extensoes);
    if candidatos.is_empty() {
        println!("(nenhum arquivo .{} nesta pasta)", extensoes.join("/."));
    }
    for (indice, nome) in candidatos.iter().enumerate() {
        println!("[{}] {}", indice + 1, nome);
    }

    let resposta = ler("Arquivo de entrada (número ou caminho): ");
    if resposta.is_empty() {
        return Err("nenhum arquivo informado.".into());
    }
    if let Ok(numero) = resposta.parse::<usize>() {
        return match candidatos.get(numero.wrapping_sub(1)) {
            Some(nome) => Ok(nome.clone()),
            None => Err("seleção inválida.".into()),
        };
    }
    Ok(resposta)
}

fn escolher_saida(padrao: &str) -> String {
    let resposta = ler(&format!("Arquivo de saída (Enter = {padrao}): "));
    if resposta.is_empty() {
        padrao.to_string()
    } else {
        resposta
    }
}

fn menu() -> Result<(), String> {
    println!("🦀 Panda: compilador de linguagens");
    println!("[1] FoxHat 🦊🎩      (JavaScript-like -> Rust)");
    println!("[2] Laser_Owl 🦉     (HTML-like -> vulkan.txt)");
    println!("[3] Lion_Dancing 🦁  (CSS -> Vulkan)");
    println!("[4] Tabela CSS -> Vulkan");
    println!("[5] Criar arquivos de exemplo");
    println!("[0] Sair");

    match ler("Escolha: ").as_str() {
        "1" => {
            let entrada = escolher_arquivo(&["txt", "js", "fox"])?;
            let saida = escolher_saida(&saida_rs(&entrada));
            compilar_foxhat(&entrada, &saida)
        }
        "2" => {
            let entrada = escolher_arquivo(&["txt", "owl"])?;
            let saida = escolher_saida(DEFAULT_FILE_NAME);
            compilar_laser_owl(&entrada, &saida)
        }
        "3" => {
            let entrada = escolher_arquivo(&["css", "txt"])?;
            let saida = escolher_saida(DEFAULT_FILE_NAME);
            compilar_dancing(&entrada, &saida)
        }
        "4" => {
            imprimir_tabela();
            Ok(())
        }
        "5" => criar_exemplos(),
        "0" => Ok(()),
        _ => Err("opção inválida.".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let resultado = if args.is_empty() { menu() } else { executar_args(&args) };

    match resultado {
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
    fn saida_rs_troca_a_extensao_e_protege_arquivos_rs() {
        assert_eq!(saida_rs("Foxhat.txt"), "Foxhat.rs");
        assert_eq!(saida_rs("pasta/app.js"), "pasta/app.rs");
        assert_eq!(saida_rs("codigo.rs"), "codigo_foxhat.rs");
    }

    #[test]
    fn remover_comentarios_tira_bloco_e_linha() {
        let css = "/* topo */\nwidth: 1px; /* meio */ height: 2px;\n// linha\ncolor: #fff;";
        let limpo = remover_comentarios(css);
        assert!(!limpo.contains("topo"));
        assert!(!limpo.contains("meio"));
        assert!(!limpo.contains("linha"));
        assert!(limpo.contains("height: 2px;"));
    }

    #[test]
    fn extrair_declaracoes_ignora_seletores() {
        let css = "button:hover {\n    width: 100px;\n    backgroundColor: #fff\n}\n";
        let declaracoes = extrair_declaracoes(css);
        assert_eq!(
            declaracoes,
            vec![
                ("width".to_string(), "100px".to_string()),
                ("backgroundColor".to_string(), "#fff".to_string()),
            ]
        );
    }

    #[test]
    fn traduzir_declaracoes_mapeia_para_vulkan() {
        let declaracoes = vec![("backgroundColor".to_string(), "#0b1020".to_string())];
        let (linhas, erros) = traduzir_declaracoes(&declaracoes);
        assert!(erros.is_empty());
        assert_eq!(linhas.len(), 1);
        assert!(linhas[0].starts_with("background-color -> set_clear_color VkClearValue #0b1020"));
    }

    #[test]
    fn traduzir_declaracoes_coleta_erros() {
        let declaracoes = vec![
            ("nope".to_string(), "1".to_string()),
            ("width".to_string(), String::new()),
            ("height".to_string(), "20px".to_string()),
        ];
        let (linhas, erros) = traduzir_declaracoes(&declaracoes);
        assert_eq!(linhas.len(), 1);
        assert_eq!(erros.len(), 2);
    }

    #[test]
    fn laser_owl_de_exemplo_compila() {
        let doc = laser_owl_markup::compile(EXEMPLO_LASER_OWL).expect("o exemplo deve compilar");
        let janela = doc.window_spec();
        assert_eq!(janela.title, "Minha janela");
        assert_eq!(janela.width, 1280);
        assert_eq!(janela.height, 720);
    }

    #[test]
    fn dancing_de_exemplo_vira_vulkan_txt() {
        let declaracoes = extrair_declaracoes(EXEMPLO_DANCING);
        assert_eq!(declaracoes.len(), 4);

        let normalizado = declaracoes
            .iter()
            .map(|(propriedade, valor)| format!("{propriedade}: {valor};"))
            .collect::<Vec<_>>()
            .join("\n");
        let texto = laser_owl_to_vulkan(&normalizado).expect("o exemplo deve compilar");
        assert!(texto.starts_with("PANDA-VULKAN"));
    }

    #[test]
    fn foxhat_de_exemplo_gera_rust() {
        let (rust, _) = JsToRustTranslator::new().translate_checked(example_js_script());
        assert!(!rust.trim().is_empty());
    }
}
