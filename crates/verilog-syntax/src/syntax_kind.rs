//! トークンと構文ノードの種類。

/// Verilog のトークンの種類。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u16)]
pub enum SyntaxKind {
    // trivia(意味を持たないが、ロスレスのために残すもの)
    Whitespace,
    LineComment,
    BlockComment,

    // 識別子とキーワード
    Identifier,
    ModuleKeyword,
    EndmoduleKeyword,

    // 記号
    LParen,
    RParen,
    Comma,
    Semicolon,

    /// 解釈できなかった文字。字句解析器は失敗せず、これを返して先へ進む。
    Error,
}
