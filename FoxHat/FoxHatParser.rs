//! Parser da FoxHat: lê o texto e monta a árvore (`ArquivoFox`).
//!
//! Regras:
//! - Só confere a FORMA (gramática do README/05, § 14). Nomes de comandos, dimensões e ids
//!   repetidos são do validador.
//! - Atributos de bloco (position, size, mode...) são conferidos aqui, porque a gramática
//!   fixa quais existem em cada bloco.
//! - Para no primeiro erro, com linha e coluna.
//! - A extensão do arquivo não importa (`.rs` serve): o parser lê só o texto. O envoltório
//!   `foxhat! { ... }` é opcional e deixa o arquivo parecer Rust para o editor de código.

use super::foxhat_lexer::{tokenizar, TipoToken, Token};
use super::foxhat_tree::{
    Argumento, ArquivoFox, Atributo, BlocoRust, Camera, Chamada, Collider, Comando, DefCenario,
    EntradaTempo, Evento, Expr, Fase, Gravidade, Instrucao, Item, Luz, Membro, Objeto, Regras,
    Spawn, Tempo, Zona,
};
use super::foxhat_types::{ErroFox, ResultadoFox, Valor};

// ============================================================================
// < Formas de atributo por bloco >
// ============================================================================

/// Como um atributo é escrito
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Forma {
    /// só o nome: `hidden;`
    Flag,
    /// nome + um valor: `size (1m, 1m, 1m);`
    Expr,
    /// nome + um ou mais nomes: `lock x z;`
    Nomes,
    /// `angle (yaw 0deg, pitch 10deg);`
    Angulo,
    /// `ortho;` ou `ortho height 10m;`
    Ortho,
}

fn forma_luz(nome: &str) -> Option<Forma> {
    match nome {
        "sun" | "ambient" => Some(Forma::Expr),
        _ => None,
    }
}

fn forma_camera(nome: &str) -> Option<Forma> {
    match nome {
        "orbit" => Some(Forma::Flag),
        "angle" => Some(Forma::Angulo),
        "ortho" => Some(Forma::Ortho),
        "mode" | "focus" | "offset" | "position" | "target" | "distance" | "height" | "yaw"
        | "pitch" | "lens" | "ortho_height" | "fov" | "near" | "far" | "smoothing"
        | "deadzone" | "bounds" | "look_ahead" | "follow_y" => Some(Forma::Expr),
        _ => None,
    }
}

fn forma_objeto(nome: &str) -> Option<Forma> {
    match nome {
        "hidden" | "solid" | "gravity" | "player" => Some(Forma::Flag),
        "lock" => Some(Forma::Nomes),
        "position" | "rotation" | "size" | "grid" => Some(Forma::Expr),
        _ => None,
    }
}

fn forma_collider(nome: &str) -> Option<Forma> {
    match nome {
        "one_way" => Some(Forma::Flag),
        "shape" | "position" | "rotation" | "size" | "radius" | "height" => Some(Forma::Expr),
        _ => None,
    }
}

fn forma_zona(nome: &str) -> Option<Forma> {
    match nome {
        "position" | "size" => Some(Forma::Expr),
        _ => None,
    }
}

fn forma_spawn(nome: &str) -> Option<Forma> {
    match nome {
        "position" | "rotation" => Some(Forma::Expr),
        _ => None,
    }
}

// ============================================================================
// < Apoio >
// ============================================================================

fn ident_de(t: &Token) -> Option<&str> {
    match &t.tipo {
        TipoToken::Ident(s) => Some(s.as_str()),
        _ => None,
    }
}

fn descrever(t: &Token) -> String {
    match &t.tipo {
        TipoToken::Ident(s) => format!("'{}'", s),
        TipoToken::Texto(s) => format!("o texto \"{}\"", s),
        TipoToken::Numero { texto, unidade } => format!("o numero '{}{}'", texto, unidade.texto()),
        TipoToken::Pontuacao(c) => format!("'{}'", c),
        TipoToken::RustCru(_) => "um bloco rust".to_string(),
        TipoToken::Fim => "o fim do arquivo".to_string(),
    }
}

fn so_atributos(membros: Vec<Membro>) -> Vec<Atributo> {
    let mut saida = Vec::new();
    for m in membros {
        if let Membro::Atributo(a) = m {
            saida.push(a);
        }
    }
    saida
}

