//! WolfStormTree2D — a árvore (WolfTree) e a leitura da sintaxe WolfStorm.
//!
//! A pessoa escreve um arquivo .js com a sintaxe de structs com blocos
//! (veja docs/WolfStormSyntax.md):
//!
//!     Button btn_jogar() {
//!         core.htmlatt { .text = "Jogar" }
//!         core.scriptatt { .onclick = "screen:2" }
//!     }
//!
//! Este módulo só LÊ a sintaxe e monta a árvore. A tradução para
//! FrontEnd_Vulkan.txt e FrontEnd_Wayland.txt é do DogRock.
//! Não usa nada fora da biblioteca padrão.

/// Um grupo de propriedades: htmlatt, styleatt, scriptatt, dockatt...
#[derive(Debug, Clone, Default)]
pub struct Grupo {
    pub nome: String,
    /// (campo, valor) na ordem em que foram escritos. O campo vem em minúsculas.
    pub campos: Vec<(String, String)>,
}

/// Um elemento da árvore. Elemento dentro de elemento vira filho.
#[derive(Debug, Clone, Default)]
pub struct Elemento {
    /// Tipo como foi escrito (Button, Main, Head...)
    pub tipo: String,
    pub id: String,
    pub grupos: Vec<Grupo>,
    pub filhos: Vec<Elemento>,
}

impl Elemento {
    pub fn grupo(&self, nome: &str) -> Option<&Grupo> {
        self.grupos.iter().find(|g| g.nome.eq_ignore_ascii_case(nome))
    }

    /// Valor de `.campo` dentro de `core.<grupo>`
    pub fn campo(&self, grupo: &str, campo: &str) -> Option<&str> {
        self.grupo(grupo)?
            .campos
            .iter()
            .find(|(c, _)| c == campo)
            .map(|(_, v)| v.as_str())
    }
}

/// Resultado da leitura: raízes mais avisos (a leitura segue quando pode).
#[derive(Debug, Default)]
pub struct Arvore {
    pub raizes: Vec<Elemento>,
    pub avisos: Vec<String>,
}

impl Arvore {
    /// Percorre em profundidade, pai antes dos filhos. `fn(elemento, índice_do_pai)`.
    pub fn percorrer<'a>(&'a self, mut f: impl FnMut(&'a Elemento, Option<usize>)) {
        fn go<'a>(
            e: &'a Elemento,
            pai: Option<usize>,
            contador: &mut usize,
            f: &mut dyn FnMut(&'a Elemento, Option<usize>),
        ) {
            let meu = *contador;
            *contador += 1;
            f(e, pai);
            for filho in &e.filhos {
                go(filho, Some(meu), contador, f);
            }
        }
        let mut contador = 0;
        for r in &self.raizes {
            go(r, None, &mut contador, &mut f);
        }
    }
}

/// Elemento em forma neutra, só com tipos da biblioteca padrão, para o Build entregar a
/// quem traduz sem que as pastas conheçam os tipos umas das outras:
/// (tipo, id, índice do pai, [(grupo, [(campo, valor)])]). Pai sempre antes dos filhos.
pub type No = (String, String, Option<usize>, Vec<(String, Vec<(String, String)>)>);

impl Arvore {
    /// A árvore como lista plana de `No`, em profundidade.
    pub fn achatar(&self) -> Vec<No> {
        let mut nos: Vec<No> = Vec::new();
        self.percorrer(|e, pai| {
            let grupos = e.grupos.iter().map(|g| (g.nome.clone(), g.campos.clone())).collect();
            nos.push((e.tipo.clone(), e.id.clone(), pai, grupos));
        });
        nos
    }
}

/// O texto tem a forma `Tipo nome() {` do WolfStorm?
pub fn reconhece(fonte: &str) -> bool {
    let mut l = Leitor::novo(fonte);
    l.ident().is_some() && l.ident().is_some() && l.esperar('(').is_ok() && l.esperar(')').is_ok() && l.esperar('{').is_ok()
}

/// Elementos conhecidos pela biblioteca JS (WolfStormElements2D.js), em minúsculas.
pub const ELEMENTOS_CONHECIDOS: &[&str] = &[
    "div", "span", "head", "foot", "header", "footer", "main", "section", "article", "aside",
    "nav", "h1", "h2", "h3", "p", "ul", "li", "form", "input", "select", "button", "label", "a",
    "img", "canvas", "dockarea", "dockpanel", "body", "sidebar", "dropdown", "hamburger",
    "viewport", "body3d", "text", "message", "timeline", "layer", "slider",
];

struct Leitor<'a> {
    c: Vec<char>,
    i: usize,
    linha: usize,
    fonte: &'a str,
}

impl<'a> Leitor<'a> {
    fn novo(fonte: &'a str) -> Self {
        Leitor { c: fonte.chars().collect(), i: 0, linha: 1, fonte }
    }

    fn erro<T>(&self, msg: &str) -> Result<T, String> {
        let _ = self.fonte;
        Err(format!("linha {}: {}", self.linha, msg))
    }

