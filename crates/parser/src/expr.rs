use chumsky::span::Spanned;

use crate::{
    BinaryExpr, BinaryOp, Literal, ParserError, UnaryExpr, UnaryOp,
    assignment::AssignmentExpr,
    group::GroupExpr,
    logical::{LogicalExpr, LogicalOp},
    unary::FnCallExpr,
};

#[derive(Debug, Clone, PartialEq, Hash)]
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
    /// A logical expression, e.g. `x and y`.
    Logical(Box<LogicalExpr>),
    /// An unaray expression, e.g. `!1234`
    Unary(Box<UnaryExpr>),
    /// An identifier or variable
    Variable(Variable),
    /// Grouped expression, delimited by parentheses
    Group(Box<GroupExpr>),
    /// An assignment expression
    Assignment(Box<AssignmentExpr>),
    /// A function call
    FnCall(Box<FnCallExpr>),
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Error(error) => write!(f, "{}", error),
            Expr::Literal(literal) => write!(f, "{literal}"),
            Expr::Binary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Unary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Logical(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Variable(variable) => write!(f, "{}", variable),
            Expr::Group(inner) => write!(f, "{}", inner),
            Expr::Assignment(expr) => write!(f, "{}", expr.as_ref()),
            Expr::FnCall(expr) => write!(f, "{}", expr.as_ref()),
        }
    }
}

impl Expr {
    pub fn variable(ident: String) -> Self {
        Self::Variable(Variable::Ident(ident.to_string()))
    }

    pub fn unary(op: UnaryOp, rhs: Spanned<Expr>) -> Self {
        Self::Unary(Box::new(UnaryExpr::new(op, rhs)))
    }

    pub fn binary(lhs: Spanned<Expr>, op: BinaryOp, rhs: Spanned<Expr>) -> Self {
        Self::Binary(Box::new(BinaryExpr::new(lhs, op, rhs)))
    }

    pub fn logical(lhs: Spanned<Expr>, op: LogicalOp, rhs: Spanned<Expr>) -> Self {
        Self::Logical(Box::new(LogicalExpr::new(lhs, op, rhs)))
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

    pub fn assignment(variable: Spanned<Variable>, rhs: Spanned<Expr>) -> Self {
        Self::Assignment(Box::new(AssignmentExpr::new(variable, rhs)))
    }

    pub fn call(expr: Spanned<Expr>, arguments: Option<Vec<Spanned<Expr>>>) -> Self {
        Self::FnCall(Box::new(FnCallExpr::new(
            expr,
            arguments.unwrap_or_default(),
        )))
    }
}
