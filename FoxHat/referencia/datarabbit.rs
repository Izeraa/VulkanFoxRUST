// src/datarabbit.rs
// ============================================================================
// 🐇 DataRabbit.rs — Banco de dados em texto leve para o VulkanFox
// Formato imutável: [♜ valor ♜]
// ============================================================================

use std::fmt;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

// ============================================================================
// 1. TRATAMENTO DE ERROS (Regra #1: A UI nunca para)
// ============================================================================

#[derive(Debug, Clone)]
pub enum ErroDataRabbit {
    ErroDeLeitura(String),
    FormatoInvalido(String),
    ErroDeEscrita(String),
}

impl fmt::Display for ErroDataRabbit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroDataRabbit::ErroDeLeitura(msg) => write!(f, "DataRabbit Leitura: {}", msg),
            ErroDataRabbit::FormatoInvalido(msg) => write!(f, "DataRabbit Formato: {}", msg),
            ErroDataRabbit::ErroDeEscrita(msg) => write!(f, "DataRabbit Escrita: {}", msg),
        }
    }
}

// ============================================================================
// 2. MARCADORES DO FORMATO (Imutável)
// ============================================================================

const MARCADOR_ABERTURA: &str = "[♜ ";
const MARCADOR_FECHAMENTO: &str = " ♜]";

// ============================================================================
// 3. ESTRUTURA PRINCIPAL (O Grid)
// ============================================================================

pub struct DataRabbit {
    grid: Vec<Vec<String>>,
    caminho_arquivo: Option<PathBuf>,
}

impl DataRabbit {
    pub fn novo() -> Self {
        DataRabbit {
            grid: Vec::new(),
            caminho_arquivo: None,
        }
    }

    // --- OPERAÇÕES DE LEITURA ---

    pub fn obter_celula(&self, linha: usize, coluna: usize) -> Option<&str> {
        self.grid.get(linha)?.get(coluna).map(|s| s.as_str())
    }

    pub fn total_de_linhas(&self) -> usize {
        self.grid.len()
    }

    // --- OPERAÇÕES DE ESCRITA ---

    pub fn definir_celula(&mut self, linha: usize, coluna: usize, valor: &str) -> Result<(), ErroDataRabbit> {
        while self.grid.len() <= linha {
            self.grid.push(Vec::new());
        }
        let linha_atual = &mut self.grid[linha];
        while linha_atual.len() <= coluna {
            linha_atual.push(String::new());
        }
        linha_atual[coluna] = String::from(valor);
        Ok(())
    }

    pub fn adicionar_linha(&mut self, valores: Vec<String>) {
        self.grid.push(valores);
    }

    // --- PERSISTÊNCIA (LOAD/SAVE) ---

    pub fn carregar_do_arquivo(caminho: &Path) -> Result<Self, ErroDataRabbit> {
        let arquivo = fs::File::open(caminho)
            .map_err(|e| ErroDataRabbit::ErroDeLeitura(format!("Falha ao abrir '{}': {}", caminho.display(), e)))?;
        
        let leitor = BufReader::new(arquivo);
        let mut grid = Vec::new();

        for linha_resultado in leitor.lines() {
            let linha_texto = linha_resultado.map_err(|e| ErroDataRabbit::ErroDeLeitura(e.to_string()))?;
            // Linhas vazias preservam o índice (Regra do C)
            if linha_texto.trim().is_empty() {
                grid.push(vec![String::new()]);
                continue;
            }
            let celulas = Self::parsear_linha(&linha_texto)?;
            grid.push(celulas);
        }

        Ok(Self {
            grid,
            caminho_arquivo: Some(caminho.to_path_buf()),
        })
    }

    pub fn salvar_no_arquivo(&self, caminho: &Path) -> Result<(), ErroDataRabbit> {
        if let Some(dir) = caminho.parent() {
            fs::create_dir_all(dir).map_err(|e| ErroDataRabbit::ErroDeEscrita(e.to_string()))?;
        }

        let mut arquivo = fs::File::create(caminho)
            .map_err(|e| ErroDataRabbit::ErroDeEscrita(e.to_string()))?;

        for linha in &self.grid {
            for (indice, celula) in linha.iter().enumerate() {
                write!(arquivo, "{}{}{}", MARCADOR_ABERTURA, Self::escapar_valor(celula), MARCADOR_FECHAMENTO)
                    .map_err(|e| ErroDataRabbit::ErroDeEscrita(e.to_string()))?;
                if indice < linha.len() - 1 {
                    write!(arquivo, " ").unwrap();
                }
            }
            writeln!(arquivo).map_err(|e| ErroDataRabbit::ErroDeEscrita(e.to_string()))?;
        }
        Ok(())
    }

