//! FoxHat parser: lê os blocos layer(number) e time(mm:ss) da DSL FoxHat.
//!
//! A forma que o autor escreve (arquivo `.rs` com texto DSL, sem `main`):
//!
//!     layer(5) {
//!       time(00:00) {
//!           alice.animation("idle")
//!       }
//!       time(00:05) {
//!           alice.animation("walk")
//!           alice.movex(0.5)m
//!       }
//!     }
//!
//! - `layer(N) { ... }` organiza a cena (3D: 1-150; 3DMAX: 1-200).
//! - `time(mm:ss) { ... }` diz quando os comandos acontecem.
//! - `subject.command(...)` é o sujeito e a ação; uma unidade pode
//!   seguir o fecha-parênteses: `movex(0.5)m` é 0.5 metros.
//!
//! Este parser só lê e monta a árvore tipada. Quem traduz é o
//! LynxLogic, quem monta o cenário é o SpiderWeb; nenhum dos dois
//! existe ainda, então a saída de prova é `scene_text`.

#[path = "Script3DTree3D.rs"]
pub mod tree;

pub use tree::{Argument, Command, EventBlock, Layer, Scene, TimeBlock};

use super::commands::is_known_command;
use super::blocks::{LAYER_BLOCK, TIME_BLOCK};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parsed {
    pub scene: Scene,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    Ident(String),
    Text(String),
    Number(String),
    Symbol(char),
}

