#![allow(dead_code)]

use crate::{Spanned, Variable, literal::ident};
use chumsky::{
    Parser,
    error::Rich,
    extra,
    input::ValueInput,
    pratt::{infix, left, prefix},
    prelude::*,
    span::{SimpleSpan, Spanned as ChumskySpanned},
};
use ci_scanner::Token;

use crate::{Expr, literal::primary};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BinaryOp {
    BangEqual,
    EqualEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Div,
    Mul,
    Subtract,
    Add,
}

impl BinaryOp {
    /// Returns the supported types of the binary operator.
    pub fn supported_types(&self) -> &[&str] {
        match self {
            BinaryOp::BangEqual | BinaryOp::EqualEqual => &["bool"],
            BinaryOp::Less | BinaryOp::LessEqual | BinaryOp::Greater | BinaryOp::GreaterEqual => {
                &["number"]
            }
            BinaryOp::Div | BinaryOp::Mul | BinaryOp::Subtract => &["number"],
            BinaryOp::Add => &["number", "string"],
        }
    }
}

impl std::fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOp::BangEqual => write!(f, "!="),
            BinaryOp::EqualEqual => write!(f, "=="),
            BinaryOp::Less => write!(f, "<"),
            BinaryOp::LessEqual => write!(f, "<="),
            BinaryOp::Greater => write!(f, ">"),
            BinaryOp::GreaterEqual => write!(f, ">="),
            BinaryOp::Div => write!(f, "/"),
            BinaryOp::Mul => write!(f, "*"),
            BinaryOp::Subtract => write!(f, "-"),
            BinaryOp::Add => write!(f, "+"),
        }
    }
}

/// Represents all supported unaryy operations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    /// Flips the boolean value, e.g. `!foo`
    Bang,
    /// Negates the expression, e.g. `-bar`
    Negate,
}

impl UnaryOp {
    pub fn cast(token: Token) -> Option<Self> {
        match token {
            Token::Bang => Some(UnaryOp::Bang),
            Token::Minus => Some(UnaryOp::Negate),
            _ => None,
        }
    }
}

impl std::fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOp::Bang => write!(f, "!"),
            UnaryOp::Negate => write!(f, "-"),
        }
    }
}

/// An unary expression.
#[derive(Debug, Clone, PartialEq)]
pub struct UnaryExpr {
    pub op: UnaryOp,
    pub right: Spanned<Expr>,
}

impl UnaryExpr {
    pub fn new(op: UnaryOp, right: Spanned<Expr>) -> Self {
        Self { op, right }
    }
}

impl std::fmt::Display for UnaryExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.op, self.right)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnCallExpr {
    /// The function callee, the name.
    pub callee: Spanned<Expr>,
    /// The list of optional arguments passed to the function.
    pub arguments: Vec<Spanned<Expr>>,
}

impl FnCallExpr {
    pub fn new(callee: Spanned<Expr>, arguments: Vec<Spanned<Expr>>) -> Self {
        Self { callee, arguments }
    }
}

impl std::fmt::Display for FnCallExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let args = self
            .arguments
            .iter()
            .map(|arg| arg.to_string())
            .collect::<Vec<_>>()
            .join(",");
        write!(f, "{}({})", self.callee, args)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LogicalOp {
    /// Marks logical and operator.
    And,
    /// Marks logical or operator.
    Or,
}

impl std::fmt::Display for LogicalOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogicalOp::And => write!(f, "and"),
            LogicalOp::Or => write!(f, "or"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogicalExpr {
    pub left: Spanned<Expr>,
    pub op: LogicalOp,
    pub right: Spanned<Expr>,
}

impl LogicalExpr {
    pub fn new(left: Spanned<Expr>, op: LogicalOp, right: Spanned<Expr>) -> Self {
        Self { left, op, right }
    }
}

impl std::fmt::Display for LogicalExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} {}", self.left, self.op, self.right)
    }
}

/// Helper type to differentiate between property and function call.
#[derive(Debug)]
pub enum Property {
    Ident(ChumskySpanned<Variable>),
    Call(ChumskySpanned<Variable>, Option<Vec<ChumskySpanned<Expr>>>),
}

const MAX_NUMBER_OF_ARGUMENTS: usize = 255;

