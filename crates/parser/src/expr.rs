use chumsky::span::Spanned;
use ci_scanner::Token;

use crate::{
    BinaryExpr, BinaryOp, FnCallExpr, Literal, LogicalExpr, LogicalOp, ParserError, UnaryExpr,
    UnaryOp, assignment::AssignmentExpr, group::GroupExpr,
};

/// Refactor a single Identifier.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct Variable(String);

impl std::fmt::Display for Variable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Variable {
    pub fn new(ident: String) -> Self {
        Self(ident)
    }
}

impl AsRef<str> for Variable {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl From<Spanned<Variable>> for crate::Spanned<Expr> {
    fn from(variable: Spanned<Variable>) -> Self {
        let span = variable.span.into_range();
        let variable = crate::Spanned::new(variable.inner.clone(), span.clone());
        crate::Spanned::new(Expr::Variable { variable }, span)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GetExpr {
    pub name: crate::Spanned<Variable>,
    pub expr: crate::Spanned<Expr>,
}

impl GetExpr {
    pub fn new(name: crate::Spanned<Variable>, expr: crate::Spanned<Expr>) -> Self {
        Self { name, expr }
    }
}

impl std::fmt::Display for GetExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<method {}>", self.name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetExpr {
    /// The left hand side expression
    pub expr: Box<crate::Spanned<Expr>>,
    /// The name of the variable to set as last chained property
    pub name: crate::Spanned<Variable>,
    /// The right hand side value
    pub value: Box<crate::Spanned<Expr>>,
}

impl SetExpr {
    pub fn new(
        expr: crate::Spanned<Expr>,
        name: crate::Spanned<Variable>,
        value: crate::Spanned<Expr>,
    ) -> Self {
        Self {
            expr: Box::new(expr),
            name,
            value: Box::new(value),
        }
    }
}

impl std::fmt::Display for SetExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<set {}>", self.name,)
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
    Variable { variable: crate::Spanned<Variable> },
    /// Grouped expression, delimited by parentheses
    Group(Box<GroupExpr>),
    /// An assignment expression
    Assignment(Box<AssignmentExpr>),
    /// A function / method call
    FnCall(Box<FnCallExpr>),
    /// A Get expression by name, e.g. `hello.world`
    Get(Box<GetExpr>),
    /// A Set expression
    Set(Box<SetExpr>),
    /// This keyword expression.
    This(crate::Spanned<Variable>),
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Error(error) => write!(f, "{}", error),
            Expr::Literal(literal) => write!(f, "{literal}"),
            Expr::Binary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Unary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Logical(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Variable { variable } => write!(f, "{}", variable),
            Expr::Group(inner) => write!(f, "{}", inner),
            Expr::Assignment(expr) => write!(f, "{}", expr.as_ref()),
            Expr::FnCall(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Get(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Set(expr) => write!(f, "{}", expr.as_ref()),
            Expr::This(variable) => write!(f, "{}", variable),
        }
    }
}

impl Expr {
    pub fn unary(op: UnaryOp, rhs: Spanned<Expr>) -> Self {
        Self::Unary(Box::new(UnaryExpr::new(op, rhs.into())))
    }

    pub fn binary(lhs: Spanned<Expr>, op: BinaryOp, rhs: Spanned<Expr>) -> Self {
        Self::Binary(Box::new(BinaryExpr::new(lhs.into(), op, rhs.into())))
    }

    pub fn logical(lhs: Spanned<Expr>, op: LogicalOp, rhs: Spanned<Expr>) -> Self {
        Self::Logical(Box::new(LogicalExpr::new(lhs.into(), op, rhs.into())))
    }

    pub fn number(value: f64) -> Self {
        Self::Literal(Literal::Number(value))
    }

    pub fn ident(variable: Spanned<Variable>) -> Self {
        Self::Variable {
            variable: variable.into(),
        }
    }

    pub fn group(expr: Spanned<Expr>) -> Self {
        Self::Group(Box::new(GroupExpr::new(expr.into())))
    }

    pub fn assignment(variable: Spanned<Variable>, rhs: Spanned<Expr>) -> Self {
        Self::Assignment(Box::new(AssignmentExpr::new(variable.into(), rhs.into())))
    }

    pub fn get(expr: Spanned<Expr>, name: Spanned<Variable>) -> Self {
        Self::Get(Box::new(GetExpr::new(name.into(), expr.into())))
    }

    pub fn set(
        expr: crate::Spanned<Expr>,
        name: crate::Spanned<Variable>,
        value: Spanned<Expr>,
    ) -> Self {
        Self::Set(Box::new(SetExpr::new(expr, name, value.into())))
    }

    pub fn call<E>(callee: E, arguments: Option<Vec<Spanned<Expr>>>) -> Self
    where
        E: Into<crate::Spanned<Expr>>,
    {
        let arguments = arguments
            .unwrap_or_default()
            .into_iter()
            .map(From::from)
            .collect::<Vec<_>>();

        Self::FnCall(Box::new(FnCallExpr::new(callee.into(), arguments)))
    }

    pub fn this(token: Spanned<Token>) -> Self {
        Self::This(crate::Spanned::new(
            Variable::new(token.inner.to_string()),
            token.span.into_range(),
        ))
    }
}
