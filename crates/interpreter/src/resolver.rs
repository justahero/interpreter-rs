use std::collections::HashMap;

use ci_parser::{ClassDeclaration, Expr, Function, Spanned, Statement, Variable};

use crate::{Interpreter, class::LoxClass};

pub type Scope = HashMap<String, LocalVariable>;

#[derive(Debug, thiserror::Error)]
pub enum ResolveError {
    #[error("Can't read local variable '{}' in its own initializer.", _0)]
    FoundInInitializer(Spanned<Variable>),
    #[error("Variable with the name '{}' already in scope.", _0)]
    AlreadyInScope(Spanned<Variable>),
    #[error("Can't return from top-level code.")]
    InvalidReturn(Box<Spanned<Statement>>),
    #[error("Can't use 'this' keyword outside a class.")]
    ThisOutsideClass(Spanned<Variable>),
    #[error("Can't return from with initializer.")]
    ReturnInInitializer(Box<Spanned<Statement>>),
    #[error("Class '{}' can't inherit from itself.", _0)]
    SameSuperclass(Spanned<Variable>),
}

impl ResolveError {
    pub fn span(&self) -> std::ops::Range<usize> {
        match self {
            ResolveError::FoundInInitializer(variable) => variable.span.clone(),
            ResolveError::AlreadyInScope(variable) => variable.span.clone(),
            ResolveError::InvalidReturn(stmt) => stmt.span.clone(),
            ResolveError::ThisOutsideClass(variable) => variable.span.clone(),
            ResolveError::ReturnInInitializer(variable) => variable.span.clone(),
            ResolveError::SameSuperclass(name) => name.span.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FunctionType {
    /// Resolving a function type
    Function,
    /// Resolving a method type
    Method,
    /// Resolving an initializer / constructor
    Initializer,
}

/// To walk syntax node and resolve variables.
pub trait VariablesResolver {
    fn resolve(&self, resolver: &mut Resolver) -> Result<(), ResolveError>;
}

/// A type to mark a variable as resolved.
#[derive(Debug)]
pub struct LocalVariable {
    /// The variable is marked as defined (when initialized)
    pub is_defined: bool,
    /// The associated slot.
    pub slot: usize,
}

impl LocalVariable {
    pub fn new(slot: usize) -> Self {
        Self {
            slot,
            is_defined: false,
        }
    }
}

/// The class type a resolver can be in.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ClassType {
    Class,
}

#[derive(Debug)]
pub struct Resolver<'a> {
    /// Reference to the interpreter.
    pub interpreter: &'a mut Interpreter,
    /// The scope stack, only used for local block scopes, ignoring global variables.
    pub scopes: Vec<Scope>,
    /// The current set class type
    pub current_class: Option<ClassType>,
    /// The current function / method type
    pub current_function: Option<FunctionType>,
}

impl<'a> Resolver<'a> {
    pub fn new(interpreter: &'a mut Interpreter) -> Self {
        Self {
            interpreter,
            scopes: Vec::new(),
            current_class: None,
            current_function: None,
        }
    }

    /// Resolves all given statemetns, e.g. from a program or block.
    pub fn resolve(&mut self, statements: &[Spanned<Statement>]) -> Result<(), ResolveError> {
        for statement in statements.iter() {
            statement.resolve(self)?;
        }
        Ok(())
    }

    /// Resolves a given variable by checking scopes.
    pub fn resolve_local(&mut self, _expr: &Spanned<Expr>, name: &str) -> Result<(), ResolveError> {
        for i in (0..self.scopes.len()).rev() {
            let scope = &self.scopes[i];
            if let Some(_variable) = scope.get(name) {
                // successfully resolved local variable.
                break;
            }
        }
        Ok(())
    }

    /// Resolves the content of a function
    pub fn resolve_function(
        &mut self,
        function_type: FunctionType,
        parameters: &[Spanned<Variable>],
        statements: &[Spanned<Statement>],
    ) -> Result<(), ResolveError> {
        let previous = self.current_function;
        self.current_function = Some(function_type);

        self.begin_scope();
        for param in parameters.iter() {
            self.declare(param.clone())?;
            self.define(param.as_ref())?;
        }

        for statement in statements {
            statement.resolve(self)?;
        }

        self.end_scope();
        self.current_function = previous;
        Ok(())
    }