/// Combines all possible binary expression parsers with precedence.
///
/// The top level grammar rule presented is `equality`.
/// The following binary / unary grammar rules are covered:
///
/// logic_or       → logic_and ( "or" logic_and )* ;
/// logic_and      → equality ( "and" equality )* ;
/// equality       → comparison ( ( "!=" | "==" ) comparison )* ;
/// comparison     → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
/// term           → factor ( ( "-" | "+" ) factor )* ;
/// factor         → unary ( ( "/" | "*" ) )* unary ;
/// unary          → ( "!" | "-" ) unary ;
/// call           → primary ( "(" arguments? ")" | "." IDENTIFIER )* ;
///
/// arguments      → expression ( "," expression )* ;
///
/// TODO: find better parser name
pub fn equality<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let mut call = Recursive::declare();

    recursive(|p| {
        let parenthesized = p
            .clone()
            .delimited_by(just(Token::LeftParen), just(Token::RightParen))
            .map_with(|expr, e| Expr::group(expr).with_span(e.span()));

        call.define({
            let arguments = p
                .clone()
                .separated_by(just(Token::Comma))
                .at_most(MAX_NUMBER_OF_ARGUMENTS)
                .collect::<Vec<_>>()
                .labelled("function args");

            let method = ident()
                .then(
                    arguments
                        .clone()
                        .or_not()
                        .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                )
                .map(|(callee, arguments)| Property::Call(callee, arguments))
                .spanned()
                .labelled("method");

            let ident = ident().map(Property::Ident).spanned().labelled("property");

            let call = primary()
                .then(
                    arguments
                        .or_not()
                        .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                )
                .map_with(|(callee, arguments), e| {
                    Expr::call(callee, arguments).with_span(e.span())
                })
                .labelled("function call");

            call.or(primary()).foldl_with(
                just(Token::Dot).ignore_then(method.or(ident)).repeated(),
                |expr, next: ChumskySpanned<Property>, e| match next.inner {
                    Property::Ident(ident) => Expr::get(expr, ident).with_span(e.span()),
                    Property::Call(callee, arguments) => {
                        let get = Expr::get(expr, callee).with_span(e.span());
                        Expr::call(get, arguments).with_span(e.span())
                    }
                },
            )
        });

        (parenthesized.or(call)).pratt((
            // unary operators
            prefix(11, just(Token::Bang), |_, r, e| {
                Expr::unary(UnaryOp::Bang, r).with_span(e.span())
            }),
            prefix(11, just(Token::Minus), |_, r, e| {
                Expr::unary(UnaryOp::Negate, r).with_span(e.span())
            }),
            // multiplication
            infix(left(10), just(Token::Star), |l, _, r, e| {
                Expr::binary(l, BinaryOp::Mul, r).with_span(e.span())
            }),
            infix(left(10), just(Token::Slash), |l, _, r, e| {
                Expr::binary(l, BinaryOp::Div, r).with_span(e.span())
            }),
            // addition
            infix(left(9), just(Token::Plus), |l, _, r, e| {
                Expr::binary(l, BinaryOp::Add, r).with_span(e.span())
            }),
            infix(left(9), just(Token::Minus), |l, _, r, e| {
                Expr::binary(l, BinaryOp::Subtract, r).with_span(e.span())
            }),
            // equality
            infix(left(8), just(Token::BangEqual), |l, _, r, e| {
                Expr::binary(l, BinaryOp::BangEqual, r).with_span(e.span())
            }),
            infix(left(8), just(Token::EqualEqual), |l, _, r, e| {
                Expr::binary(l, BinaryOp::EqualEqual, r).with_span(e.span())
            }),
            // comparison
            infix(left(7), just(Token::Greater), |l, _, r, e| {
                Expr::binary(l, BinaryOp::Greater, r).with_span(e.span())
            }),
            infix(left(7), just(Token::GreaterEqual), |l, _, r, e| {
                Expr::binary(l, BinaryOp::GreaterEqual, r).with_span(e.span())
            }),
            infix(left(7), just(Token::Less), |l, _, r, e| {
                Expr::binary(l, BinaryOp::Less, r).with_span(e.span())
            }),
            infix(left(7), just(Token::LessEqual), |l, _, r, e| {
                Expr::binary(l, BinaryOp::LessEqual, r).with_span(e.span())
            }),
            // Logical operators
            infix(left(6), just(Token::AndKw), |l, _, r, e| {
                Expr::logical(l, LogicalOp::And, r).with_span(e.span())
            }),
            infix(left(5), just(Token::OrKw), |l, _, r, e| {
                Expr::logical(l, LogicalOp::Or, r).with_span(e.span())
            }),
        ))
    })
}

