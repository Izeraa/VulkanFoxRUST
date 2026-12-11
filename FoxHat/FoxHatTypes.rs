//! Tipos básicos da FoxHat: posição no texto, erros e valores com unidade.
//!
//! Regras:
//! - Todo valor com unidade guarda o texto ORIGINAL do número (o formatador regrava igual).
//! - O valor interno (`em_si`) é sempre no SI: metros, radianos, segundos, m/s, m/s2, N e kg.
//! - Erros sempre levam a posição (linha e coluna) onde aconteceram.

use std::fmt;

// ============================================================================
// < Posição e erro >
// ============================================================================

/// Posição no texto (linha e coluna, contadas a partir de 1)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Posicao {
    pub linha: u32,
    pub coluna: u32,
}

/// Erro de leitura da FoxHat
#[derive(Debug, Clone, PartialEq)]
pub struct ErroFox {
    pub posicao: Posicao,
    pub mensagem: String,
}

impl ErroFox {
    pub fn novo(posicao: Posicao, mensagem: &str) -> ErroFox {
        ErroFox {
            posicao,
            mensagem: mensagem.to_string(),
        }
    }
}

impl fmt::Display for ErroFox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.posicao.linha, self.posicao.coluna, self.mensagem
        )
    }
}

pub type ResultadoFox<T> = Result<T, ErroFox>;

// ============================================================================
// < Dimensões e unidades >
// ============================================================================

/// O "tipo físico" de um valor (README/05, § 4)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimensao {
    Escalar,
    Comprimento,
    Angulo,
    Tempo,
    Velocidade,
    VelocidadeAngular,
    Aceleracao,
    Forca,
    Massa,
}

/// Unidades aceitas coladas ao número (README/05, § 3.4)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unidade {
    Nenhuma,
    Metro,
    Centimetro,
    Milimetro,
    Grau,
    Radiano,
    Segundo,
    Milissegundo,
    MetroPorSegundo,
    MetroPorSegundo2,
    GrauPorSegundo,
    RadianoPorSegundo,
    Newton,
    Quilograma,
}

impl Unidade {
    /// Converte o texto da unidade (vazio = sem unidade). None se for desconhecida.
    pub fn de_texto(t: &str) -> Option<Unidade> {
        match t {
            "" => Some(Unidade::Nenhuma),
            "m" => Some(Unidade::Metro),
            "cm" => Some(Unidade::Centimetro),
            "mm" => Some(Unidade::Milimetro),
            "deg" => Some(Unidade::Grau),
            "rad" => Some(Unidade::Radiano),
            "s" => Some(Unidade::Segundo),
            "ms" => Some(Unidade::Milissegundo),
            "m/s" => Some(Unidade::MetroPorSegundo),
            "m/s2" => Some(Unidade::MetroPorSegundo2),
            "deg/s" => Some(Unidade::GrauPorSegundo),
            "rad/s" => Some(Unidade::RadianoPorSegundo),
            "N" => Some(Unidade::Newton),
            "kg" => Some(Unidade::Quilograma),
            _ => None,
        }
    }

    /// Texto da unidade, como se escreve
    pub fn texto(&self) -> &'static str {
        match self {
            Unidade::Nenhuma => "",
            Unidade::Metro => "m",
            Unidade::Centimetro => "cm",
            Unidade::Milimetro => "mm",
            Unidade::Grau => "deg",
            Unidade::Radiano => "rad",
            Unidade::Segundo => "s",
            Unidade::Milissegundo => "ms",
            Unidade::MetroPorSegundo => "m/s",
            Unidade::MetroPorSegundo2 => "m/s2",
            Unidade::GrauPorSegundo => "deg/s",
            Unidade::RadianoPorSegundo => "rad/s",
            Unidade::Newton => "N",
            Unidade::Quilograma => "kg",
        }
    }

    /// Dimensão física da unidade
    pub fn dimensao(&self) -> Dimensao {
        match self {
            Unidade::Nenhuma => Dimensao::Escalar,
            Unidade::Metro | Unidade::Centimetro | Unidade::Milimetro => Dimensao::Comprimento,
            Unidade::Grau | Unidade::Radiano => Dimensao::Angulo,
            Unidade::Segundo | Unidade::Milissegundo => Dimensao::Tempo,
            Unidade::MetroPorSegundo => Dimensao::Velocidade,
            Unidade::MetroPorSegundo2 => Dimensao::Aceleracao,
            Unidade::GrauPorSegundo | Unidade::RadianoPorSegundo => Dimensao::VelocidadeAngular,
            Unidade::Newton => Dimensao::Forca,
            Unidade::Quilograma => Dimensao::Massa,
        }
    }

    /// Fator que leva o número escrito para o SI (cm -> m, deg -> rad, ms -> s...)
    pub fn fator_si(&self) -> f32 {
        match self {
            Unidade::Centimetro => 0.01,
            Unidade::Milimetro => 0.001,
            Unidade::Grau | Unidade::GrauPorSegundo => std::f32::consts::PI / 180.0,
            Unidade::Milissegundo => 0.001,
            _ => 1.0,
        }
    }
}

