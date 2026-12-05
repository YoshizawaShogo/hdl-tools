//! Verilog の字句解析と構文解析。

mod lexer;
mod parser;
mod syntax_kind;
mod syntax_node;
mod token;

pub use lexer::Lexer;
pub use parser::parse;
pub use syntax_kind::SyntaxKind;
pub use syntax_node::{SyntaxElement, SyntaxNode};
pub use token::Token;
