use logos::Logos;

// TODO: maybe parse Number & String outside this
#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(utf8 = true)]
pub enum TokenKind {
    #[regex(r"//(.*)$", |s| s.slice().to_owned(), allow_greedy = true)]
    InlineComment(String),
    #[regex(r"[ \t\n\r]+", |s| s.slice().to_owned())]
    Whitespace(String),
    #[token("(")]
    LeftParen,
    #[token(")")]
    RightParen,
    #[token("{")]
    LeftBrace,
    #[token("}")]
    RightBrace,
    #[token(",")]
    Comma,
    #[token(".")]
    Dot,
    #[token("-")]
    Minus,
    #[token("+")]
    Plus,
    #[token(";")]
    Semicolon,
    #[token("/")]
    Slash,
    #[token("*")]
    Star,

    #[token("!")]
    Bang,
    #[token("!=")]
    BangEqual,
    #[token("=")]
    Equal,
    #[token("==")]
    EqualEqual,
    #[token(">")]
    Greater,
    #[token(">=")]
    GreaterEqual,
    #[token("<")]
    Less,
    #[token("<=")]
    LessEqual,

    #[regex(r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?", |lex| lex.slice().parse::<f64>().unwrap())]
    Number(f64),
    #[regex(r#""([^"\\\x00-\x1F]|\\(["\\bnfrt/]|u[a-fA-F0-9]{4}))*""#, |lex| lex.slice().to_owned())]
    String(String),

    #[token("and")]
    AndKw,
    #[token("class")]
    ClassKw,
    #[token("else")]
    ElseKw,
    #[token("false")]
    FalseKw,
    #[token("fun")]
    FunKw,
    #[token("for")]
    ForKw,
    #[token("if")]
    IfKw,
    #[token("nil")]
    NilKw,
    #[token("or")]
    OrKw,
    #[token("print")]
    PrintKw,
    #[token("return")]
    ReturnKw,
    #[token("super")]
    SuperKw,
    #[token("this")]
    ThisKw,
    #[token("true")]
    TrueKw,
    #[token("var")]
    VarKw,
    #[token("while")]
    WhileKw,

    Error,
    #[doc = r"Marker token to indicate end of input."]
    Eof,
}

impl TokenKind {
    /// Returns true if the token is a trivia token, e.g. comment
    pub fn is_trivia(self) -> bool {
        matches!(self, Self::InlineComment(_) | Self::Whitespace(_))
    }

    /// Returns true if the token kind is a keyword
    pub fn is_keyword(self) -> bool {
        matches!(
            self,
            Self::AndKw
                | Self::ClassKw
                | Self::ElseKw
                | Self::FalseKw
                | Self::FunKw
                | Self::ForKw
                | Self::IfKw
                | Self::NilKw
                | Self::OrKw
                | Self::PrintKw
                | Self::ReturnKw
                | Self::SuperKw
                | Self::ThisKw
                | Self::TrueKw
                | Self::VarKw
                | Self::WhileKw
        )
    }
}

#[cfg(test)]
mod tests {
    use logos::Logos;

    use crate::TokenKind;

    #[test]
    fn scan_comment() {
        let mut lexer = TokenKind::lexer("// hello");
        assert_eq!(
            lexer.next(),
            Some(Ok(TokenKind::InlineComment("// hello".to_string())))
        );
    }
}