    /// Declares a new variable, makes it known to current scope.
    pub fn declare(&mut self, variable: Spanned<Variable>) -> Result<(), ResolveError> {
        let name = variable.as_ref().to_string();
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(&name) {
                return Err(ResolveError::AlreadyInScope(variable));
            }
            scope.insert(name, LocalVariable::new(scope.len()));
        }
        Ok(())
    }

    /// Marks a variable as initialized / defined.
    pub fn define(&mut self, name: &str) -> Result<(), ResolveError> {
        if let Some(scope) = self.scopes.last_mut() {
            scope
                .entry(name.to_string())
                .and_modify(|variable| variable.is_defined = true);
        }
        Ok(())
    }

    /// Returns the current scope
    pub fn scope(&self) -> Option<&Scope> {
        self.scopes.last()
    }

    /// Returns the current scope
    pub fn scope_mut(&mut self) -> Option<&mut Scope> {
        self.scopes.last_mut()
    }

    /// Returns the current class type
    pub fn class_type(&self) -> Option<ClassType> {
        self.current_class
    }

    /// Sets the class type
    pub fn set_class_type(&mut self, class_type: Option<ClassType>) {
        self.current_class = class_type;
    }

    /// Returns the current function type
    pub fn current_function(&self) -> Option<FunctionType> {
        self.current_function
    }

    /// Open a new scope.
    ///
    /// Variables declared at the top are not tracked in local scopes.
    pub fn begin_scope(&mut self) {
        self.scopes.push(Scope::new());
    }

    /// Ends / removes the current scope.
    ///
    /// Only used for local block scopes.
    pub fn end_scope(&mut self) {
        debug_assert!(!self.scopes.is_empty());
        self.scopes.pop();
    }
}

impl VariablesResolver for Spanned<Statement> {
    fn resolve(&self, resolver: &mut Resolver) -> Result<(), ResolveError> {
        let Spanned {
            value: statement, ..
        } = self;
        match statement {
            Statement::Dummy => (),
            Statement::Print(expr) => expr.resolve(resolver)?,
            Statement::Return(expr) => {
                if resolver.scopes.is_empty() {
                    return Err(ResolveError::InvalidReturn(Box::new(self.clone())));
                }
                if resolver.current_function() == Some(FunctionType::Initializer) {
                    return Err(ResolveError::ReturnInInitializer(Box::new(self.clone())));
                }
                if let Some(expr) = expr {
                    expr.resolve(resolver)?;
                }
            }
            Statement::Expression(expr) => {
                expr.resolve(resolver)?;
            }
            Statement::VarDeclaration {
                variable,
                initializer,
            } => {
                resolver.declare(variable.clone())?;
                if let Some(initializer) = initializer {
                    initializer.resolve(resolver)?;
                }
                resolver.define(variable.as_ref())?;
            }
            Statement::Block(statements) => {
                resolver.begin_scope();
                resolver.resolve(statements)?;
                resolver.end_scope();
            }
            Statement::If {
                condition,
                then_,
                else_,
            } => {
                condition.resolve(resolver)?;
                then_.resolve(resolver)?;
                if let Some(else_) = else_ {
                    else_.resolve(resolver)?;
                }
            }
            Statement::While { condition, body } => {
                condition.resolve(resolver)?;
                body.resolve(resolver)?;
            }
            Statement::For(statement) => {
                statement.init.resolve(resolver)?;
                if let Some(condition) = &statement.condition {
                    condition.resolve(resolver)?;
                }
                if let Some(increment) = &statement.increment {
                    increment.resolve(resolver)?;
                }
                statement.statement.resolve(resolver)?;
            }
            Statement::FunDeclaration(fun) => {
                let Function {
                    name,
                    parameters,
                    statements,
                } = fun.as_ref();
                resolver.declare(name.clone())?;
                resolver.define(name.as_ref())?;
                resolver.resolve_function(
                    FunctionType::Function,
                    parameters.as_slice(),
                    statements,
                )?;
            }
            Statement::ClassDeclaraion(declaration) => {
                let ClassDeclaration {
                    name,
                    superclass,
                    methods,
                } = declaration.as_ref();

                resolver.begin_scope();
                resolver.set_class_type(Some(ClassType::Class));

                resolver.declare(name.clone())?;
                resolver.define(name.as_ref())?;

                if let Some(superclass) = superclass {
                    if name.as_ref() == superclass.value.to_string() {
                        return Err(ResolveError::SameSuperclass(name.clone()));
                    }
                    superclass.resolve(resolver)?;
                }

                if let Some(scope) = resolver.scope_mut() {
                    scope.insert(
                        "this".to_string(),
                        LocalVariable {
                            is_defined: true,
                            slot: scope.len(),
                        },
                    );
                }

                for method in methods {
                    let Function {
                        parameters,
                        statements,
                        ..
                    } = &method.value;
                    let function_type = match method.name.to_string().eq(LoxClass::INITIALIZER) {
                        true => FunctionType::Initializer,
                        false => FunctionType::Method,
                    };

                    resolver.resolve_function(function_type, parameters, statements)?;
                }

                resolver.end_scope();
            }
        }
        Ok(())
    }
}

