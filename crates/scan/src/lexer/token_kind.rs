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

    #[token("false", |_| false)]
    #[token("true", |_| true)]
    Bool(bool),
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
    #[token("var")]
    VarKw,
    #[token("while")]
    WhileKw,

    Error,
    #[doc = r"Marker token to indicate end of input."]
    Eof,
}

impl TokenKind {
    pub fn is_trivia(self) -> bool {
        todo!("")
    }
}

#[cfg(test)]
mod tests {
    use logos::Logos;

    use crate::TokenKind;

    #[test]
    fn scan_comment() {
        let mut lexer = TokenKind::lexer("// hello");
        assert_eq!(lexer.next(), Some(Ok(TokenKind::InlineComment("// hello".to_string()))));
    }
}