    fn ver(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn avancar(&mut self) -> Option<char> {
        let c = self.ver()?;
        self.i += 1;
        if c == '\n' {
            self.linha += 1;
        }
        Some(c)
    }

    /// Pula espaços e comentários (// e /* */)
    fn pular(&mut self) {
        loop {
            match self.ver() {
                Some(c) if c.is_whitespace() => {
                    self.avancar();
                }
                Some('/') if self.c.get(self.i + 1) == Some(&'/') => {
                    while let Some(c) = self.ver() {
                        if c == '\n' {
                            break;
                        }
                        self.avancar();
                    }
                }
                Some('/') if self.c.get(self.i + 1) == Some(&'*') => {
                    self.avancar();
                    self.avancar();
                    while let Some(c) = self.avancar() {
                        if c == '*' && self.ver() == Some('/') {
                            self.avancar();
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
    }

    fn ident(&mut self) -> Option<String> {
        self.pular();
        let ini = self.i;
        match self.ver() {
            Some(c) if c.is_alphabetic() || c == '_' => {}
            _ => return None,
        }
        while matches!(self.ver(), Some(c) if c.is_alphanumeric() || c == '_') {
            self.avancar();
        }
        Some(self.c[ini..self.i].iter().collect())
    }

    fn esperar(&mut self, esperado: char) -> Result<(), String> {
        self.pular();
        if self.ver() == Some(esperado) {
            self.avancar();
            Ok(())
        } else {
            self.erro(&format!("esperava '{}'", esperado))
        }
    }

    /// Valor: "texto", 'texto', número com unidade (12vw, 4vh, 0.5) ou palavra (true, center)
    fn valor(&mut self) -> Result<String, String> {
        self.pular();
        match self.ver() {
            Some(q) if q == '"' || q == '\'' => {
                self.avancar();
                let mut s = String::new();
                loop {
                    match self.avancar() {
                        None => return self.erro("texto sem fechar aspas"),
                        Some(c) if c == q => break,
                        Some('\\') => match self.avancar() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(o) => s.push(o),
                            None => return self.erro("texto sem fechar aspas"),
                        },
                        Some(c) => s.push(c),
                    }
                }
                Ok(s)
            }
            Some(c) if c.is_alphanumeric() || matches!(c, '-' | '+' | '.' | '#' | '_' | '%') => {
                let ini = self.i;
                while matches!(self.ver(), Some(c) if c.is_alphanumeric() || matches!(c, '-' | '+' | '.' | '#' | '_' | '%'))
                {
                    self.avancar();
                }
                Ok(self.c[ini..self.i].iter().collect())
            }
            _ => self.erro("esperava um valor"),
        }
    }

    /// `{ .campo = valor, .campo = valor }`, vírgulas e quebras de linha separam
    fn campos(&mut self) -> Result<Vec<(String, String)>, String> {
        self.esperar('{')?;
        let mut campos = Vec::new();
        loop {
            self.pular();
            match self.ver() {
                Some('}') => {
                    self.avancar();
                    return Ok(campos);
                }
                Some(',') | Some(';') => {
                    self.avancar();
                }
                Some('.') => {
                    self.avancar();
                    let Some(nome) = self.ident() else {
                        return self.erro("esperava o nome do campo depois do ponto");
                    };
                    self.esperar('=')?;
                    let v = self.valor()?;
                    campos.push((nome.to_ascii_lowercase(), v));
                }
                _ => return self.erro("dentro do grupo esperava '.campo = valor' ou '}'"),
            }
        }
    }

    fn elemento(&mut self, tipo: String, avisos: &mut Vec<String>) -> Result<Elemento, String> {
        let Some(id) = self.ident() else {
            return self.erro(&format!("esperava o nome do elemento depois de '{}'", tipo));
        };
        self.esperar('(')?;
        self.esperar(')')?;
        self.esperar('{')?;
        let mut el = Elemento { tipo, id, ..Default::default() };
        if !ELEMENTOS_CONHECIDOS.contains(&el.tipo.to_ascii_lowercase().as_str()) {
            avisos.push(format!(
                "linha {}: elemento desconhecido '{}' (mantido como escrito)",
                self.linha, el.tipo
            ));
        }
        loop {
            self.pular();
            if self.ver() == Some('}') {
                self.avancar();
                return Ok(el);
            }
            let Some(palavra) = self.ident() else {
                return self.erro("dentro do elemento esperava 'core.grupo {...}' ou um elemento filho");
            };
            if palavra == "core" && self.ver() == Some('.') {
                self.avancar();
                let Some(grupo) = self.ident() else {
                    return self.erro("esperava o nome do grupo depois de 'core.'");
                };
                self.pular();
                if self.ver() == Some('=') {
                    // core.id = "valor"
                    self.avancar();
                    let v = self.valor()?;
                    if grupo.eq_ignore_ascii_case("id") {
                        el.id = v;
                    } else {
                        avisos.push(format!("linha {}: 'core.{}' ignorado", self.linha, grupo));
                    }
                } else {
                    let campos = self.campos()?;
                    let nome = grupo.to_ascii_lowercase();
                    match el.grupos.iter_mut().find(|g| g.nome == nome) {
                        Some(g) => g.campos.extend(campos),
                        None => el.grupos.push(Grupo { nome, campos }),
                    }
                }
            } else {
                let filho = self.elemento(palavra, avisos)?;
                el.filhos.push(filho);
            }
        }
    }
}

/// Lê o texto de um arquivo WolfStorm (.js) e devolve a árvore.
pub fn ler(fonte: &str) -> Result<Arvore, String> {
    let mut l = Leitor::novo(fonte);
    let mut arvore = Arvore::default();
    loop {
        l.pular();
        if l.ver().is_none() {
            break;
        }
        let Some(tipo) = l.ident() else {
            return l.erro("esperava um elemento (Tipo nome() { ... })");
        };
        let el = l.elemento(tipo, &mut arvore.avisos)?;
        arvore.raizes.push(el);
    }
    if arvore.raizes.is_empty() {
        return Err("nenhum elemento WolfStorm encontrado no arquivo".to_string());
    }
    Ok(arvore)
}
