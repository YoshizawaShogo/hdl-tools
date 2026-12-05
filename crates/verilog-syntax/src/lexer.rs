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

    fn lex_whitespace(&mut self) -> SyntaxKind {
        self.advance_while(|c| c.is_ascii_whitespace());
        SyntaxKind::Whitespace
    }

    fn lex_identifier_or_keyword(&mut self, start: usize) -> SyntaxKind {
        self.advance_while(is_identifier_continue);
        let text = &self.src[start..self.position];
        SyntaxKind::from_keyword(text).unwrap_or(SyntaxKind::Identifier)
    }

    fn lex_number(&mut self) -> SyntaxKind {
        self.advance_while(|c| c.is_ascii_digit());
        SyntaxKind::Number
    }

    /// Lexes a token starting with `/`: a line comment, a block comment, or a lone slash.
    fn lex_slash(&mut self) -> SyntaxKind {
        let remaining = self.remaining();
        if remaining.starts_with("//") {
            // The newline is left for the next whitespace token.
            self.position += remaining.find('\n').unwrap_or(remaining.len());
            SyntaxKind::LineComment
        } else if let Some(body) = remaining.strip_prefix("/*") {
            // An unterminated block comment runs to the end of the source.
            self.position += body
                .find("*/")
                .map_or(remaining.len(), |end| "/*".len() + end + "*/".len());
            SyntaxKind::BlockComment
        } else {
            self.position += 1;
            SyntaxKind::Error
        }
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;
    fn next(&mut self) -> Option<Token> {
        let start = self.position;
        let c = self.remaining().chars().next()?;

        let kind = if c.is_ascii_whitespace() {
            self.lex_whitespace()
        } else if is_identifier_start(c) {
            self.lex_identifier_or_keyword(start)
        } else if c.is_ascii_digit() {
            self.lex_number()
        } else if c == '/' {
            self.lex_slash()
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
        '#' => Some(SyntaxKind::Hash),
        '.' => Some(SyntaxKind::Dot),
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

    #[test]
    fn digit_run_is_one_number() {
        assert_eq!(
            kinds("#.8 12"),
            [
                SyntaxKind::Hash,
                SyntaxKind::Dot,
                SyntaxKind::Number,
                SyntaxKind::Whitespace,
                SyntaxKind::Number,
            ]
        );
    }

    #[test]
    fn line_comment_stops_before_newline() {
        assert_eq!(
            kinds("// note\nmodule"),
            [
                SyntaxKind::LineComment,
                SyntaxKind::Whitespace,
                SyntaxKind::ModuleKeyword,
            ]
        );
    }

    #[test]
    fn block_comment_spans_lines() {
        assert_eq!(
            kinds("/* a\n b */module"),
            [SyntaxKind::BlockComment, SyntaxKind::ModuleKeyword]
        );
    }

    #[test]
    fn unterminated_block_comment_runs_to_end() {
        assert_eq!(kinds("/* a module"), [SyntaxKind::BlockComment]);
    }

    #[test]
    fn lone_slash_is_error() {
        assert_eq!(kinds("/a"), [SyntaxKind::Error, SyntaxKind::Identifier]);
    }
}
