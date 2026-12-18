// ============================================================================
// 🐇 HareBackend.rs — Backend dinâmico do Filebox (Rust)
// ABI estável para dlopen. Regra #1: a UI nunca para.
// ============================================================================

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::fmt;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::raw::c_char;
use std::path::{Path, PathBuf};

// ============================================================================
// 1. CÓDIGOS DE RETORNO (ABI estável, espelho do C)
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
const SCHEMA_FILE: &str = "Class.sqlite";
const PROPS_FILE: &str = "Properties.sqlite";
const LEGACY_SCHEMA_FILE: &str = "Class.txt";
const LEGACY_PROPS_FILE: &str = "Properties.txt";
const MAX_DEPTH: usize = 16;

// ============================================================================
// 2. ERROS INTERNOS (para uso dentro do Rust)
// ============================================================================

#[derive(Debug)]
enum ErroInterno {
    ArgInvalido(String),
    TipoInvalido(String),
    FaixaInvalida(String),
    EstadoInvalido(String),
    FormatoInvalido(String),
    HerancaInvalida(String),
}

impl fmt::Display for ErroInterno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroInterno::ArgInvalido(m) => write!(f, "argumento inválido: {}", m),
            ErroInterno::TipoInvalido(m) => write!(f, "tipo inválido: {}", m),
            ErroInterno::FaixaInvalida(m) => write!(f, "faixa inválida: {}", m),
            ErroInterno::EstadoInvalido(m) => write!(f, "estado inválido: {}", m),
            ErroInterno::FormatoInvalido(m) => write!(f, "formato inválido: {}", m),
            ErroInterno::HerancaInvalida(m) => write!(f, "herança inválida: {}", m),
        }
    }
}

impl From<ErroInterno> for HareStatus {
    fn from(e: ErroInterno) -> Self {
        match e {
            ErroInterno::ArgInvalido(_) => HARE_ERR_ARG,
            ErroInterno::TipoInvalido(_) => HARE_ERR_TYPE,
            ErroInterno::FaixaInvalida(_) => HARE_ERR_RANGE,
            ErroInterno::EstadoInvalido(_) => HARE_ERR_STATE,
            ErroInterno::FormatoInvalido(_) => HARE_ERR_ARG,
            ErroInterno::HerancaInvalida(_) => HARE_ERR_STATE,
        }
    }
}

// Log no stderr (Regra 2: terminal é apenas para logs)
macro_rules! hare_log {
    ($($arg:tt)*) => {
        eprint!("[hare] ");
        eprintln!($($arg)*);
    };
}

// ============================================================================
// 3. VALIDAÇÃO DE NOMES (espelho de valid_name do C)
// ============================================================================

fn nome_valido(n: &str) -> bool {
    if n.is_empty() || n.len() > 255 { return false; }
    if n.starts_with('-') || n.starts_with(' ') || n.ends_with(' ') { return false; }
    if n == "." || n == ".." { return false; }
    for c in n.chars() {
        if c == '/' || c == '\\' { return false; }
        if (c as u32) < 0x20 || c == '\x7F' { return false; }
    }
    true
}

// ============================================================================
// 4. FORMATO DATARABBIT: parser e writer de células [♜ valor ♜]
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
                _ => return Err(ErroInterno::FormatoInvalido("escape desconhecido".into())),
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
        
        if !resto.starts_with(MARK_OPEN.trim_start_matches('[')) {
            return Err(ErroInterno::FormatoInvalido("marcador ♜ faltando".into()));
        }
        let inicio_valor = MARK_OPEN.len() - 1;
        if resto.len() < inicio_valor {
            return Err(ErroInterno::FormatoInvalido("linha muito curta".into()));
        }
        resto = &resto[inicio_valor..];
        
        let fim = resto.find(MARK_CLOSE).ok_or_else(|| ErroInterno::FormatoInvalido("fechamento faltando".into()))?;
        let valor_bruto = &resto[..fim];
        resto = &resto[fim + MARK_CLOSE.len()..];
        
        celulas.push(desescapar_valor(valor_bruto)?);
    }
    
    Ok(celulas)
}


