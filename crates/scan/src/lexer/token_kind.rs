use logos::Logos;
use thiserror::Error;

#[derive(Debug, PartialEq, Clone, Default, Error)]
pub enum LexerError {
    #[error("Unknown syntax found")]
    #[default]
    Other,
}

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(error = LexerError)]
#[logos(utf8 = true)]
pub(crate) enum TokenKind {
    #[regex(r"\/\/(.*)[^\n]", |s| s.slice().to_owned(), allow_greedy = true)]
    InlineComment(String),
    #[regex(r"[ \t\r]+", |s| s.slice().to_owned())]
    Whitespace(String),
    #[regex(r"\n")]
    NewLine,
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

    #[regex(r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?", |lex| lex.slice().parse::<f64>().unwrap())]
    Number(f64),
    #[regex(r#""([^"\\\x00-\x1F]|\\(["\\bnfrt/]|u[a-fA-F0-9]{4}))*""#, |lex| lex.slice().to_owned())]
    String(String),
    #[regex(r"[[:alpha:]][[:alnum:]]*", |lex| lex.slice().to_owned())]
    Identifier(String),

    #[allow(dead_code)]
    Error(String),
}

#[allow(dead_code)]
impl TokenKind {
    /// Returns true if the token is a trivia token, e.g. comment
    pub fn is_trivia(&self) -> bool {
        matches!(self, Self::InlineComment(_) | Self::Whitespace(_))
    }

    /// Returns true if the token kind is a keyword
    pub fn is_keyword(&self) -> bool {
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

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InlineComment(comment) => write!(f, "//{comment}"),
            Self::Whitespace(ws) => write!(f, "{ws}"),
            Self::NewLine => writeln!(f),
            Self::LeftParen => write!(f, "("),
            Self::RightParen => write!(f, ")"),
            Self::LeftBrace => write!(f, "{{"),
            Self::RightBrace => write!(f, "}}"),
            Self::Comma => write!(f, ","),
            Self::Dot => write!(f, "."),
            Self::Minus => write!(f, "-"),
            Self::Plus => write!(f, "+"),
            Self::Semicolon => write!(f, ";"),
            Self::Slash => write!(f, "/"),
            Self::Star => write!(f, "*"),
            Self::Bang => write!(f, "!"),
            Self::BangEqual => write!(f, "!="),
            Self::Equal => write!(f, "="),
            Self::EqualEqual => write!(f, "=="),
            Self::Greater => write!(f, ">"),
            Self::GreaterEqual => write!(f, ">="),
            Self::Less => write!(f, "<"),
            Self::LessEqual => write!(f, "<="),
            Self::AndKw => write!(f, "and"),
            Self::ClassKw => write!(f, "class"),
            Self::ElseKw => write!(f, "else"),
            Self::FalseKw => write!(f, "false"),
            Self::FunKw => write!(f, "fun"),
            Self::ForKw => write!(f, "for"),
            Self::IfKw => write!(f, "if"),
            Self::NilKw => write!(f, "nil"),
            Self::OrKw => write!(f, "or"),
            Self::PrintKw => write!(f, "print"),
            Self::ReturnKw => write!(f, "return"),
            Self::SuperKw => write!(f, "super"),
            Self::ThisKw => write!(f, "this"),
            Self::TrueKw => write!(f, "true"),
            Self::VarKw => write!(f, "var"),
            Self::WhileKw => write!(f, "while"),
            Self::Number(number) => write!(f, "{number}"),
            Self::String(literal) => write!(f, "\"{literal}\""),
            Self::Identifier(ident) => write!(f, "{ident}"),
            Self::Error(_) => write!(f, "<error>"), // TODO: check if that makes sense
        }
    }
}

#[cfg(test)]
mod tests {
    use logos::Logos;

    use crate::lexer::TokenKind;

    #[test]
    fn scan_comment() {
        let mut lexer = TokenKind::lexer("// hello\n var language = \"los\"");
        assert_eq!(
            lexer.next(),
            Some(Ok(TokenKind::InlineComment("// hello".to_string())))
        );
    }

    #[test]
    fn scan_unknown_token() {
        let mut lexer = TokenKind::lexer("::");
        let result = lexer.next();
        dbg!(&result);
    }

    #[test]
    fn is_trivia() {
        assert!(TokenKind::InlineComment("bla".to_string()).is_trivia());
    }
}
