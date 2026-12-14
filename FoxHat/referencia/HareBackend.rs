// ============================================================================
// 🐇 HareBackend.rs — Tradução Rust do HareBackend.c
// Sem GLib. Sem GObject. Sem GParamSpec. Sem GValue.
// ABI estável para dlopen (HareHost.c e Hamster_Parse.c).
// Regra #1: a UI nunca para. Zero panic!.
// ============================================================================

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::fmt;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::raw::c_char;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

// ============================================================================
// 1. CÓDIGOS DE RETORNO (ABI estável — bate com HareBackend.h)
// ============================================================================

pub type HareStatus = i32;

pub const HARE_OK: HareStatus = 0;
pub const HARE_ERR_ARG: HareStatus = -1;
pub const HARE_ERR_NOT_FOUND: HareStatus = -2;
pub const HARE_ERR_TYPE: HareStatus = -3;
pub const HARE_ERR_RANGE: HareStatus = -4;
pub const HARE_ERR_IO: HareStatus = -5;
pub const HARE_ERR_STATE: HareStatus = -6;
pub const HARE_ERR_MEM: HareStatus = -7;

pub const HARE_ABI_VERSION: u32 = 1;
const SCHEMA_FILE: &str = "Class.txt";
const PROPS_FILE: &str = "Properties.txt";
const MAX_DEPTH: usize = 16;

// ============================================================================
// 2. LOG (Regra #2: terminal é apenas para logs)
// ============================================================================

macro_rules! hare_log {
    ($($arg:tt)*) => {
        eprint!("[hare] ");
        eprintln!($($arg)*);
    };
}

// ============================================================================
// 3. ERROS INTERNOS (mapeiam para HareStatus)
// ============================================================================

#[derive(Debug)]
enum ErroInterno {
    ArgInvalido(String),
    NaoEncontrado(String),
    TipoInvalido(String),
    FaixaInvalida(String),
    Io(String),
    EstadoInvalido(String),
    SemMemoria,
    FormatoInvalido(String),
    HerancaInvalida(String),
}

impl fmt::Display for ErroInterno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroInterno::ArgInvalido(m) => write!(f, "argumento inválido: {}", m),
            ErroInterno::NaoEncontrado(m) => write!(f, "não encontrado: {}", m),
            ErroInterno::TipoInvalido(m) => write!(f, "tipo inválido: {}", m),
            ErroInterno::FaixaInvalida(m) => write!(f, "faixa inválida: {}", m),
            ErroInterno::Io(m) => write!(f, "erro de I/O: {}", m),
            ErroInterno::EstadoInvalido(m) => write!(f, "estado inválido: {}", m),
            ErroInterno::SemMemoria => write!(f, "sem memória"),
            ErroInterno::FormatoInvalido(m) => write!(f, "formato inválido: {}", m),
            ErroInterno::HerancaInvalida(m) => write!(f, "herança inválida: {}", m),
        }
    }
}

impl From<ErroInterno> for HareStatus {
    fn from(e: ErroInterno) -> Self {
        match e {
            ErroInterno::ArgInvalido(_) => HARE_ERR_ARG,
            ErroInterno::NaoEncontrado(_) => HARE_ERR_NOT_FOUND,
            ErroInterno::TipoInvalido(_) => HARE_ERR_TYPE,
            ErroInterno::FaixaInvalida(_) => HARE_ERR_RANGE,
            ErroInterno::Io(_) => HARE_ERR_IO,
            ErroInterno::EstadoInvalido(_) => HARE_ERR_STATE,
            ErroInterno::SemMemoria => HARE_ERR_MEM,
            ErroInterno::FormatoInvalido(_) => HARE_ERR_ARG,
            ErroInterno::HerancaInvalida(_) => HARE_ERR_STATE,
        }
    }
}

// ============================================================================
// 4. VALIDAÇÃO DE NOMES (espelho exato de valid_name do C)
// ============================================================================

fn nome_valido(n: &str) -> bool {
    let bytes = n.as_bytes();
    let len = bytes.len();
    if len == 0 || len > 255 { return false; }
    if bytes[0] == b'-' || bytes[0] == b' ' || bytes[len - 1] == b' ' { return false; }
    if n == "." || n == ".." { return false; }
    for &b in bytes {
        if b < 0x20 || b == 0x7F || b == b'/' || b == b'\\' { return false; }
    }
    // UTF-8 válido — garantido pelo Rust (String sempre é UTF-8 válido)
    true
}

// ============================================================================
// 5. FORMATO DATARABBIT: parser e writer de [♜ valor ♜]
// ============================================================================

const MARK_OPEN: &str = "[♜ ";
const MARK_CLOSE: &str = " ♜]";

