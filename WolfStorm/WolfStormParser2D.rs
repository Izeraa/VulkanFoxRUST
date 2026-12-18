//! Parser WolfStorm 2D: lê o arquivo do autor, escrito só em WolfStorm,
//! e entrega os elementos em ordem de percurso, com pai, grupos e campos.
//! Quem escreve não precisa de flags nem de `main` do Rust.

/// Neutral node exchanged through Build: kind, id, parent index and
/// attribute groups. Only std types cross the connection boundary.
pub type Node = (
    String,
    String,
    Option<usize>,
    Vec<(String, Vec<(String, String)>)>,
);

#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    pub nodes: Vec<Node>,
    pub warnings: Vec<String>,
}

impl Parsed {
    pub fn flatten(self) -> Vec<Node> {
        self.nodes
    }
}

#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    Ident(String),
    Text(String),
    Symbol(char),
}

#[derive(Debug, Clone, PartialEq)]
struct Token {
    kind: TokenKind,
    line: usize,
}

fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    let mut line = 1usize;

    while index < chars.len() {
        let current = chars[index];
        if current == '\n' {
            line += 1;
            index += 1;
            continue;
        }
        if current.is_whitespace() {
            index += 1;
            continue;
        }
        if current == '/' && chars.get(index + 1) == Some(&'/') {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }
        if current == '/' && chars.get(index + 1) == Some(&'*') {
            let start_line = line;
            index += 2;
            let mut closed = false;
            while index < chars.len() {
                if chars[index] == '\n' {
                    line += 1;
                }
                if chars[index] == '*' && chars.get(index + 1) == Some(&'/') {
                    index += 2;
                    closed = true;
                    break;
                }
                index += 1;
            }
            if !closed {
                return Err(format!("line {start_line}: unterminated block comment"));
            }
            continue;
        }
        if current == '"' || current == '\'' {
            let quote = current;
            let start_line = line;
            index += 1;
            let mut text = String::new();
            let mut closed = false;
            while index < chars.len() {
                let ch = chars[index];
                index += 1;
                if ch == quote {
                    closed = true;
                    break;
                }
                if ch == '\n' {
                    line += 1;
                }
                if ch == '\\' && index < chars.len() {
                    let escaped = chars[index];
                    index += 1;
                    match escaped {
                        'n' => text.push('\n'),
                        'r' => text.push('\r'),
                        't' => text.push('\t'),
                        other => text.push(other),
                    }
                } else {
                    text.push(ch);
                }
            }
            if !closed {
                return Err(format!("line {start_line}: unterminated text value"));
            }
            tokens.push(Token { kind: TokenKind::Text(text), line: start_line });
            continue;
        }
        if current.is_ascii_alphabetic() || current == '_' {
            let start = index;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric() || chars[index] == '_' || chars[index] == '-')
            {
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Ident(chars[start..index].iter().collect()),
                line,
            });
            continue;
        }
        if current.is_ascii_digit()
            || (current == '-' && chars.get(index + 1).is_some_and(|ch| ch.is_ascii_digit()))
        {
            let start = index;
            index += 1;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric() || matches!(chars[index], '.' | '%' | '_'))
            {
                // A dot followed by a field name is syntax, not part of a number.
                if chars[index] == '.'
                    && chars.get(index + 1).is_some_and(|ch| ch.is_ascii_alphabetic() || *ch == '_')
                {
                    break;
                }
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Text(chars[start..index].iter().collect()),
                line,
            });
            continue;
        }
        if matches!(current, '{' | '}' | '(' | ')' | '.' | ',' | '=' | ';') {
            tokens.push(Token { kind: TokenKind::Symbol(current), line });
            index += 1;
            continue;
        }
        return Err(format!("line {line}: unexpected character `{current}`"));
    }

    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
    nodes: Vec<Node>,
    warnings: Vec<String>,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position).cloned();
        if token.is_some() {
            self.position += 1;
        }
        token
    }

    fn error(&self, message: &str) -> String {
        let line = self.peek().map(|token| token.line).unwrap_or_else(|| {
            self.tokens.last().map(|token| token.line).unwrap_or(1)
        });
        format!("line {line}: {message}")
    }

    fn accept_symbol(&mut self, symbol: char) -> bool {
        if matches!(self.peek().map(|token| &token.kind), Some(TokenKind::Symbol(found)) if *found == symbol) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn expect_symbol(&mut self, symbol: char) -> Result<(), String> {
        if self.accept_symbol(symbol) {
            Ok(())
        } else {
            Err(self.error(&format!("expected `{symbol}`")))
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<String, String> {
        match self.next() {
            Some(Token { kind: TokenKind::Ident(name), .. }) => Ok(name),
            _ => Err(self.error(&format!("expected {what}"))),
        }
    }

    fn expect_value(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Token { kind: TokenKind::Text(value), .. }) => Ok(value),
            Some(Token { kind: TokenKind::Ident(value), .. }) => Ok(value),
            _ => Err(self.error("expected a value")),
        }
    }

    fn parse_element(&mut self, parent: Option<usize>) -> Result<(), String> {
        let kind = self.expect_ident("element type")?;
        let name = self.expect_ident("element name")?;
        self.expect_symbol('(')?;
        self.expect_symbol(')')?;
        self.expect_symbol('{')?;

        let index = self.nodes.len();
        self.nodes.push((kind, name, parent, Vec::new()));

        loop {
            if self.accept_symbol('}') {
                return Ok(());
            }
            let Some(token) = self.peek().cloned() else {
                return Err(self.error("unterminated element block"));
            };
            match token.kind {
                TokenKind::Ident(word) if word == "core" => {
                    self.position += 1;
                    self.parse_core(index)?;
                }
                TokenKind::Ident(_) => {
                    self.parse_element(Some(index))?;
                }
                _ => return Err(self.error("expected `core`, a child element or `}`")),
            }
            while self.accept_symbol(',') || self.accept_symbol(';') {}
        }
    }

    fn parse_core(&mut self, index: usize) -> Result<(), String> {
        self.expect_symbol('.')?;
        let group = self.expect_ident("attribute group")?;

        if self.accept_symbol('=') {
            let value = self.expect_value()?;
            if group == "id" {
                self.nodes[index].1 = value;
            } else {
                self.push_field(index, "core", group, value);
            }
            return Ok(());
        }

        self.expect_symbol('{')?;
        loop {
            if self.accept_symbol('}') {
                return Ok(());
            }
            self.expect_symbol('.')?;
            let field = self.expect_ident("attribute field")?;
            self.expect_symbol('=')?;
            let value = self.expect_value()?;
            if group == "id" && field == "id" {
                self.nodes[index].1 = value;
            } else {
                self.push_field(index, &group, field, value);
            }
            while self.accept_symbol(',') || self.accept_symbol(';') {}
        }
    }

    fn push_field(&mut self, index: usize, group: &str, field: String, value: String) {
        let groups = &mut self.nodes[index].3;
        if let Some((_, fields)) = groups.iter_mut().find(|(name, _)| name == group) {
            fields.push((field, value));
        } else {
            groups.push((group.to_string(), vec![(field, value)]));
        }
    }
}