#[derive(Debug, Clone, PartialEq)]
struct Token {
    kind: TokenKind,
    line: usize,
    /// Character offsets in the source. The unit in `movex(0.5)m` must
    /// touch the closing parenthesis; a subject on the next line is not
    /// a unit.
    start: usize,
    end: usize,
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
            let start_index = index;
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
            tokens.push(Token { kind: TokenKind::Text(text), line: start_line, start: start_index, end: index });
            continue;
        }
        if current.is_ascii_alphabetic() || current == '_' {
            let start = index;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric() || chars[index] == '_')
            {
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Ident(chars[start..index].iter().collect()),
                line,
                start,
                end: index,
            });
            continue;
        }
        if current.is_ascii_digit()
            || (current == '-' && chars.get(index + 1).is_some_and(|ch| ch.is_ascii_digit()))
        {
            let start = index;
            if current == '-' {
                index += 1;
            }
            let mut seen_dot = false;
            while index < chars.len() {
                let ch = chars[index];
                if ch.is_ascii_digit() {
                    index += 1;
                } else if ch == '.' && !seen_dot
                    && chars.get(index + 1).is_some_and(|next| next.is_ascii_digit())
                {
                    seen_dot = true;
                    index += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token {
                kind: TokenKind::Number(chars[start..index].iter().collect()),
                line,
                start,
                end: index,
            });
            continue;
        }
        if matches!(current, '{' | '}' | '(' | ')' | '.' | ',' | ';' | ':') {
            tokens.push(Token { kind: TokenKind::Symbol(current), line, start: index, end: index + 1 });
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

    fn expect_keyword(&mut self, keyword: &str) -> Result<(), String> {
        match self.next() {
            Some(Token { kind: TokenKind::Ident(name), .. }) if name == keyword => Ok(()),
            _ => Err(self.error(&format!("expected `{keyword}`"))),
        }
    }

    fn expect_number(&mut self, what: &str) -> Result<f64, String> {
        match self.next() {
            Some(Token { kind: TokenKind::Number(text), line }) => text
                .parse::<f64>()
                .map_err(|_| format!("line {line}: invalid number `{text}`")),
            _ => Err(self.error(&format!("expected {what}"))),
        }
    }

    fn parse_scene(&mut self) -> Result<Scene, String> {
        let mut scene = Scene::default();
        while self.peek().is_some() {
            let layer = self.parse_layer()?;
            if scene.layers.iter().any(|other| other.number == layer.number) {
                self.warnings
                    .push(format!("layer {} declared more than once", layer.number));
            }
            scene.layers.push(layer);
            while self.accept_symbol(';') {}
        }
        if scene.layers.is_empty() {
            return Err("line 1: empty FoxHat scene".to_string());
        }
        Ok(scene)
    }

    fn parse_layer(&mut self) -> Result<Layer, String> {
        self.expect_keyword(LAYER_BLOCK.name)?;
        let parenthesized = self.accept_symbol('(');
        let number = self.expect_number("layer number")?;
        if parenthesized { self.expect_symbol(')')?; }
        if number < 0.0 || number.fract() != 0.0 {
            return Err(self.error("layer number must be a whole number"));
        }
        let number = number as u32;
        if number == 0 || number > 200 {
            self.warnings.push(format!(
                "layer {number} is outside 1-200 (3D uses 1-150, 3DMAX uses 1-200)"
            ));
        }
        self.expect_symbol('{')?;

        let mut times = Vec::new();
        let mut events = Vec::new();
        loop {
            if self.accept_symbol('}') {
                break;
            }
            if self.peek().is_none() {
                return Err(self.error("unterminated layer block"));
            }
            // Evento do personagem: alice.on("collide") { ... }
            let is_time = matches!(
                self.peek().map(|token| &token.kind),
                Some(TokenKind::Ident(name)) if name == TIME_BLOCK.name || name == "Time"
            );
            if !is_time {
                events.push(self.parse_event()?);
                while self.accept_symbol(';') {}
                continue;
            }
            let time = self.parse_time()?;
            if let Some(previous) = times.last() {
                let previous: &TimeBlock = previous;
                if time.at_seconds < previous.at_seconds {
                    self.warnings.push(format!(
                        "layer {number}: Time blocks out of order ({}s after {}s)",
                        time.at_seconds, previous.at_seconds
                    ));
                }
            }
            times.push(time);
            while self.accept_symbol(';') {}
        }
        Ok(Layer { number, times, events })
    }

    fn parse_time(&mut self) -> Result<TimeBlock, String> {
        let keyword = self.expect_ident("time block")?;
        if keyword != TIME_BLOCK.name && keyword != "Time" { return Err(self.error("expected time")); }
        self.expect_symbol('(')?;
        // mm:ss, optionally hh:mm:ss; seconds may carry a fraction.
        let first = self.expect_number("time")?;
        self.expect_symbol(':')?;
        let second = self.expect_number("time")?;
        let at_seconds = if self.accept_symbol(':') {
            let third = self.expect_number("time")?;
            first * 3600.0 + second * 60.0 + third
        } else {
            first * 60.0 + second
        };
        if at_seconds < 0.0 {
            return Err(self.error("time must not be negative"));
        }
        self.expect_symbol(')')?;
        self.expect_symbol('{')?;

        let mut commands = Vec::new();
        loop {
            if self.accept_symbol('}') {
                break;
            }
            if self.peek().is_none() {
                return Err(self.error("unterminated Time block"));
            }
            commands.push(self.parse_command()?);
            while self.accept_symbol(';') {}
        }
        Ok(TimeBlock { at_seconds, commands })
    }

    fn parse_event(&mut self) -> Result<EventBlock, String> {
        let subject = self.expect_ident("subject name")?;
        self.expect_symbol('.')?;
        self.expect_keyword("on")?;
        self.expect_symbol('(')?;
        let event = match self.next() {
            Some(Token { kind: TokenKind::Text(text), .. }) => text,
            _ => return Err(self.error("expected event name in text, e.g. \"collide\"")),
        };
        self.expect_symbol(')')?;
        self.expect_symbol('{')?;
        let mut commands = Vec::new();
        loop {
            if self.accept_symbol('}') {
                break;
            }
            if self.peek().is_none() {
                return Err(self.error("unterminated event block"));
            }
            commands.push(self.parse_command()?);
            while self.accept_symbol(';') {}
        }
        Ok(EventBlock { subject, event, commands })
    }

    fn parse_command(&mut self) -> Result<Command, String> {
        let subject = self.expect_ident("subject name")?;
        self.expect_symbol('.')?;
        let name = self.expect_ident("command name")?;
        if !is_known_command(&name) {
            self.warnings
                .push(format!("unknown command `{subject}.{name}` (kept as declared)"));
        }
        self.expect_symbol('(')?;

        let mut arguments = Vec::new();
        let closing_end = if self.accept_symbol(')') {
            self.tokens[self.position - 1].end
        } else {
            loop {
                arguments.push(self.parse_argument()?);
                if self.accept_symbol(')') {
                    break self.tokens[self.position - 1].end;
                }
                self.expect_symbol(',')?;
            }
        };

        // Optional unit touching the closing parenthesis: movex(0.5)m.
        // An identifier after whitespace is the next command's subject.
        let unit = match self.peek() {
            Some(token) if token.start == closing_end => match &token.kind {
                TokenKind::Ident(unit) => {
                    let unit = unit.clone();
                    self.position += 1;
                    Some(unit)
                }
                _ => None,
            },
            _ => None,
        };

        Ok(Command { subject, name, arguments, unit })
    }

    fn parse_argument(&mut self) -> Result<Argument, String> {
        match self.next() {
            Some(Token { kind: TokenKind::Text(text), .. }) => Ok(Argument::Text(text)),
            Some(Token { kind: TokenKind::Ident(name), .. }) => Ok(Argument::Ident(name)),
            Some(Token { kind: TokenKind::Number(text), line }) => text
                .parse::<f64>()
                .map(Argument::Number)
                .map_err(|_| format!("line {line}: invalid number `{text}`")),
            _ => Err(self.error("expected an argument (text, number or name)")),
        }
    }
}

/// True when the source starts with the FoxHat layer/Time form.
pub fn recognizes(source: &str) -> bool {
    let Ok(tokens) = tokenize(source) else { return false; };
    if !matches!(tokens.first().map(|token| &token.kind),
        Some(TokenKind::Ident(name)) if name == LAYER_BLOCK.name) {
        return false;
    }
    matches!(tokens.get(1..4), Some([
        Token { kind: TokenKind::Symbol('('), .. },
        Token { kind: TokenKind::Number(_), .. },
        Token { kind: TokenKind::Symbol(')'), .. }
    ])) || matches!(tokens.get(1..3), Some([
        Token { kind: TokenKind::Number(_), .. },
        Token { kind: TokenKind::Symbol('{'), .. }
    ]))
}

/// Parses FoxHat layer/Time source text into a typed scene.
pub fn parse(source: &str) -> Result<Parsed, String> {
    let tokens = tokenize(source)?;
    if tokens.is_empty() {
        return Err("line 1: empty FoxHat source".to_string());
    }
    let mut parser = Parser { tokens, position: 0, warnings: Vec::new() };
    let scene = parser.parse_scene()?;
    Ok(Parsed { scene, warnings: parser.warnings })
}

fn argument_text(argument: &Argument) -> String {
    match argument {
        Argument::Text(text) => format!("\"{}\"", text.replace('\n', " ")),
        Argument::Number(number) => {
            if number.fract() == 0.0 {
                format!("{}", *number as i64)
            } else {
                format!("{number}")
            }
        }
        Argument::Ident(name) => name.clone(),
    }
}

fn time_text(at_seconds: f64) -> String {
    let total = at_seconds.round() as u64;
    format!("{:02}:{:02}", total / 60, total % 60)
}

/// Deterministic text form of the parsed scene. This is the proof
/// output until LynxLogic/SpiderWeb generate the real phase artifacts.
pub fn scene_text(scene: &Scene) -> String {
    let mut out = String::from("# FoxHat_Scene.txt — generated by FoxHatParser from FoxHat\n");
    for layer in &scene.layers {
        out.push_str(&format!("\n[LAYER_{}]\n", layer.number));
        for time in &layer.times {
            out.push_str(&format!("time={}\n", time_text(time.at_seconds)));
            for command in &time.commands {
                let arguments: Vec<String> =
                    command.arguments.iter().map(argument_text).collect();
                out.push_str(&format!(
                    "command={}.{}({}){}\n",
                    command.subject,
                    command.name,
                    arguments.join(", "),
                    command.unit.as_deref().unwrap_or("")
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: &str = r#"
        layer(5) {
          time(00:00) {
              alice.animation("idle")
          }
          time(00:05) {
              alice.animation("walk")
              alice.movex(0.5)m
          }
          time(00:08) {
              alice.animation("jump")
          }
        }

        layer(6) {
          time(00:05) {
              rabbit.run()
          }
        }
    "#;

    #[test]
    fn parses_the_alice_scene() {
        let parsed = parse(ALICE).unwrap();
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert_eq!(parsed.scene.layers.len(), 2);
        assert_eq!(parsed.scene.command_count(), 5);

        let layer5 = &parsed.scene.layers[0];
        assert_eq!(layer5.number, 5);
        assert_eq!(layer5.times.len(), 3);
        assert_eq!(layer5.times[1].at_seconds, 5.0);

        let walk = &layer5.times[1].commands[0];
        assert_eq!(walk.subject, "alice");
        assert_eq!(walk.name, "animation");
        assert_eq!(walk.arguments, vec![Argument::Text("walk".to_string())]);
        assert_eq!(walk.unit, None);

        let movex = &layer5.times[1].commands[1];
        assert_eq!(movex.arguments, vec![Argument::Number(0.5)]);
        assert_eq!(movex.unit.as_deref(), Some("m"));

        assert_eq!(parsed.scene.layers[1].times[0].commands[0].subject, "rabbit");
    }

    #[test]
    fn next_subject_is_not_a_unit() {
        // The unit must touch the parenthesis: a subject starting the
        // next command is never swallowed as a unit.
        let parsed = parse(
            "layer(5) { time(00:05) { alice.animation(\"walk\") alice.movex(0.5)m } }",
        )
        .unwrap();
        let commands = &parsed.scene.layers[0].times[0].commands;
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0].unit, None);
        assert_eq!(commands[1].subject, "alice");
        assert_eq!(commands[1].unit.as_deref(), Some("m"));
    }

    #[test]
    fn scene_text_is_the_proof_output() {
        let parsed = parse(ALICE).unwrap();
        let text = scene_text(&parsed.scene);
        assert!(text.contains("[LAYER_5]\n"), "{text}");
        assert!(text.contains("time=00:05\n"), "{text}");
        assert!(text.contains("command=alice.animation(\"walk\")\n"), "{text}");
        assert!(text.contains("command=alice.movex(0.5)m\n"), "{text}");
        assert!(text.contains("command=rabbit.run()\n"), "{text}");
    }

    #[test]
    fn recognizes_only_the_layer_form() {
        assert!(recognizes(ALICE));
        assert!(!recognizes("Main menu() {}"));
        assert!(!recognizes("foxhat! { scene minima {} }"));
    }

    #[test]
    fn warnings_do_not_stop_the_scene() {
        let parsed = parse(
            "layer(999) { time(00:10) { alice.fly() } time(00:05) { alice.idle() } }",
        )
        .unwrap();
        assert_eq!(parsed.scene.command_count(), 2);
        assert_eq!(parsed.warnings.len(), 3, "{:?}", parsed.warnings);
    }

    #[test]
    fn errors_carry_the_line() {
        assert!(parse("layer(5) { time(00:05) { alice.run() }").unwrap_err().contains("line"));
        assert!(parse("layer(5) { time(cinco) {} }").is_err());
        assert!(parse("").is_err());
        assert!(parse("scene minima {}").is_err());
    }
}
