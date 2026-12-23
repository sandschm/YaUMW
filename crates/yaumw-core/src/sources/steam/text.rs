//! The text format of Steam: names in quotes, followed by a text in quotes or
//! by a block in braces.

use std::iter::Peekable;
use std::str::Chars;

/// A block. Names can occur repeatedly and are not case-sensitive.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Node(Vec<(String, Value)>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Text(String),
    Block(Node),
}

/// Protects against files that are nested on purpose.
const MAX_DEPTH: usize = 32;

impl Node {
    pub fn parse(text: &str) -> Option<Self> {
        let mut characters = text.trim_start_matches('\u{feff}').chars().peekable();
        parse_block(&mut characters, 0)
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.0.iter().find_map(|(key, value)| match value {
            Value::Text(text) if key.eq_ignore_ascii_case(name) => Some(text.as_str()),
            _ => None,
        })
    }

    pub fn child(&self, name: &str) -> Option<&Self> {
        self.0.iter().find_map(|(key, value)| match value {
            Value::Block(block) if key.eq_ignore_ascii_case(name) => Some(block),
            _ => None,
        })
    }

    /// All blocks inside the block with this name.
    pub fn children(&self, name: &str) -> impl Iterator<Item = &Self> {
        let blocks = self.child(name).map(|block| block.0.as_slice());
        blocks
            .unwrap_or_default()
            .iter()
            .filter_map(|(_, value)| match value {
                Value::Block(block) => Some(block),
                Value::Text(_) => None,
            })
    }
}

enum Token {
    Text(String),
    Open,
    Close,
    /// Anything else, e.g. a text without an end.
    Invalid,
}

fn parse_block(characters: &mut Peekable<Chars<'_>>, depth: usize) -> Option<Node> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut entries = Vec::new();
    loop {
        let name = match next_token(characters) {
            Some(Token::Text(name)) => name,
            Some(Token::Close) if depth > 0 => return Some(Node(entries)),
            None if depth == 0 => return Some(Node(entries)),
            _ => return None,
        };
        let value = match next_token(characters)? {
            Token::Text(text) => Value::Text(text),
            Token::Open => Value::Block(parse_block(characters, depth + 1)?),
            Token::Close | Token::Invalid => return None,
        };
        entries.push((name, value));
    }
}

fn next_token(characters: &mut Peekable<Chars<'_>>) -> Option<Token> {
    while characters.next_if(|c| c.is_whitespace()).is_some() {}
    match characters.next()? {
        '{' => Some(Token::Open),
        '}' => Some(Token::Close),
        '"' => Some(quoted(characters).map_or(Token::Invalid, Token::Text)),
        _ => Some(Token::Invalid),
    }
}

fn quoted(characters: &mut Peekable<Chars<'_>>) -> Option<String> {
    let mut text = String::new();
    loop {
        match characters.next()? {
            '"' => return Some(text),
            '\\' => text.push(match characters.next()? {
                'n' => '\n',
                't' => '\t',
                other => other,
            }),
            other => text.push(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_blocks_are_read() {
        let text = "\"AppState\"\n{\n\t\"name\"\t\t\"A \\\"B\\\"\"\n\t\"UserConfig\"\n\t{\n\t\t\"betakey\"\t\"x\"\n\t}\n\t\"path\" \"D:\\\\Games\"\n}\n";
        let root = Node::parse(text).unwrap();
        let state = root.child("appstate").unwrap();
        assert_eq!(state.text("name"), Some("A \"B\""));
        assert_eq!(state.text("path"), Some(r"D:\Games"));
        let config = state.child("UserConfig").unwrap();
        assert_eq!(config.text("BetaKey"), Some("x"));
        assert_eq!(state.text("UserConfig"), None);
        assert_eq!(root.children("AppState").count(), 1);
    }

    #[test]
    fn damaged_files_are_rejected() {
        let endless = "\"a\" {".repeat(100_000);
        for text in ["\"a\"", "\"a\" {", "\"a\" }", "}", "x", "\"a", &endless] {
            assert_eq!(Node::parse(text), None);
        }
        assert_eq!(Node::parse(""), Some(Node::default()));
    }
}
