use chumsky::span::Spanned;
use ci_scanner::Token;

use crate::{BinaryExpr, BinaryOp, Literal, ParserError, UnaryExpr, UnaryOp, group::GroupExpr};

#[derive(Debug, Clone, PartialEq)]
pub enum Variable {
    Ident(String),
}

impl std::fmt::Display for Variable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Variable::Ident(ident) => write!(f, "{ident}"),
        }
    }
}

/// Main Expression type.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Error Type
    Error(ParserError),
    /// A literal, e.g. `nil`, `1234`
    Literal(Literal),
    /// A binary expression, e.g. `1 + 2`
    Binary(Box<BinaryExpr>),
    /// An unaray expression, e.g. `!1234`
    Unary(Box<UnaryExpr>),
    /// An identifier or variable
    Variable(Variable),
    /// Grouped expression, delimited by parentheses
    Group(Box<GroupExpr>),
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Error(error) => write!(f, "{}", error),
            Expr::Literal(literal) => write!(f, "{literal}"),
            Expr::Binary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Unary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Variable(variable) => write!(f, "{}", variable),
            Expr::Group(inner) => write!(f, "{}", inner),
        }
    }
}

impl Expr {
    pub fn unary(token: Token, rhs: Spanned<Expr>) -> Self {
        let op = UnaryOp::cast(token).expect("Failed to cast token");
        Self::Unary(Box::new(UnaryExpr::new(op, rhs)))
    }

    pub fn binary(lhs: Spanned<Expr>, op: BinaryOp, rhs: Spanned<Expr>) -> Self {
        Self::Binary(Box::new(BinaryExpr::new(lhs, op, rhs)))
    }

    pub fn logic(lhs: Spanned<Expr>, token: Token, rhs: Spanned<Expr>) -> Self {
        let op = BinaryOp::cast(token).expect("Failed to cast token");
        Self::binary(lhs, op, rhs)
    }

    pub fn number(value: f64) -> Self {
        Self::Literal(Literal::Number(value))
    }

    pub fn ident(ident: String) -> Self {
        Self::Variable(Variable::Ident(ident))
    }

    pub fn group(expr: Spanned<Expr>) -> Self {
        Self::Group(Box::new(GroupExpr::new(expr)))
    }

    pub fn is_binary(&self) -> bool {
        matches!(self, Self::Binary(_))
    }
}