// ============================================================================
// < Parser >
// ============================================================================

struct Parser {
    tokens: Vec<Token>,
    i: usize,
}

impl Parser {
    // ---- movimento sobre os tokens -----------------------------------------

    /// O token `desloc` posições adiante (sem consumir). Passando do fim, devolve `Fim`.
    fn espiar(&self, desloc: usize) -> Token {
        let ultimo = self.tokens.len() - 1;
        let idx = (self.i + desloc).min(ultimo);
        self.tokens[idx].clone()
    }

    /// Consome e devolve o token atual (nunca passa do `Fim`)
    fn consumir(&mut self) -> Token {
        let t = self.espiar(0);
        if self.i + 1 < self.tokens.len() {
            self.i += 1;
        }
        t
    }

    fn eh_pont(&self, c: char, desloc: usize) -> bool {
        let t = self.espiar(desloc);
        let r = match &t.tipo {
            TipoToken::Pontuacao(x) => *x == c,
            _ => false,
        };
        r
    }

    fn eh_ident(&self, palavra: &str, desloc: usize) -> bool {
        let t = self.espiar(desloc);
        let r = match &t.tipo {
            TipoToken::Ident(s) => s.as_str() == palavra,
            _ => false,
        };
        r
    }

    fn eh_qualquer_ident(&self, desloc: usize) -> bool {
        let t = self.espiar(desloc);
        let r = ident_de(&t).is_some();
        r
    }

    fn erro_esperado(&self, esperado: &str, t: &Token) -> ErroFox {
        ErroFox::novo(
            t.posicao,
            &format!("esperado {}, veio {}", esperado, descrever(t)),
        )
    }

    fn esperar_pont(&mut self, c: char) -> ResultadoFox<Token> {
        if self.eh_pont(c, 0) {
            Ok(self.consumir())
        } else {
            let t = self.espiar(0);
            Err(self.erro_esperado(&format!("'{}'", c), &t))
        }
    }

    fn esperar_ident(&mut self) -> ResultadoFox<(String, Token)> {
        let t = self.espiar(0);
        let nome = match ident_de(&t) {
            Some(n) => n.to_string(),
            None => return Err(self.erro_esperado("um nome", &t)),
        };
        self.consumir();
        Ok((nome, t))
    }

    fn esperar_texto(&mut self) -> ResultadoFox<String> {
        let t = self.espiar(0);
        let s = match &t.tipo {
            TipoToken::Texto(s) => s.clone(),
            _ => return Err(self.erro_esperado("um texto entre aspas", &t)),
        };
        self.consumir();
        Ok(s)
    }

    // ---- valores -------------------------------------------------------------

    fn valor(&mut self) -> ResultadoFox<Valor> {
        let t = self.espiar(0);
        let v = match &t.tipo {
            TipoToken::Numero { texto, unidade } => Valor::novo(texto, *unidade),
            _ => return Err(self.erro_esperado("um numero", &t)),
        };
        self.consumir();
        Ok(v)
    }

    fn expr(&mut self) -> ResultadoFox<Expr> {
        let t = self.espiar(0);
        match &t.tipo {
            TipoToken::Numero { .. } => {
                let v = self.valor()?;
                Ok(Expr::Valor(v))
            }
            TipoToken::Texto(s) => {
                let s = s.clone();
                self.consumir();
                Ok(Expr::Texto(s))
            }
            TipoToken::Ident(nome) => {
                let nome = nome.clone();
                self.consumir();
                if self.eh_pont('.', 0) && self.eh_qualquer_ident(1) {
                    self.consumir();
                    let (campo, _) = self.esperar_ident()?;
                    return Ok(Expr::Propriedade(nome, campo));
                }
                Ok(Expr::Nome(nome))
            }
            TipoToken::Pontuacao('(') => {
                self.consumir();
                let primeiro = self.expr()?;
                let mut itens = vec![primeiro];
                while self.eh_pont(',', 0) {
                    self.consumir();
                    let e = self.expr()?;
                    itens.push(e);
                }
                self.esperar_pont(')')?;
                Ok(Expr::Tupla(itens))
            }
            _ => Err(self.erro_esperado("um valor", &t)),
        }
    }

