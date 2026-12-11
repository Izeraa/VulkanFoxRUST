//! Árvore da FoxHat: guarda o que o parser leu, na ordem em que o autor escreveu.
//!
//! Regras:
//! - A árvore só GUARDA: não valida nada (nomes, dimensões, ids repetidos). Isso é do validador.
//! - Cada peça guarda os comentários que vieram antes dela (e os que vieram antes do `}` que a
//!   fecha), para o formatador regravar sem perder nada.
//! - A ordem de escrita do autor é preservada; quem reordena é o formatador.
//! - Blocos `rust { ... }` guardam o texto cru, caractere por caractere.

use super::foxhat_types::{Posicao, Valor};

// ============================================================================
// < Expressões e atributos >
// ============================================================================

/// Um valor escrito: número com unidade, texto, nome, propriedade (`alice.speed`) ou tupla
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Valor(Valor),
    Texto(String),
    Nome(String),
    Propriedade(String, String),
    Tupla(Vec<Expr>),
}

/// Um atributo de bloco: `position (0m, 1m, 0m);` `hidden;` `angle (yaw 0deg, pitch 10deg);`
#[derive(Debug, Clone, PartialEq)]
pub struct Atributo {
    pub nome: String,
    /// Os valores que vêm depois do nome (zero para flags como `hidden;`)
    pub args: Vec<Expr>,
    /// Pares chave-valor: `yaw 0deg` em `angle (...)` e `height 10m` em `ortho height 10m;`
    pub pares: Vec<(String, Valor)>,
    pub comentarios: Vec<String>,
    pub posicao: Posicao,
}

impl Atributo {
    /// O primeiro argumento, se for um número com unidade
    pub fn primeiro_valor(&self) -> Option<&Valor> {
        match self.args.first() {
            Some(Expr::Valor(v)) => Some(v),
            _ => None,
        }
    }
}

/// Bloco `rust { ... }`: o texto entre as chaves, sem mudança
#[derive(Debug, Clone, PartialEq)]
pub struct BlocoRust {
    pub codigo: String,
    pub comentarios: Vec<String>,
    pub posicao: Posicao,
}

// ============================================================================
// < Comandos >
// ============================================================================

/// Um argumento de chamada: `distance: 0.5m` (com nome) ou `0.5m` (atalho, sem nome)
#[derive(Debug, Clone, PartialEq)]
pub struct Argumento {
    pub nome: Option<String>,
    pub valor: Expr,
}

/// Uma chamada: `moveTo(point: (1m, 0m, 0m), duration: 2s)` ou `.key(W)`
#[derive(Debug, Clone, PartialEq)]
pub struct Chamada {
    pub nome: String,
    pub args: Vec<Argumento>,
    pub posicao: Posicao,
}

/// Um comando: alvo + chamadas encadeadas, terminado em `;`
#[derive(Debug, Clone, PartialEq)]
pub struct Comando {
    pub alvo: String,
    pub chamadas: Vec<Chamada>,
    pub comentarios: Vec<String>,
    pub posicao: Posicao,
}

/// Uma instrução dentro de `time`, `rules` ou de um evento
#[derive(Debug, Clone, PartialEq)]
pub enum Instrucao {
    Comando(Comando),
    Rust(BlocoRust),
}

/// Evento: `on enter(hero) { ... }`, `on interact(hero) { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub nome: String,
    pub quem: Option<String>,
    pub corpo: Vec<Instrucao>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// O que pode haver dentro de um objeto ou zona: atributos e eventos, na ordem escrita
#[derive(Debug, Clone, PartialEq)]
pub enum Membro {
    Atributo(Atributo),
    Evento(Evento),
}

// ============================================================================
// < Itens da fase >
// ============================================================================

/// `set "Scenery/Floresta";`
#[derive(Debug, Clone, PartialEq)]
pub struct DefCenario {
    pub subject: String,
    pub comentarios: Vec<String>,
    pub posicao: Posicao,
}

/// `gravity 25m/s2;`
#[derive(Debug, Clone, PartialEq)]
pub struct Gravidade {
    pub valor: Valor,
    pub comentarios: Vec<String>,
    pub posicao: Posicao,
}

