//! Léxico da FoxHat: quebra o texto em peças (tokens), guardando posição e comentários.
//!
//! Regras:
//! - Só ASCII em identificadores; acento só em textos e comentários.
//! - Número com unidade COLADA: `0.5m`, `90deg`, `1.5m/s`, `3m/s2`. Unidade desconhecida é erro.
//! - Comentários (`//` e `/* */`) não viram token: ficam guardados no PRÓXIMO token.
//! - `rust { ... }` vira UM token (`RustCru`) com o texto entre as chaves, sem mudar nada.
//!   As chaves são contadas respeitando strings, strings cruas, caracteres e comentários do Rust.
//! - O lexer só QUEBRA o texto: quem confere nomes e dimensões é o validador.

use super::foxhat_types::{ErroFox, Posicao, ResultadoFox, Unidade};

// ============================================================================
// < Token >
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum TipoToken {
    /// Palavra: letras ASCII, dígitos e "_" (não começa com dígito)
    Ident(String),
    /// Texto entre aspas duplas, já sem as aspas e com os escapes resolvidos
    Texto(String),
    /// Número (como foi escrito) + unidade
    Numero { texto: String, unidade: Unidade },
    /// Um destes: { } ( ) ; , . = : !
    Pontuacao(char),
    /// Texto de um bloco `rust { ... }`, sem as chaves de fora e sem mudança
    RustCru(String),
    /// Fim do arquivo (sempre o último token)
    Fim,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tipo: TipoToken,
    pub posicao: Posicao,
    /// Comentários que vieram logo antes deste token
    pub comentarios: Vec<String>,
}

// ============================================================================
// < Cursor sobre o texto >
// ============================================================================

struct Cursor {
    c: Vec<char>,
    i: usize,
    linha: u32,
    coluna: u32,
}

impl Cursor {
    fn novo(fonte: &str) -> Cursor {
        Cursor {
            c: fonte.chars().collect(),
            i: 0,
            linha: 1,
            coluna: 1,
        }
    }

    fn fim(&self) -> bool {
        self.i >= self.c.len()
    }

    fn pos(&self) -> Posicao {
        Posicao {
            linha: self.linha,
            coluna: self.coluna,
        }
    }

    fn avancar(&mut self) {
        if self.i < self.c.len() {
            if self.c[self.i] == '\n' {
                self.linha += 1;
                self.coluna = 1;
            } else {
                self.coluna += 1;
            }
            self.i += 1;
        }
    }

    fn avancar_ate(&mut self, destino: usize) {
        while self.i < destino && self.i < self.c.len() {
            self.avancar();
        }
    }

    /// O texto `s` começa na posição `p`?
    fn comeca_em(&self, p: usize, s: &str) -> bool {
        let mut k = p;
        for ch in s.chars() {
            match self.c.get(k) {
                Some(x) if *x == ch => {}
                _ => return false,
            }
            k += 1;
        }
        true
    }

    /// Trecho [de, ate) como texto
    fn texto(&self, de: usize, ate: usize) -> String {
        let ate = ate.min(self.c.len());
        let de = de.min(ate);
        self.c[de..ate].iter().collect()
    }
}

const PONTUACAO: &str = "{}();,.=:!";

// ============================================================================
// < Tokenizar >
// ============================================================================

