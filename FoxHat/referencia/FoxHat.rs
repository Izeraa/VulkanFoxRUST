use std::collections::HashMap;
use std::fmt;

// Erros do Script (Regra 1: A UI nunca para)
#[derive(Debug, Clone)]
pub enum ErroFoxHat {
    Sintaxe(String),
    VariavelNaoEncontrada(String),
    ChamadaInvalida(String),
}

impl fmt::Display for ErroFoxHat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroFoxHat::Sintaxe(msg) => write!(f, "FoxHat Sintaxe: {}", msg),
            ErroFoxHat::VariavelNaoEncontrada(msg) => write!(f, "FoxHat Variável: {}", msg),
            ErroFoxHat::ChamadaInvalida(msg) => write!(f, "FoxHat Chamada: {}", msg),
        }
    }
}

// Tipos que o script manipula
#[derive(Debug, Clone)]
pub enum ValorFoxHat {
    Numero(f64),
    Texto(String),
    Booleano(bool),
    // No futuro, podemos adicionar Vetor3D e Matriz4x4 aqui
}

// O Motor do Script
pub struct MotorFoxHat {
    variaveis: HashMap<String, ValorFoxHat>,
    pub esta_rodando: bool,
}

impl MotorFoxHat {
    pub fn novo() -> Self {
        MotorFoxHat { variaveis: HashMap::new(), esta_rodando: false }
    }

    // Função principal para rodar um script .txt
    pub fn executar(&mut self, codigo: &str) -> Result<(), ErroFoxHat> {
        // 1. Tokenizar (Lexer)
        // 2. Analisar (Parser)
        // 3. Executar (Interpreter)
        
        // Por enquanto, um log simples para provar que está vivo (Regra 2)
        println!("[FoxHat] Recebi script com {} caracteres.", codigo.len());
        
        self.esta_rodando = true;
        Ok(())
    }

    // Exemplo de como o Hamster (C) registraria uma função nativa no futuro
    pub fn registrar_nativa(&mut self, nome: &str) {
        println!("[FoxHat] Registrando função nativa do Hamster: {}", nome);
    }
}