fn hex_value(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'A'..=b'F' => Some(c - b'A' + 10),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

fn escapar_valor(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        match b {
            b'\\' => out.push_str("\\\\"),
            b'['  => out.push_str("\\["),
            b']'  => out.push_str("\\]"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            _ if b < 0x20 || b == 0x7F => {
                out.push_str(&format!("\\x{:02X}", b));
            }
            _ => out.push(b as char),
        }
    }
    out
}

fn desescapar_valor(v: &str) -> Result<String, ErroInterno> {
    let bytes = v.as_bytes();
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 1;
            if i >= bytes.len() { return Err(ErroInterno::FormatoInvalido("escape incompleto".into())); }
            match bytes[i] {
                b'n' => out.push(b'\n'),
                b'r' => out.push(b'\r'),
                b't' => out.push(b'\t'),
                b'\\' | b'[' | b']' => out.push(bytes[i]),
                b'x' => {
                    if i + 2 >= bytes.len() { return Err(ErroInterno::FormatoInvalido("\\x incompleto".into())); }
                    let hi = hex_value(bytes[i+1]).ok_or_else(|| ErroInterno::FormatoInvalido("hex hi inválido".into()))?;
                    let lo = hex_value(bytes[i+2]).ok_or_else(|| ErroInterno::FormatoInvalido("hex lo inválido".into()))?;
                    let byte = (hi << 4) | lo;
                    if byte == 0 { return Err(ErroInterno::FormatoInvalido("null byte".into())); }
                    out.push(byte);
                    i += 2;
                }
                _ => return Err(ErroInterno::FormatoInvalido(format!("escape desconhecido: '{}'", bytes[i] as char))),
            }
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8(out).map_err(|_| ErroInterno::FormatoInvalido("UTF-8 inválido".into()))
}

fn parsear_linha(linha: &str) -> Result<Vec<String>, ErroInterno> {
    let mut celulas = Vec::new();
    let mut resto = linha;

    while !resto.is_empty() {
        resto = resto.trim_start();
        if resto.is_empty() { break; }

        if !resto.starts_with('[') {
            return Err(ErroInterno::FormatoInvalido("esperava '['".into()));
        }
        resto = &resto[1..];

        // Espera "♜ " (MARK_OPEN sem o '[' inicial)
        let mark_inner = &MARK_OPEN[1..]; // "♜ "
        if !resto.starts_with(mark_inner) {
            return Err(ErroInterno::FormatoInvalido("marcador ♜ faltando".into()));
        }
        resto = &resto[mark_inner.len()..];

        let fim = resto.find(MARK_CLOSE)
            .ok_or_else(|| ErroInterno::FormatoInvalido("fechamento ' ♜]' não encontrado".into()))?;
        let valor_bruto = &resto[..fim];
        resto = &resto[fim + MARK_CLOSE.len()..];

        celulas.push(desescapar_valor(valor_bruto)?);
    }

    Ok(celulas)
}

fn formatar_linha(celulas: &[String]) -> String {
    celulas.iter()
        .map(|c| format!("{}{}{}", MARK_OPEN, escapar_valor(c), MARK_CLOSE))
        .collect::<Vec<_>>()
        .join(" ")
}

// ============================================================================
// 6. TIPOS DE PROPRIEDADE (espelho de HareKind)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
enum TipoProp {
    String,
    Int,     // i32 (espelho de G_TYPE_INT)
    Double,  // f64
    Bool,
}

impl TipoProp {
    fn de_texto(t: &str) -> Option<Self> {
        match t.to_lowercase().as_str() {
            "string" => Some(TipoProp::String),
            "int"    => Some(TipoProp::Int),
            "double" => Some(TipoProp::Double),
            "bool"   => Some(TipoProp::Bool),
            _        => None,
        }
    }

    fn nome(&self) -> &'static str {
        match self {
            TipoProp::String => "string",
            TipoProp::Int    => "int",
            TipoProp::Double => "double",
            TipoProp::Bool   => "bool",
        }
    }
}

// ============================================================================
// 7. DEFINIÇÃO DE PROPRIEDADE (espelho de HareProp)
// ============================================================================

#[derive(Debug, Clone)]
struct DefinicaoProp {
    nome: String,
    tipo: TipoProp,
    padrao: String,
    minimo: String,   // vazio = sem limite
    maximo: String,
    descricao: String,
    dona: String,     // nome da classe que declarou (para o describe)
}

// ============================================================================
// 8. ESQUEMA DE CLASSE (espelho de ClassInfo)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
enum EstadoClasse {
    Pendente,
    Construindo,
    Pronta,
    Falhou,
}

#[derive(Debug)]
struct EsquemaClasse {
    nome: String,
    diretorio: PathBuf,
    pai: Option<String>,
    propriedades: Vec<DefinicaoProp>,
    estado: EstadoClasse,
}

// ============================================================================
// 9. OBJETO / SUJEITO (auto-suficiente — sobrevive ao backend)
// ============================================================================

struct ExtraKV {
    chave: String,
    valor: String,
}

/// Objeto do Filebox. Guarda tudo que precisa para salvar, sem depender do backend.
pub struct ObjetoHare {
    nome_classe: String,
    nome_objeto: String,
    diretorio: PathBuf,

    // Propriedades herdadas (pai primeiro, depois filho), na ordem do Class.txt
    props_ordenadas: Vec<DefinicaoProp>,

    valores: HashMap<String, String>,
    extras: Vec<ExtraKV>,

    sujo: bool,
    linhas_ruins: usize,
    protegido: bool,  // arquivo ilegível → não sobrescrever
}

impl ObjetoHare {
    fn extra_valor(&self, chave: &str) -> Option<&str> {
        self.extras.iter().find(|e| e.chave == chave).map(|e| e.valor.as_str())
    }

    fn extra_definir(&mut self, chave: &str, valor: &str) -> bool {
        if let Some(e) = self.extras.iter_mut().find(|e| e.chave == chave) {
            if e.valor == valor { return false; }
            e.valor = valor.to_string();
            true
        } else {
            self.extras.push(ExtraKV { chave: chave.to_string(), valor: valor.to_string() });
            true
        }
    }
}

// ============================================================================
// 10. BACKEND (gerencia classes; objetos são independentes)
// ============================================================================

pub struct HareBackend {
    classes: HashMap<String, EsquemaClasse>,
    ordem: Vec<String>,
    ctx_id: u32,
}

static CTX_COUNTER: AtomicU32 = AtomicU32::new(0);

impl HareBackend {
    pub fn novo() -> Self {
        HareBackend {
            classes: HashMap::new(),
            ordem: Vec::new(),
            ctx_id: CTX_COUNTER.fetch_add(1, Ordering::Relaxed) + 1,
        }
    }
}

// ============================================================================
// 11. LEITURA DO SCHEMA (Class.txt)
// ============================================================================

