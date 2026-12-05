//! Kinds of tokens and syntax nodes.

/// Defines `SyntaxKind` and its keyword table from a single list,
/// so a keyword cannot be added to one and forgotten in the other.
macro_rules! syntax_kinds {
    (
        tokens { $( $(#[$token_attribute:meta])* $token:ident, )* }
        keywords { $( $text:literal => $keyword:ident, )* }
        nodes { $( $node:ident, )* }
    ) => {
        /// The kind of a Verilog token or syntax node.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u16)]
        pub enum SyntaxKind {
            $( $(#[$token_attribute])* $token, )*
            $( $keyword, )*
            $( $node, )*
        }

        impl SyntaxKind {
            /// Returns the keyword kind for `text`, or `None` if it is not a keyword.
            pub(crate) fn from_keyword(text: &str) -> Option<SyntaxKind> {
                match text {
                    $( $text => Some(SyntaxKind::$keyword), )*
                    _ => None,
                }
            }
        }
    };
}

syntax_kinds! {
    tokens {
        // Trivia: no meaning, kept only for losslessness.
        Whitespace,
        LineComment,
        BlockComment,

        Identifier,
        /// An unsized decimal number such as `8`.
        Number,

        // Punctuation
        LParen,
        RParen,
        Comma,
        Semicolon,
        Hash,
        Dot,

        /// A character that could not be lexed. The lexer never fails; it emits this and moves on.
        Error,
    }

    // Reserved words of IEEE 1364-2005, Annex B.
    keywords {
        "always" => AlwaysKeyword,
        "and" => AndKeyword,
        "assign" => AssignKeyword,
        "automatic" => AutomaticKeyword,
        "begin" => BeginKeyword,
        "buf" => BufKeyword,
        "bufif0" => Bufif0Keyword,
        "bufif1" => Bufif1Keyword,
        "case" => CaseKeyword,
        "casex" => CasexKeyword,
        "casez" => CasezKeyword,
        "cell" => CellKeyword,
        "cmos" => CmosKeyword,
        "config" => ConfigKeyword,
        "deassign" => DeassignKeyword,
        "default" => DefaultKeyword,
        "defparam" => DefparamKeyword,
        "design" => DesignKeyword,
        "disable" => DisableKeyword,
        "edge" => EdgeKeyword,
        "else" => ElseKeyword,
        "end" => EndKeyword,
        "endcase" => EndcaseKeyword,
        "endconfig" => EndconfigKeyword,
        "endfunction" => EndfunctionKeyword,
        "endgenerate" => EndgenerateKeyword,
        "endmodule" => EndmoduleKeyword,
        "endprimitive" => EndprimitiveKeyword,
        "endspecify" => EndspecifyKeyword,
        "endtable" => EndtableKeyword,
        "endtask" => EndtaskKeyword,
        "event" => EventKeyword,
        "for" => ForKeyword,
        "force" => ForceKeyword,
        "forever" => ForeverKeyword,
        "fork" => ForkKeyword,
        "function" => FunctionKeyword,
        "generate" => GenerateKeyword,
        "genvar" => GenvarKeyword,
        "highz0" => Highz0Keyword,
        "highz1" => Highz1Keyword,
        "if" => IfKeyword,
        "ifnone" => IfnoneKeyword,
        "incdir" => IncdirKeyword,
        "include" => IncludeKeyword,
        "initial" => InitialKeyword,
        "inout" => InoutKeyword,
        "input" => InputKeyword,
        "instance" => InstanceKeyword,
        "integer" => IntegerKeyword,
        "join" => JoinKeyword,
        "large" => LargeKeyword,
        "liblist" => LiblistKeyword,
        "library" => LibraryKeyword,
        "localparam" => LocalparamKeyword,
        "macromodule" => MacromoduleKeyword,
        "medium" => MediumKeyword,
        "module" => ModuleKeyword,
        "nand" => NandKeyword,
        "negedge" => NegedgeKeyword,
        "nmos" => NmosKeyword,
        "nor" => NorKeyword,
        "noshowcancelled" => NoshowcancelledKeyword,
        "not" => NotKeyword,
        "notif0" => Notif0Keyword,
        "notif1" => Notif1Keyword,
        "or" => OrKeyword,
        "output" => OutputKeyword,
        "parameter" => ParameterKeyword,
        "pmos" => PmosKeyword,
        "posedge" => PosedgeKeyword,
        "primitive" => PrimitiveKeyword,
        "pull0" => Pull0Keyword,
        "pull1" => Pull1Keyword,
        "pulldown" => PulldownKeyword,
        "pullup" => PullupKeyword,
        "pulsestyle_ondetect" => PulsestyleOndetectKeyword,
        "pulsestyle_onevent" => PulsestyleOneventKeyword,
        "rcmos" => RcmosKeyword,
        "real" => RealKeyword,
        "realtime" => RealtimeKeyword,
        "reg" => RegKeyword,
        "release" => ReleaseKeyword,
        "repeat" => RepeatKeyword,
        "rnmos" => RnmosKeyword,
        "rpmos" => RpmosKeyword,
        "rtran" => RtranKeyword,
        "rtranif0" => Rtranif0Keyword,
        "rtranif1" => Rtranif1Keyword,
        "scalared" => ScalaredKeyword,
        "showcancelled" => ShowcancelledKeyword,
        "signed" => SignedKeyword,
        "small" => SmallKeyword,
        "specify" => SpecifyKeyword,
        "specparam" => SpecparamKeyword,
        "strong0" => Strong0Keyword,
        "strong1" => Strong1Keyword,
        "supply0" => Supply0Keyword,
        "supply1" => Supply1Keyword,
        "table" => TableKeyword,
        "task" => TaskKeyword,
        "time" => TimeKeyword,
        "tran" => TranKeyword,
        "tranif0" => Tranif0Keyword,
        "tranif1" => Tranif1Keyword,
        "tri" => TriKeyword,
        "tri0" => Tri0Keyword,
        "tri1" => Tri1Keyword,
        "triand" => TriandKeyword,
        "trior" => TriorKeyword,
        "trireg" => TriregKeyword,
        "unsigned" => UnsignedKeyword,
        "use" => UseKeyword,
        "uwire" => UwireKeyword,
        "vectored" => VectoredKeyword,
        "wait" => WaitKeyword,
        "wand" => WandKeyword,
        "weak0" => Weak0Keyword,
        "weak1" => Weak1Keyword,
        "while" => WhileKeyword,
        "wire" => WireKeyword,
        "wor" => WorKeyword,
        "xnor" => XnorKeyword,
        "xor" => XorKeyword,
    }

    nodes {
        SourceFile,
        ModuleDeclaration,
        PortList,
        Instantiation,
        ParameterAssignment,
        ParameterConnection,
        Instance,
        PortConnectionList,
        PortConnection,
    }
}

impl SyntaxKind {
    /// Returns whether this kind carries no meaning and is kept only for losslessness.
    pub fn is_trivia(self) -> bool {
        matches!(
            self,
            SyntaxKind::Whitespace | SyntaxKind::LineComment | SyntaxKind::BlockComment
        )
    }
}