// ============================================================================
// < Valor com unidade >
// ============================================================================

/// Um número com unidade, guardando o texto original do número
#[derive(Debug, Clone, PartialEq)]
pub struct Valor {
    /// O número como foi escrito (ex.: "0.5", "-10")
    pub texto_numero: String,
    pub unidade: Unidade,
}

impl Valor {
    pub fn novo(texto_numero: &str, unidade: Unidade) -> Valor {
        Valor {
            texto_numero: texto_numero.to_string(),
            unidade,
        }
    }

    /// O número como foi escrito, em f32 (sem converter a unidade)
    pub fn numero(&self) -> f32 {
        self.texto_numero.parse::<f32>().unwrap_or(0.0)
    }

    /// O valor no SI (metros, radianos, segundos...)
    pub fn em_si(&self) -> f32 {
        self.numero() * self.unidade.fator_si()
    }

    pub fn dimensao(&self) -> Dimensao {
        self.unidade.dimensao()
    }

    /// Como se escreve: número + unidade, colados (ex.: "0.5m")
    pub fn texto(&self) -> String {
        format!("{}{}", self.texto_numero, self.unidade.texto())
    }
}

// ============================================================================
// < Apoio aos testes: saída em Output/<nome do teste>/ >
// ============================================================================

#[cfg(test)]
pub mod apoio_testes {
    use std::fs;
    use std::path::PathBuf;

    /// Raiz do projeto: variável VULKANFOX_RAIZ, ou a pasta atual
    pub fn raiz_do_projeto() -> PathBuf {
        match std::env::var("VULKANFOX_RAIZ") {
            Ok(v) if !v.is_empty() => PathBuf::from(v),
            _ => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        }
    }

    /// Grava um arquivo de saída do teste em `Output/<teste>/<arquivo>`.
    /// Falha vira aviso (regra R2): o teste continua.
    pub fn gravar_saida(teste: &str, arquivo: &str, conteudo: &str) {
        let pasta = raiz_do_projeto().join("Output").join(teste);
        if let Err(e) = fs::create_dir_all(&pasta) {
            eprintln!("aviso: nao consegui criar {:?}: {}", pasta, e);
            return;
        }
        let destino = pasta.join(arquivo);
        if let Err(e) = fs::write(&destino, conteudo) {
            eprintln!("aviso: nao consegui gravar {:?}: {}", destino, e);
        }
    }
}

// ============================================================================
// < Testes >
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    fn quase(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn unidades_conhecidas_e_desconhecidas() {
        assert_eq!(Unidade::de_texto(""), Some(Unidade::Nenhuma));
        assert_eq!(Unidade::de_texto("m/s2"), Some(Unidade::MetroPorSegundo2));
        assert_eq!(Unidade::de_texto("deg/s"), Some(Unidade::GrauPorSegundo));
        assert_eq!(Unidade::de_texto("N"), Some(Unidade::Newton));
        assert_eq!(Unidade::de_texto("km"), None);
        assert_eq!(Unidade::de_texto("M"), None);
    }

    #[test]
    fn texto_da_unidade_volta_igual() {
        let todas = [
            "", "m", "cm", "mm", "deg", "rad", "s", "ms", "m/s", "m/s2", "deg/s", "rad/s", "N",
            "kg",
        ];
        for t in todas.iter() {
            let u = Unidade::de_texto(t).expect("unidade conhecida");
            assert_eq!(u.texto(), *t);
        }
    }

    #[test]
    fn dimensoes() {
        assert_eq!(Unidade::Centimetro.dimensao(), Dimensao::Comprimento);
        assert_eq!(Unidade::Grau.dimensao(), Dimensao::Angulo);
        assert_eq!(Unidade::Milissegundo.dimensao(), Dimensao::Tempo);
        assert_eq!(Unidade::MetroPorSegundo.dimensao(), Dimensao::Velocidade);
        assert_eq!(Unidade::MetroPorSegundo2.dimensao(), Dimensao::Aceleracao);
        assert_eq!(Unidade::Nenhuma.dimensao(), Dimensao::Escalar);
    }

    #[test]
    fn conversao_para_o_si() {
        assert!(quase(Valor::novo("50", Unidade::Centimetro).em_si(), 0.5));
        assert!(quase(Valor::novo("500", Unidade::Milimetro).em_si(), 0.5));
        assert!(quase(
            Valor::novo("180", Unidade::Grau).em_si(),
            std::f32::consts::PI
        ));
        assert!(quase(Valor::novo("500", Unidade::Milissegundo).em_si(), 0.5));
        assert!(quase(Valor::novo("2", Unidade::Segundo).em_si(), 2.0));
    }

    #[test]
    fn valor_guarda_o_texto_original() {
        let v = Valor::novo("-1.50", Unidade::Metro);
        assert_eq!(v.texto(), "-1.50m");
        assert!(quase(v.numero(), -1.5));
    }

    #[test]
    fn erro_mostra_linha_e_coluna() {
        let e = ErroFox::novo(Posicao { linha: 3, coluna: 7 }, "teste");
        assert_eq!(format!("{}", e), "3:7: teste");
    }
}
