//! Lexer.

use hdl_common::{TextRange, TextSize};

use crate::{SyntaxKind, Token};

/// Splits source text into tokens, front to back.
pub struct Lexer<'a> {
    src: &'a str,
    position: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self { src, position: 0 }
    }

    fn remaining(&self) -> &'a str {
        &self.src[self.position..]
    }

    fn advance_while(&mut self, keep_going: impl Fn(char) -> bool) {
        let len = self
            .remaining()
            .find(|c: char| !keep_going(c))
            .unwrap_or(self.remaining().len());
        self.position += len;
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;
    fn next(&mut self) -> Option<Token> {
        let start = self.position;
        let c = self.remaining().chars().next()?;

        let kind = if c.is_ascii_whitespace() {
            self.advance_while(|c| c.is_ascii_whitespace());
            SyntaxKind::Whitespace
        } else if is_identifier_start(c) {
            self.advance_while(is_identifier_continue);
            let text = &self.src[start..self.position];
            keyword(text).unwrap_or(SyntaxKind::Identifier)
        } else if let Some(kind) = punctuation(c) {
            self.position += c.len_utf8();
            kind
        } else {
            self.position += c.len_utf8();
            SyntaxKind::Error
        };

        Some(Token {
            kind,
            range: TextRange::new(to_text_size(start), to_text_size(self.position)),
        })
    }
}

fn to_text_size(position: usize) -> TextSize {
    TextSize::new(position as u64)
}

fn is_identifier_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_identifier_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// Returns the kind of a single-character punctuation token, or `None` if `c` is not one.
fn punctuation(c: char) -> Option<SyntaxKind> {
    match c {
        '(' => Some(SyntaxKind::LParen),
        ')' => Some(SyntaxKind::RParen),
        ',' => Some(SyntaxKind::Comma),
        ';' => Some(SyntaxKind::Semicolon),
        _ => None,
    }
}

/// Returns the keyword kind for `text`, or `None` if it is not a keyword.
fn keyword(text: &str) -> Option<SyntaxKind> {
    match text {
        "module" => Some(SyntaxKind::ModuleKeyword),
        "endmodule" => Some(SyntaxKind::EndmoduleKeyword),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<SyntaxKind> {
        Lexer::new(src).map(|token| token.kind).collect()
    }

    #[test]
    fn whitespace_run_is_one_token() {
        assert_eq!(kinds(" \t\n "), [SyntaxKind::Whitespace]);
    }

    #[test]
    fn unknown_character_is_error_and_lexing_continues() {
        assert_eq!(
            kinds("\u{3042} "),
            [SyntaxKind::Error, SyntaxKind::Whitespace]
        );
    }

    #[test]
    fn identifier_and_keywords() {
        assert_eq!(
            kinds("module foo_1$ endmodule"),
            [
                SyntaxKind::ModuleKeyword,
                SyntaxKind::Whitespace,
                SyntaxKind::Identifier,
                SyntaxKind::Whitespace,
                SyntaxKind::EndmoduleKeyword,
            ]
        );
    }

    #[test]
    fn keyword_prefix_is_identifier() {
        assert_eq!(kinds("modules"), [SyntaxKind::Identifier]);
    }

    #[test]
    fn punctuation_is_one_token_per_character() {
        assert_eq!(
            kinds("(a,b);"),
            [
                SyntaxKind::LParen,
                SyntaxKind::Identifier,
                SyntaxKind::Comma,
                SyntaxKind::Identifier,
                SyntaxKind::RParen,
                SyntaxKind::Semicolon,
            ]
        );
    }
}