impl VariablesResolver for Spanned<Expr> {
    fn resolve(&self, resolver: &mut Resolver) -> Result<(), ResolveError> {
        let Spanned { value: expr, .. } = self;
        match expr {
            Expr::Error(_) => {}
            Expr::Literal(_) => {}
            Expr::Binary(expr) => {
                expr.left.resolve(resolver)?;
                expr.right.resolve(resolver)?;
            }
            Expr::Logical(expr) => {
                expr.left.resolve(resolver)?;
                expr.right.resolve(resolver)?;
            }
            Expr::Unary(expr) => {
                expr.right.resolve(resolver)?;
            }
            Expr::Variable(variable) => {
                if let Some(scope) = resolver.scopes.last()
                    && let Some(LocalVariable {
                        is_defined: false, ..
                    }) = scope.get(variable.as_ref())
                {
                    return Err(ResolveError::FoundInInitializer(variable.clone()));
                }

                resolver.resolve_local(self, variable.as_ref())?;
            }
            Expr::Group(group) => {
                group.expr.resolve(resolver)?;
            }
            Expr::Assignment(assignment) => {
                assignment.right.resolve(resolver)?;
                resolver.resolve_local(self, assignment.variable.as_ref())?;
            }
            Expr::FnCall(call) => {
                call.callee.resolve(resolver)?;
                for arg in &call.arguments {
                    arg.resolve(resolver)?;
                }
            }
            Expr::Get(get) => {
                get.expr.resolve(resolver)?;
            }
            Expr::Set(set) => {
                set.expr.resolve(resolver)?;
                set.value.resolve(resolver)?;
            }
            Expr::This(variable) => {
                if resolver.class_type().is_none() {
                    return Err(ResolveError::ThisOutsideClass(variable.clone()));
                }

                resolver.resolve_local(self, variable.as_ref())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use ci_parser::LoxParser;

    use crate::{Interpreter, Resolver, resolver::ResolveError};

    /// Helper method to resolve parsed Lox source.
    fn resolve(source: &str) -> Result<(), ResolveError> {
        let statements = LoxParser::scan(source)
            .parse_program()
            .expect("Failed to parse program");

        let mut interpreter = Interpreter::new();
        let mut resolver = Resolver::new(&mut interpreter);
        resolver.resolve(&statements)
    }

    #[test]
    fn resolve_fails_with_top_level_return_statement() {
        let source = r#"
            var language = "lox";
            return language;
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::InvalidReturn(_))
        ))
    }

    #[test]
    fn resolve_fails_when_shadowing_variable() {
        let source = r#"
            var a = "outer";
            {
                var a = a;
            }
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::FoundInInitializer(_))
        ));
    }

    #[test]
    fn resolve_fails_with_duplicate_var_definitions() {
        let source = r#"
            fun bad() {
                var a = "first";
                var a = "second";
            }
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::AlreadyInScope(_))
        ));
    }

    #[test]
    fn resolve_fails_with_top_level_this_keyword() {
        let source = r#"
            print this;
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::ThisOutsideClass(_))
        ));
    }

    #[test]
    fn resolve_fails_with_this_keyword_in_function() {
        let source = r#"
            fun notAMethod() {
                print this;
            }
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::ThisOutsideClass(_))
        ));
    }

    #[test]
    fn resolve_fails_when_value_returned_in_initializer() {
        let source = r#"
            class Foo {
                init() {
                    return "something else";
                }
            }
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::ReturnInInitializer(_))
        ));
    }

    #[test]
    fn resolve_superclass_with_same_name_returns_error() {
        let source = r#"
            class Oops < Oops {}
        "#;
        assert!(matches!(
            resolve(source),
            Err(ResolveError::SameSuperclass(_))
        ));
    }
}