// ============================================================================
// 5. TIPOS DE PROPRIEDADE (espelho de HareKind)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
enum TipoProp {
    String,
    Int,
    Double,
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
// 6. DEFINIÇÃO DE PROPRIEDADE (espelho de HareProp)
// ============================================================================

#[derive(Debug, Clone)]
struct DefinicaoProp {
    nome: String,
    tipo: TipoProp,
    padrao: String,
    minimo: String,
    maximo: String,
    descricao: String,
}

// ============================================================================
// 7. ESQUEMA DE CLASSE (espelho de ClassInfo)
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
// 8. OBJETO / SUJEITO (espelho de HareObject)
// ============================================================================

struct ExtraKV {
    chave: String,
    valor: String,
    c_valor: CString,
}

pub struct ObjetoHare {
    nome_objeto: String,
    diretorio: PathBuf,
    c_nome_classe: CString,
    c_nome_objeto: CString,
    c_diretorio: CString,
    definicoes: Vec<DefinicaoProp>,
    valores: HashMap<String, String>,
    extras: Vec<ExtraKV>,
    sujo: bool,
    carregando: bool,
    linhas_ruins: usize,
    protegido: bool,
}

impl ObjetoHare {
    fn novo(nome_classe: &str, nome_objeto: &str, dir: PathBuf) -> Self {
        ObjetoHare {
            nome_objeto: nome_objeto.to_string(),
            c_nome_classe: CString::new(nome_classe).unwrap_or_default(),
            c_nome_objeto: CString::new(nome_objeto).unwrap_or_default(),
            c_diretorio: CString::new(dir.to_string_lossy().as_bytes()).unwrap_or_default(),
            diretorio: dir,
            definicoes: Vec::new(),
            valores: HashMap::new(),
            extras: Vec::new(),
            sujo: false,
            carregando: false,
            linhas_ruins: 0,
            protegido: false,
        }
    }
    
    fn extra_definir(&mut self, chave: &str, valor: &str) -> bool {
        if let Some(e) = self.extras.iter_mut().find(|e| e.chave == chave) {
            if e.valor == valor { return false; }
            e.valor = valor.to_string();
            e.c_valor = CString::new(valor).unwrap_or_default();
            true
        } else {
            self.extras.push(ExtraKV {
                chave: chave.to_string(),
                valor: valor.to_string(),
                c_valor: CString::new(valor).unwrap_or_default(),
            });
            true
        }
    }
}

// ============================================================================
// 9. BACKEND (espelho de HareBackend)
// ============================================================================

pub struct ElementoRegistrado {
    pub id: String,
    pub tipo: String,
    c_tipo: CString,
}

pub struct HareBackend {
    classes: HashMap<String, EsquemaClasse>,
    ordem: Vec<String>,
    // IDs: Turtle registra, Hare entrega (2026-12-18).
    elementos: HashMap<String, ElementoRegistrado>,
}

impl HareBackend {
    pub fn novo() -> Self {
        HareBackend {
            classes: HashMap::new(),
            ordem: Vec::new(),
            elementos: HashMap::new(),
        }
    }

    // Turtle registra os ids declarados ao montar a estrutura; o Hare
    // também registra o elemento que nasce dinâmico, no mesmo registro.
    pub fn elemento_registrar(&mut self, id: &str, tipo: &str) -> HareStatus {
        if !nome_valido(id) || tipo.is_empty() { return HARE_ERR_ARG; }
        self.elementos.insert(id.to_string(), ElementoRegistrado {
            id: id.to_string(),
            tipo: tipo.to_string(),
            c_tipo: CString::new(tipo).unwrap_or_default(),
        });
        HARE_OK
    }

    // Hare entrega: a lógica pede pelo id, por exemplo
    // getElementByIdD("btn_jogar"), e recebe o elemento registrado.
    pub fn elemento_por_id(&self, id: &str) -> Option<&ElementoRegistrado> {
        self.elementos.get(id)
    }

    pub fn elemento_remover(&mut self, id: &str) -> HareStatus {
        if self.elementos.remove(id).is_some() { HARE_OK } else { HARE_ERR_NOT_FOUND }
    }

