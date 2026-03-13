use ariadne::{Color, Fmt, Label, Report, ReportKind};
use ci_interpreter::{
    BinaryOpMismatchError, CallableError, FunctionArgumentsError, ResolveError, RuntimeError,
    TypeMismatchError,
};
use ci_parser::{ParserError, Spanned, Variable};

pub type ErrorReport<'r> = ariadne::Report<'r, (String, std::ops::Range<usize>)>;

/// Trait to generate an error report.
pub trait Reporter {
    fn report(&self, filename: &str) -> ErrorReport<'_>;
}

impl Reporter for BinaryOpMismatchError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        let filename = filename.to_string();
        let BinaryOpMismatchError { left, right, op } = self;

        let total_span = left.span.start..right.span.end;
        let left_label = Label::new((filename.clone(), left.span.clone()))
            .with_message(format!("is of type {}", left.type_name()))
            .with_color(Color::Blue);
        let right_label = Label::new((filename.clone(), right.span.clone()))
            .with_message(format!("is of type {}", right.type_name()))
            .with_color(Color::Green);

        let op_types = op.supported_types().join(", ");
        let note = format!(
            "Both values of binary operator '{}' must coerce to type '{}'",
            op.fg(Color::Green),
            op_types.fg(Color::Green)
        );

        Report::build(ReportKind::Error, (filename.clone(), total_span))
            .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
            .with_code(3)
            .with_message(self.to_string())
            .with_label(left_label)
            .with_label(right_label)
            .with_note(note)
            .finish()
    }
}

impl Reporter for TypeMismatchError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        let filename = filename.to_string();
        let TypeMismatchError { value, expected } = self;
        let span = value.span.clone();

        let label = Label::new((filename.clone(), span))
            .with_message(format!("Type does not evaluate to '{expected}'"))
            .with_color(Color::Red);

        Report::build(ReportKind::Error, (filename.clone(), value.span.clone()))
            .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
            .with_code(3)
            .with_message(self.to_string())
            .with_label(label)
            .finish()
    }
}

impl Reporter for CallableError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        let filename = filename.to_string();

        match self {
            CallableError::NotFound(expr) => {
                let fn_name = expr.value.to_string();
                let reason = self.to_string();
                let span = expr.span.clone();
                let label = Label::new((filename.clone(), span.clone()))
                    .with_message(format!(
                        "Function {} not defined",
                        fn_name.clone().fg(Color::Blue)
                    ))
                    .with_color(Color::Red);

                Report::build(ReportKind::Error, (filename.clone(), span.clone()))
                    .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
                    .with_code(3)
                    .with_message(reason)
                    .with_label(label)
                    .finish()
            }
            CallableError::ArityMismatch(error) => {
                let FunctionArgumentsError {
                    callee,
                    arguments,
                    expected,
                } = error;
                let reason = self.to_string();
                let fn_name = callee.value.clone();
                let span = callee.span.clone();

                let label = Label::new((filename.clone(), span.clone()))
                    .with_message(format!(
                        "Function expected {} arguments, {} were given",
                        expected.fg(Color::Blue),
                        arguments.len().fg(Color::Green)
                    ))
                    .with_color(Color::Red);

                Report::build(ReportKind::Error, (filename.clone(), span.clone()))
                    .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
                    .with_code(3)
                    .with_message(reason)
                    .with_label(label)
                    .with_help(format!(
                        "Check the arguments of function {}",
                        fn_name.fg(Color::Green)
                    ))
                    .finish()
            }
        }
    }
}

fn report_undefined_ident<'a>(
    variable: &Spanned<Variable>,
    reason: String,
    filename: &str,
) -> ErrorReport<'a> {
    let filename = filename.to_string();
    let span = variable.span.clone();

    let label = Label::new((filename.clone(), span.clone()))
        .with_message(format!(
            "Unidentified variable {}",
            variable.fg(Color::Blue)
        ))
        .with_color(Color::Red);

    Report::build(ReportKind::Error, (filename.clone(), span.clone()))
        .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
        .with_code(3)
        .with_message(reason)
        .with_label(label)
        .finish()
}

impl Reporter for RuntimeError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        // TODO: handle other errors
        match self {
            RuntimeError::BinaryOpMismatch(error) => error.report(filename),
            RuntimeError::TypeMismatch(error) => error.report(filename),
            RuntimeError::CallableError(error) => error.report(filename),
            RuntimeError::UndefinedIdent(variable) => {
                report_undefined_ident(variable, self.to_string(), filename)
            }
            RuntimeError::ResolveError(error) => error.report(filename),
            _ => unimplemented!(),
        }
    }
}

impl Reporter for ParserError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        let filename = filename.to_string();
        let span = self.span();
        let label = Label::new((filename.clone(), span.clone()))
            .with_message(self.reason().to_string())
            .with_color(Color::Red);

        Report::build(ReportKind::Error, (filename.clone(), span.clone()))
            .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
            .with_code(3)
            .with_message(self.reason().to_string())
            .with_label(label)
            .finish()
    }
}

impl Reporter for ResolveError {
    fn report(&self, filename: &str) -> ErrorReport<'_> {
        let filename = filename.to_string();
        let span = self.span();
        let label = Label::new((filename.clone(), span.clone()))
            .with_message(self.to_string())
            .with_color(Color::Red);

        Report::build(ReportKind::Error, (filename.clone(), span.clone()))
            .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
            .with_code(3)
            .with_message(self.to_string())
            .with_label(label)
            .finish()
    }
}