/// Quebra o texto em tokens. O último token é sempre `Fim`.
pub fn tokenizar(fonte: &str) -> ResultadoFox<Vec<Token>> {
    let mut cur = Cursor::novo(fonte);
    let mut tokens: Vec<Token> = Vec::new();
    let mut pendentes: Vec<String> = Vec::new();

    while !cur.fim() {
        let ch = cur.c[cur.i];

        // espaço
        if ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n' {
            cur.avancar();
            continue;
        }

        // comentário de linha
        if cur.comeca_em(cur.i, "//") {
            let ini = cur.i;
            let mut fim = ini;
            while fim < cur.c.len() && cur.c[fim] != '\n' {
                fim += 1;
            }
            pendentes.push(cur.texto(ini, fim).trim_end().to_string());
            cur.avancar_ate(fim);
            continue;
        }

        // comentário de bloco
        if cur.comeca_em(cur.i, "/*") {
            let pos = cur.pos();
            let ini = cur.i;
            let mut p = ini + 2;
            let mut achou = false;
            while p < cur.c.len() {
                if cur.comeca_em(p, "*/") {
                    p += 2;
                    achou = true;
                    break;
                }
                p += 1;
            }
            if !achou {
                return Err(ErroFox::novo(pos, "comentario de bloco nao fechado"));
            }
            pendentes.push(cur.texto(ini, p));
            cur.avancar_ate(p);
            continue;
        }

        // texto entre aspas
        if ch == '"' {
            let pos = cur.pos();
            let mut p = cur.i + 1;
            let mut saida = String::new();
            loop {
                let x = match cur.c.get(p) {
                    Some(x) => *x,
                    None => return Err(ErroFox::novo(pos, "texto sem aspas finais")),
                };
                if x == '\n' {
                    return Err(ErroFox::novo(pos, "texto sem aspas finais"));
                }
                if x == '\\' {
                    match cur.c.get(p + 1) {
                        Some('"') => saida.push('"'),
                        Some('\\') => saida.push('\\'),
                        Some('n') => saida.push('\n'),
                        Some('t') => saida.push('\t'),
                        _ => return Err(ErroFox::novo(pos, "escape invalido no texto")),
                    }
                    p += 2;
                    continue;
                }
                if x == '"' {
                    break;
                }
                saida.push(x);
                p += 1;
            }
            cur.avancar_ate(p + 1);
            tokens.push(Token {
                tipo: TipoToken::Texto(saida),
                posicao: pos,
                comentarios: std::mem::take(&mut pendentes),
            });
            continue;
        }

        // número com unidade
        let proximo_digito = match cur.c.get(cur.i + 1) {
            Some(x) => x.is_ascii_digit(),
            None => false,
        };
        if ch.is_ascii_digit() || (ch == '-' && proximo_digito) {
            let pos = cur.pos();
            let ini = cur.i;
            let mut p = ini;
            if cur.c[p] == '-' {
                p += 1;
            }
            while p < cur.c.len() && cur.c[p].is_ascii_digit() {
                p += 1;
            }
            let ponto_e_digito = match (cur.c.get(p), cur.c.get(p + 1)) {
                (Some('.'), Some(d)) => d.is_ascii_digit(),
                _ => false,
            };
            if ponto_e_digito {
                p += 1;
                while p < cur.c.len() && cur.c[p].is_ascii_digit() {
                    p += 1;
                }
            }
            let texto = cur.texto(ini, p);
            let mut q = p;
            while q < cur.c.len() {
                let x = cur.c[q];
                if x == '/' {
                    if cur.comeca_em(q, "//") || cur.comeca_em(q, "/*") {
                        break;
                    }
                    q += 1;
                } else if x.is_ascii_alphanumeric() {
                    q += 1;
                } else {
                    break;
                }
            }
            let un = cur.texto(p, q);
            let unidade = match Unidade::de_texto(&un) {
                Some(u) => u,
                None => {
                    return Err(ErroFox::novo(
                        pos,
                        &format!("unidade desconhecida '{}'", un),
                    ))
                }
            };
            cur.avancar_ate(q);
            tokens.push(Token {
                tipo: TipoToken::Numero { texto, unidade },
                posicao: pos,
                comentarios: std::mem::take(&mut pendentes),
            });
            continue;
        }

        // identificador (e o bloco rust)
        if ch.is_ascii_alphabetic() || ch == '_' {
            let pos = cur.pos();
            let ini = cur.i;
            let mut p = ini;
            while p < cur.c.len() && (cur.c[p].is_ascii_alphanumeric() || cur.c[p] == '_') {
                p += 1;
            }
            let palavra = cur.texto(ini, p);
            if palavra == "rust" {
                let mut k = p;
                while k < cur.c.len() && (cur.c[k] == ' ' || cur.c[k] == '\t' || cur.c[k] == '\r' || cur.c[k] == '\n') {
                    k += 1;
                }
                if k < cur.c.len() && cur.c[k] == '{' {
                    let (codigo, fim) = capturar_rust(&cur, k, pos)?;
                    cur.avancar_ate(fim);
                    tokens.push(Token {
                        tipo: TipoToken::RustCru(codigo),
                        posicao: pos,
                        comentarios: std::mem::take(&mut pendentes),
                    });
                    continue;
                }
            }
            cur.avancar_ate(p);
            tokens.push(Token {
                tipo: TipoToken::Ident(palavra),
                posicao: pos,
                comentarios: std::mem::take(&mut pendentes),
            });
            continue;
        }

        // pontuação
        if PONTUACAO.contains(ch) {
            let pos = cur.pos();
            cur.avancar();
            tokens.push(Token {
                tipo: TipoToken::Pontuacao(ch),
                posicao: pos,
                comentarios: std::mem::take(&mut pendentes),
            });
            continue;
        }

        return Err(ErroFox::novo(
            cur.pos(),
            &format!("caractere inesperado '{}'", ch),
        ));
    }

    tokens.push(Token {
        tipo: TipoToken::Fim,
        posicao: cur.pos(),
        comentarios: pendentes,
    });
    Ok(tokens)
}

