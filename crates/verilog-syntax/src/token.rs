//! 字句解析器が返すトークン。

use hdl_common::TextRange;

use crate::SyntaxKind;

/// トークン1つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Token {
    pub kind: SyntaxKind,
    pub range: TextRange,
}