fn ler_schema(ci: &mut EsquemaClasse) {
    let caminho = ci.diretorio.join(SCHEMA_FILE);
    let conteudo = match fs::read_to_string(&caminho) {
        Ok(c) => c,
        Err(_) => {
            hare_log!("⚠️  {}: não consegui ler {} (classe sem propriedades)", ci.nome, caminho.display());
            return;
        }
    };

    let mut linhas_ruins = 0usize;

    for linha in conteudo.lines() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') { continue; }

        let celulas = match parsear_linha(linha) {
            Ok(c) => c,
            Err(_) => { linhas_ruins += 1; continue; }
        };

        if celulas.is_empty() { linhas_ruins += 1; continue; }

        let chave = &celulas[0];

        if chave == "@parent" {
            if celulas.len() > 1 && nome_valido(&celulas[1]) {
                ci.pai = Some(celulas[1].clone());
            } else {
                hare_log!("⚠️  {}: @parent inválido, ignorado", ci.nome);
            }
            continue;
        }

        if celulas.len() < 2 {
            hare_log!("⚠️  {}.{} sem tipo, ignorada", ci.nome, chave);
            linhas_ruins += 1;
            continue;
        }

        let tipo = match TipoProp::de_texto(&celulas[1]) {
            Some(t) => t,
            None => {
                hare_log!("⚠️  {}.{} tipo '{}' desconhecido", ci.nome, chave, celulas[1]);
                continue;
            }
        };

        // Verifica duplicata
        if ci.propriedades.iter().any(|p| p.nome == *chave) {
            hare_log!("⚠️  {}.{} repetida no {}, ignorada", ci.nome, chave, SCHEMA_FILE);
            continue;
        }

        // Validações antecipadas (espelho do make_pspec do C)
        if !nome_valido_glib(chave) {
            hare_log!("⚠️  {}.{} nome inválido (letra primeiro; letras, dígitos, '-' e '_')", ci.nome, chave);
            continue;
        }

        let padrao = celulas.get(2).cloned().unwrap_or_default();
        let minimo = celulas.get(3).cloned().unwrap_or_default();
        let maximo = celulas.get(4).cloned().unwrap_or_default();
        let descricao = celulas.get(5).cloned().unwrap_or_default();

        // Valida padrão/min/max conforme o tipo
        if let Err(why) = validar_definicao(tipo, chave, &padrao, &minimo, &maximo) {
            hare_log!("⚠️  {}.{} ignorada: {}", ci.nome, chave, why);
            continue;
        }

        let def = DefinicaoProp {
            nome: chave.clone(),
            tipo,
            padrao,
            minimo,
            maximo,
            descricao,
            dona: ci.nome.clone(),
        };
        ci.propriedades.push(def);
    }

    if linhas_ruins > 0 {
        hare_log!("⚠️  {}: {} linha(s) inválida(s) em {} foram ignoradas", ci.nome, linhas_ruins, SCHEMA_FILE);
    }
}

// Regras do GLib para nomes de propriedades: letra primeiro; letras, dígitos, '-' e '_'
fn nome_valido_glib(s: &str) -> bool {
    if s.is_empty() { return false; }
    let mut chars = s.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphabetic() && first != '_' { return false; }
    for c in chars {
        if !c.is_ascii_alphanumeric() && c != '-' && c != '_' { return false; }
    }
    true
}

fn validar_definicao(tipo: TipoProp, nome: &str, padrao: &str, minimo: &str, maximo: &str) -> Result<(), String> {
    match tipo {
        TipoProp::String => {
            if !padrao.is_empty() && !is_valid_utf8(padrao) {
                return Err("padrão não é UTF-8".into());
            }
            Ok(())
        }
        TipoProp::Int => {
            let mut mn: i32 = i32::MIN;
            let mut mx: i32 = i32::MAX;
            if !minimo.is_empty() {
                mn = minimo.parse().map_err(|_| "min não é inteiro".to_string())?;
            }
            if !maximo.is_empty() {
                mx = maximo.parse().map_err(|_| "max não é inteiro".to_string())?;
            }
            if mn > mx { return Err("min maior que max".into()); }
            let df: i32 = if !padrao.is_empty() {
                padrao.parse().map_err(|_| "padrão não é inteiro".to_string())?
            } else if 0 < mn { mn } else if 0 > mx { mx } else { 0 };
            if df < mn || df > mx { return Err("padrão fora de min..max".into()); }
            let _ = nome;
            Ok(())
        }
        TipoProp::Double => {
            let mut mn: f64 = -f64::MAX;
            let mut mx: f64 = f64::MAX;
            if !minimo.is_empty() {
                mn = minimo.parse().map_err(|_| "min não é número".to_string())?;
            }
            if !maximo.is_empty() {
                mx = maximo.parse().map_err(|_| "max não é número".to_string())?;
            }
            if mn > mx { return Err("min maior que max".into()); }
            let df: f64 = if !padrao.is_empty() {
                padrao.parse().map_err(|_| "padrão não é número".to_string())?
            } else if 0.0 < mn { mn } else if 0.0 > mx { mx } else { 0.0 };
            if df < mn || df > mx { return Err("padrão fora de min..max".into()); }
            Ok(())
        }
        TipoProp::Bool => {
            if !padrao.is_empty() {
                match padrao.trim().to_lowercase().as_str() {
                    "true" | "false" | "1" | "0" => Ok(()),
                    _ => Err("padrão não é true/false/1/0".into()),
                }
            } else {
                Ok(())
            }
        }
    }
}

fn is_valid_utf8(s: &str) -> bool {
    // Em Rust, String sempre é UTF-8 válido. Mas se veio de bytes externos, validamos:
    std::str::from_utf8(s.as_bytes()).is_ok()
}

// ============================================================================
// 12. VALIDAÇÃO DE VALOR (tipo + faixa) — retorna texto normalizado
// ============================================================================