// ============================================================================
// < Captura do bloco rust { ... } >
// ============================================================================

/// Se uma string crua do Rust (r"..." ou r#"..."#) começa em `p`, devolve o índice logo
/// depois dela. Sem fim, consome até o fim do texto (o erro de chave aparece depois).
fn fim_string_crua(cur: &Cursor, p: usize) -> Option<usize> {
    let n = cur.c.len();
    if cur.c.get(p) != Some(&'r') {
        return None;
    }
    let mut q = p + 1;
    let mut hashes = 0usize;
    while q < n && cur.c[q] == '#' {
        hashes += 1;
        q += 1;
    }
    if q >= n || cur.c[q] != '"' {
        return None;
    }
    q += 1;
    while q < n {
        if cur.c[q] == '"' {
            let mut ok = true;
            for h in 0..hashes {
                if cur.c.get(q + 1 + h) != Some(&'#') {
                    ok = false;
                    break;
                }
            }
            if ok {
                return Some(q + 1 + hashes);
            }
        }
        q += 1;
    }
    Some(n)
}

/// `k` é o índice da chave de abertura. Devolve (texto entre as chaves, índice depois da
/// chave de fechamento).
fn capturar_rust(cur: &Cursor, k: usize, pos: Posicao) -> ResultadoFox<(String, usize)> {
    let n = cur.c.len();
    let mut p = k;
    let mut nivel: i32 = 0;
    while p < n {
        let x = cur.c[p];
        if x == '{' {
            nivel += 1;
            p += 1;
        } else if x == '}' {
            nivel -= 1;
            p += 1;
            if nivel == 0 {
                return Ok((cur.texto(k + 1, p - 1), p));
            }
        } else if x == 'r'
            && (p == 0 || !(cur.c[p - 1].is_ascii_alphanumeric() || cur.c[p - 1] == '_'))
            && fim_string_crua(cur, p).is_some()
        {
            p = fim_string_crua(cur, p).unwrap_or(n);
        } else if x == '"' {
            p += 1;
            while p < n && cur.c[p] != '"' {
                if cur.c[p] == '\\' {
                    p += 2;
                } else {
                    p += 1;
                }
            }
            p += 1;
        } else if x == '\'' {
            if p + 1 < n && cur.c[p + 1] == '\\' {
                let mut q = p + 3;
                while q < n && cur.c[q] != '\'' {
                    q += 1;
                }
                p = q + 1;
            } else if p + 2 < n && cur.c[p + 2] == '\'' {
                p += 3;
            } else {
                p += 1;
            }
        } else if cur.comeca_em(p, "//") {
            while p < n && cur.c[p] != '\n' {
                p += 1;
            }
        } else if cur.comeca_em(p, "/*") {
            let mut prof = 1;
            p += 2;
            while p < n && prof > 0 {
                if cur.comeca_em(p, "/*") {
                    prof += 1;
                    p += 2;
                } else if cur.comeca_em(p, "*/") {
                    prof -= 1;
                    p += 2;
                } else {
                    p += 1;
                }
            }
        } else {
            p += 1;
        }
    }
    Err(ErroFox::novo(pos, "bloco rust sem chave de fechamento"))
}

// ============================================================================
// < Testes >
// ============================================================================

#[cfg(test)]
mod testes {
    use super::*;

    fn tipos(fonte: &str) -> Vec<TipoToken> {
        tokenizar(fonte)
            .expect("deveria tokenizar")
            .into_iter()
            .map(|t| t.tipo)
            .collect()
    }

    fn num(texto: &str, unidade: Unidade) -> TipoToken {
        TipoToken::Numero {
            texto: texto.to_string(),
            unidade,
        }
    }

    #[test]
    fn numeros_com_unidade() {
        let t = tipos("0.5m 90deg 2s 1.5m/s 3m/s2 -10deg 7 45deg/s 300N 70kg");
        assert_eq!(
            t,
            vec![
                num("0.5", Unidade::Metro),
                num("90", Unidade::Grau),
                num("2", Unidade::Segundo),
                num("1.5", Unidade::MetroPorSegundo),
                num("3", Unidade::MetroPorSegundo2),
                num("-10", Unidade::Grau),
                num("7", Unidade::Nenhuma),
                num("45", Unidade::GrauPorSegundo),
                num("300", Unidade::Newton),
                num("70", Unidade::Quilograma),
                TipoToken::Fim,
            ]
        );
    }