    // ---- comandos ------------------------------------------------------------

    fn chamada(&mut self) -> ResultadoFox<Chamada> {
        let (nome, t) = self.esperar_ident()?;
        self.esperar_pont('(')?;
        let mut args: Vec<Argumento> = Vec::new();
        if !self.eh_pont(')', 0) {
            loop {
                let mut nome_arg: Option<String> = None;
                if self.eh_qualquer_ident(0) && self.eh_pont(':', 1) {
                    let (n, _) = self.esperar_ident()?;
                    self.esperar_pont(':')?;
                    nome_arg = Some(n);
                }
                let valor = self.expr()?;
                args.push(Argumento {
                    nome: nome_arg,
                    valor,
                });
                if self.eh_pont(',', 0) {
                    self.consumir();
                    continue;
                }
                break;
            }
        }
        self.esperar_pont(')')?;
        Ok(Chamada {
            nome,
            args,
            posicao: t.posicao,
        })
    }

    fn comando(&mut self) -> ResultadoFox<Comando> {
        let (alvo, t) = self.esperar_ident()?;
        self.esperar_pont('.')?;
        let primeira = self.chamada()?;
        let mut chamadas = vec![primeira];
        while self.eh_pont('.', 0) {
            self.consumir();
            let c = self.chamada()?;
            chamadas.push(c);
        }
        self.esperar_pont(';')?;
        Ok(Comando {
            alvo,
            chamadas,
            comentarios: t.comentarios,
            posicao: t.posicao,
        })
    }

    /// Instruções até o `}` (que não é consumido)
    fn instrucoes(&mut self) -> ResultadoFox<Vec<Instrucao>> {
        let mut saida: Vec<Instrucao> = Vec::new();
        while !self.eh_pont('}', 0) {
            let t = self.espiar(0);
            if let TipoToken::RustCru(codigo) = &t.tipo {
                let bloco = BlocoRust {
                    codigo: codigo.clone(),
                    comentarios: t.comentarios.clone(),
                    posicao: t.posicao,
                };
                self.consumir();
                saida.push(Instrucao::Rust(bloco));
                continue;
            }
            let c = self.comando()?;
            saida.push(Instrucao::Comando(c));
        }
        Ok(saida)
    }

    fn evento(&mut self) -> ResultadoFox<Evento> {
        let (_, t_on) = self.esperar_ident()?;
        let (nome, _) = self.esperar_ident()?;
        let mut quem: Option<String> = None;
        if self.eh_pont('(', 0) {
            self.consumir();
            let (q, _) = self.esperar_ident()?;
            quem = Some(q);
            self.esperar_pont(')')?;
        }
        self.esperar_pont('{')?;
        let corpo = self.instrucoes()?;
        let fecho = self.esperar_pont('}')?;
        Ok(Evento {
            nome,
            quem,
            corpo,
            comentarios: t_on.comentarios,
            comentarios_finais: fecho.comentarios,
            posicao: t_on.posicao,
        })
    }

    // ---- atributos de bloco ------------------------------------------------------