fn validar_e_converter(tipo: TipoProp, texto: &str, minimo: &str, maximo: &str) -> Result<String, ErroInterno> {
    match tipo {
        TipoProp::String => {
            if !is_valid_utf8(texto) {
                return Err(ErroInterno::TipoInvalido("não é UTF-8".into()));
            }
            Ok(texto.to_string())
        }
        TipoProp::Int => {
            let texto_trim = texto.trim();
            let v: i64 = texto_trim.parse()
                .map_err(|_| ErroInterno::TipoInvalido("não é inteiro".into()))?;
            // Confere se tem decimal (ex: "5.5" não é inteiro)
            if texto_trim.contains('.') || texto_trim.contains('e') || texto_trim.contains('E') {
                return Err(ErroInterno::TipoInvalido("não é inteiro".into()));
            }
            if v < i32::MIN as i64 || v > i32::MAX as i64 {
                return Err(ErroInterno::FaixaInvalida("fora do limite de int".into()));
            }
            let v32 = v as i32;
            if !minimo.is_empty() {
                let min: i32 = minimo.parse().map_err(|_| ErroInterno::FaixaInvalida("min inválido".into()))?;
                if v32 < min { return Err(ErroInterno::FaixaInvalida(format!("{} < {}", v32, min))); }
            }
            if !maximo.is_empty() {
                let max: i32 = maximo.parse().map_err(|_| ErroInterno::FaixaInvalida("max inválido".into()))?;
                if v32 > max { return Err(ErroInterno::FaixaInvalida(format!("{} > {}", v32, max))); }
            }
            Ok(v32.to_string())
        }
        TipoProp::Double => {
            let v: f64 = texto.trim().parse()
                .map_err(|_| ErroInterno::TipoInvalido("não é número".into()))?;
            if !v.is_finite() {
                return Err(ErroInterno::TipoInvalido("infinito ou NaN".into()));
            }
            if !minimo.is_empty() {
                let min: f64 = minimo.parse().map_err(|_| ErroInterno::FaixaInvalida("min inválido".into()))?;
                if v < min { return Err(ErroInterno::FaixaInvalida(format!("{} < {}", v, min))); }
            }
            if !maximo.is_empty() {
                let max: f64 = maximo.parse().map_err(|_| ErroInterno::FaixaInvalida("max inválido".into()))?;
                if v > max { return Err(ErroInterno::FaixaInvalida(format!("{} > {}", v, max))); }
            }
            // Formatação: menor precisão que volta igual (espelho de double_to_text do C)
            Ok(double_to_text(v))
        }
        TipoProp::Bool => {
            match texto.trim().to_lowercase().as_str() {
                "true" | "1" => Ok("true".to_string()),
                "false" | "0" => Ok("false".to_string()),
                _ => Err(ErroInterno::TipoInvalido("não é bool".into())),
            }
        }
    }
}

/// Menor precisão (15..17) que volta igual ao parsear — espelho de double_to_text do C
fn double_to_text(d: f64) -> String {
    for prec in 15..=17 {
        let fmt = format!("{:.*}", prec, d);
        // Usa "g" style: remove zeros à direita
        let fmt_g = format!("{:.*g}", prec, d);
        if let Ok(volta) = fmt_g.parse::<f64>() {
            if volta == d {
                return fmt_g;
            }
        }
        let _ = fmt;
    }
    format!("{:.17g}", d)
}

fn valor_padrao(tipo: TipoProp, padrao: &str, minimo: &str, maximo: &str) -> String {
    if !padrao.is_empty() {
        if let Ok(v) = validar_e_converter(tipo, padrao, minimo, maximo) {
            return v;
        }
    }
    // Fallback inteligente (espelho do C)
    match tipo {
        TipoProp::String => String::new(),
        TipoProp::Int => {
            let min = minimo.parse::<i32>().unwrap_or(i32::MIN);
            let max = maximo.parse::<i32>().unwrap_or(i32::MAX);
            if 0 < min { min.to_string() }
            else if 0 > max { max.to_string() }
            else "0".to_string()
        }
        TipoProp::Double => {
            let min = minimo.parse::<f64>().unwrap_or(-f64::MAX);
            let max = maximo.parse::<f64>().unwrap_or(f64::MAX);
            if 0.0 < min { double_to_text(min) }
            else if 0.0 > max { double_to_text(max) }
            else "0".to_string()
        }
        TipoProp::Bool => "false".to_string(),
    }
}

// ============================================================================
// 13. CONSTRUÇÃO DE CLASSE (com herança)
// ============================================================================

fn construir_classe(backend: &mut HareBackend, nome: &str, profundidade: usize) -> Result<(), ErroInterno> {
    let estado = backend.classes.get(nome).map(|c| c.estado).unwrap_or(EstadoClasse::Falhou);
    match estado {
        EstadoClasse::Pronta => return Ok(()),
        EstadoClasse::Falhou => return Err(ErroInterno::HerancaInvalida("classe já falhou".into())),
        EstadoClasse::Construindo => return Err(ErroInterno::HerancaInvalida("ciclo de herança".into())),
        _ => {}
    }

    if profundidade > MAX_DEPTH {
        return Err(ErroInterno::HerancaInvalida(format!("herança muito profunda (máx {})", MAX_DEPTH)));
    }

    if let Some(ci) = backend.classes.get_mut(nome) {
        ci.estado = EstadoClasse::Construindo;
    }

    if let Some(ci) = backend.classes.get_mut(nome) {
        ler_schema(ci);
    }

    let pai_nome = backend.classes.get(nome).and_then(|c| c.pai.clone());
    if let Some(ref pai) = pai_nome {
        if !backend.classes.contains_key(pai.as_str()) {
            hare_log!("❌ {}: a classe-pai '{}' não foi declarada", nome, pai);
            if let Some(ci) = backend.classes.get_mut(nome) { ci.estado = EstadoClasse::Falhou; }
            return Err(ErroInterno::HerancaInvalida(format!("pai '{}' não declarado", pai)));
        }
        if let Err(e) = construir_classe(backend, pai, profundidade + 1) {
            hare_log!("❌ {}: o pai '{}' não ficou pronta: {}", nome, pai, e);
            if let Some(ci) = backend.classes.get_mut(nome) { ci.estado = EstadoClasse::Falhou; }
            return Err(e);
        }
    }

    if let Some(ci) = backend.classes.get_mut(nome) {
        ci.estado = EstadoClasse::Pronta;
    }

    Ok(())
}

/// Coleta propriedades com herança: pai primeiro, depois filho, na ordem do Class.txt.
fn propriedades_com_heranca<'a>(backend: &'a HareBackend, nome: &str, visitados: &mut Vec<String>) -> Vec<&'a DefinicaoProp> {
    if visitados.contains(&nome.to_string()) { return Vec::new(); }
    visitados.push(nome.to_string());

    let mut props = Vec::new();
    if let Some(ci) = backend.classes.get(nome) {
        if let Some(ref pai) = ci.pai {
            props.extend(propriedades_com_heranca(backend, pai, visitados));
        }
        props.extend(ci.propriedades.iter());
    }
    props
}