    // Lê a lista oficial que o Turtle escreveu ao montar a estrutura
    // (Elements.txt, uma linha `id=tipo` por elemento) e registra
    // tudo: Turtle registra, Hare entrega.
    pub fn elementos_carregar_lista(&mut self, caminho: &str) -> HareStatus {
        let texto = match fs::read_to_string(caminho) {
            Ok(t) => t,
            Err(_) => return HARE_ERR_IO,
        };
        for linha in texto.lines() {
            let linha = linha.trim();
            if linha.is_empty() { continue; }
            if let Some((id, tipo)) = linha.split_once('=') {
                self.elemento_registrar(id.trim(), tipo.trim());
            }
        }
        HARE_OK
    }

    pub fn elementos_total(&self) -> usize {
        self.elementos.len()
    }
}

// ============================================================================
// 10. LEITURA DO SCHEMA (Class.sqlite; Class.txt só para migração)
// ============================================================================

fn ler_schema_legado_txt(ci: &mut EsquemaClasse) {
    let caminho = ci.diretorio.join(LEGACY_SCHEMA_FILE);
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
        
        if ci.propriedades.iter().any(|p| p.nome == *chave) {
            hare_log!("⚠️  {}.{} repetida, ignorada", ci.nome, chave);
            continue;
        }
        
        let def = DefinicaoProp {
            nome: chave.clone(),
            tipo,
            padrao: celulas.get(2).cloned().unwrap_or_default(),
            minimo: celulas.get(3).cloned().unwrap_or_default(),
            maximo: celulas.get(4).cloned().unwrap_or_default(),
            descricao: celulas.get(5).cloned().unwrap_or_default(),
        };
        ci.propriedades.push(def);
    }
    
    if linhas_ruins > 0 {
        hare_log!("⚠️  {}: {} linha(s) inválida(s) em {} foram ignoradas", ci.nome, linhas_ruins, LEGACY_SCHEMA_FILE);
    }
}


fn ler_schema_sqlite(ci: &mut EsquemaClasse, caminho: &Path) -> Result<(), ErroInterno> {
    let conn = rusqlite::Connection::open(caminho)
        .map_err(|e| ErroInterno::FormatoInvalido(format!("Class.sqlite: {e}")))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS class_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS class_properties (
            name TEXT PRIMARY KEY,
            type TEXT NOT NULL,
            default_value TEXT NOT NULL DEFAULT '',
            minimum TEXT NOT NULL DEFAULT '',
            maximum TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            position INTEGER NOT NULL DEFAULT 0
         );",
    ).map_err(|e| ErroInterno::FormatoInvalido(format!("Class.sqlite: {e}")))?;

    if let Ok(parent) = conn.query_row(
        "SELECT value FROM class_meta WHERE key = 'parent'",
        [],
        |row| row.get::<_, String>(0),
    ) {
        if nome_valido(&parent) {
            ci.pai = Some(parent);
        }
    }

    let mut stmt = conn.prepare(
        "SELECT name, type, default_value, minimum, maximum, description
         FROM class_properties ORDER BY position, name",
    ).map_err(|e| ErroInterno::FormatoInvalido(format!("Class.sqlite: {e}")))?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
        ))
    }).map_err(|e| ErroInterno::FormatoInvalido(format!("Class.sqlite: {e}")))?;

    for row in rows {
        let (nome, tipo_texto, padrao, minimo, maximo, descricao) =
            row.map_err(|e| ErroInterno::FormatoInvalido(format!("Class.sqlite: {e}")))?;
        let Some(tipo) = TipoProp::de_texto(&tipo_texto) else {
            hare_log!("⚠️  {}.{} tipo '{}' desconhecido", ci.nome, nome, tipo_texto);
            continue;
        };
        if ci.propriedades.iter().any(|p| p.nome == nome) {
            continue;
        }
        ci.propriedades.push(DefinicaoProp {
            nome,
            tipo,
            padrao,
            minimo,
            maximo,
            descricao,
        });
    }
    Ok(())
}

fn ler_schema(ci: &mut EsquemaClasse) {
    let caminho = ci.diretorio.join(SCHEMA_FILE);
    if caminho.exists() {
        if let Err(e) = ler_schema_sqlite(ci, &caminho) {
            hare_log!("⚠️  {}: não consegui ler {}: {}", ci.nome, caminho.display(), e);
        }
        return;
    }
    // Migração: banco antigo em txt é lido uma vez; o novo banco é .sqlite.
    if ci.diretorio.join(LEGACY_SCHEMA_FILE).exists() {
        ler_schema_legado_txt(ci);
    } else {
        hare_log!("⚠️  {}: não consegui ler {} (classe sem propriedades)", ci.nome, caminho.display());
    }
}