    pub fn salvar_aqui(&self) -> Result<(), ErroDataRabbit> {
        match &self.caminho_arquivo {
            Some(caminho) => self.salvar_no_arquivo(caminho),
            None => Err(ErroDataRabbit::ErroDeEscrita("Nenhum arquivo de origem definido".into())),
        }
    }

    // --- PARSER E FORMATTER (O coração do formato) ---

    fn parsear_linha(linha: &str) -> Result<Vec<String>, ErroDataRabbit> {
        let mut celulas = Vec::new();
        let mut resto = linha;

        while !resto.is_empty() {
            resto = resto.trim_start();
            if resto.is_empty() { break; }
            
            if !resto.starts_with('[') {
                return Err(ErroDataRabbit::FormatoInvalido("Esperava '['".into()));
            }
            resto = &resto[1..];
            
            if !resto.starts_with(MARCADOR_ABERTURA.trim_start_matches('[')) {
                return Err(ErroDataRabbit::FormatoInvalido("Marcador ♜ faltando".into()));
            }
            let inicio_valor = MARCADOR_ABERTURA.len() - 1;
            if resto.len() < inicio_valor {
                return Err(ErroDataRabbit::FormatoInvalido("Linha muito curta".into()));
            }
            resto = &resto[inicio_valor..];
            
            let fim = resto.find(MARCADOR_FECHAMENTO)
                .ok_or_else(|| ErroDataRabbit::FormatoInvalido("Fechamento ' ♜]' não encontrado".into()))?;
            let valor_bruto = &resto[..fim];
            resto = &resto[fim + MARCADOR_FECHAMENTO.len()..];
            
            celulas.push(Self::desescapar_valor(valor_bruto)?);
        }

        if celulas.is_empty() {
            celulas.push(String::new());
        }

        Ok(celulas)
    }

    fn desescapar_valor(texto: &str) -> Result<String, ErroDataRabbit> {
        let mut resultado = String::with_capacity(texto.len());
        let mut chars = texto.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => resultado.push('\n'),
                    Some('r') => resultado.push('\r'),
                    Some('t') => resultado.push('\t'),
                    Some('\\') => resultado.push('\\'),
                    Some('[') => resultado.push('['),
                    Some(']') => resultado.push(']'),
                    Some('x') => {
                        let hi = chars.next().unwrap_or('0');
                        let lo = chars.next().unwrap_or('0');
                        let hi_val = hi.to_digit(16).unwrap_or(0) as u8;
                        let lo_val = lo.to_digit(16).unwrap_or(0) as u8;
                        let byte = (hi_val << 4) | lo_val;
                        if byte != 0 { resultado.push(byte as char); }
                    }
                    _ => resultado.push('\\'),
                }
            } else {
                resultado.push(c);
            }
        }
        Ok(resultado)
    }

    fn escapar_valor(texto: &str) -> String {
        texto.replace('\\', "\\\\")
             .replace('[', "\\[")
             .replace(']', "\\]")
             .replace('\n', "\\n")
             .replace('\r', "\\r")
             .replace('\t', "\\t")
    }
}

// ============================================================================
// 4. TESTES
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_parsear_e_formatar() {
        let linha = "[♜ Ana ♜] [♜ 30 ♜]";
        let celulas = DataRabbit::parsear_linha(linha).unwrap();
        assert_eq!(celulas.len(), 2);
        assert_eq!(celulas[0], "Ana");
        assert_eq!(celulas[1], "30");
    }

    #[test]
    fn test_escapes() {
        let original = "Linha1\nLinha2\t[x]";
        let escapado = DataRabbit::escapar_valor(original);
        let desescapado = DataRabbit::desescapar_valor(&escapado).unwrap();
        assert_eq!(original, desescapado);
    }
}