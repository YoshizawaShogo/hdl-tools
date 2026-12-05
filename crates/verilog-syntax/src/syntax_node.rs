//! Concrete syntax tree.

use crate::{SyntaxKind, Token};

/// An immutable node of the lossless syntax tree.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SyntaxNode {
    kind: SyntaxKind,
    children: Vec<SyntaxElement>,
}

/// A child of a node: either a nested node or a token (a leaf).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SyntaxElement {
    Node(SyntaxNode),
    Token(Token),
}

impl SyntaxNode {
    pub fn new(kind: SyntaxKind, children: Vec<SyntaxElement>) -> Self {
        Self { kind, children }
    }

    pub fn kind(&self) -> SyntaxKind {
        self.kind
    }

    pub fn children(&self) -> &[SyntaxElement] {
        &self.children
    }
}