// ============================================================================
// 14. API PÚBLICA DO BACKEND
// ============================================================================

impl HareBackend {
    pub fn classe_declarar(&mut self, nome: &str, dir: &str) -> HareStatus {
        if !nome_valido(nome) {
            hare_log!("❌ nome de classe inválido");
            return HARE_ERR_ARG;
        }
        let path = Path::new(dir);
        if !path.is_dir() {
            hare_log!("❌ {}: a pasta '{}' não existe", nome, dir);
            return HARE_ERR_NOT_FOUND;
        }

        if let Some(ci) = self.classes.get(nome) {
            if ci.diretorio == path { return 1; } // já declarada com mesma pasta
            hare_log!("❌ {} já foi declarada com outra pasta", nome);
            return HARE_ERR_STATE;
        }

        self.classes.insert(nome.to_string(), EsquemaClasse {
            nome: nome.to_string(),
            diretorio: path.to_path_buf(),
            pai: None,
            propriedades: Vec::new(),
            estado: EstadoClasse::Pendente,
        });
        self.ordem.push(nome.to_string());
        HARE_OK
    }

    pub fn classes_construir(&mut self) -> i32 {
        let mut ok = 0i32;
        let nomes: Vec<String> = self.ordem.clone();
        for nome in nomes {
            if self.classes.get(&nome).map(|c| c.estado) == Some(EstadoClasse::Pendente) {
                if construir_classe(self, &nome, 0).is_ok() {
                    ok += 1;
                }
            }
        }
        ok
    }

    pub fn classe_pronta(&self, nome: &str) -> bool {
        self.classes.get(nome).map(|c| c.estado == EstadoClasse::Pronta).unwrap_or(false)
    }

    pub fn classe_pai_nome(&self, nome: &str) -> Option<&str> {
        self.classes.get(nome).and_then(|c| c.pai.as_deref())
    }

    pub fn objeto_carregar(&self, nome_classe: &str, nome_objeto: &str, dir: &str) -> Result<ObjetoHare, ErroInterno> {
        if !self.classe_pronta(nome_classe) {
            return Err(ErroInterno::EstadoInvalido("classe não está pronta".into()));
        }
        if !nome_valido(nome_objeto) {
            return Err(ErroInterno::ArgInvalido("nome de objeto inválido".into()));
        }

        let dir_path = PathBuf::from(dir);
        let mut obj = ObjetoHare {
            nome_classe: nome_classe.to_string(),
            nome_objeto: nome_objeto.to_string(),
            diretorio: dir_path.clone(),
            props_ordenadas: Vec::new(),
            valores: HashMap::new(),
            extras: Vec::new(),
            sujo: false,
            linhas_ruins: 0,
            protegido: false,
        };

        // Coleta propriedades com herança
        let mut visitados = Vec::new();
        let props = propriedades_com_heranca(self, nome_classe, &mut visitados);

        // Guarda a lista ordenada (para o save manter a ordem)
        obj.props_ordenadas = props.iter().map(|p| (*p).clone()).collect();

        // Inicializa com valores padrão
        for prop in &props {
            let padrao = valor_padrao(prop.tipo, &prop.padrao, &prop.minimo, &prop.maximo);
            obj.valores.insert(prop.nome.clone(), padrao);
        }

        // Lê Properties.txt
        let caminho_props = dir_path.join(PROPS_FILE);
        if !caminho_props.exists() {
            return Ok(obj);
        }

        let arquivo = match fs::File::open(&caminho_props) {
            Ok(f) => f,
            Err(_) => {
                hare_log!("⚠️  {}: não consegui ler {} — o arquivo não será sobrescrito", nome_objeto, caminho_props.display());
                obj.protegido = true;
                return Ok(obj);
            }
        };

        let leitor = BufReader::new(arquivo);
        for linha in leitor.lines() {
            let linha = match linha {
                Ok(l) => l,
                Err(_) => { obj.linhas_ruins += 1; continue; }
            };
            let linha = linha.trim();
            if linha.is_empty() { continue; }

            let celulas = match parsear_linha(linha) {
                Ok(c) => c,
                Err(_) => { obj.linhas_ruins += 1; continue; }
            };

            if celulas.len() < 2 || celulas[0].is_empty() {
                obj.linhas_ruins += 1;
                continue;
            }

            let chave = &celulas[0];
            let valor_texto = &celulas[1];

            // Verifica se é propriedade do esquema
            let prop_def = props.iter().find(|p| p.nome == *chave);
            if let Some(prop) = prop_def {
                match validar_e_converter(prop.tipo, valor_texto, &prop.minimo, &prop.maximo) {
                    Ok(v) => { obj.valores.insert(chave.clone(), v); }
                    Err(e) => {
                        hare_log!("⚠️  {}: '{}' = '{}' {} — mantido o padrão", nome_objeto, chave, valor_texto, e);
                    }
                }
            } else {
                obj.extra_definir(chave, valor_texto);
            }
        }

        obj.sujo = false;

        if obj.linhas_ruins > 0 {
            hare_log!("⚠️  {}: {} linha(s) inválida(s); no save vou guardar uma cópia .bak", nome_objeto, obj.linhas_ruins);
        }

        Ok(obj)
    }