// ============================================================================
// 11. VALIDAÇÃO DE VALOR (tipo + faixa)
// ============================================================================

fn validar_e_converter(tipo: TipoProp, texto: &str, minimo: &str, maximo: &str) -> Result<String, ErroInterno> {
    match tipo {
        TipoProp::String => Ok(texto.to_string()),
        TipoProp::Int => {
            let v: i64 = texto.trim().parse().map_err(|_| ErroInterno::TipoInvalido("não é inteiro".into()))?;
            if !minimo.is_empty() {
                let min: i64 = minimo.parse().map_err(|_| ErroInterno::FaixaInvalida("min inválido".into()))?;
                if v < min { return Err(ErroInterno::FaixaInvalida(format!("{} < {}", v, min))); }
            }
            if !maximo.is_empty() {
                let max: i64 = maximo.parse().map_err(|_| ErroInterno::FaixaInvalida("max inválido".into()))?;
                if v > max { return Err(ErroInterno::FaixaInvalida(format!("{} > {}", v, max))); }
            }
            Ok(v.to_string())
        }
        TipoProp::Double => {
            let v: f64 = texto.trim().parse().map_err(|_| ErroInterno::TipoInvalido("não é número".into()))?;
            if !v.is_finite() { return Err(ErroInterno::TipoInvalido("infinito ou NaN".into())); }
            if !minimo.is_empty() {
                let min: f64 = minimo.parse().map_err(|_| ErroInterno::FaixaInvalida("min inválido".into()))?;
                if v < min { return Err(ErroInterno::FaixaInvalida(format!("{} < {}", v, min))); }
            }
            if !maximo.is_empty() {
                let max: f64 = maximo.parse().map_err(|_| ErroInterno::FaixaInvalida("max inválido".into()))?;
                if v > max { return Err(ErroInterno::FaixaInvalida(format!("{} > {}", v, max))); }
            }
            Ok(v.to_string())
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

fn valor_padrao(tipo: TipoProp, padrao: &str, minimo: &str, maximo: &str) -> String {
    if !padrao.is_empty() {
        if let Ok(v) = validar_e_converter(tipo, padrao, minimo, maximo) {
            return v;
        }
    }
    match tipo {
        TipoProp::String => String::new(),
        TipoProp::Int => {
            let min = minimo.parse::<i64>().unwrap_or(i64::MIN);
            let max = maximo.parse::<i64>().unwrap_or(i64::MAX);
            if 0 < min { min.to_string() }
            else if 0 > max { max.to_string() }
            else { "0".to_string() }
        }
        TipoProp::Double => {
            let min = minimo.parse::<f64>().unwrap_or(f64::MIN);
            let max = maximo.parse::<f64>().unwrap_or(f64::MAX);
            if 0.0 < min { min.to_string() }
            else if 0.0 > max { max.to_string() }
            else { "0".to_string() }
        }
        TipoProp::Bool => "false".to_string(),
    }
}

// ============================================================================
// 12. CONSTRUÇÃO DE CLASSE (com herança)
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
            hare_log!("❌ {}: o pai '{}' falhou: {}", nome, pai, e);
            if let Some(ci) = backend.classes.get_mut(nome) { ci.estado = EstadoClasse::Falhou; }
            return Err(e);
        }
    }
    
    if let Some(ci) = backend.classes.get_mut(nome) {
        ci.estado = EstadoClasse::Pronta;
    }
    
    Ok(())
}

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
// 13. API PÚBLICA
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
            if ci.diretorio == path { return 1; }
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
    
    fn objeto_carregar(&self, nome_classe: &str, nome_objeto: &str, dir: &str) -> Result<ObjetoHare, ErroInterno> {
        if !self.classe_pronta(nome_classe) {
            return Err(ErroInterno::EstadoInvalido("classe não está pronta".into()));
        }
        if !nome_valido(nome_objeto) {
            return Err(ErroInterno::ArgInvalido("nome de objeto inválido".into()));
        }
        
        let dir_path = PathBuf::from(dir);
        let mut obj = ObjetoHare::novo(nome_classe, nome_objeto, dir_path);
        
        let mut visitados = Vec::new();
        let props = propriedades_com_heranca(self, nome_classe, &mut visitados);
        obj.definicoes = props.iter().map(|prop| (*prop).clone()).collect();
        for prop in &props {
            let padrao = valor_padrao(prop.tipo, &prop.padrao, &prop.minimo, &prop.maximo);
            obj.valores.insert(prop.nome.clone(), padrao);
        }
        
        let caminho_props = obj.diretorio.join(PROPS_FILE);
        let caminho_legado = obj.diretorio.join(LEGACY_PROPS_FILE);
        if !caminho_props.exists() && !caminho_legado.exists() {
            return Ok(obj);
        }

        obj.carregando = true;
        let mut linhas: Vec<(String, String)> = Vec::new();
        if caminho_props.exists() {
            match rusqlite::Connection::open(&caminho_props) {
                Ok(conn) => {
                    let _ = conn.execute_batch(
                        "CREATE TABLE IF NOT EXISTS properties (
                            name TEXT PRIMARY KEY,
                            value TEXT NOT NULL,
                            extra INTEGER NOT NULL DEFAULT 0,
                            position INTEGER NOT NULL DEFAULT 0
                         );",
                    );
                    match conn.prepare("SELECT name, value FROM properties ORDER BY position, name") {
                        Ok(mut stmt) => {
                            match stmt.query_map([], |row| {
                                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                            }) {
                                Ok(rows) => {
                                    for row in rows {
                                        match row {
                                            Ok(pair) => linhas.push(pair),
                                            Err(_) => obj.linhas_ruins += 1,
                                        }
                                    }
                                }
                                Err(_) => obj.protegido = true,
                            }
                        }
                        Err(_) => obj.protegido = true,
                    }
                }
                Err(_) => {
                    hare_log!("⚠️  {}: não consegui ler {} — o arquivo não será sobrescrito", nome_objeto, caminho_props.display());
                    obj.protegido = true;
                }
            }
        } else {
            // Migração do banco antigo: lê Properties.txt uma vez; salvar grava Properties.sqlite.
            match fs::File::open(&caminho_legado) {
                Ok(arquivo) => {
                    let leitor = BufReader::new(arquivo);
                    for linha in leitor.lines() {
                        let linha = match linha {
                            Ok(l) => l,
                            Err(_) => { obj.linhas_ruins += 1; continue; }
                        };
                        let linha = linha.trim();
                        if linha.is_empty() { continue; }
                        match parsear_linha(linha) {
                            Ok(celulas) if celulas.len() >= 2 && !celulas[0].is_empty() => {
                                linhas.push((celulas[0].clone(), celulas[1].clone()));
                            }
                            _ => obj.linhas_ruins += 1,
                        }
                    }
                }
                Err(_) => {
                    hare_log!("⚠️  {}: não consegui ler {} — o arquivo não será sobrescrito", nome_objeto, caminho_legado.display());
                    obj.protegido = true;
                }
            }
        }

        for (chave, valor_texto) in &linhas {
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
        obj.carregando = false;
        obj.sujo = false;

        if obj.linhas_ruins > 0 {
            hare_log!("⚠️  {}: {} linha(s) inválida(s); no save vou guardar uma cópia .bak", nome_objeto, obj.linhas_ruins);
        }

        Ok(obj)
    }
    
    fn objeto_salvar(obj: &mut ObjetoHare) -> HareStatus {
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
            let bak = caminho_props.with_extension("sqlite.bak");
            if !bak.exists() {
                if let Err(e) = fs::copy(&caminho_props, &bak) {
                    hare_log!("❌ {}: não consegui guardar cópia {}: {}", obj.nome_objeto, bak.display(), e);
                    return HARE_ERR_IO;
                }
            }
        }

        let mut conn = match rusqlite::Connection::open(&caminho_props) {
            Ok(conn) => conn,
            Err(e) => {
                hare_log!("❌ {}: não consegui abrir {}: {}", obj.nome_objeto, caminho_props.display(), e);
                return HARE_ERR_IO;
            }
        };
        let tx = match conn.transaction() {
            Ok(tx) => tx,
            Err(e) => {
                hare_log!("❌ {}: não consegui iniciar transação em {}: {}", obj.nome_objeto, caminho_props.display(), e);
                return HARE_ERR_IO;
            }
        };
        let write_result = (|| -> rusqlite::Result<()> {
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS properties (
                    name TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    extra INTEGER NOT NULL DEFAULT 0,
                    position INTEGER NOT NULL DEFAULT 0
                 );
                 DELETE FROM properties;",
            )?;
            let mut position = 0i64;
            for prop in &obj.definicoes {
                let valor = obj.valores.get(&prop.nome).cloned().unwrap_or_else(|| {
                    valor_padrao(prop.tipo, &prop.padrao, &prop.minimo, &prop.maximo)
                });
                tx.execute(
                    "INSERT INTO properties (name, value, extra, position) VALUES (?1, ?2, 0, ?3)",
                    rusqlite::params![prop.nome, valor, position],
                )?;
                position += 1;
            }
            for extra in &obj.extras {
                tx.execute(
                    "INSERT INTO properties (name, value, extra, position) VALUES (?1, ?2, 1, ?3)
                     ON CONFLICT(name) DO UPDATE SET value = excluded.value, extra = 1, position = excluded.position",
                    rusqlite::params![extra.chave, extra.valor, position],
                )?;
                position += 1;
            }
            Ok(())
        })();
        if let Err(e) = write_result {
            hare_log!("❌ {}: não consegui gravar {}: {}", obj.nome_objeto, caminho_props.display(), e);
            return HARE_ERR_IO;
        }
        if let Err(e) = tx.commit() {
            hare_log!("❌ {}: não consegui confirmar {}: {}", obj.nome_objeto, caminho_props.display(), e);
            return HARE_ERR_IO;
        }
        obj.sujo = false;
        obj.linhas_ruins = 0;
        HARE_OK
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
            s.push_str(&format!("  {}.{}  {}  padrão={}", ci.nome, prop.nome, prop.tipo.nome(), padrao));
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
// 14. ABI ESTÁVEL (extern "C") — para dlopen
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
    Box::into_raw(Box::new(HareBackend::novo()))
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
    let nome = unsafe { CStr::from_ptr(nome) }.to_str().unwrap_or("");
    let dir = unsafe { CStr::from_ptr(dir) }.to_str().unwrap_or("");
    unsafe { &mut *h }.classe_declarar(nome, dir)
}