/// `lighting { sun tarde; ambient 0.3; }`
#[derive(Debug, Clone, PartialEq)]
pub struct Luz {
    pub atributos: Vec<Atributo>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `camera <id> { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub id: String,
    pub atributos: Vec<Atributo>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `<id> = "Categoria/Subject" { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Objeto {
    pub id: String,
    pub subject: String,
    pub membros: Vec<Membro>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `collider <id> { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Collider {
    pub id: String,
    pub atributos: Vec<Atributo>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `zone <id> { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Zona {
    pub id: String,
    pub membros: Vec<Membro>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `spawn <id> { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Spawn {
    pub id: String,
    pub atributos: Vec<Atributo>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// Uma entrada de `time`: `at 1s alice.moveX(...);` ou `at 4s { ...; ...; }`
#[derive(Debug, Clone, PartialEq)]
pub struct EntradaTempo {
    pub quando: Valor,
    pub corpo: Vec<Instrucao>,
    /// true se foi escrita com chaves: `at 4s { ... }`
    pub agrupado: bool,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `time { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Tempo {
    pub entradas: Vec<EntradaTempo>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// `rules { ... }`
#[derive(Debug, Clone, PartialEq)]
pub struct Regras {
    pub corpo: Vec<Instrucao>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

/// Qualquer item que pode aparecer dentro de `scene { ... }`
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Cenario(DefCenario),
    Luz(Luz),
    Gravidade(Gravidade),
    Camera(Camera),
    Objeto(Objeto),
    Collider(Collider),
    Zona(Zona),
    Spawn(Spawn),
    Tempo(Tempo),
    Regras(Regras),
    Rust(BlocoRust),
}

impl Item {
    /// O id do item, para os que têm id (câmera, objeto, collider, zona, spawn)
    pub fn id(&self) -> Option<&str> {
        match self {
            Item::Camera(c) => Some(c.id.as_str()),
            Item::Objeto(o) => Some(o.id.as_str()),
            Item::Collider(c) => Some(c.id.as_str()),
            Item::Zona(z) => Some(z.id.as_str()),
            Item::Spawn(s) => Some(s.id.as_str()),
            _ => None,
        }
    }

    pub fn posicao(&self) -> Posicao {
        match self {
            Item::Cenario(x) => x.posicao,
            Item::Luz(x) => x.posicao,
            Item::Gravidade(x) => x.posicao,
            Item::Camera(x) => x.posicao,
            Item::Objeto(x) => x.posicao,
            Item::Collider(x) => x.posicao,
            Item::Zona(x) => x.posicao,
            Item::Spawn(x) => x.posicao,
            Item::Tempo(x) => x.posicao,
            Item::Regras(x) => x.posicao,
            Item::Rust(x) => x.posicao,
        }
    }
}

// ============================================================================
// < Fase e arquivo >
// ============================================================================

/// `scene <id> { ... }`: um mapa (README/05, § 2)
#[derive(Debug, Clone, PartialEq)]
pub struct Fase {
    pub id: String,
    pub itens: Vec<Item>,
    pub comentarios: Vec<String>,
    pub comentarios_finais: Vec<String>,
    pub posicao: Posicao,
}

impl Fase {
    pub fn objetos(&self) -> Vec<&Objeto> {
        let mut v = Vec::new();
        for item in &self.itens {
            if let Item::Objeto(o) = item {
                v.push(o);
            }
        }
        v
    }

    pub fn cameras(&self) -> Vec<&Camera> {
        let mut v = Vec::new();
        for item in &self.itens {
            if let Item::Camera(c) = item {
                v.push(c);
            }
        }
        v
    }

    pub fn colliders(&self) -> Vec<&Collider> {
        let mut v = Vec::new();
        for item in &self.itens {
            if let Item::Collider(c) = item {
                v.push(c);
            }
        }
        v
    }

    pub fn zonas(&self) -> Vec<&Zona> {
        let mut v = Vec::new();
        for item in &self.itens {
            if let Item::Zona(z) = item {
                v.push(z);
            }
        }
        v
    }

    pub fn spawns(&self) -> Vec<&Spawn> {
        let mut v = Vec::new();
        for item in &self.itens {
            if let Item::Spawn(s) = item {
                v.push(s);
            }
        }
        v
    }
}

/// O arquivo inteiro. Pode vir com o envoltório `foxhat! { ... }` (para o arquivo ser `.rs`
/// sem encher o editor de código de erros) ou sem ele.
#[derive(Debug, Clone, PartialEq)]
pub struct ArquivoFox {
    /// true se a fase veio dentro de `foxhat! { ... }`
    pub envolvido: bool,
    /// Comentários antes do `foxhat!` (só quando envolvido; senão ficam na fase)
    pub comentarios_iniciais: Vec<String>,
    pub fase: Fase,
    /// Comentários antes do `}` do envoltório (só quando envolvido)
    pub comentarios_do_fecho: Vec<String>,
    /// Comentários depois de tudo
    pub comentarios_finais: Vec<String>,
}