/// True when the source starts with the WolfStorm element form
/// `Type name() { ... }`.
pub fn recognizes(source: &str) -> bool {
    let Ok(tokens) = tokenize(source) else {
        return false;
    };
    matches!(
        tokens.as_slice(),
        [
            Token { kind: TokenKind::Ident(kind), .. },
            Token { kind: TokenKind::Ident(_), .. },
            Token { kind: TokenKind::Symbol('('), .. },
            Token { kind: TokenKind::Symbol(')'), .. },
            Token { kind: TokenKind::Symbol('{'), .. },
            ..
        ] if kind != "fn"
    )
}

/// Parses WolfStorm source text into nodes in traversal order. Parents
/// always appear before their children.
pub fn parse(source: &str) -> Result<Parsed, String> {
    let tokens = tokenize(source)?;
    if tokens.is_empty() {
        return Err("line 1: empty WolfStorm source".to_string());
    }
    let mut parser = Parser {
        tokens,
        position: 0,
        nodes: Vec::new(),
        warnings: Vec::new(),
    };
    while parser.peek().is_some() {
        parser.parse_element(None)?;
        while parser.accept_symbol(',') || parser.accept_symbol(';') {}
    }
    Ok(Parsed {
        nodes: parser.nodes,
        warnings: parser.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_elements_groups_and_core_id() {
        let parsed = parse(
            r#"
            // menu
            Main menu() {
                core.layoutatt { .width = "30vw", .height = 50 }
                Button btn_play() {
                    core.id = "play"
                    core.htmlatt { .text = "Play" }
                    core.scriptatt { .onclick = "screen:2" }
                }
            }
            "#,
        )
        .unwrap();

        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.nodes[0].0, "Main");
        assert_eq!(parsed.nodes[1].1, "play");
        assert_eq!(parsed.nodes[1].2, Some(0));
        assert_eq!(
            parsed.nodes[1].3[1],
            ("scriptatt".to_string(), vec![("onclick".to_string(), "screen:2".to_string())])
        );
    }

    #[test]
    fn parses_inputatt_requires_keyboard() {
        let parsed = parse(
            r#"
            Input search_field() {
                core.htmlatt { .placeholder = "Search..." }
                core.inputatt { .requires_keyboard = true }
            }
            "#,
        )
        .unwrap();

        assert_eq!(parsed.nodes.len(), 1);
        assert_eq!(
            parsed.nodes[0].3[1],
            (
                "inputatt".to_string(),
                vec![("requires_keyboard".to_string(), "true".to_string())]
            )
        );
    }

    #[test]
    fn recognizes_only_element_form() {
        assert!(recognizes("Button play() {}"));
        assert!(!recognizes("fn main() {}"));
    }
}