#[no_mangle]
pub extern "C" fn hare_classes_build(h: *mut HareBackend) -> i32 {
    if h.is_null() { return -1; }
    unsafe { &mut *h }.classes_construir()
}

#[no_mangle]
pub extern "C" fn hare_object_load(h: *const HareBackend, classe: *const c_char, objeto: *const c_char, dir: *const c_char) -> *mut ObjetoHare {
    if h.is_null() || classe.is_null() || objeto.is_null() || dir.is_null() { return std::ptr::null_mut(); }
    let classe = unsafe { CStr::from_ptr(classe) }.to_str().unwrap_or("");
    let objeto = unsafe { CStr::from_ptr(objeto) }.to_str().unwrap_or("");
    let dir = unsafe { CStr::from_ptr(dir) }.to_str().unwrap_or("");
    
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
    HareBackend::objeto_salvar(unsafe { &mut *o })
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
    let (prop, texto) = unsafe { (CStr::from_ptr(prop).to_str(), CStr::from_ptr(texto).to_str()) };
    let (Ok(prop), Ok(texto)) = (prop, texto) else { return HARE_ERR_ARG; };
    let obj = unsafe { &mut *o };
    let Some(def) = obj.definicoes.iter().find(|def| def.nome == prop) else { return HARE_ERR_NOT_FOUND; };
    match validar_e_converter(def.tipo, texto, &def.minimo, &def.maximo) {
        Ok(valor) => {
            if obj.valores.get(prop) != Some(&valor) {
                obj.valores.insert(prop.to_owned(), valor);
                if !obj.carregando { obj.sujo = true; }
            }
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
    let prop = match unsafe { CStr::from_ptr(prop) }.to_str() { Ok(v) => v, Err(_) => return std::ptr::null_mut() };
    match unsafe { &*o }.valores.get(prop) {
        Some(valor) => CString::new(valor.as_str()).map(CString::into_raw).unwrap_or(std::ptr::null_mut()),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn hare_object_name(o: *const ObjetoHare) -> *const c_char {
    if o.is_null() { return std::ptr::null(); }
    unsafe { (&*o).c_nome_objeto.as_ptr() }
}

#[no_mangle]
pub extern "C" fn hare_object_class_name(o: *const ObjetoHare) -> *const c_char {
    if o.is_null() { return std::ptr::null(); }
    unsafe { (&*o).c_nome_classe.as_ptr() }
}

#[no_mangle]
pub extern "C" fn hare_object_dir(o: *const ObjetoHare) -> *const c_char {
    if o.is_null() { return std::ptr::null(); }
    unsafe { (&*o).c_diretorio.as_ptr() }
}

#[no_mangle]
pub extern "C" fn hare_object_is_dirty(o: *const ObjetoHare) -> bool {
    !o.is_null() && unsafe { (&*o).sujo }
}

#[no_mangle]
pub extern "C" fn hare_object_set_extra(o: *mut ObjetoHare, chave: *const c_char, valor: *const c_char) -> HareStatus {
    if o.is_null() || chave.is_null() || valor.is_null() { return HARE_ERR_ARG; }
    let (chave, valor) = unsafe { (CStr::from_ptr(chave).to_str(), CStr::from_ptr(valor).to_str()) };
    let (Ok(chave), Ok(valor)) = (chave, valor) else { return HARE_ERR_ARG; };
    if !nome_valido(chave) { return HARE_ERR_ARG; }
    let obj = unsafe { &mut *o };
    if obj.definicoes.iter().any(|def| def.nome == chave) { return HARE_ERR_ARG; }
    if obj.extra_definir(chave, valor) { obj.sujo = true; }
    HARE_OK
}

#[no_mangle]
pub extern "C" fn hare_object_get_extra(o: *const ObjetoHare, chave: *const c_char) -> *const c_char {
    if o.is_null() || chave.is_null() { return std::ptr::null(); }
    let chave = match unsafe { CStr::from_ptr(chave) }.to_str() { Ok(v) => v, Err(_) => return std::ptr::null() };
    unsafe { (&*o).extras.iter().find(|e| e.chave == chave).map_or(std::ptr::null(), |e| e.c_valor.as_ptr()) }
}

#[no_mangle]
pub extern "C" fn hare_class_describe(h: *const HareBackend, nome: *const c_char) -> *mut c_char {
    if h.is_null() || nome.is_null() { return std::ptr::null_mut(); }
    let nome = match unsafe { CStr::from_ptr(nome) }.to_str() { Ok(v) => v, Err(_) => return std::ptr::null_mut() };
    match unsafe { &*h }.classe_descrever(nome).and_then(|s| CString::new(s).ok()) {
        Some(texto) => texto.into_raw(),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn hare_element_register(h: *mut HareBackend, id: *const c_char, tipo: *const c_char) -> HareStatus {
    if h.is_null() || id.is_null() || tipo.is_null() { return HARE_ERR_ARG; }
    let id = unsafe { CStr::from_ptr(id) }.to_string_lossy();
    let tipo = unsafe { CStr::from_ptr(tipo) }.to_string_lossy();
    unsafe { &mut *h }.elemento_registrar(&id, &tipo)
}

#[no_mangle]
pub extern "C" fn hare_element_by_id(h: *const HareBackend, id: *const c_char) -> *const c_char {
    if h.is_null() || id.is_null() { return std::ptr::null(); }
    let id = unsafe { CStr::from_ptr(id) }.to_string_lossy();
    match unsafe { &*h }.elemento_por_id(&id) {
        Some(elemento) => elemento.c_tipo.as_ptr(),
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn hare_element_remove(h: *mut HareBackend, id: *const c_char) -> HareStatus {
    if h.is_null() || id.is_null() { return HARE_ERR_ARG; }
    let id = unsafe { CStr::from_ptr(id) }.to_string_lossy();
    unsafe { &mut *h }.elemento_remover(&id)
}

#[no_mangle]
pub extern "C" fn hare_elements_total(h: *const HareBackend) -> usize {
    if h.is_null() { return 0; }
    unsafe { &*h }.elementos_total()
}

#[no_mangle]
pub extern "C" fn hare_elements_load_list(h: *mut HareBackend, caminho: *const c_char) -> HareStatus {
    if h.is_null() || caminho.is_null() { return HARE_ERR_ARG; }
    let caminho = unsafe { CStr::from_ptr(caminho) }.to_string_lossy();
    unsafe { &mut *h }.elementos_carregar_lista(&caminho)
}

#[no_mangle]
pub extern "C" fn hare_text_free(text: *mut c_char) {
    if !text.is_null() {
        unsafe { drop(CString::from_raw(text)); }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hare-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn backend_with_class(dir: &Path) -> HareBackend {
        let conn = rusqlite::Connection::open(dir.join(SCHEMA_FILE)).unwrap();
        conn.execute_batch(
            "CREATE TABLE class_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE class_properties (
                name TEXT PRIMARY KEY, type TEXT NOT NULL,
                default_value TEXT NOT NULL DEFAULT '', minimum TEXT NOT NULL DEFAULT '',
                maximum TEXT NOT NULL DEFAULT '', description TEXT NOT NULL DEFAULT '',
                position INTEGER NOT NULL DEFAULT 0);
             INSERT INTO class_properties VALUES ('life', 'int', '100', '0', '999', '', 0);
             INSERT INTO class_properties VALUES ('name', 'string', 'Hero', '', '', '', 1);",
        ).unwrap();
        let mut backend = HareBackend::novo();
        assert_eq!(backend.classe_declarar("Characters", dir.to_str().unwrap()), HARE_OK);
        assert_eq!(backend.classes_construir(), 1);
        backend
    }

    #[test]
    fn properties_roundtrip_uses_sqlite() {
        let root = temp_dir("sqlite");
        let class_dir = root.join("Characters");
        let object_dir = class_dir.join("Hero");
        fs::create_dir_all(&object_dir).unwrap();
        let backend = backend_with_class(&class_dir);
        let mut object = backend.objeto_carregar("Characters", "Hero", object_dir.to_str().unwrap()).unwrap();
        object.valores.insert("life".into(), "321".into());
        object.extra_definir("note", "sqlite");
        assert_eq!(HareBackend::objeto_salvar(&mut object), HARE_OK);
        assert!(object_dir.join(PROPS_FILE).exists());
        assert!(!object_dir.join(LEGACY_PROPS_FILE).exists());
        let loaded = backend.objeto_carregar("Characters", "Hero", object_dir.to_str().unwrap()).unwrap();
        assert_eq!(loaded.valores.get("life").map(String::as_str), Some("321"));
        assert_eq!(loaded.extras[0].valor, "sqlite");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn hare_delivers_element_by_id() {
        let mut backend = HareBackend::novo();
        assert_eq!(backend.elemento_registrar("btn_jogar", "Button"), HARE_OK);
        assert_eq!(backend.elemento_registrar("alice", "Subject"), HARE_OK);
        assert_eq!(backend.elementos_total(), 2);
        assert_eq!(backend.elemento_por_id("btn_jogar").map(|e| e.tipo.as_str()), Some("Button"));
        assert!(backend.elemento_por_id("nao_existe").is_none());
        assert_eq!(backend.elemento_remover("alice"), HARE_OK);
        assert_eq!(backend.elemento_remover("alice"), HARE_ERR_NOT_FOUND);
    }

    #[test]
    fn legacy_txt_is_read_once_and_saved_as_sqlite() {
        let root = temp_dir("migration");
        let class_dir = root.join("Characters");
        let object_dir = class_dir.join("Hero");
        fs::create_dir_all(&object_dir).unwrap();
        let backend = backend_with_class(&class_dir);
        fs::write(object_dir.join(LEGACY_PROPS_FILE), "[♜ life ♜][♜ 42 ♜]\n").unwrap();
        let mut object = backend.objeto_carregar("Characters", "Hero", object_dir.to_str().unwrap()).unwrap();
        assert_eq!(object.valores.get("life").map(String::as_str), Some("42"));
        assert_eq!(HareBackend::objeto_salvar(&mut object), HARE_OK);
        assert!(object_dir.join(PROPS_FILE).exists());
        let _ = fs::remove_dir_all(root);
    }
}