/// A binary expression with left and right hand side expressions.
#[derive(Debug, Clone, PartialEq)]
pub struct BinaryExpr {
    pub left: Spanned<Expr>,
    pub op: BinaryOp,
    pub right: Spanned<Expr>,
}

impl BinaryExpr {
    pub fn new(left: Spanned<Expr>, op: BinaryOp, right: Spanned<Expr>) -> Self {
        Self { left, op, right }
    }
}

impl std::fmt::Display for BinaryExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.left, self.op, self.right)
    }
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use super::equality;
    use crate::{ExprResult, tests::scan_tokens};

    fn parse(input: &str) -> ExprResult<'_> {
        equality().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parse_binary_calculations() {
        assert!(parse("1 * 2").is_ok());
        assert!(parse("4 / 0").is_ok());
        assert!(parse("4 + 10").is_ok());
        assert!(parse("123 - 23").is_ok());
    }

    #[test]
    fn parse_nested_binary() {
        assert!(parse("(1 * (3 - 1)) == 1").is_ok());
    }

    #[test]
    fn parse_invalid_binary_calculations() {
        assert!(parse("12 * * 2").is_err());
        assert!(parse("(1 * (3 - 4) == 1").is_err());
        assert!(parse("((1 * 13) - 4 * (1 : 2))").is_err());
    }

    #[test]
    fn parse_binary_comparisons() {
        assert!(parse("1 != 2").is_ok());
        assert!(parse("42 == 42").is_ok());
        assert!(parse("1 == 4").is_ok());
        assert!(parse("1 < 4").is_ok());
        assert!(parse("1 <= 4").is_ok());
        assert!(parse("5 > 4").is_ok());
        assert!(parse("9 >= 4").is_ok());
    }

    #[test]
    fn parse_invalid_binary_comparisons() {
        assert!(parse("a ! b").is_err());
        assert!(parse("a == == b").is_err());
        assert!(parse("a <> b").is_err());
    }

    #[test]
    fn parses_unary_negate_expressions() {
        assert!(parse("-32").is_ok());
        assert!(parse("--32").is_ok());
        assert!(parse("---(32)").is_ok());
        assert!(parse("-((32))").is_ok());
        assert!(parse("-abc").is_ok());
        assert!(parse("-(-test(1, 2))").is_ok());
    }

    #[test]
    #[ignore]
    fn detects_invalid_negate_expressions() {
        assert!(parse("-true").is_err());
        assert!(parse("-(-false)").is_err());
        assert!(parse("-\"hello\"").is_err());
    }

    #[test]
    fn parses_unary_bang_expressions() {
        assert!(parse("!true").is_ok());
        assert!(parse("!!false").is_ok());
        assert!(parse("!0.0").is_ok());
        assert!(parse("!\"hello\"").is_ok());
        assert!(parse("!(!!variable)").is_ok());
        assert!(parse("!isvalid(1, 2)").is_ok());
    }

    #[test]
    fn parses_function_calls() {
        assert!(parse("hello()").is_ok());
        assert!(parse("hello(-1)").is_ok());
        assert!(parse("hello(!true)").is_ok());
        assert!(parse("hello(-bar(!1))").is_ok());
        assert!(parse("hello(wolrd(1, 2), true)").is_ok());
        assert!(parse("hello(1 + 2)").is_ok());
    }

    #[test]
    fn parses_instance_fields() {
        assert!(parse("primary").is_ok());
        assert!(parse("hello.world").is_ok());
        assert!(parse("lisa.marge.simpsons(maggie)").is_ok());
        assert!(parse("hello.test(n)").is_ok());
        assert!(parse("egg.scramble(3).with(cheddar)").is_ok());
    }

    #[test]
    fn parses_logical_operators() {
        assert!(parse("true and false").is_ok());
        assert!(parse("(1 + 2) or (3 * 4)").is_ok());
    }
}