    /// Atributos (e eventos, se permitidos) até o `}` (que não é consumido)
    fn membros(
        &mut self,
        forma_de: fn(&str) -> Option<Forma>,
        aceita_eventos: bool,
    ) -> ResultadoFox<Vec<Membro>> {
        let mut saida: Vec<Membro> = Vec::new();
        while !self.eh_pont('}', 0) {
            let t = self.espiar(0);
            let nome = match ident_de(&t) {
                Some(n) => n.to_string(),
                None => return Err(self.erro_esperado("um atributo", &t)),
            };
            if aceita_eventos && nome == "on" {
                let ev = self.evento()?;
                saida.push(Membro::Evento(ev));
                continue;
            }
            let forma = match forma_de(&nome) {
                Some(f) => f,
                None => {
                    return Err(ErroFox::novo(
                        t.posicao,
                        &format!("atributo desconhecido '{}'", nome),
                    ))
                }
            };
            self.consumir();
            let mut a = Atributo {
                nome: nome.clone(),
                args: Vec::new(),
                pares: Vec::new(),
                comentarios: t.comentarios.clone(),
                posicao: t.posicao,
            };
            match forma {
                Forma::Flag => {}
                Forma::Expr => {
                    let e = self.expr()?;
                    a.args.push(e);
                }
                Forma::Nomes => {
                    let (n, _) = self.esperar_ident()?;
                    a.args.push(Expr::Nome(n));
                    while self.eh_qualquer_ident(0) {
                        let (n2, _) = self.esperar_ident()?;
                        a.args.push(Expr::Nome(n2));
                    }
                }
                Forma::Angulo => {
                    self.esperar_pont('(')?;
                    loop {
                        let (chave, tk) = self.esperar_ident()?;
                        if chave != "yaw" && chave != "pitch" && chave != "roll" {
                            return Err(ErroFox::novo(
                                tk.posicao,
                                &format!("esperado yaw, pitch ou roll, veio '{}'", chave),
                            ));
                        }
                        let v = self.valor()?;
                        a.pares.push((chave, v));
                        if self.eh_pont(',', 0) {
                            self.consumir();
                            continue;
                        }
                        break;
                    }
                    self.esperar_pont(')')?;
                }
                Forma::Ortho => {
                    if self.eh_ident("height", 0) {
                        self.consumir();
                        let v = self.valor()?;
                        a.pares.push(("height".to_string(), v));
                    }
                }
            }
            self.esperar_pont(';')?;
            saida.push(Membro::Atributo(a));
        }
        Ok(saida)
    }

    // ---- itens da fase ---------------------------------------------------------------

    fn entrada_tempo(&mut self) -> ResultadoFox<EntradaTempo> {
        let t = self.espiar(0);
        if !self.eh_ident("at", 0) {
            return Err(self.erro_esperado("'at'", &t));
        }
        self.consumir();
        let quando = self.valor()?;
        if self.eh_pont('{', 0) {
            self.consumir();
            let corpo = self.instrucoes()?;
            let fecho = self.esperar_pont('}')?;
            return Ok(EntradaTempo {
                quando,
                corpo,
                agrupado: true,
                comentarios: t.comentarios,
                comentarios_finais: fecho.comentarios,
                posicao: t.posicao,
            });
        }
        let t2 = self.espiar(0);
        let instrucao = if let TipoToken::RustCru(codigo) = &t2.tipo {
            let bloco = BlocoRust {
                codigo: codigo.clone(),
                comentarios: t2.comentarios.clone(),
                posicao: t2.posicao,
            };
            self.consumir();
            Instrucao::Rust(bloco)
        } else {
            let c = self.comando()?;
            Instrucao::Comando(c)
        };
        Ok(EntradaTempo {
            quando,
            corpo: vec![instrucao],
            agrupado: false,
            comentarios: t.comentarios,
            comentarios_finais: Vec::new(),
            posicao: t.posicao,
        })
    }

