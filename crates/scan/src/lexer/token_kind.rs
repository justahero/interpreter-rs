use logos::{Logos, Skip};
use thiserror::Error;

/// To keep the current line as extra field in lexer.
#[derive(Default, Debug, Copy, Clone)]
pub(crate) struct Extra {
    pub line: usize,
}

impl Extra {
    pub fn new() -> Self {
        Self { line: 0 }
    }
}

/// Called when a newline (`\n`) appears while scanning, increases the line number.
fn newline_callback(lexer: &mut logos::Lexer<TokenKind>) -> Skip {
    lexer.extras.line += 1;
    Skip
}

#[derive(Debug, PartialEq, Clone, Default, Error)]
pub enum LexerError {
    #[error("Unknown syntax found")]
    #[default]
    Other,
}

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(error = LexerError)]
#[logos(utf8 = true)]
#[logos(extras = Extra)]
#[logos(skip(r"\n", newline_callback))]
pub(crate) enum TokenKind {
    #[regex(r"\/\/(.*)[^\n]", |s| s.slice().to_owned(), allow_greedy = true)]
    InlineComment(String),
    #[regex(r"[ \t\r]+", |s| s.slice().to_owned())]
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
}

#[allow(dead_code)]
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

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[cfg(test)]
mod tests {
    use logos::Logos;

    use crate::{lexer::TokenKind, lexer::token_kind::Extra};

    #[test]
    fn scan_comment() {
        let mut lexer = TokenKind::lexer_with_extras("// hello", Extra::new());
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