    #[test]
    fn unidade_desconhecida_aponta_a_posicao() {
        let e = tokenizar("scene a { 0.5km }").unwrap_err();
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 11 });
        assert!(e.mensagem.contains("unidade desconhecida"));
    }

    #[test]
    fn unidade_seguida_de_comentario() {
        let t = tokenizar("1m// resto da linha\n2s").expect("ok");
        assert_eq!(t[0].tipo, num("1", Unidade::Metro));
        assert_eq!(t[1].tipo, num("2", Unidade::Segundo));
        assert_eq!(t[1].comentarios, vec!["// resto da linha".to_string()]);
    }

    #[test]
    fn pontuacao_e_identificadores() {
        let t = tipos("alice.moveX(distance: 1m);");
        assert_eq!(
            t,
            vec![
                TipoToken::Ident("alice".to_string()),
                TipoToken::Pontuacao('.'),
                TipoToken::Ident("moveX".to_string()),
                TipoToken::Pontuacao('('),
                TipoToken::Ident("distance".to_string()),
                TipoToken::Pontuacao(':'),
                num("1", Unidade::Metro),
                TipoToken::Pontuacao(')'),
                TipoToken::Pontuacao(';'),
                TipoToken::Fim,
            ]
        );
    }

    #[test]
    fn textos_com_escapes() {
        let t = tipos("\"a\\\"b\\n\\\\\"");
        assert_eq!(
            t,
            vec![TipoToken::Texto("a\"b\n\\".to_string()), TipoToken::Fim]
        );
    }

    #[test]
    fn texto_sem_aspas_finais() {
        let e = tokenizar("set \"abc;").unwrap_err();
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 5 });
        assert!(e.mensagem.contains("sem aspas finais"));
    }

    #[test]
    fn comentarios_ficam_no_proximo_token() {
        let t = tokenizar("/* c1 */ set // c2\n x").expect("ok");
        assert_eq!(t[0].comentarios, vec!["/* c1 */".to_string()]);
        assert_eq!(t[1].comentarios, vec!["// c2".to_string()]);
    }

    #[test]
    fn comentario_de_bloco_aberto_e_erro() {
        let e = tokenizar("a /* sem fim").unwrap_err();
        assert!(e.mensagem.contains("comentario de bloco"));
    }

    #[test]
    fn caractere_inesperado() {
        let e = tokenizar("scene a { @ }").unwrap_err();
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 11 });
    }

    #[test]
    fn posicao_acompanha_as_linhas() {
        let t = tokenizar("a\n  b").expect("ok");
        assert_eq!(t[0].posicao, Posicao { linha: 1, coluna: 1 });
        assert_eq!(t[1].posicao, Posicao { linha: 2, coluna: 3 });
    }

    #[test]
    fn rust_cru_simples_e_aninhado() {
        let t = tipos("rust { if x { y(); } else { z(); } }");
        assert_eq!(
            t,
            vec![
                TipoToken::RustCru(" if x { y(); } else { z(); } ".to_string()),
                TipoToken::Fim
            ]
        );
    }

    #[test]
    fn rust_cru_respeita_strings_chars_e_comentarios() {
        let fonte = "rust { let s = \"}\"; // }\n let c = '{'; let l: &'static str = \"x\"; }";
        let t = tipos(fonte);
        match &t[0] {
            TipoToken::RustCru(codigo) => {
                assert!(codigo.contains("let s = \"}\";"));
                assert!(codigo.contains("let c = '{';"));
            }
            outro => panic!("esperava RustCru, veio {:?}", outro),
        }
        assert_eq!(t[1], TipoToken::Fim);
    }

    #[test]
    fn rust_cru_com_string_crua_e_comentario_aninhado() {
        let t1 = tipos("rust { let s = r#\"} { \"#; }");
        assert_eq!(
            t1[0],
            TipoToken::RustCru(" let s = r#\"} { \"#; ".to_string())
        );
        let t2 = tipos("rust { /* a /* b } */ } */ x(); }");
        assert_eq!(
            t2[0],
            TipoToken::RustCru(" /* a /* b } */ } */ x(); ".to_string())
        );
    }

    #[test]
    fn rust_vazio_e_sem_fechar() {
        let t = tipos("rust { }");
        assert_eq!(t[0], TipoToken::RustCru(" ".to_string()));
        let e = tokenizar("scene a { rust { let x = 1; ").unwrap_err();
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 11 });
        assert!(e.mensagem.contains("sem chave de fechamento"));
    }

    #[test]
    fn rust_sem_chave_e_um_identificador() {
        let t = tipos("rust;");
        assert_eq!(
            t,
            vec![
                TipoToken::Ident("rust".to_string()),
                TipoToken::Pontuacao(';'),
                TipoToken::Fim
            ]
        );
    }
}