    fn item(&mut self) -> ResultadoFox<Item> {
        let t = self.espiar(0);
        if let TipoToken::RustCru(codigo) = &t.tipo {
            let bloco = BlocoRust {
                codigo: codigo.clone(),
                comentarios: t.comentarios.clone(),
                posicao: t.posicao,
            };
            self.consumir();
            return Ok(Item::Rust(bloco));
        }
        let palavra = match ident_de(&t) {
            Some(p) => p.to_string(),
            None => return Err(self.erro_esperado("um item da fase", &t)),
        };
        let comentarios = t.comentarios.clone();
        let posicao = t.posicao;

        match palavra.as_str() {
            "set" => {
                self.consumir();
                let subject = self.esperar_texto()?;
                self.esperar_pont(';')?;
                Ok(Item::Cenario(DefCenario {
                    subject,
                    comentarios,
                    posicao,
                }))
            }
            "gravity" => {
                self.consumir();
                let valor = self.valor()?;
                self.esperar_pont(';')?;
                Ok(Item::Gravidade(Gravidade {
                    valor,
                    comentarios,
                    posicao,
                }))
            }
            "lighting" => {
                self.consumir();
                self.esperar_pont('{')?;
                let membros = self.membros(forma_luz, false)?;
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Luz(Luz {
                    atributos: so_atributos(membros),
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            "camera" => {
                self.consumir();
                let (id, _) = self.esperar_ident()?;
                self.esperar_pont('{')?;
                let membros = self.membros(forma_camera, false)?;
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Camera(Camera {
                    id,
                    atributos: so_atributos(membros),
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            "collider" => {
                self.consumir();
                let (id, _) = self.esperar_ident()?;
                self.esperar_pont('{')?;
                let membros = self.membros(forma_collider, false)?;
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Collider(Collider {
                    id,
                    atributos: so_atributos(membros),
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            "zone" => {
                self.consumir();
                let (id, _) = self.esperar_ident()?;
                self.esperar_pont('{')?;
                let membros = self.membros(forma_zona, true)?;
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Zona(Zona {
                    id,
                    membros,
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            "spawn" => {
                self.consumir();
                let (id, _) = self.esperar_ident()?;
                self.esperar_pont('{')?;
                let membros = self.membros(forma_spawn, false)?;
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Spawn(Spawn {
                    id,
                    atributos: so_atributos(membros),
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            "time" => {
                self.consumir();
                self.esperar_pont('{')?;
                let mut entradas: Vec<EntradaTempo> = Vec::new();
                while !self.eh_pont('}', 0) {
                    let e = self.entrada_tempo()?;
                    entradas.push(e);
                }
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Tempo(Tempo {
                    entradas,
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            "rules" => {
                self.consumir();
                self.esperar_pont('{')?;
                let corpo = self.instrucoes()?;
                let fecho = self.esperar_pont('}')?;
                Ok(Item::Regras(Regras {
                    corpo,
                    comentarios,
                    comentarios_finais: fecho.comentarios,
                    posicao,
                }))
            }
            _ => {
                if self.eh_pont('=', 1) {
                    self.consumir();
                    self.esperar_pont('=')?;
                    let subject = self.esperar_texto()?;
                    self.esperar_pont('{')?;
                    let membros = self.membros(forma_objeto, true)?;
                    let fecho = self.esperar_pont('}')?;
                    Ok(Item::Objeto(Objeto {
                        id: palavra.clone(),
                        subject,
                        membros,
                        comentarios,
                        comentarios_finais: fecho.comentarios,
                        posicao,
                    }))
                } else {
                    Err(ErroFox::novo(
                        posicao,
                        &format!("item desconhecido '{}'", palavra),
                    ))
                }
            }
        }
    }

    fn fase(&mut self) -> ResultadoFox<Fase> {
        let t = self.espiar(0);
        if !self.eh_ident("scene", 0) {
            return Err(self.erro_esperado("'scene'", &t));
        }
        self.consumir();
        let (id, _) = self.esperar_ident()?;
        self.esperar_pont('{')?;
        let mut itens: Vec<Item> = Vec::new();
        while !self.eh_pont('}', 0) {
            let it = self.item()?;
            itens.push(it);
        }
        let fecho = self.esperar_pont('}')?;
        Ok(Fase {
            id,
            itens,
            comentarios: t.comentarios,
            comentarios_finais: fecho.comentarios,
            posicao: t.posicao,
        })
    }

    fn arquivo(&mut self) -> ResultadoFox<ArquivoFox> {
        let envolvido = self.eh_ident("foxhat", 0) && self.eh_pont('!', 1) && self.eh_pont('{', 2);
        let mut comentarios_iniciais: Vec<String> = Vec::new();
        if envolvido {
            let t = self.consumir();
            comentarios_iniciais = t.comentarios;
            self.consumir();
            self.consumir();
        }
        let fase = self.fase()?;
        let mut comentarios_do_fecho: Vec<String> = Vec::new();
        if envolvido {
            let fecho = self.esperar_pont('}')?;
            comentarios_do_fecho = fecho.comentarios;
        }
        let fim = self.espiar(0);
        if !matches!(fim.tipo, TipoToken::Fim) {
            return Err(self.erro_esperado("o fim do arquivo", &fim));
        }
        Ok(ArquivoFox {
            envolvido,
            comentarios_iniciais,
            fase,
            comentarios_do_fecho,
            comentarios_finais: fim.comentarios,
        })
    }
}

// ============================================================================
// < Entrada pública >
// ============================================================================

/// Lê o texto de uma fase e devolve a árvore, ou o primeiro erro (com linha e coluna).
pub fn analisar(fonte: &str) -> ResultadoFox<ArquivoFox> {
    let tokens = tokenizar(fonte)?;
    let mut parser = Parser { tokens, i: 0 };
    parser.arquivo()
}

// ============================================================================
// < Testes >
// ============================================================================

#[cfg(test)]
mod testes {
    use super::super::foxhat_tree::{Instrucao, Item, Membro};
    use super::super::foxhat_types::apoio_testes::gravar_saida;
    use super::super::foxhat_types::{Posicao, Unidade};
    use super::*;

    const MINIMA: &str = include_str!("Exemplos/minima.rs");
    const CUTSCENE: &str = include_str!("Exemplos/cutscene.rs");
    const RPG: &str = include_str!("Exemplos/rpg.rs");
    const PLATFORMER: &str = include_str!("Exemplos/platformer.rs");

    fn erro_de(fonte: &str) -> ErroFox {
        match analisar(fonte) {
            Err(e) => e,
            Ok(_) => panic!("era para dar erro: {}", fonte),
        }
    }

    #[test]
    fn exemplo_minima() {
        let a = analisar(MINIMA).expect("minima deve ler");
        assert!(a.envolvido);
        assert_eq!(a.fase.id, "minima");
        assert_eq!(a.fase.itens.len(), 1);
        match &a.fase.itens[0] {
            Item::Cenario(c) => assert_eq!(c.subject, "Scenery/Sala"),
            outro => panic!("esperava Cenario, veio {:?}", outro),
        }
    }

    #[test]
    fn sem_envoltorio_tambem_le() {
        let a = analisar("scene a { set \"Scenery/X\"; }").expect("deve ler");
        assert!(!a.envolvido);
        assert_eq!(a.fase.id, "a");
        assert_eq!(a.fase.itens.len(), 1);
    }

    #[test]
    fn exemplo_cutscene() {
        let a = analisar(CUTSCENE).expect("cutscene deve ler");
        assert!(a.envolvido);
        assert!(!a.comentarios_iniciais.is_empty());
        assert_eq!(a.fase.id, "fase1");
        assert_eq!(a.fase.itens.len(), 6);
        assert_eq!(a.fase.objetos().len(), 2);
        assert_eq!(a.fase.cameras().len(), 1);
        // o bloco time tem 6 entradas (o grupo "at 4s { ... }" conta como uma)
        let mut achou_tempo = false;
        for item in &a.fase.itens {
            if let Item::Tempo(t) = item {
                achou_tempo = true;
                assert_eq!(t.entradas.len(), 6);
                assert!(t.entradas[3].agrupado);
                assert_eq!(t.entradas[3].corpo.len(), 3);
                assert_eq!(t.entradas[0].quando.texto(), "0s");
            }
        }
        assert!(achou_tempo);
    }

    #[test]
    fn exemplo_rpg() {
        let a = analisar(RPG).expect("rpg deve ler");
        assert_eq!(a.fase.id, "cidade");
        assert_eq!(a.fase.itens.len(), 9);
        assert_eq!(a.fase.colliders().len(), 2);
        assert_eq!(a.fase.zonas().len(), 1);
        assert_eq!(a.fase.spawns().len(), 1);
        // o NPC tem um evento "interact" e um bloco rust cru, com as chaves e o recuo intactos
        let objetos = a.fase.objetos();
        let npc = objetos
            .iter()
            .find(|o| o.id == "npc_oak")
            .expect("npc_oak existe");
        let mut achou = false;
        for m in &npc.membros {
            if let Membro::Evento(e) = m {
                assert_eq!(e.nome, "interact");
                assert_eq!(e.quem, Some("hero".to_string()));
                assert_eq!(e.corpo.len(), 2);
                match &e.corpo[1] {
                    Instrucao::Rust(b) => {
                        assert_eq!(b.codigo, " /* mostrar diálogo { com chave } */ ")
                    }
                    outro => panic!("esperava Rust, veio {:?}", outro),
                }
                achou = true;
            }
        }
        assert!(achou);
    }

    #[test]
    fn exemplo_platformer() {
        let a = analisar(PLATFORMER).expect("platformer deve ler");
        assert_eq!(a.fase.id, "fase_1_1");
        assert_eq!(a.fase.itens.len(), 7);
        match &a.fase.itens[1] {
            Item::Gravidade(g) => {
                assert_eq!(g.valor.texto(), "25m/s2");
                assert_eq!(g.valor.unidade, Unidade::MetroPorSegundo2);
            }
            outro => panic!("esperava Gravidade, veio {:?}", outro),
        }
        let objetos = a.fase.objetos();
        let hero = objetos[0];
        let nomes: Vec<String> = hero
            .membros
            .iter()
            .filter_map(|m| match m {
                Membro::Atributo(at) => Some(at.nome.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(nomes, vec!["player", "gravity", "lock", "position"]);
        // a câmera tem look_ahead e follow_y
        let cam = a.fase.cameras()[0];
        assert!(cam.atributos.iter().any(|x| x.nome == "look_ahead"));
        assert!(cam.atributos.iter().any(|x| x.nome == "follow_y"));
        // o collider "nuvem" é one_way
        let nuvem = a
            .fase
            .colliders()
            .into_iter()
            .find(|c| c.id == "nuvem")
            .expect("nuvem existe");
        assert!(nuvem.atributos.iter().any(|x| x.nome == "one_way"));
    }

    #[test]
    fn comandos_encadeados_com_entrada() {
        let a = analisar("scene a { rules { h.walk().joystick(STICK).keys(WASD); } }")
            .expect("deve ler");
        match &a.fase.itens[0] {
            Item::Regras(r) => match &r.corpo[0] {
                Instrucao::Comando(c) => {
                    assert_eq!(c.alvo, "h");
                    let nomes: Vec<&str> = c.chamadas.iter().map(|x| x.nome.as_str()).collect();
                    assert_eq!(nomes, vec!["walk", "joystick", "keys"]);
                }
                outro => panic!("esperava Comando, veio {:?}", outro),
            },
            outro => panic!("esperava Regras, veio {:?}", outro),
        }
    }

    #[test]
    fn argumentos_nomeados_unidades_e_propriedades() {
        let a = analisar(
            "scene a { rules { x.walk(speed: 2m/s, acceleration: 3m/s2, distance: -1.5m); b.walk(speed: alice.speed); } }",
        )
        .expect("deve ler");
        let regras = match &a.fase.itens[0] {
            Item::Regras(r) => r,
            outro => panic!("esperava Regras, veio {:?}", outro),
        };
        match &regras.corpo[0] {
            Instrucao::Comando(c) => {
                let args = &c.chamadas[0].args;
                assert_eq!(args.len(), 3);
                assert_eq!(args[0].nome, Some("speed".to_string()));
                match &args[0].valor {
                    Expr::Valor(v) => assert_eq!(v.unidade, Unidade::MetroPorSegundo),
                    outro => panic!("{:?}", outro),
                }
                match &args[2].valor {
                    Expr::Valor(v) => assert_eq!(v.texto(), "-1.5m"),
                    outro => panic!("{:?}", outro),
                }
            }
            outro => panic!("{:?}", outro),
        }
        match &regras.corpo[1] {
            Instrucao::Comando(c) => match &c.chamadas[0].args[0].valor {
                Expr::Propriedade(obj, campo) => {
                    assert_eq!(obj, "alice");
                    assert_eq!(campo, "speed");
                }
                outro => panic!("{:?}", outro),
            },
            outro => panic!("{:?}", outro),
        }
    }

    #[test]
    fn argumento_sem_nome_e_tupla_dentro_de_tupla() {
        let a = analisar(
            "scene a { rules { x.moveX(0.5m); } camera c { bounds ((-20m, -5m), (200m, 15m)); } }",
        )
        .expect("deve ler");
        match &a.fase.itens[0] {
            Item::Regras(r) => match &r.corpo[0] {
                Instrucao::Comando(c) => {
                    assert_eq!(c.chamadas[0].args[0].nome, None);
                }
                outro => panic!("{:?}", outro),
            },
            outro => panic!("{:?}", outro),
        }
        match &a.fase.itens[1] {
            Item::Camera(c) => match &c.atributos[0].args[0] {
                Expr::Tupla(t) => {
                    assert_eq!(t.len(), 2);
                    match &t[0] {
                        Expr::Tupla(interna) => assert_eq!(interna.len(), 2),
                        outro => panic!("{:?}", outro),
                    }
                }
                outro => panic!("{:?}", outro),
            },
            outro => panic!("{:?}", outro),
        }
    }

    #[test]
    fn angulo_e_ortho_com_altura() {
        let a = analisar(
            "scene a { camera c { angle (yaw 0deg, pitch -10deg); ortho height 10m; ortho; } }",
        )
        .expect("deve ler");
        match &a.fase.itens[0] {
            Item::Camera(c) => {
                assert_eq!(c.atributos[0].pares.len(), 2);
                assert_eq!(c.atributos[0].pares[1].0, "pitch");
                assert_eq!(c.atributos[0].pares[1].1.texto(), "-10deg");
                assert_eq!(c.atributos[1].pares[0].1.texto(), "10m");
                assert!(c.atributos[2].pares.is_empty());
            }
            outro => panic!("{:?}", outro),
        }
    }

    #[test]
    fn comentarios_ficam_nos_itens() {
        let a = analisar("scene a { /* c1 */ set \"x\"; // c2\n rules { } }").expect("deve ler");
        match &a.fase.itens[0] {
            Item::Cenario(c) => assert_eq!(c.comentarios, vec!["/* c1 */".to_string()]),
            outro => panic!("{:?}", outro),
        }
        match &a.fase.itens[1] {
            Item::Regras(r) => assert_eq!(r.comentarios, vec!["// c2".to_string()]),
            outro => panic!("{:?}", outro),
        }
    }

    #[test]
    fn comentario_antes_do_fecho_nao_se_perde() {
        let a = analisar("scene a { set \"x\"; // ultimo\n }").expect("deve ler");
        assert_eq!(a.fase.comentarios_finais, vec!["// ultimo".to_string()]);
    }

    // ---- erros com linha e coluna ----------------------------------------------------

    #[test]
    fn erro_unidade_desconhecida() {
        let e = erro_de("scene a { rules { x.moveX(0.5km); } }");
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 27 });
        assert!(e.mensagem.contains("unidade desconhecida"));
    }

    #[test]
    fn erro_faltou_ponto_e_virgula() {
        let e = erro_de("scene a { set \"x\" }");
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 19 });
        assert!(e.mensagem.contains("esperado ';'"));
    }

    #[test]
    fn erro_atributo_desconhecido() {
        let e = erro_de("scene a { camera c { banana 1; } }");
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 22 });
        assert!(e.mensagem.contains("atributo desconhecido 'banana'"));
    }

    #[test]
    fn erro_item_desconhecido() {
        let e = erro_de("scene a { foo \"x\"; }");
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 11 });
        assert!(e.mensagem.contains("item desconhecido 'foo'"));
    }

    #[test]
    fn erro_texto_depois_do_fim() {
        let e = erro_de("scene a { } lixo");
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 13 });
        assert!(e.mensagem.contains("o fim do arquivo"));
    }

    #[test]
    fn erro_angulo_com_chave_errada() {
        let e = erro_de("scene a { camera c { angle (yaw 0deg, foo 1deg); } }");
        assert!(e.mensagem.contains("yaw, pitch ou roll"));
    }

    #[test]
    fn erro_arquivo_vazio_e_envoltorio_aberto() {
        let e1 = erro_de("");
        assert!(e1.mensagem.contains("'scene'"));
        let e2 = erro_de("foxhat! { scene a { }");
        assert!(e2.mensagem.contains("'}'"));
    }

    #[test]
    fn erro_rust_sem_fechar_vem_do_lexer() {
        let e = erro_de("scene a { rust { let x = 1; ");
        assert_eq!(e.posicao, Posicao { linha: 1, coluna: 11 });
    }

    // ---- saída em Output/FoxHat_Parser/ -----------------------------------------------

    #[test]
    fn grava_as_arvores_dos_exemplos() {
        let exemplos = [
            ("minima", MINIMA),
            ("cutscene", CUTSCENE),
            ("rpg", RPG),
            ("platformer", PLATFORMER),
        ];
        for (nome, fonte) in exemplos.iter() {
            let a = analisar(fonte).expect("exemplo deve ler");
            let texto = format!("{:#?}\n", a);
            gravar_saida("FoxHat_Parser", &format!("{}.arvore.txt", nome), &texto);
        }
    }
}
