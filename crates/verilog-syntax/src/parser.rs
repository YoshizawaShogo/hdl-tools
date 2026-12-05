//! Coarse recursive descent parser: module headers and instantiations only,
//! everything else is skipped.

use crate::{Lexer, SyntaxElement, SyntaxKind, SyntaxNode, Token};

/// Parses `src` into a lossless syntax tree rooted at `SourceFile`.
pub fn parse(src: &str) -> SyntaxNode {
    Parser::new(Lexer::new(src).collect()).parse_source_file()
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    /// Returns the kind of the next non-trivia token, or `None` at the end.
    fn peek(&self) -> Option<SyntaxKind> {
        self.nth(0)
    }

    /// Returns the kind of the `n`-th upcoming non-trivia token (0 is the next one).
    fn nth(&self, n: usize) -> Option<SyntaxKind> {
        self.tokens[self.position..]
            .iter()
            .map(|token| token.kind)
            .filter(|kind| !kind.is_trivia())
            .nth(n)
    }

    /// Moves the trivia at the current position into `children`.
    fn bump_trivia(&mut self, children: &mut Vec<SyntaxElement>) {
        while let Some(&token) = self.tokens.get(self.position)
            && token.kind.is_trivia()
        {
            children.push(SyntaxElement::Token(token));
            self.position += 1;
        }
    }

    /// Moves the leading trivia and the next token into `children`.
    fn bump(&mut self, children: &mut Vec<SyntaxElement>) {
        self.bump_trivia(children);
        if let Some(&token) = self.tokens.get(self.position) {
            children.push(SyntaxElement::Token(token));
            self.position += 1;
        }
    }

    /// Bumps the next token if it is `kind`; leaves everything untouched otherwise.
    fn eat(&mut self, kind: SyntaxKind, children: &mut Vec<SyntaxElement>) -> bool {
        let matches = self.peek() == Some(kind);
        if matches {
            self.bump(children);
        }
        matches
    }

    fn parse_source_file(mut self) -> SyntaxNode {
        let mut children = Vec::new();
        loop {
            // Trivia between items belongs to the file, not to the next item.
            self.bump_trivia(&mut children);
            match self.peek() {
                None => break,
                Some(SyntaxKind::ModuleKeyword) => {
                    let module = self.parse_module_declaration();
                    children.push(SyntaxElement::Node(module));
                }
                Some(_) => self.bump(&mut children),
            }
        }
        SyntaxNode::new(SyntaxKind::SourceFile, children)
    }

    fn parse_module_declaration(&mut self) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // `module`
        self.eat(SyntaxKind::Identifier, &mut children);
        if self.peek() == Some(SyntaxKind::LParen) {
            self.bump_trivia(&mut children);
            let ports = self.parse_port_list();
            children.push(SyntaxElement::Node(ports));
        }
        self.eat(SyntaxKind::Semicolon, &mut children);

        // Module items other than instantiations are skipped. Stopping at
        // `module` too keeps a missing `endmodule` from swallowing the next module.
        loop {
            match self.peek() {
                None | Some(SyntaxKind::EndmoduleKeyword | SyntaxKind::ModuleKeyword) => break,
                Some(SyntaxKind::Identifier) if self.starts_instantiation() => {
                    self.bump_trivia(&mut children);
                    let instantiation = self.parse_instantiation();
                    children.push(SyntaxElement::Node(instantiation));
                }
                Some(_) => self.bump(&mut children),
            }
        }
        self.eat(SyntaxKind::EndmoduleKeyword, &mut children);
        SyntaxNode::new(SyntaxKind::ModuleDeclaration, children)
    }

    /// Returns whether the upcoming identifier starts an instantiation:
    /// `sub u1 (...)` or `sub #(...) u1 (...)`.
    fn starts_instantiation(&self) -> bool {
        matches!(self.nth(1), Some(SyntaxKind::Identifier | SyntaxKind::Hash))
    }

    fn parse_instantiation(&mut self) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // module name
        if self.peek() == Some(SyntaxKind::Hash) {
            self.bump_trivia(&mut children);
            let parameters = self.parse_parameter_assignment();
            children.push(SyntaxElement::Node(parameters));
        }
        // One statement may create several instances: `sub u1 (...), u2 (...);`
        while self.peek() == Some(SyntaxKind::Identifier) {
            self.bump_trivia(&mut children);
            let instance = self.parse_instance();
            children.push(SyntaxElement::Node(instance));
            if !self.eat(SyntaxKind::Comma, &mut children) {
                break;
            }
        }
        self.eat(SyntaxKind::Semicolon, &mut children);
        SyntaxNode::new(SyntaxKind::Instantiation, children)
    }

    fn parse_parameter_assignment(&mut self) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // `#`
        if self.eat(SyntaxKind::LParen, &mut children) {
            self.parse_connections(SyntaxKind::ParameterConnection, &mut children);
            self.eat(SyntaxKind::RParen, &mut children);
        }
        SyntaxNode::new(SyntaxKind::ParameterAssignment, children)
    }

    fn parse_instance(&mut self) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // instance name
        if self.peek() == Some(SyntaxKind::LParen) {
            self.bump_trivia(&mut children);
            let ports = self.parse_port_connection_list();
            children.push(SyntaxElement::Node(ports));
        }
        SyntaxNode::new(SyntaxKind::Instance, children)
    }

    fn parse_port_connection_list(&mut self) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // `(`
        self.parse_connections(SyntaxKind::PortConnection, &mut children);
        self.eat(SyntaxKind::RParen, &mut children);
        SyntaxNode::new(SyntaxKind::PortConnectionList, children)
    }

    /// Parses the inside of a connection list up to (not including) the closing `)`.
    /// Named connections `.name(...)` become `kind` nodes; any other form is not
    /// supported yet and its tokens stay flat in `children`.
    fn parse_connections(&mut self, kind: SyntaxKind, children: &mut Vec<SyntaxElement>) {
        // Stopping at `;` keeps a missing `)` from swallowing the module body.
        while let Some(next) = self.peek()
            && next != SyntaxKind::RParen
            && next != SyntaxKind::Semicolon
        {
            if next == SyntaxKind::Dot {
                self.bump_trivia(children);
                let connection = self.parse_named_connection(kind);
                children.push(SyntaxElement::Node(connection));
            } else {
                self.bump(children);
            }
        }
    }

    /// Parses `.name(...)`. The parenthesized expression is not analyzed: its
    /// tokens are kept flat, counting nested parentheses to find the closing one.
    fn parse_named_connection(&mut self, kind: SyntaxKind) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // `.`
        self.eat(SyntaxKind::Identifier, &mut children);
        if self.eat(SyntaxKind::LParen, &mut children) {
            let mut depth = 0;
            loop {
                match self.peek() {
                    None | Some(SyntaxKind::Semicolon) => break,
                    Some(SyntaxKind::RParen) if depth == 0 => {
                        self.bump(&mut children);
                        break;
                    }
                    Some(SyntaxKind::LParen) => depth += 1,
                    Some(SyntaxKind::RParen) => depth -= 1,
                    Some(_) => {}
                }
                self.bump(&mut children);
            }
        }
        SyntaxNode::new(kind, children)
    }

    fn parse_port_list(&mut self) -> SyntaxNode {
        let mut children = Vec::new();
        self.bump(&mut children); // `(`
        // Stopping at `;` keeps a missing `)` from swallowing the module body.
        while let Some(kind) = self.peek()
            && kind != SyntaxKind::RParen
            && kind != SyntaxKind::Semicolon
        {
            self.bump(&mut children);
        }
        self.eat(SyntaxKind::RParen, &mut children);
        SyntaxNode::new(SyntaxKind::PortList, children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Concatenates the source text of every token in the tree, in order.
    fn text(node: &SyntaxNode, src: &str) -> String {
        node.children()
            .iter()
            .map(|child| match child {
                SyntaxElement::Node(node) => text(node, src),
                SyntaxElement::Token(token) => {
                    let start = token.range.start().get() as usize;
                    let end = token.range.end().get() as usize;
                    src[start..end].to_string()
                }
            })
            .collect()
    }

    /// Lists the kinds of all nodes, parents before children.
    fn node_kinds(node: &SyntaxNode) -> Vec<SyntaxKind> {
        let mut kinds = vec![node.kind()];
        for child in node.children() {
            if let SyntaxElement::Node(node) = child {
                kinds.extend(node_kinds(node));
            }
        }
        kinds
    }

    /// Returns the first node of `kind`, searching parents before children.
    fn find(node: &SyntaxNode, kind: SyntaxKind) -> Option<&SyntaxNode> {
        if node.kind() == kind {
            return Some(node);
        }
        node.children().iter().find_map(|child| match child {
            SyntaxElement::Node(node) => find(node, kind),
            SyntaxElement::Token(_) => None,
        })
    }

    /// Returns the kind of the last direct child of `node`, which must be a token.
    fn last_token_kind(node: &SyntaxNode) -> SyntaxKind {
        let Some(SyntaxElement::Token(last)) = node.children().last() else {
            panic!("expected a token at the end of {:?}", node.kind());
        };
        last.kind
    }

    /// Wraps module items in a module so they are parsed as its body.
    fn in_module(items: &str) -> String {
        format!("module top; {items} endmodule")
    }

    #[test]
    fn round_trip_keeps_every_character() {
        let src = "// head\nmodule a(x, /* y */ y);\n  wire \u{3042};\n\
                   \x20 sub #(.W(8)) u1 (.a(x[(W-1):0]), .b()), u2 (x, y);\nendmodule\n\
                   junk module b(; endmodule /* open";
        assert_eq!(text(&parse(src), src), src);
    }

    #[test]
    fn module_with_ports() {
        assert_eq!(
            node_kinds(&parse("module foo(a, b); endmodule")),
            [
                SyntaxKind::SourceFile,
                SyntaxKind::ModuleDeclaration,
                SyntaxKind::PortList,
            ]
        );
    }

    #[test]
    fn module_starts_with_keyword_and_leading_trivia_stays_in_file() {
        let file = parse("// note\nmodule a; endmodule");
        let SyntaxElement::Node(module) = &file.children()[2] else {
            panic!("expected the module node after the comment and newline");
        };
        let SyntaxElement::Token(first) = &module.children()[0] else {
            panic!("expected a token at the start of the module");
        };
        assert_eq!(first.kind, SyntaxKind::ModuleKeyword);
    }

    #[test]
    fn missing_endmodule_does_not_swallow_next_module() {
        assert_eq!(
            node_kinds(&parse("module a; module b; endmodule")),
            [
                SyntaxKind::SourceFile,
                SyntaxKind::ModuleDeclaration,
                SyntaxKind::ModuleDeclaration,
            ]
        );
    }

    #[test]
    fn missing_right_parenthesis_stops_port_list_at_semicolon() {
        let file = parse("module a(x; endmodule");
        let module = find(&file, SyntaxKind::ModuleDeclaration).unwrap();
        assert_eq!(last_token_kind(module), SyntaxKind::EndmoduleKeyword);
    }

    #[test]
    fn instantiation_with_named_ports() {
        assert_eq!(
            node_kinds(&parse(&in_module("sub u1 (.a(x), .b(y));"))),
            [
                SyntaxKind::SourceFile,
                SyntaxKind::ModuleDeclaration,
                SyntaxKind::Instantiation,
                SyntaxKind::Instance,
                SyntaxKind::PortConnectionList,
                SyntaxKind::PortConnection,
                SyntaxKind::PortConnection,
            ]
        );
    }

    #[test]
    fn instantiation_with_parameters() {
        assert_eq!(
            node_kinds(&parse(&in_module("sub #(.W(8)) u1 (.a(x));"))),
            [
                SyntaxKind::SourceFile,
                SyntaxKind::ModuleDeclaration,
                SyntaxKind::Instantiation,
                SyntaxKind::ParameterAssignment,
                SyntaxKind::ParameterConnection,
                SyntaxKind::Instance,
                SyntaxKind::PortConnectionList,
                SyntaxKind::PortConnection,
            ]
        );
    }

    #[test]
    fn one_statement_with_two_instances() {
        assert_eq!(
            node_kinds(&parse(&in_module("sub u1 (.a(x)), u2 (.a(y));"))),
            [
                SyntaxKind::SourceFile,
                SyntaxKind::ModuleDeclaration,
                SyntaxKind::Instantiation,
                SyntaxKind::Instance,
                SyntaxKind::PortConnectionList,
                SyntaxKind::PortConnection,
                SyntaxKind::Instance,
                SyntaxKind::PortConnectionList,
                SyntaxKind::PortConnection,
            ]
        );
    }

    #[test]
    fn nested_parentheses_stay_in_one_connection() {
        let src = in_module("sub u1 (.a(x[(W-1):0]));");
        let file = parse(&src);
        let connection = find(&file, SyntaxKind::PortConnection).unwrap();
        assert_eq!(text(connection, &src), ".a(x[(W-1):0])");
    }

    #[test]
    fn empty_connection_is_still_a_connection() {
        let src = in_module("sub u1 (.a());");
        let file = parse(&src);
        let connection = find(&file, SyntaxKind::PortConnection).unwrap();
        assert_eq!(text(connection, &src), ".a()");
    }

    #[test]
    fn net_declaration_is_not_an_instantiation() {
        assert_eq!(
            node_kinds(&parse(&in_module("wire x;"))),
            [SyntaxKind::SourceFile, SyntaxKind::ModuleDeclaration]
        );
    }

    #[test]
    fn missing_right_parenthesis_in_instance_does_not_swallow_endmodule() {
        let file = parse(&in_module("sub u1 (.a(x);"));
        let module = find(&file, SyntaxKind::ModuleDeclaration).unwrap();
        assert_eq!(last_token_kind(module), SyntaxKind::EndmoduleKeyword);
        let instantiation = find(&file, SyntaxKind::Instantiation).unwrap();
        assert_eq!(last_token_kind(instantiation), SyntaxKind::Semicolon);
    }
}