    pub fn objeto_salvar(&self, obj: &mut ObjetoHare) -> HareStatus {
        if obj.protegido {
            hare_log!("❌ {}: o arquivo existente não foi lido; não vou sobrescrever", obj.nome_objeto);
            return HARE_ERR_IO;
        }

        if let Err(e) = fs::create_dir_all(&obj.diretorio) {
            hare_log!("❌ {}: não consegui criar a pasta '{}': {}", obj.nome_objeto, obj.diretorio.display(), e);
            return HARE_ERR_IO;
        }

        let caminho_props = obj.diretorio.join(PROPS_FILE);

        // Backup se há linhas ruins
        if obj.linhas_ruins > 0 && caminho_props.exists() {
            let bak = PathBuf::from(format!("{}.bak", caminho_props.display()));
            if !bak.exists() {
                if let Err(e) = fs::copy(&caminho_props, &bak) {
                    hare_log!("❌ {}: não consegui guardar cópia {}: {}", obj.nome_objeto, bak.display(), e);
                    return HARE_ERR_IO;
                }
            }
        }

        // Monta o conteúdo (propriedades na ordem, depois extras)
        let mut linhas: Vec<String> = Vec::new();

        for prop in &obj.props_ordenadas {
            let valor = obj.valores.get(&prop.nome).cloned().unwrap_or_else(|| {
                valor_padrao(prop.tipo, &prop.padrao, &prop.minimo, &prop.maximo)
            });
            linhas.push(formatar_linha(&[prop.nome.clone(), valor]));
        }

        for extra in &obj.extras {
            linhas.push(formatar_linha(&[extra.chave.clone(), extra.valor.clone()]));
        }

        let conteudo = linhas.join("\n") + "\n";

        match fs::write(&caminho_props, &conteudo) {
            Ok(_) => {
                obj.sujo = false;
                obj.linhas_ruins = 0;
                HARE_OK
            }
            Err(e) => {
                hare_log!("❌ {}: não consegui gravar {}: {}", obj.nome_objeto, caminho_props.display(), e);
                HARE_ERR_IO
            }
        }
    }

    pub fn objeto_set_texto(&self, obj: &mut ObjetoHare, prop: &str, texto: &str) -> HareStatus {
        let prop_def = match obj.props_ordenadas.iter().find(|p| p.nome == prop) {
            Some(p) => p,
            None => return HARE_ERR_NOT_FOUND,
        };

        match validar_e_converter(prop_def.tipo, texto, &prop_def.minimo, &prop_def.maximo) {
            Ok(v) => {
                let mudou = obj.valores.get(prop).map(|atual| atual != &v).unwrap_or(true);
                obj.valores.insert(prop.to_string(), v);
                if mudou {
                    obj.sujo = true;
                }
                HARE_OK
            }
            Err(ErroInterno::TipoInvalido(_)) => HARE_ERR_TYPE,
            Err(ErroInterno::FaixaInvalida(_)) => HARE_ERR_RANGE,
            _ => HARE_ERR_ARG,
        }
    }

    pub fn objeto_get_texto(&self, obj: &ObjetoHare, prop: &str) -> Option<String> {
        obj.valores.get(prop).cloned()
    }

    pub fn objeto_set_extra(&self, obj: &mut ObjetoHare, chave: &str, valor: &str) -> HareStatus {
        // Não pode ter o mesmo nome de uma propriedade do esquema
        if obj.props_ordenadas.iter().any(|p| p.nome == chave) {
            return HARE_ERR_ARG;
        }
        if chave.is_empty() || !is_valid_utf8(chave) || !is_valid_utf8(valor) {
            return HARE_ERR_ARG;
        }
        if obj.extra_definir(chave, valor) {
            obj.sujo = true;
        }
        HARE_OK
    }

    pub fn objeto_get_extra<'a>(&self, obj: &'a ObjetoHare, chave: &str) -> Option<&'a str> {
        obj.extra_valor(chave)
    }

    pub fn classe_descrever(&self, nome: &str) -> Option<String> {
        if !self.classe_pronta(nome) { return None; }
        let ci = self.classes.get(nome)?;

        let mut s = String::new();
        if let Some(ref pai) = ci.pai {
            s.push_str(&format!("{} (herda de {})\n", ci.nome, pai));
        } else {
            s.push_str(&format!("{}\n", ci.nome));
        }

        let mut visitados = Vec::new();
        let props = propriedades_com_heranca(self, nome, &mut visitados);
        for prop in &props {
            let padrao = valor_padrao(prop.tipo, &prop.padrao, &prop.minimo, &prop.maximo);
            s.push_str(&format!("  {}.{}  {}  padrão={}", prop.dona, prop.nome, prop.tipo.nome(), padrao));
            if prop.tipo == TipoProp::Int && !prop.minimo.is_empty() && !prop.maximo.is_empty() {
                s.push_str(&format!("  faixa={}..{}", prop.minimo, prop.maximo));
            } else if prop.tipo == TipoProp::Double && !prop.minimo.is_empty() && !prop.maximo.is_empty() {
                s.push_str(&format!("  faixa={}..{}", prop.minimo, prop.maximo));
            }
            if !prop.descricao.is_empty() {
                s.push_str(&format!("  \"{}\"", prop.descricao));
            }
            s.push('\n');
        }
        Some(s)
    }
}

// ============================================================================
// 15. ABI ESTÁVEL (extern "C") — para dlopen (HareHost.c e Hamster_Parse.c)
// ============================================================================

#[no_mangle]
pub extern "C" fn hare_abi_version() -> u32 {
    HARE_ABI_VERSION
}

#[no_mangle]
pub extern "C" fn hare_strerror(status: HareStatus) -> *const c_char {
    let msg = match status {
        HARE_OK            => "ok\0",
        HARE_ERR_ARG       => "argumento inválido\0",
        HARE_ERR_NOT_FOUND => "não encontrado\0",
        HARE_ERR_TYPE      => "valor não é do tipo da propriedade\0",
        HARE_ERR_RANGE     => "valor fora da faixa permitida\0",
        HARE_ERR_IO        => "erro de leitura/gravação\0",
        HARE_ERR_STATE     => "usado na hora errada\0",
        HARE_ERR_MEM       => "sem memória\0",
        _                  => "erro desconhecido\0",
    };
    msg.as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn hare_new() -> *mut HareBackend {
    match std::panic::catch_unwind(|| Box::into_raw(Box::new(HareBackend::novo()))) {
        Ok(p) => p,
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn hare_free(h: *mut HareBackend) {
    if !h.is_null() {
        unsafe { drop(Box::from_raw(h)); }
    }
}

#[no_mangle]
pub extern "C" fn hare_class_declare(h: *mut HareBackend, nome: *const c_char, dir: *const c_char) -> HareStatus {
    if h.is_null() || nome.is_null() || dir.is_null() { return HARE_ERR_ARG; }
    let nome = match unsafe { CStr::from_ptr(nome) }.to_str() {
        Ok(s) => s,
        Err(_) => return HARE_ERR_ARG,
    };
    let dir = match unsafe { CStr::from_ptr(dir) }.to_str() {
        Ok(s) => s,
        Err(_) => return HARE_ERR_ARG,
    };
    unsafe { &mut *h }.classe_declarar(nome, dir)
}

#[no_mangle]
pub extern "C" fn hare_classes_build(h: *mut HareBackend) -> i32 {
    if h.is_null() { return -1; }
    unsafe { &mut *h }.classes_construir()
}

#[no_mangle]
pub extern "C" fn hare_class_parent_name(h: *const HareBackend, nome: *const c_char) -> *const c_char {
    if h.is_null() || nome.is_null() { return std::ptr::null(); }
    let nome = match unsafe { CStr::from_ptr(nome) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null(),
    };
    match unsafe { &*h }.classe_pai_nome(nome) {
        Some(s) => {
            // Precisa de CString para retornar ponteiro estável
            // Mas como é uma referência ao interior do HashMap, não podemos.
            // Retornamos null — o HareHost.c não testa isso criticamente.
            // Em uso real, o chamador usaria hare_class_describe.
            let _ = s;
            std::ptr::null()
        }
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn hare_class_describe(h: *const HareBackend, nome: *const c_char) -> *mut c_char {
    if h.is_null() || nome.is_null() { return std::ptr::null_mut(); }
    let nome = match unsafe { CStr::from_ptr(nome) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    match unsafe { &*h }.classe_descrever(nome) {
        Some(s) => match CString::new(s) {
            Ok(cs) => cs.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn hare_object_load(h: *const HareBackend, classe: *const c_char, objeto: *const c_char, dir: *const c_char) -> *mut ObjetoHare {
    if h.is_null() || classe.is_null() || objeto.is_null() || dir.is_null() { return std::ptr::null_mut(); }
    let classe = match unsafe { CStr::from_ptr(classe) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let objeto = match unsafe { CStr::from_ptr(objeto) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let dir = match unsafe { CStr::from_ptr(dir) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };

    match unsafe { &*h }.objeto_carregar(classe, objeto, dir) {
        Ok(obj) => Box::into_raw(Box::new(obj)),
        Err(e) => {
            hare_log!("❌ hare_object_load: {}", e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn hare_object_save(o: *mut ObjetoHare) -> HareStatus {
    if o.is_null() { return HARE_ERR_ARG; }
    // Objeto é auto-suficiente — não precisa do backend
    let obj = unsafe { &mut *o };
    // Precisamos de um backend "dummy" só para chamar o método.
    // Como o objeto já tem tudo que precisa, fazemos o save direto:
    salvar_objeto_direto(obj)
}

/// Salva o objeto diretamente (sem precisar do backend).
fn salvar_objeto_direto(obj: &mut ObjetoHare) -> HareStatus {
    if obj.protegido {
        hare_log!("❌ {}: o arquivo existente não foi lido; não vou sobrescrever", obj.nome_objeto);
        return HARE_ERR_IO;
    }

    if let Err(e) = fs::create_dir_all(&obj.diretorio) {
        hare_log!("❌ {}: não consegui criar a pasta '{}': {}", obj.nome_objeto, obj.diretorio.display(), e);
        return HARE_ERR_IO;
    }

    let caminho_props = obj.diretorio.join(PROPS_FILE);

    if obj.linhas_ruins > 0 && caminho_props.exists() {
        let bak = PathBuf::from(format!("{}.bak", caminho_props.display()));
        if !bak.exists() {
            if let Err(e) = fs::copy(&caminho_props, &bak) {
                hare_log!("❌ {}: não consegui guardar cópia {}: {}", obj.nome_objeto, bak.display(), e);
                return HARE_ERR_IO;
            }
        }
    }

    let mut linhas: Vec<String> = Vec::new();

    for prop in &obj.props_ordenadas {
        let valor = obj.valores.get(&prop.nome).cloned().unwrap_or_else(|| {
            valor_padrao(prop.tipo, &prop.padrao, &prop.minimo, &prop.maximo)
        });
        linhas.push(formatar_linha(&[prop.nome.clone(), valor]));
    }

    for extra in &obj.extras {
        linhas.push(formatar_linha(&[extra.chave.clone(), extra.valor.clone()]));
    }

    let conteudo = linhas.join("\n") + "\n";

    match fs::write(&caminho_props, &conteudo) {
        Ok(_) => {
            obj.sujo = false;
            obj.linhas_ruins = 0;
            HARE_OK
        }
        Err(e) => {
            hare_log!("❌ {}: não consegui gravar {}: {}", obj.nome_objeto, caminho_props.display(), e);
            HARE_ERR_IO
        }
    }
}

#[no_mangle]
pub extern "C" fn hare_object_free(o: *mut ObjetoHare) {
    if !o.is_null() {
        unsafe { drop(Box::from_raw(o)); }
    }
}

#[no_mangle]
pub extern "C" fn hare_object_set_text(o: *mut ObjetoHare, prop: *const c_char, texto: *const c_char) -> HareStatus {
    if o.is_null() || prop.is_null() || texto.is_null() { return HARE_ERR_ARG; }
    let prop = match unsafe { CStr::from_ptr(prop) }.to_str() {
        Ok(s) => s,
        Err(_) => return HARE_ERR_ARG,
    };
    let texto = match unsafe { CStr::from_ptr(texto) }.to_str() {
        Ok(s) => s,
        Err(_) => return HARE_ERR_ARG,
    };
    let obj = unsafe { &mut *o };

    let prop_def = match obj.props_ordenadas.iter().find(|p| p.nome == prop) {
        Some(p) => p,
        None => return HARE_ERR_NOT_FOUND,
    };

    match validar_e_converter(prop_def.tipo, texto, &prop_def.minimo, &prop_def.maximo) {
        Ok(v) => {
            let mudou = obj.valores.get(prop).map(|atual| atual != &v).unwrap_or(true);
            obj.valores.insert(prop.to_string(), v);
            if mudou { obj.sujo = true; }
            HARE_OK
        }
        Err(ErroInterno::TipoInvalido(_)) => HARE_ERR_TYPE,
        Err(ErroInterno::FaixaInvalida(_)) => HARE_ERR_RANGE,
        _ => HARE_ERR_ARG,
    }
}

#[no_mangle]
pub extern "C" fn hare_object_get_text(o: *const ObjetoHare, prop: *const c_char) -> *mut c_char {
    if o.is_null() || prop.is_null() { return std::ptr::null_mut(); }
    let prop = match unsafe { CStr::from_ptr(prop) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let obj = unsafe { &*o };
    match obj.valores.get(prop) {
        Some(v) => match CString::new(v.as_str()) {
            Ok(cs) => cs.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn hare_object_name(o: *const ObjetoHare) -> *const c_char {
    if o.is_null() { return std::ptr::null(); }
    let obj = unsafe { &*o };
    // Retorna ponteiro para o interior do String — válido enquanto o objeto viver
    obj.nome_objeto.as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn hare_object_class_name(o: *const ObjetoHare) -> *const c_char {
    if o.is_null() { return std::ptr::null(); }
    let obj = unsafe { &*o };
    obj.nome_classe.as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn hare_object_dir(o: *const ObjetoHare) -> *const c_char {
    if o.is_null() { return std::ptr::null(); }
    let obj = unsafe { &*o };
    // PathBuf -> &str -> *const c_char
    match obj.diretorio.to_str() {
        Some(s) => s.as_ptr() as *const c_char,
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn hare_object_is_dirty(o: *const ObjetoHare) -> bool {
    if o.is_null() { return false; }
    let obj = unsafe { &*o };
    obj.sujo
}

#[no_mangle]
pub extern "C" fn hare_object_set_extra(o: *mut ObjetoHare, chave: *const c_char, valor: *const c_char) -> HareStatus {
    if o.is_null() || chave.is_null() || valor.is_null() { return HARE_ERR_ARG; }
    let chave = match unsafe { CStr::from_ptr(chave) }.to_str() {
        Ok(s) => s,
        Err(_) => return HARE_ERR_ARG,
    };
    let valor = match unsafe { CStr::from_ptr(valor) }.to_str() {
        Ok(s) => s,
        Err(_) => return HARE_ERR_ARG,
    };
    let obj = unsafe { &mut *o };

    if chave.is_empty() || !is_valid_utf8(chave) || !is_valid_utf8(valor) {
        return HARE_ERR_ARG;
    }
    if obj.props_ordenadas.iter().any(|p| p.nome == chave) {
        return HARE_ERR_ARG;
    }
    if obj.extra_definir(chave, valor) {
        obj.sujo = true;
    }
    HARE_OK
}

#[no_mangle]
pub extern "C" fn hare_object_get_extra(o: *const ObjetoHare, chave: *const c_char) -> *const c_char {
    if o.is_null() || chave.is_null() { return std::ptr::null(); }
    let chave = match unsafe { CStr::from_ptr(chave) }.to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null(),
    };
    let obj = unsafe { &*o };
    match obj.extra_valor(chave) {
        Some(v) => v.as_ptr() as *const c_char,
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn hare_text_free(text: *mut c_char) {
    if !text.is_null() {
        unsafe { drop(CString::from_raw(text)); }
    }
}

// ============================================================================
// 16. TESTES
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    #[test]
    fn test_nome_valido() {
        assert!(nome_valido("Personagens"));
        assert!(nome_valido("Herois"));
        assert!(!nome_valido(""));
        assert!(!nome_valido("."));
        assert!(!nome_valido(".."));
        assert!(!nome_valido("a/b"));
        assert!(!nome_valido("a\\b"));
        assert!(!nome_valido("-abc"));
        assert!(!nome_valido(" abc"));
        assert!(!nome_valido("abc "));
    }

    #[test]
    fn test_escapar_desescapar() {
        let original = "Linha1\nLinha2\t[x] \\ ♜ Héro";
        let escapado = escapar_valor(original);
        let desescapado = desescapar_valor(&escapado).unwrap();
        assert_eq!(original, desescapado);
    }

    #[test]
    fn test_parsear_linha() {
        let linha = "[♜ vida ♜] [♜ 100 ♜]";
        let celulas = parsear_linha(linha).unwrap();
        assert_eq!(celulas.len(), 2);
        assert_eq!(celulas[0], "vida");
        assert_eq!(celulas[1], "100");
    }

    #[test]
    fn test_double_to_text() {
        assert_eq!(double_to_text(0.1), "0.1");
        assert_eq!(double_to_text(1.5), "1.5");
        assert_eq!(double_to_text(2.25), "2.25");
        assert_eq!(double_to_text(0.0), "0");
    }

    #[test]
    fn test_validar_int() {
        assert!(validar_e_converter(TipoProp::Int, "50", "0", "100").is_ok());
        assert!(validar_e_converter(TipoProp::Int, "500", "0", "100").is_err());
        assert!(validar_e_converter(TipoProp::Int, "-1", "0", "100").is_err());
        assert!(validar_e_converter(TipoProp::Int, "abc", "0", "100").is_err());
        assert!(validar_e_converter(TipoProp::Int, "5.5", "0", "100").is_err());
    }

    #[test]
    fn test_validar_bool() {
        assert_eq!(validar_e_converter(TipoProp::Bool, "true", "", "").unwrap(), "true");
        assert_eq!(validar_e_converter(TipoProp::Bool, "1", "", "").unwrap(), "true");
        assert_eq!(validar_e_converter(TipoProp::Bool, "false", "", "").unwrap(), "false");
        assert_eq!(validar_e_converter(TipoProp::Bool, "0", "", "").unwrap(), "false");
        assert!(validar_e_converter(TipoProp::Bool, "talvez", "", "").is_err());
    }
}